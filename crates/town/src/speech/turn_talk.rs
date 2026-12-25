//! The turns of a conversation: what was asked, what was replied, and the lines that follow.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;
use lingua::bridge::Tongue;

impl Chat {
    /// A resident asked a visitor something: if it goes unanswered the resident prompts and closes it (packet OC).
    pub(super) fn turns_asked(&mut self, u: &Utter, plan: Option<&SpeechPlan>, now: GameTime, g: &Ground) {
        let Some(to) = u.to.filter(|&t| !g.resident(t)) else { return };
        // "Which product?" keeps the open quantity roles as they are; it opens no question of its own.
        if u.text == crate::turns::WHICH_PRODUCT {
            return;
        }
        // A question for an amount ("How many bags of flour?") is kept as an open quantity role of its good.
        let amount = plan.is_some_and(|p| expect::Open::of(&self.language.said(p).0, now, u.speaker, to).is_some_and(|o| o.role == lingua::mcl::Role::Amount));
        let topic = if let Some(plan) = plan {
            plan.utt.content.as_ref().and_then(|c| match &c.thing {
                Arg::Thing { concept, .. } => Some(*concept),
                _ => None,
            })
        } else {
            if !u.text.trim_end().ends_with('?') { return; }
            crate::turns::topic_of(&u.text)
        };
        let waits = crate::turns::waits(u.speaker, to, g);
        // The question is a thread of its pair: its speech id is what its answer, repair or interruption carries (`Floor::resolve`).
        if self.mode == SpeechMode::Organic {
            self.floor.open_thread(u.id, u.speaker, to, topic, 1, now);
        }
        if amount {
            self.turns.asked_quantity(u.speaker, to, now, u.id, &u.text, topic, waits);
        } else {
            self.turns.asked(u.speaker, to, now, u.id, &u.text, topic, waits);
        }
    }

    /// The player is typing a line to the residents: what they owe of their own questions waits for it.
    pub(crate) fn typing(&mut self, player: PersonId, now: GameTime) {
        self.turns.typing(player, now);
    }

    /// A bare count in a line heard ("Five bags.", "Five loaves.", "Five."): the count, the container it is in (a
    /// bag, a basket, a bowl, a cup) and the good it names, when it names one. `None` for any other line. A line
    /// that gives no count ("Some flour.") is no count.
    pub(super) fn bare_quantity(tongue: &dyn Tongue, text: &str) -> Option<(u32, Option<Concept>, Option<Concept>)> {
        // The sentence reader gives such a line no reading, so the typed words are read (`Hearing::bare_quantity`).
        let q = tongue.bare_quantity(text)?;
        Some((q.qty?, q.unit, q.good))
    }

    /// The bare count of `said` as this listener caught it (`heard`, with "..." for each lost word). When no word was
    /// lost it is the count of the line. When words were lost it counts only if the caught words give the very same
    /// count, container and good: a lost "Five" or a lost "bags" leaves no count, so nothing is bound and no "Which?"
    /// is asked from a number the listener never heard.
    pub(super) fn heard_quantity(tongue: &dyn Tongue, said: &str, heard: &str) -> Option<(u32, Option<Concept>, Option<Concept>)> {
        let full = Self::bare_quantity(tongue, said)?;
        if heard == said {
            return Some(full);
        }
        (Self::bare_quantity(tongue, heard)? == full).then_some(full)
    }

