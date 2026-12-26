//! Saying a chosen candidate and the topics a resident cares about (A11).

use super::*;

impl Life {
    /// The thing a resident cares about in a line it overheard (not said to it), if any: a thing its
    /// work is short of, or one it holds that someone it likes asks for. This is what makes it
    /// join the talk. Nothing is cared about in a line that was not heard whole.
    pub(crate) fn cared_topic(&mut self, who: PersonId, from: PersonId, text: &str, cx: &Ctx) -> Option<Concept> {
        if text.contains("...") {
            return None;
        }
        let now = cx.sim.now();
        let (concept, asked) = self.news_plans.about(text)?;
        let living = self.living.as_ref()?;
        let work = cx.sim.world().people.get(who.index())?.work;
        let lacks = shortages(who, work, living, &cx.soc.minds, now);
        let liked = cx.soc.minds.relation(who, from).liking >= 10;
        kinds_for(concept)
            .iter()
            .any(|&k| lacks.iter().any(|s| s.0 == k) || (asked && liked && believed(&cx.soc.minds, who, person_key(k, who), now).is_some_and(|n| n > 0)))
            .then_some(concept)
    }

    /// Words, admits and says one candidate. False when it could not be said: the next is tried.
    ///
    /// The floor is asked last (B06A): a check that is held back queues the speaker for a turn, so a candidate that admission
    /// refuses or that cannot be worded must never reach it, or it would keep a place at the head of the queue (for up to
    /// five minutes) for a line that is never said.
    pub(crate) fn say_candidate(&mut self, who: PersonId, me: &Stand, c: &Candidate, cx: &mut Ctx) -> bool {
        self.say_for_proposal(who, me, c, cx, None)
    }

