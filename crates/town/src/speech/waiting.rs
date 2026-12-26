//! Waiting replies: when one is due, the tick, and speaking a pending reply.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

impl Chat {
    /// True while `who` has a reply of their own waiting to be spoken.
    pub(crate) fn replying(&self, who: PersonId) -> bool {
        self.pending.iter().any(|p| p.me == who)
    }

    /// True while some resident has a reply due to `to`: read-only, for the interface's dots.
    pub fn reply_pending(&self, to: PersonId) -> bool {
        self.pending.iter().any(|p| p.speaker == to)
    }

    /// The name `who` was given by `by`, when `who` was told it.
    pub fn given_name(&self, who: PersonId, by: PersonId) -> Option<&str> {
        self.facts.name_of(who, by, 30)
    }

    /// What residents remember of events (empty while the switch `memory` is off).
    pub fn memory(&self) -> &crate::memory::Memory {
        &self.memory
    }

    pub fn memory_mut(&mut self) -> &mut crate::memory::Memory {
        &mut self.memory
    }

    /// Whether a resident's reply to a line is still to come (not an owed prompt or leave-taking). (Named `replying_any` because `replying(who)` exists.)
    pub fn replying_any(&self) -> bool {
        !self.pending.is_empty() || self.turns.owes()
    }

    /// Whether a reply is waiting for its deadline.
    pub fn waiting(&self) -> bool {
        self.replying_any() || self.motives.off_grid()
    }

    /// Whether any reply or promise could be due.
    pub fn due(&self, now: GameTime) -> bool {
        self.pending.iter().any(|p| p.due <= now)
            || !self.promised.is_empty()
            || !self.loans.is_empty()
            || self.turns.due(now)
            || !self.floor.rests_due().is_empty()
            || (self.organic.memory && self.memory.pass_due(now.0 / 60))
    }

    /// Spoken replies whose time has come; each is reconsidered against the
    /// world as it is now, and cancelled if what it rested on has changed.
    pub fn tick(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
        if self.organic.memory {
            self.remember_sights(now, gm);
        }
        if !self.used {
            return Vec::new();
        }
        self.expire(now);
        self.settle_days(now, gm);
        self.settle_watches(now, gm);
        let (mut taken, keep): (Vec<Pending>, Vec<Pending>) =
            std::mem::take(&mut self.pending).into_iter().partition(|p| p.due <= now);
        self.pending = keep;
        taken.sort_by_key(|p| (p.due, p.because));
        let mut spoken = Vec::new();
        for mut p in taken {
            // One audible turn at a time in a group of three or more: a reply waits for the line
            // being said to end, and goes on then.
            if let Some(until) = self.line_in_the_way(p.me, now, gm) {
                p.due = until;
                self.pending.push(p);
                continue;
            }
            if let Some(out) = self.speak(p, now, gm) {
                spoken.push(out);
            }
        }
        if self.organic.turns && self.mode == SpeechMode::Organic {
            let more = self.turn_lines(now, gm);
            spoken.extend(more);
        }
        // What an interruption cut off of a reply, taken up again by the floor (`resumed_lines`).
        if self.mode == SpeechMode::Organic {
            let rest = self.resumed_lines(now, gm);
            spoken.extend(rest);
        }
        self.outbox.extend(spoken.iter().cloned());
        spoken
    }

    /// When the line another is saying in `me`'s group of three or more ends, if it is still being said.
    pub(super) fn line_in_the_way(&self, me: PersonId, now: GameTime, gm: &GroundMut) -> Option<GameTime> {
        if self.mode != SpeechMode::Organic {
            return None;
        }
        let g = gm.ground();
        let sounding: Vec<Stand> = g.stands.iter().filter(|s| !(g.resident(s.who) && reply::asleep(&g, s.who))).copied().collect();
        let sight = Sight::in_town(g.sim, &sounding);
        let at = sounding.iter().find(|s| s.who == me)?;
        let near = sounding.iter().filter(|s| s.who != me && crate::floor::close(&sight, s, at)).count();
        if near + 1 < crate::floor::GROUP_MIN {
            return None;
        }
        self.floor.busy_until(at, &sight, now)
    }