    /// A reply was said to a visitor: a question in it is owed an answer, what the resident holds
    /// more on the topic may follow it, and a run of replies may be the last (packet OC).
    pub(super) fn turns_replied(&mut self, p: &Pending, line: &Utter, plan: &SpeechPlan, now: GameTime, g: &Ground) {
        if g.resident(p.speaker) {
            return;
        }
        // A grammar repair is consumed by the next turn. Scheduling a return here
        // would bring the discarded question back after the player changes topic.
        let repairing = self.convs.iter().any(|c| c.id == p.conv && c.clarification.is_some());
        // With `intent`, a question for one role is kept as open: a fragment may answer it later (`expect::bind`).
        if self.organic.intent && matches!(plan.utt.act, Act::AskWh(_)) {
            if let Some(open) = expect::Open::of(&self.language.said(plan).0, now, p.me, p.speaker) {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    expect::push(&mut c.opens, open.said_in(line.id).naming(plan));
                }
            }
        }
        if !repairing && (matches!(plan.utt.act, Act::AskIf | Act::AskWh(_)) || (plan.utt.act == Act::Clarify && plan.utt.content.is_some())) {
            if plan.utt.act == Act::Clarify && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && c.thing == Arg::Asked) {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    c.last = Some(plan.utt.clone());
                }
            }
            self.turns_asked(line, Some(plan), now, g);
            let need_asked = matches!(plan.utt.act, Act::AskWh(_)) && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Need && c.thing == Arg::Asked);
            if plan.utt.act == Act::Clarify || need_asked {
                self.turns.meant(p.me, p.speaker);
            }
        }
        let closed = self.convs.iter().any(|c| c.id == p.conv && c.closed) || plan.utt.act == Act::Farewell;
        if closed {
            // One who had said it must go still goes, without a second farewell.
            if let Some(why) = self.turns.pressed_why(p.me, p.speaker) {
                self.turns.note_gone(p.me, why);
            }
            self.turns.end(p.me, p.speaker);
            // The talk is over: what was owed in it is not said later, and no queued reply of the pair is revived (D-R5-3).
            self.floor.close_pair(p.me, p.speaker, None, crate::floor::CloseWhy::Topic);
            self.drop_replies_between(p.me, p.speaker);
            return;
        }
        // One who has said it must go counts the lines it still answers, and plans nothing more of its own; a grudge
        // alone ends the talk sooner.
        if self.turns.pressed(p.me, p.speaker) {
            self.turns.pressed_reply(p.me, p.speaker, now, line.id);
            if crate::turns::leaving(p.me, p.speaker, g, 2) == Some(lingua::response::Leaving::Grudge) {
                self.turns.plan_leave(p.me, p.speaker, now, line.id, lingua::response::Leaving::Grudge);
            }
            return;
        }
        // A request to finish the same thought is still part of that turn.
        if plan.utt.act == Act::Clarify {
            return;
        }
        let n = self.turns.replied(p.me, p.speaker, p.conv, now);
        let listening_lvl = self.organic.listening.then(|| {
            self.convs
                .iter()
                .find(|c| c.id == p.conv)
                .and_then(|c| c.members.iter().find(|m| m.who == p.me))
                .map_or(100, |m| m.engagement)
        });
        if listening_lvl.is_none_or(|l| l >= 60) {
            if let Some((concept, qty, rest)) = crate::turns::more(p.me, &plan.utt, g) {
                let adds = crate::idiolect::bearing_toward(p.me, p.speaker, g).adds;
                self.turns.plan_stock(p.me, p.speaker, now, line.id, concept, qty, rest, g.sim.world().params.seed, adds);
            }
        }
        // With `norms`: what the other owes, or agreed to do for a request of the resident's, is spoken of once a day.
        if self.norms_on() && listening_lvl.is_none_or(|l| l >= 60) {
            if let Some(kind) = crate::turns::need_of(p.me, p.speaker, &self.duties, g, now) {
                self.turns.plan_need(p.me, p.speaker, now, line.id, kind);
            }
        }
        let heard = p.heard.readings.first().map(|r| self.language.heard(r).0);
        if heard.as_ref().and_then(|m| crate::appraise::appraise(m, p.speaker, p.me, g, now).wrong).is_some_and(|w| w.by != crate::appraise::Party::Speaker) {
            self.turns.note_wronged(p.me, p.speaker, now.day());
        }
        let stakes = self.leave_stakes(p.me, p.speaker, heard.as_ref(), now, g);
        let priced = g.with_quote(self.open_price(p.me, p.speaker));
        if let Some(why) = crate::turns::leaving_with_listening(p.me, p.speaker, &priced, n, listening_lvl, stakes) {
            self.turns.plan_leave(p.me, p.speaker, now, line.id, why);
        }
    }

    /// What holds `me` to the talk with `to`: a matter of the line heard, a wrong told today, or a question of its own that waits.
    fn leave_stakes(&self, me: PersonId, to: PersonId, msg: Option<&lingua::mcl::Message>, now: GameTime, g: &Ground) -> crate::listening::Stakes {
        let turn = crate::listening::ListenTurn {
            listener: me, speaker: to, prev: None, addressed: true, streak: 1, msg, profile_reads: true, has_unknown: false, g,
        };
        let mut stakes = self.stakes(&turn, now);
        stakes.unfinished |= self.turns.waits_answer(me, to) || self.turns.wronged(me, to, now.day());
        stakes
    }

    /// A price `me` has named to `to` and not yet closed.
    fn open_price(&self, me: PersonId, to: PersonId) -> Option<Quote> {
        let c = &self.convs[self.conv_of(me, to)?];
        c.quote.iter().chain(&c.open).find(|q| q.me == me && q.asker == to).copied()
    }

    /// Whether a line calls back one who walked off: an apology, or the telling of a wrong.
    pub(super) fn calls_back(&self, a: &Analysis, by: PersonId, to: PersonId, g: &Ground, now: GameTime) -> bool {
        crate::slight::says_sorry(a, |r| self.language.heard(r).0, by, to)
            || a.readings.first().is_some_and(|r| {
                r.confidence >= 50 && crate::appraise::appraise(&self.language.heard(r).0, by, to, g, now).wrong.is_some()
            })
    }

    /// `me`, its leave said, walks off from `to`: the talk closes and it does not take it up for a while.
    fn walk_off(&mut self, me: PersonId, to: PersonId, why: lingua::response::Leaving, now: GameTime) {
        self.turns.note_gone(me, why);
        if let Some(i) = self.conv_of(me, to) {
            self.convs[i].closed = true;
            if self.organic.episodes {
                let cid = self.convs[i].id;
                self.episodes.left(cid, me);
            }
        }
        self.floor.close_pair(me, to, None, crate::floor::CloseWhy::Exit);
        self.turns.walk_on(me, to, now.plus(crate::turns::WALKED_FOR), why);
        self.pending.retain(|p| !(p.me == me && p.speaker == to));
    }

    /// The replies of `a` and `b` to each other that are queued are not said: the talk of the pair closed, and a reply queued for it is
    /// not revived (D-R5-3). Counted as cancelled, as any reply that is not said.
    pub(super) fn drop_replies_between(&mut self, a: PersonId, b: PersonId) -> usize {
        let before = self.pending.len();
        self.pending.retain(|p| !((p.me == a && p.speaker == b) || (p.me == b && p.speaker == a)));
        let n = before - self.pending.len();
        self.counters.cancelled += u32::try_from(n).unwrap_or(u32::MAX);
        n
    }

    /// `who` went out of the talk (an exit from the floor): the replies queued by it or for it are not said (D-R5-3).
    pub(crate) fn drop_replies_of(&mut self, who: PersonId) -> usize {
        let before = self.pending.len();
        self.pending.retain(|p| p.me != who && p.speaker != who);
        let n = before - self.pending.len();
        self.counters.cancelled += u32::try_from(n).unwrap_or(u32::MAX);
        n
    }

    /// Says the rest of a reply that an interruption cut off, once the floor has taken it up again (`Floor::tend_threads`, O10.06).
    /// Only what was not said is said, and once (`Floor::take_rest`); before it is, the pair is rechecked: still within hearing of each
    /// other, both awake and free to speak, and the talk still open (the need). A line of another in the way, or a reply of its own
    /// that is waiting to be said, puts it off; any other failed check ends the thread and nothing of it is said, ever.
    pub(super) fn resumed_lines(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
        use crate::floor::CloseWhy;
        let mut out = Vec::new();
        if self.mode != SpeechMode::Organic {
            return out;
        }
        for (speech, me, to) in self.floor.rests_due() {
            if self.line_in_the_way(me, now, gm).is_some() || self.pending.iter().any(|p| p.me == me) {
                continue;
            }
            let (me_at, to_at, free, resident) = {
                let g = gm.ground();
                let (a, b) = (g.stands.iter().find(|s| s.who == me).copied(), g.stands.iter().find(|s| s.who == to).copied());
                let free = !reply::asleep(&g, me) && !(g.resident(to) && reply::asleep(&g, to)) && !self.turns.walking(me, to, now);
                (a, b, free, g.resident(me))
            };
            // Proximity and availability: out of hearing, asleep or walking off is an exit.
            let (Some(me_at), Some(to_at)) = (me_at, to_at) else {
                self.floor.end_thread(speech, CloseWhy::Exit);
                continue;
            };
            if !resident || !free || hearing(&gm.sight(), &me_at, &to_at, Volume::Say, true).is_none() || hearing(&gm.sight(), &to_at, &me_at, Volume::Say, true).is_none() {
                self.floor.end_thread(speech, CloseWhy::Exit);
                continue;
            }
            // Need: the talk of the pair is still open.
            if !self.conv_of(me, to).is_some_and(|i| !self.convs[i].closed) {
                self.floor.end_thread(speech, CloseWhy::Topic);
                continue;
            }
            let mut plans = self.floor.take_rest(speech);
            // The offer may have changed while the line waited (S2 investigation 3): a part that states a count or a price of
            // stock the resident no longer holds as it was is not said; if none is left the thread ends.
            {
                let g = gm.ground();
                plans.retain(|plan| !plan.utt.content.as_ref().is_some_and(|c| offer_lapsed(c, |item| crate::turns::stock_count(me, item, &g))));
            }
            let Some(first) = plans.first().cloned() else {
                self.floor.end_thread(speech, CloseWhy::Topic);
                continue;
            };
            let (cx, var) = {
                let g = gm.ground();
                let mut cx = self.lang(me, to, &g);
                cx.speaker_name = g.name(me);
                cx.addressee_name = g.name(to).filter(|_| self.nameable(to)).or_else(|| self.given_name(me, to).map(str::to_string));
                let (var, _) = self.vary(me, &first);
                (cx, var)
            };
            let prepared = plans.iter().enumerate().map(|(id, plan)| wording::Part {
                id,
                plan,
                words: None,
                can_quote: false,
                native: None,
                link: if id == 0 { lingua::plan::Link::First } else { lingua::plan::Link::Next },
            });
            let worded = {
                let language = self.language.with(PortSettings { cx: &cx, var, told_days: 0 });
                wording::realise(prepared, &*self.language, &*language, &cx, var, (me, to), None)
            };
            if worded.text.trim().is_empty() {
                self.floor.end_thread(speech, CloseWhy::Topic);
                continue;
            }
            let id = self.fresh_id();
            let line = Utter { id, speaker: me, from: me_at, text: worded.text, volume: Volume::Say, to: Some(to) };
            let deliveries = {
                let g = gm.ground();
                self.route(line.clone(), now, &g, false, None)
            };
            self.floor.rest_said(speech);
            self.count_act(&first.utt.act);
            out.push((Spoken { utter: line, plan: first, because: speech, delivered_parts: Vec::new(), basis: crate::basis::Basis::Unset }, deliveries));
        }
        out
    }

    /// Says the lines of the turns that are due, each through the floor: a resident whose line is in the
    /// way of another's waits for it, and none talks while another is saying a line (packet OC).
    pub(super) fn turn_lines(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
        use crate::turns::Kind;
        let mut out = Vec::new();
        self.turns.tidy(now);
        for mut it in self.turns.take_due(now) {
            if let Some(until) = self.line_in_the_way(it.me, now, gm) {
                self.turns.put_back(it, until.max(now.plus(1)));
                continue;
            }
            // A resident busy with a reply of its own says nothing else first.
            if it.kind != Kind::Woken && self.pending.iter().any(|p| p.me == it.me) {
                self.turns.put_back(it, now.plus(2));
                continue;
            }
            let (me_at, to_at, asleep, resident) = {
                let g = gm.ground();
                (
                    g.stands.iter().find(|s| s.who == it.me).copied(),
                    g.stands.iter().find(|s| s.who == it.to).copied(),
                    reply::asleep(&g, it.me),
                    g.resident(it.me),
                )
            };
            let (Some(me_at), Some(to_at)) = (me_at, to_at) else { continue };
            // The other has gone out of hearing: nothing is said into the air.
            if !resident || hearing(&gm.sight(), &me_at, &to_at, Volume::Say, true).is_none() || hearing(&gm.sight(), &to_at, &me_at, Volume::Say, true).is_none() {
                // One of the two went out of hearing: the line is dropped, and so is every thread of the pair.
                self.floor.close_pair(it.me, it.to, None, crate::floor::CloseWhy::Exit);
                // The farewell goes unheard, but the one who said it must go still goes.
                if let Kind::Farewell(why) = it.kind {
                    self.turns.note_gone(it.me, why);
                    self.turns.end(it.me, it.to);
                }
                continue;
            }
            let ended = self.conv_of(it.me, it.to).is_some_and(|i| self.convs[i].closed);
            if matches!(it.kind, Kind::Leave(_)) {
                let n = self.turns.run_length(it.me, it.to, now);
                let listening = self.engagement_of(it.me, it.to).filter(|_| self.organic.listening);
                let price = self.open_price(it.me, it.to);
                let g = gm.ground();
                let stakes = self.leave_stakes(it.me, it.to, None, now, &g);
                let Some(why) = crate::turns::leaving_with_listening(it.me, it.to, &g.with_quote(price), n, listening, stakes) else { continue };
                it.kind = Kind::Leave(why);
            }
            let text = match it.kind {
                Kind::Decline if !asleep && self.turns.walking(it.me, it.to, now) => lingua::response::Response::Later.words(),
                Kind::Parting { thanks } if !asleep && self.turns.walking(it.me, it.to, now) =>
                    self.language.parting(thanks).to_owned(),
                Kind::Decline | Kind::Parting { .. } => continue,
                Kind::Woken if asleep && !self.turns.was_woken(it.me, now) => self.language.woken().to_string(),
                Kind::Woken => continue,
                _ if asleep || ended => continue,
                Kind::Prompt => self.language.prompt().to_string(),
                Kind::Which => crate::turns::WHICH_PRODUCT.to_string(),
                Kind::Undone(what) => crate::turns::undone_text(what).to_string(),
                Kind::Close => self.language.closing().to_string(),
                Kind::After => {
                    let (Some(item), Some(qty)) = (it.topic, it.qty) else { continue };
                    if self.turns.shared_stock(it.me, it.to, item, qty, now.day())
                        || crate::turns::stock_count(it.me, item, &gm.ground()) != Some(qty) {
                        continue;
                    }
                    it.text.clone()
                }
                Kind::Return => self.language.returned(&it.text, it.topic),
                Kind::Leave(why) => {
                    let words = self.language.leaving(why);
                    match crate::turns::whither(gm.sim.world(), it.me, why) {
                        Some(to_where) => format!("{words} {to_where}"),
                        None => words.to_string(),
                    }
                }
                Kind::Farewell(_) => self.language.parting(false).to_owned(),
                // Still owed, and still asked about: said only while the duty stands open or the request is open.
                Kind::Remind(id) => {
                    let Some(duty) = self.duties.all().iter().find(|d| d.id == id && d.status == crate::norms::DutyStatus::Open) else { continue };
                    let Some(words) = crate::turns::remind_text(duty, it.me) else { continue };
                    words
                }
                Kind::Check(id) => {
                    let g = gm.ground();
                    let Some(r) = g.requests.iter().find(|r| r.id == id && r.open()) else { continue };
                    let Some(words) = crate::turns::check_text(r, it.to, it.me) else { continue };
                    words
                }
            };
            // "Another time, perhaps." to one turned away is said for the grudge.
            let basis = if matches!(it.kind, Kind::Decline) && self.turns.shuns(it.me, it.to, now) {
                crate::basis::Basis::Inferred("grudge")
            } else {
                crate::basis::Basis::Formula
            };
            let id = self.fresh_id();
            let line = Utter { id, speaker: it.me, from: me_at, text, volume: Volume::Say, to: Some(it.to) };
            let plan = crate::turns::plan_of(it.kind);
            let deliveries = {
                let g = gm.ground();
                self.route(line.clone(), now, &g, false, None)
            };
            match it.kind {
                // A prompt is a word of the talk: the closing that follows it comes before the talk is stale.
                Kind::Prompt => {
                    if let Some(i) = self.conv_of(it.me, it.to) {
                        self.convs[i].last_at = now;
                    }
                }
                Kind::Woken => self.turns.note_woken(it.me, now),
                Kind::After if deliveries.iter().any(|d| d.listener == it.to && d.reach == Reach::Attentive) => {
                    if let (Some(item), Some(qty)) = (it.topic, it.qty) {
                        self.turns.note_stock(it.me, it.to, item, qty, now.day());
                    }
                }
                Kind::Leave(why) => {
                    use lingua::response::Leaving;
                    // A visitor still gets a few short answers from one who is hungry, late or wanted at work.
                    let stays = matches!(why, Leaving::Hunger | Leaving::Late | Leaving::Work | Leaving::Busy)
                        && crate::turns::is_visitor(it.to, &gm.ground());
                    if stays {
                        self.turns.press(it.me, it.to, why, now, it.because);
                        if let Some(i) = self.conv_of(it.me, it.to) {
                            self.convs[i].last_at = now;
                        }
                    } else {
                        self.walk_off(it.me, it.to, why, now);
                    }
                }
                Kind::Farewell(why) => self.walk_off(it.me, it.to, why, now),
                _ => {}
            }
            self.count_act(&plan.utt.act);
            out.push((Spoken { utter: line, plan, because: it.because, delivered_parts: Vec::new(), basis }, deliveries));
        }
        out
    }
}