    pub(super) fn say_for_proposal(&mut self, who: PersonId, me: &Stand, c: &Candidate, cx: &mut Ctx, proposal: Option<u32>) -> bool {
        use initiative::Status;
        let Some(p) = c.plan.as_ref() else {
            self.chat.motives_mut().attempt(who, c.id, Status::Refused);
            return false;
        };
        let now = cx.sim.now();
        let view = SpeakerView { minds: &cx.soc.minds, who, now };
        let admission = admit::admit(p, c.claim(), &view, &c.intent);
        if let Admission::Refused(_) = admission {
            self.chat.motives_mut().attempt(who, c.id, Status::Refused);
            self.chat.motives_mut().tally.refused += 1;
            return false;
        }
        // A fact told by a source the resident has found wanting is passed on as heard.
        let mut held = p.clone();
        held.certainty = admit::held_certainty(p, &admission, &cx.soc.minds, who);
        let to = match c.target {
            SpeechTarget::Person(o) => Some(o),
            _ => None,
        };
        // The answer of the decision: the held plan as a message (no record number: the context of
        // the decision is not read here), worded from `wording()`, an equal plan either way.
        let said = crate::answer::Said::of(held, None);
        let (p, via) = said.wording();
        let p = &p;
        let worded = 'word: {
            let g = Ground { sim: &*cx.sim, soc: &*cx.soc, needs: self.needs.as_ref(), living: self.living.as_ref(), projects: &self.projects, stands: Vec::new(), quote: None, requests: &[] };
            let (knows, says) = self.chat.words(who, &g);
            let chat = &self.chat;
            let name = |p: PersonId| g.sim.world().people.get(p.index()).filter(|_| chat.nameable(p)).map(|x| x.name.clone());
            let cxl = LanguageContext { knows, says, referents: Vec::new(), last: None, mentions: Vec::new(), speaker_name: g.sim.world().people.get(who.index()).map(|x| x.name.clone()), addressee_name: to.and_then(name), daypart: Some(daypart(now)), here: None, learned: Vec::new(), coined: Vec::new() };
            let (var, lv) = self.chat.vary(who, p);
            let r = crate::speech::default_tongue().realize_varied(p, &cxl, var);
            if r.text.trim().is_empty() || !r.lost.is_empty() {
                break 'word None;
            }
            // The surface form is drawn from the seed and the line's number; the first form the
            // resident has not said this week is taken, so a line is not said twice in the same words.
            let seed = cx.sim.world().params.seed;
            let mut start = draw(seed, stream::TALK, u64::from(who.0), SALT ^ 0x5048, self.chat.totals().0) as u32 % PHRASES;
            if c.kind == CandKind::Greet && cxl.addressee_name.is_some() {
                // A person met is greeted by name more often than not.
                start = PHRASES / 2 + start % (PHRASES / 2);
            }
            let mut text = r.text.clone();
            if self.chat.motives().said_lately(who, &text, now) || start != 0 {
                for k in 0..PHRASES {
                    let t = crate::speech::default_tongue().realize_phrased(p, &cxl, var, (start + k) % PHRASES).text;
                    if !t.trim().is_empty() && !self.chat.motives().said_lately(who, &t, now) {
                        text = t;
                        break;
                    }
                }
            }
            Some((text, lv))
        };
        let Some((text, line_var)) = worded else {
            self.chat.motives_mut().attempt(who, c.id, Status::NoWords);
            if let (Intent::Held(_), Some(o)) = (&c.intent, to) {
                self.news_missed(who, o, cx);
            }
            return false;
        };
        if !self.floor_allows(who, me, c, cx) {
            self.chat.motives_mut().attempt(who, c.id, Status::Floor);
            return false;
        }
        let id = self.chat.fresh_id();
        self.chat.motives_mut().note_surface(who, &text, now);
        let u = Utter { id, speaker: who, from: *me, text, volume: Volume::Say, to };
        #[cfg(test)]
        crate::pin_said::self_started(p);
        if self.chat.keeps_said() {
            let print = self.chat.motives().last_print;
            let parts = crate::said_record::Part::of(&said, via).into_iter().collect();
            let record = crate::said_record::SaidRecord { source: crate::said_record::Source::Own, who, to, at: now.0, print, text: crate::said_record::text_print(&u.text), parts };
            self.chat.keep_said_row(record);
        }
        self.chat.motives_mut().last_answer = Some((said.clone(), via));
        self.chat.set_next_motive(c.motive);
        self.chat.set_next_line_var(line_var);
        self.chat.count_act(&p.utt.act);
        let sent = c.plan.as_ref().and_then(|p| self.chat.facts_mut().take_pending(who, p));
        let observation = self.chat.motives().observe_line(&u, now, c, proposal);
        let deliveries = self.say(u, cx);
        if let (Some(line), Some(t)) = (observation, self.chat.motives_mut().initiative.as_mut()) {
            t.line(line.delivered(&deliveries));
        }
        let received = |listener| deliveries.iter().any(|d| d.listener == listener && d.understood);
        if let Some(sent) = sent.filter(|s| match s {
            crate::player_facts::Pending::Gossip { to, .. } => received(*to),
            crate::player_facts::Pending::Ask { subject, .. } => received(*subject),
            crate::player_facts::Pending::Voice { .. } => true,
        }) {
            self.chat.facts_mut().said(who, &sent, now);
        }
        let lacking = c.plan.as_ref().map_or(1, crate::line::qty_or_one);
        self.chat.motives_mut().said(who, c, lacking, now);
        // What the listener now has been told, and what the speaker takes it to know.
        if let (CandKind::Tell, Some(o), Some(Claim { key, value })) = (c.kind, to.filter(|&o| received(o)), c.claim()) {
            self.chat.motives_mut().learn.push(Learn::Told { who: o, teller: who, key, value, at: now });
            cx.soc.minds.note_saw_observe(who, o, key, now);
        }
        if let (Intent::Held(_), Some(o)) = (&c.intent, to) {
            if received(o) {
                self.told_news(who, o, cx);
            } else {
                self.news_missed(who, o, cx);
            }
        }
        self.open_predictions_for(who, c, now); // L1: what the resident expects of the line
        true
    }
}