    pub(super) fn speak(&mut self, p: Pending, now: GameTime, gm: &mut GroundMut) -> Option<(Spoken, Vec<Delivery>)> {
        let Some(ci) = self.convs.iter().position(|c| c.id == p.conv) else {
            self.counters.cancelled += 1;
            return None;
        };
        if self.organic.turns && self.turns.walking(p.me, p.speaker, now) {
            // The resident ended this talk itself a moment ago and walked on.
            self.counters.cancelled += 1;
            return None;
        }
        // With `learning`: a definition, a taught fragment, or the guess about a new form (`learn_step`).
        let mut p = p;
        let (mut taught, mut told_word, asking) = self.read_step(&mut p, ci, now, gm);
        let mut framed = p.work.filter(|_| !p.looking && taught.is_none() && told_word.is_none()
            && self.mode == SpeechMode::Organic && self.organic.worldgraph)
            .and_then(|work| crate::answers::frames_q::plan(work, p.me, &gm.ground(), Register::Plain));
        // With `intent`: a fragment ("Tom") that answers a question of the resident's own goes on as the full message.
        if taught.is_none() {
            self.bind_fragment(&mut p, ci, now, gm);
            // "Yes." to the resident's own check-back of a garbled age is the statement of that age (`age_check.rs`).
            self.confirm_age(&mut p, ci);
        }
        // A request to hear the last reply again or plainer goes back to its parts that arrived whole (`mend_of`, card B05D).
        let mend = if taught.is_none() && told_word.is_none() && framed.is_none() { self.mend_of(&p, ci) } else { None };
        let mut said: Option<String> = None;
        let vague;
        let mut word_ask;
        let asked;
        let mut gap;
        let surface = p.completed.as_deref().unwrap_or(&p.line);
        let family_trace = self.lab.as_ref().filter(|lab| lab.trace_families)
            .map(|_| std::cell::RefCell::new(Vec::new()));
        let stage_trace = self.lab.as_ref().filter(|lab| lab.trace_stages)
            .map(|_| std::cell::RefCell::new(p.stages.clone().unwrap_or_default()));
        let (planned, mut earlier, from, fixed) = {
            let g = gm.ground();
            let me_at = g.stands.iter().find(|s| s.who == p.me).copied();
            let from_at = g.stands.iter().find(|s| s.who == p.speaker).copied();
            let in_range = matches!((me_at, from_at), (Some(m), Some(f)) if reaches(&g.sight(), &m, &f, p.volume, self.mode));
            let newest = self.convs[ci].newest.iter().find(|n| n.0 == p.speaker).map(|n| n.1);
            if !in_range || newest != Some(p.because) || reply::asleep(&g, p.me) {
                self.counters.cancelled += 1;
                return None;
            }
            let earlier = p.before.question.as_deref_mut().into_iter().chain(&mut p.before.extra_questions);
            for d in std::iter::once(&mut p.dialogue).chain(earlier.map(|(_, d)| d)) {
                if let reply::Dialogue::QuoteDetail { offer, .. } = *d {
                    if !interpret::current_quote(&self.convs[ci], offer, p.me, p.speaker, now) {
                        *d = reply::Dialogue::WhichItem;
                    }
                }
            }
            if self.organic.episodes && self.mode == SpeechMode::Organic && p.dialogue == reply::Dialogue::Ordinary {
                self.restore_quotes(ci, p.me, p.speaker, now, &g);
            }
            let mut ctx = self.convs[ci].ctx.clone();
            let g2 = g.with_quote(self.convs[ci].quote);
            let organic = self.mode == SpeechMode::Organic;
            let open = self.convs[ci].open.clone();
            // Organic: what cannot be acted on is asked about, never guessed at (`repair.rs`).
            let found = self.read_repair(&p, now, &g, &g2, &open, surface);
            let (repair, hush) = (found.repair, found.hush);
            gap = found.gap;
            vague = found.vague;
            word_ask = found.word;
            asked = repair.is_some();
            let suspicion = if organic { self.motives.suspicion(p.me, p.speaker, now) } else { 0 };
            let again_plan = self.convs[ci].last_said.as_ref().filter(|l| l.0 == p.me).map(|l| l.1.clone());
            let news_plan = self.convs[ci].told_news.as_ref().filter(|l| l.0 == p.me).map(|l| l.1.clone());
            let listening = self.organic.listening.then(|| {
                self.convs[ci].members.iter().find(|m| m.who == p.me).map_or(100, |m| m.engagement)
            });
            let debts = self.debts_between(p.me, p.speaker, now, g.living);
            let hushed = self.hushed(p.me);
            let tr = reply::Trade { expected_wh: None, hushed: &hushed, filled: p.filled, guard_sales: self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(p.speaker), organic, infer: organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known: self.known_names.as_deref(), facts: self.facts.of(p.me, p.speaker), prev_name: self.facts.superseded_name(p.me, p.speaker, p.heard_at), again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening, memory: self.organic.memory.then_some(&self.memory), heard: Some(p.heard_at), told: self.convs[ci].story.as_ref().map_or(&[][..], |s| s.told.as_slice()), telling: self.convs[ci].story.as_ref().and_then(|s| s.topic.as_ref()), claimed: self.last_claim(p.me, p.speaker).is_some(), recent: self.convs[ci].story.as_ref().map_or(&[][..], |s| s.recent.as_slice()), since: self.organic.memory.then_some(self.convs[ci].started), last_question: self.convs[ci].exchange.as_ref().map(|e| e.question), last_told: self.convs[ci].last_told.filter(|(by, _)| *by == p.me).map(|(_, fp)| fp), last_heard: self.convs[ci].last_heard.filter(|(by, _)| *by == p.me).map(|(_, fp)| fp), debts: &debts, chain: self.chain.as_deref(), episodes: self.organic.episodes.then_some(&self.episodes), assertion: self.convs[ci].claim.as_ref().filter(|c| c.shared(p.me, p.speaker)).and_then(|c| c.proposition.as_deref()), reports: &self.convs[ci].reports, delivered_news: &self.convs[ci].delivered_news, said_on: self.convs[ci].last_ground, news: news_plan.as_ref(), recalled: None, aside: self.convs[ci].story.as_ref().is_some_and(|s| s.aside), beside: None, modes: self.family_modes, family_trace: family_trace.as_ref(), dispute: self.convs[ci].dispute.filter(|&(by, to, _)| by == p.me && to == p.speaker).map(|(_, _, source)| source), intent: organic && self.organic.intent, canon: organic && self.organic.canon, norms: organic && self.organic.norms, learning: organic && self.organic.learning, basis: organic && self.organic.basis, worldgraph: organic && self.organic.worldgraph, peel: organic && self.organic.peel, appraise: organic && self.organic.appraise, idiolect: organic && self.organic.idiolect, initiative: organic && self.organic.initiative, orders: organic && self.organic.orders, pressed: organic && self.turns.pressed(p.me, p.speaker), offers: &self.offers, trace: stage_trace.as_ref() };
            // Only the reply to the line itself is traced, not the answers owed to its earlier questions.
            let tr_earlier = tr.without_stage_trace();
            let seed = g.sim.world().params.seed;
            // Both questions were bound before the line entered memory.
            // Decide against today's ground, and never perform a deed
            // from a subordinate part of a coordinated question.
            let earlier = p.before.question.as_deref().into_iter().chain(&p.before.extra_questions)
                .filter(|_| repair.is_none() && !hush && !p.looking && taught.is_none() && told_word.is_none() && framed.is_none())
                .filter_map(|(a, d)| reply::respond_to(*d, p.me, a, &mut ctx.clone(), &g2, now, p.bias, &tr_earlier))
                .collect::<Vec<_>>();
            let fixed = taught.is_some() || told_word.is_some() || framed.is_some() || mend.is_some();
            let planned = self.plan_turn(&p, repair, hush, &mut taught, &mut told_word, &mut framed, &mut said, &mut ctx, &g2, now, &tr, seed, mend.as_ref());
            self.convs[ci].ctx = ctx;
            (planned, earlier, me_at?, fixed)
        };
        if let Some((lab, outcomes)) = self.lab.as_mut().zip(family_trace) {
            lab.families.push(FamilyTrace { trigger: p.because, listener: p.me, outcomes: outcomes.into_inner() });
        }
        let mut stages = stage_trace.map(std::cell::RefCell::into_inner);
        let Some(mut turn) = planned else {
            self.counters.cancelled += 1;
            return None;
        };
        // The asker was still there to hear it: only now does the question about the new form stand, and "yes" can answer it.
        if let Some(guess) = asking {
            self.convs[ci].guess = Some(guess);
        }
        // A question read whole with nothing to answer it is met honestly, not with a "what?".
        let blank = turn.parts.len() == 1 && turn.parts[turn.main].response.is_none() && super::age_check::is_blank_answer(&turn.parts[turn.main].said.plan) && turn.parts[turn.main].said.plan.utt.act == Act::Clarify;
        if blank && !asked && !fixed && !p.looking && p.dialogue == reply::Dialogue::Ordinary {
            if let Some(answer) = super::repair::unanswered(&p.heard) {
                let part = &mut turn.parts[turn.main];
                part.said.plan = answer;
                part.response = None;
            }
        }
        // The ground a part was given after the decision (`news::grounded`) is the one the trace shows.
        if let (Some(done), Some(part)) = (stages.as_mut(), turn.parts.first()) {
            if let Some((_, text)) = done.stages.iter_mut().find(|(name, _)| *name == "source") {
                if let Some(rest) = text.strip_prefix("basis=unset") {
                    *text = format!("basis={}{rest}", part.basis.name());
                }
            }
        }
        // One selected operation per addressed line. A second delivery cannot spend it again.
        let key = (p.because, p.me.0, p.speaker.0);
        let receipt = self.reserve_deed(&p, &turn, key)?;
        let ambiguous_action = self.admit_turn(&p, &mut turn, &earlier);
        let quoted_pair = self.quote_report(&p, ci, &mut turn, &mut said);
        let joined = !earlier.is_empty() && !ambiguous_action && said.is_none() && turn.deed().is_none() && turn.recalled.is_none();
        let answered_both = joined && p.before.extra_questions.is_empty();
        if joined {
            turn.prepend_answers(&mut earlier);
        }
        let reply::Turn { mut parts, main, print, lies, recalled, loan_ground, .. } = turn;
        let mut basis = parts[main].basis;
        let deed = parts[main].deed.take();
        let response = parts[main].response.as_ref();
        let revises_price = response.is_some_and(|response| response.revises_price);
        let explicit_complete = response.is_some_and(|response| response.complete);
        let worded = parts.iter().any(|part| part.response.is_some());
        if parts.len() == 1 && response.is_some() {
            said = parts[main].response.as_mut().map(|response| std::mem::take(&mut response.text));
        }
        let lied = !lies.is_empty();
        let reminder = recalled.is_some();
        self.lies_told(lies);
        let mut plan = parts[main].said.plan.clone();
        if said.is_none() && plan.utt.act == Act::Clarify && parts.len() == 1 && !p.looking {
            if let Some((q, trouble)) = vague {
                said = Some(q);
                gap = Some(trouble);
            }
        }
        // The reply of last resort: a line read whole whose answer is only the bare acknowledgement or "what?" asks about the word
        // it lacks, once for each word, speaker and day.
        if let Some(ask) = word_ask.take().filter(|_| !fixed && deed.is_none() && parts.len() == 1 && !p.looking && super::age_check::is_blank_answer(&plan)) {
            let rep = self.repertoires.entry(p.me.0).or_default();
            if rep.ask(p.speaker.0, ask.key, now.day() as u32) {
                if self.organic.learning {
                    if let Some(w) = &ask.learned {
                        rep.wonder(p.speaker.0, w, now.day() as u32);
                    }
                }
                said = Some(ask.text);
                plan = crate::answers::nonanswer::word_unknown();
                basis = crate::basis::Basis::Inferred("word");
            }
        }
        if self.mode == SpeechMode::Organic {
            // A resident asks "Pardon?" once in an exchange, and calls a price too much a few times at most.
            // The second time they say a short line instead: an unreadable line is never met with silence.
            let repair_on = self.organic.repair;
            let conv = &mut self.convs[ci];
            let pardon = plan.utt.act == Act::Clarify && said.is_none() && !p.looking && parts.len() == 1;
            let haggle = plan.utt.act == Act::Refuse && crate::line::has_pred(&plan, &[Concept::Buy]);
            if haggle && conv.haggled >= HAGGLES {
                self.counters.cancelled += 1;
                return None;
            }
            if pardon && conv.pardoned.contains(&p.me) {
                said = Some(short_line(&*self.language, gm.ground().sim.world().params.seed, p.because, repair_on));
            } else if pardon {
                conv.pardoned.push(p.me);
            } else {
                conv.pardoned.retain(|&x| x != p.me);
            }
            said = said.take().map(|said| super::helpers::not_twice(&mut conv.manner, p.me, &*self.language, repair_on, said));
            if haggle {
                conv.haggled += 1;
                if let Some(concept) = crate::line::thing_concept(&plan) {
                    self.motives.note_declined(p.me, p.speaker, concept, now);
                    self.note_trade_words([p.me, p.speaker], false, now);
                }
            }
        }
        let sold = match &deed {
            Some(d) => self.settle_deed(&p, d, key, now, gm, &mut plan, &mut parts, main),
            None => None,
        };
        let Realized { cx, var, lv, at, counted, kept_parts, repaired, plain, report, mut text, worded_parts, arrival, hesitation } =
            self.realize(&p, gm, &plan, &mut parts, said, main, worded, joined, revises_price, explicit_complete, mend.as_ref().map(|m| m.meta));
        if let (Some(lab), Some(mut done)) = (self.lab.as_mut(), stages.take()) {
            done.push("text", text.clone());
            if lab.traces.len() == 64 {
                lab.traces.pop_front();
            }
            lab.traces.push_back((p.because, p.me, p.speaker, done));
        }
        let direct = plain && recalled.is_none() && p.report == Report::None && deed.is_none();
        let unled = text.clone();
        let episode = self.word_episode(&p, ci, now, gm, from, &plan, &cx, &mut text, direct, worded);
        // One hesitation, before the first sentence of a statement, and none where a lead-in (a repeat, a memory) stands first.
        if text == unled && !p.before.greet && !repaired && !worded && parts.first().is_some_and(|part| part.said.plan.utt.act == Act::Assert && part.said.plan.register != lingua::marks::Register::Curt) {
            text = self.language.hesitated(&hesitation, &text);
        }
        // A report changes only the wording. Replaying a price as the current plan would issue a new quote.
        let mut recalled_question = quoted_pair;
        if let Some(line) = recalled.filter(|_| plain) {
            text = line.text;
            recalled_question = line.question;
        } else if p.report == Report::Question && plain && deed.is_none() && self.organic.memory {
            if let Some(e) = &self.convs[ci].exchange {
                if let Some(words) = self.memory.of(p.me).into_iter().find(|r| r.fp == e.question)
                    .and_then(|r| crate::answers::recall::repeat_question(r, plan.certainty)) {
                    text = words;
                    recalled_question = Some(e.question);
                }
            }
        }
        // With `learning`, a resident says a plain question in a form it learnt, when the whole reply is that one question.
        let mut said_form: Option<crate::variants::FormKey> = None;
        if self.mode == SpeechMode::Organic && self.organic.learning && parts.len() == 1 && !p.before.greet && !reminder && deed.is_none() {
            let rng = draw(self.variants.seed(), stream::TALK, p.because, 0x4B40, u64::from(p.me.0));
            if let Some((own, key)) = self.own_form_rule(p.me, &text, gm.sim.world(), rng) {
                text = own;
                said_form = Some(key);
            }
        }
        let delivered_greeting = self.prefix_greeting(&p, &plan, &cx, var, repaired, &mut text, parts.len());
        if text.trim().is_empty() {
            if let Some((because, me, speaker, trace)) = self.lab.as_mut().and_then(|lab| lab.traces.back_mut()) {
                if (*because, *me, *speaker) == (p.because, p.me, p.speaker) {
                    if let Some(answers) = trace.answers.as_deref_mut() {
                        answers.delivered(&parts, main, &reply::arrival(&parts, []), &[]);
                    }
                }
            }
            self.counters.cancelled += 1;
            return None;
        }
        let [first_question, remembered] = if self.organic.memory { self.remember_talk(&p, now, gm.sim.world()) } else { [None; 2] };
        self.next_line_var = Some(lv);
        for v in counted {
            self.via.note(v);
        }
        if self.keep_said {
            let record = crate::said_record::SaidRecord { source: crate::said_record::Source::Reply, who: p.me, to: Some(p.speaker), at: now.0, print, text: crate::said_record::text_print(&text), parts: kept_parts };
            self.keep_said_row(record);
        }
        let id = self.fresh_id();
        let line = Utter { id, speaker: p.me, from, text, volume: p.volume, to: Some(p.speaker) };
        self.settle_offers(&p, ci, now, gm, &deed, sold);
        let g = gm.ground();
        self.next_motive = Some(Motive::Question);
        // In organic mode a line about a trade can be answered in turn, by a resident: that is how an
        // offer is taken or called too much, and how the sale is made. Other replies end the exchange.
        let go_on = self.mode == SpeechMode::Organic && trade_line(&plan);
        if self.mode == SpeechMode::Organic {
            self.motives.replied(p.me, now);
        }
        let deliveries = self.route(line.clone(), now, &g, go_on, None);
        let understood = deliveries.iter().any(|d| d.listener == p.speaker && d.understood);
        if let Some(record) = receipt.and_then(|key| self.receipts.get_mut(&key)) {
            record.understood = Some(understood);
            if let Some(lab) = &mut self.lab { lab.deeds.push(record.clone()); }
        }
        if let Some(pending) = episode {
            self.episodes.delivered(pending, understood);
        }
        let received = deliveries.iter().any(|d| d.listener == p.speaker && d.reach == Reach::Attentive);
        let fresh = understood && p.report == Report::None && !reminder && recalled_question.is_none();
        let visible_main = worded_parts.iter().any(|part| part.id == at);
        let told = Told { parts: &parts, worded_parts: &worded_parts, arrival: &arrival, plan: &plan, at, main, fresh, received, visible_main, plain, repaired, worded,
            reminder, lied, has_deed: deed.is_some(), remembered, first_question, answered_both, recalled_question, loan_ground };
        // A reply of several parts is a thread of the pair: what an interruption cuts off waits on the floor, to be said once
        // the line in the way has ended (`Floor::keep_rest`, `resumed_lines`; B06A, O10.06). It is opened before the note of the
        // line, whose question would open a thread of one part with the same speech.
        if self.mode == SpeechMode::Organic {
            let said_whole: Vec<SpeechPlan> = worded_parts.iter().filter(|w| w.complete).map(|w| parts[w.id].said.plan.clone()).collect();
            if said_whole.len() >= 2 {
                let topic = crate::line::thing_concept(&plan);
                let n = u8::try_from(said_whole.len()).unwrap_or(u8::MAX);
                if self.floor.open_thread(line.id, p.me, p.speaker, topic, n, now) {
                    self.floor.keep_rest(line.id, said_whole);
                }
            }
        }
        // A request to hear it again or plainer is a repair asked of what was said before: the forms of that exchange failed.
        if mend.is_some() {
            self.settle_forms([p.me, p.speaker], false, now);
        }
        // The novel form said, and the exchange it waits on (B07C): its own use now, its success or failure when the exchange settles.
        if let Some(key) = said_form {
            self.variants.say_form(p.me, key, line.id, None, false, now.day());
            self.wait_form(ci, p.me, key, line.id, now);
        }
        self.remember_said(&p, now, &g, &told);
        self.record_exchange(&p, now, &g, &told, &line.text);
        self.record_claim(&p, now, &g, &told, gap);
        self.note_replied(&p, &line, now, &g, &told);
        self.tally_reply(&p, &plan, now);
        let delivered_parts = if self.lab.is_some() {
            let delivered_report = report.filter(|_| understood).map(|message| (at, message));
            delivered_greeting.filter(|_| received).into_iter().chain(delivered_report).chain(told.complete_parts().filter_map(|(part, answer)| {
                if let Some(said) = &part.said {
                    return Some((part.id, said.said.clone()));
                }
                let lingua::mcl::Operation::Say { message, .. } = &answer.op else { return None };
                Some((part.id, message.clone()))
            })).collect()
        } else {
            Vec::new()
        };
        if let Some(lab) = self.lab.as_mut() {
            if let Some((because, me, speaker, trace)) = lab.traces.back_mut() {
                if (*because, *me, *speaker) == (p.because, p.me, p.speaker) {
                    if let Some(answers) = trace.answers.as_deref_mut() {
                        answers.delivered(&parts, main, &arrival, &delivered_parts);
                    }
                }
            }
        }
        Some((Spoken { utter: line, plan, because: p.because, delivered_parts, basis }, deliveries))
    }

    /// The prices of the last talk of the pair come back with its topics when it reopens within the day (packet OB).
    pub(super) fn restore_quotes(&mut self, ci: usize, me: PersonId, asker: PersonId, now: GameTime, g: &Ground) {
        if !self.convs[ci].open.is_empty() || self.convs[ci].quote.is_some() {
            return;
        }
        self.settle_episodes(now);
        let kept = self.episodes.recent_quotes(me, asker, now).map(<[Quote]>::to_vec);
        if let Some(mut open) = kept {
            open.retain(|q| q.me == me && q.asker == asker && reply::sale_stands(g, me, q.thing, q.qty));
            let c = &mut self.convs[ci];
            c.quote = open.last().copied();
            c.open = open;
        }
    }
}