/// Whether a part kept for a cut-off reply no longer holds: a price (`Cost`) of something none is left of, or "I have N" of
/// something held in another number now. `held` gives the stock of an item as the resident holds it, None when it is not tracked,
/// and then nothing lapses. A typed reading of the part's content, never of its words.
pub(super) fn offer_lapsed(c: &lingua::speech_plan::Content, held: impl Fn(Concept) -> Option<u32>) -> bool {
    if c.neg {
        return false;
    }
    let Arg::Thing { concept, .. } = c.thing else { return false };
    match (c.pred, c.qty) {
        (Concept::Cost, _) => held(concept) == Some(0),
        (Concept::Have, Some(n)) if c.agent == Arg::Speaker => held(concept).is_some_and(|now| now != n),
        _ => false,
    }
}

#[cfg(test)]
mod lapse_tests {
    use super::*;

    fn content(say: Say) -> lingua::speech_plan::Content {
        say.plan().utt.content.expect("a plan with content")
    }

    #[test]
    fn a_price_or_a_count_that_no_longer_holds_is_not_said_after_the_pause() {
        let price = content(Say::new(Act::Assert, Concept::Cost).thing(Np::Bare(Concept::Bread)).coins(2));
        let count = content(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).qty(3));
        assert!(matches!(price.thing, Arg::Thing { .. }), "the fixture names the thing");
        // Sold out: the price lapses, and a count of three does too.
        assert!(offer_lapsed(&price, |_| Some(0)));
        assert!(offer_lapsed(&count, |_| Some(0)));
        // A different count lapses the count only; the price still stands while some is left.
        assert!(offer_lapsed(&count, |_| Some(2)));
        assert!(!offer_lapsed(&price, |_| Some(2)));
        // Unchanged, or not tracked: said as planned.
        assert!(!offer_lapsed(&count, |_| Some(3)));
        assert!(!offer_lapsed(&price, |_| None) && !offer_lapsed(&count, |_| None));
    }
}
