//! What the chat records once a reply has been routed to its listeners: the memory of what was said, the state of the
//! talk, the claim and the anchor, what was learnt about the stock, and the counts. Split out of `Chat::speak` (card D06);
//! every step runs in the order `speak` ran it.

use super::*;

/// What `speak` worded and delivered, read by the steps after the route.
#[derive(Clone, Copy)]
pub(super) struct Told<'a> {
    pub parts: &'a [reply::ReplyPart],
    pub worded_parts: &'a [wording::WordedPart],
    /// What arrived whole, by `PartId` (`reply::arrival`).
    pub arrival: &'a reply::Arrival,
    pub plan: &'a SpeechPlan,
    pub at: usize,
    pub main: usize,
    /// Understood, and not a report or a recall: what was said whole is taken as said.
    pub fresh: bool,
    /// The listener the reply was for heard it attentively.
    pub received: bool,
    pub visible_main: bool,
    pub plain: bool,
    pub repaired: bool,
    /// Some part carries its own typed words.
    pub worded: bool,
    pub reminder: bool,
    pub lied: bool,
    pub has_deed: bool,
    pub remembered: Option<u64>,
    pub first_question: Option<u64>,
    pub answered_both: bool,
    pub recalled_question: Option<u64>,
    pub loan_ground: Option<reply::LoanGround>,
}

impl<'a> Told<'a> {
    /// The parts that were delivered whole and count as said, with how each was worded.
    pub(super) fn complete_parts<'s>(&'s self) -> impl Iterator<Item = (&'s wording::WordedPart, &'s answer::Said)> + 's {
        self.worded_parts.iter().filter(move |part| self.fresh && part.complete && self.arrival.arrived(self.parts[part.id].id)).map(move |part| (part, &self.parts[part.id].said))
    }

    /// The answer of the main part, if it was delivered whole.
    fn complete_main(&self) -> Option<&answer::Said> {
        self.complete_parts().find(|(part, _)| part.id == self.at).map(|(_, answer)| answer)
    }

    /// The plans of the parts delivered whole.
    pub(super) fn complete_plans(&self) -> Vec<SpeechPlan> {
        self.complete_parts().map(|(_, answer)| answer.plan.clone()).collect::<Vec<_>>()
    }

    /// The meaning of the main part, if it was delivered whole.
    pub(super) fn main_meaning(&self) -> Option<lingua::mcl::Message> {
        let lingua::mcl::Operation::Say { message, .. } = &self.complete_main()?.op else { return None };
        Some(message.clone())
    }
}

impl Chat {
    /// Where the talk stands once the reply is on its way: the offers it closes, and the end of the talk.
    pub(super) fn settle_offers(&mut self, p: &Pending, ci: usize, now: GameTime, gm: &GroundMut, deed: &Option<Deed>, sold: Option<ThingId>) {
        let conv = &mut self.convs[ci];
        conv.last_at = now;
        if self.mode == SpeechMode::Organic {
            // A question keeps prices open. An explicit withdrawal ends
            // negotiations between this pair, including in the episode.
            if matches!(p.dialogue, reply::Dialogue::Payment(lingua::asked::Payment::Withdraw) | reply::Dialogue::DeclineItem(_)) {
                conv.open.retain(|q| {
                    if q.me != p.me || q.asker != p.speaker { return true; }
                    match p.dialogue {
                        reply::Dialogue::DeclineItem(item) => gm.living.as_deref().and_then(|l| l.things.get(q.thing))
                            .is_some_and(|t| Some(t.kind) != reply::kind_of(item)),
                        _ => false,
                    }
                });
                conv.quote = conv.open.last().copied();
            }
            if let Some(t) = sold {
                conv.open.retain(|o| o.thing != t);
                conv.quote = conv.open.last().copied();
            }
        }
        if matches!(deed, Some(Deed::Leave)) {
            conv.closed = true;
        }
        // A threat ends the talk, and the resident turns away until an apology or the next day.
        let kind = p.heard.readings.first().and_then(|r| crate::slight::classify(&self.language.heard(r).0, p.speaker, p.me));
        if let Some(shun) = kind.map(|k| crate::slight::row(k).shun).filter(|&s| s > 0 && self.organic.turns) {
            let cid = self.convs[ci].id;
            self.convs[ci].closed = true;
            if self.organic.episodes {
                self.episodes.left(cid, p.me);
            }
            self.turns.shun(p.me, p.speaker, now.plus(shun));
            self.pending.retain(|q| !(q.me == p.me && q.speaker == p.speaker));
            self.convs[ci].open.retain(|q| !(q.me == p.me && q.asker == p.speaker));
            self.convs[ci].quote = self.convs[ci].open.last().copied();
        }
    }

    /// What the resident said, and what it decided and why, is remembered as well (`Organic.basis` with `Organic.memory`):
    /// the meaning of each part delivered whole, and the decision of a part that carries its reason.
    pub(super) fn remember_said(&mut self, p: &Pending, now: GameTime, g: &Ground<'_>, told: &Told<'_>) {
        let Told { parts, worded_parts, fresh, .. } = *told;
        if self.organic.basis && self.organic.memory && fresh {
            if let Some(person) = g.sim.world().people.get(p.me.index()) {
                let (profile, when) = (crate::memory::Profile::of(person), Self::memory_when(now));
                let mut noted: Vec<crate::memory::Mem> = Vec::new();
                for part in worded_parts.iter().filter(|part| part.complete) {
                    let delivered = &parts[part.id];
                    // What the words really said, when the turn was worded so (`word_turn_said`); never the plan's graph then.
                    let message = match (&part.said, &delivered.said.op) {
                        (Some(said), _) => &said.said,
                        (None, lingua::mcl::Operation::Say { message, .. }) => message,
                        _ => continue,
                    };
                    noted.extend(crate::memory::said(p.me, p.speaker, message, when, &profile));
                    noted.extend(delivered.why.as_ref().and_then(|why| crate::memory::decision(p.me, p.speaker, message, why, when, &profile)));
                }
                for record in noted {
                    self.memory.note(p.me, record);
                }
            }
        }
    }

    /// The state of the talk after a delivered reply: what was said last, the places and things mentioned, the prices that
    /// stand open, and the exchange the memory keeps.
    pub(super) fn record_exchange(&mut self, p: &Pending, now: GameTime, g: &Ground<'_>, told: &Told<'_>, line_text: &str) {
        let Told { parts, plan, fresh, received, visible_main, plain, repaired, worded, reminder, lied, has_deed, remembered, first_question, answered_both, .. } = *told;
        let complete_parts = || told.complete_parts();
        let main_meaning = || told.main_meaning();
        let complete_plans = || told.complete_plans();
        if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
            // "I lost you there." is no line to go back to: "Say that again." wants the one before it.
            let lost = plan.utt.act == Act::Clarify && plan.utt.content.is_none();
            if received && visible_main && !(lost && c.last_said.is_some()) {
                c.last_said = Some((p.me, plan.clone()));
                // Every part that arrived whole, in the order said: what "Pardon?" goes back to (`answers::talk::mend`).
                c.last_parts = Some((p.me, told.worded_parts.iter().filter(|w| w.complete && told.arrival.arrived(parts[w.id].id)).map(|w| parts[w.id].said.plan.clone()).collect()));
                // The ground of the last part that arrived whole: what a question about the source of what was said goes to.
                let ground = told.worded_parts.iter().rev().find(|w| w.complete && told.arrival.arrived(parts[w.id].id))
                    .map(|w| (parts[w.id].basis, parts[w.id].source)).filter(|(basis, _)| basis.grounds_a_statement());
                // A line about the line before (where it comes from, whether it is so) has no ground of its own.
                if !matches!(p.dialogue, reply::Dialogue::Family(reply::Family::Known(_)))
                    && !matches!(ground, Some((crate::basis::Basis::Inferred("last-line"), _))) {
                    c.last_ground = ground;
                }
                // The news told last, kept while other lines are said: what "When was that?" and its source go back to.
                if matches!(ground, Some((crate::basis::Basis::Inferred("news"), _)))
                    && !matches!(p.dialogue, reply::Dialogue::Family(reply::Family::Known(_))) {
                    c.told_news = Some((p.me, plan.clone()));
                }
            }
            if received {
                let topic = if !lied && self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent {
                    main_meaning().and_then(|m| g.sim.world().people.get(p.me.index())
                        .and_then(|person| interpret::LocationTopic::delivered(&m, person, now)))
                } else { None };
                c.note_location(p.me, p.speaker, topic);
            }
            if fresh {
                c.ctx.next_turn(p.me);
                for (_, answer) in complete_parts() {
                    let plan = &answer.plan;
                    if self.organic.focus {
                        if let lingua::mcl::Operation::Say { message, .. } = &answer.op {
                            let mut message = message.clone();
                            resolve_names_for_focus(&mut message, p.me, p.speaker, true, &g);
                            c.ctx.ingest_message(&message, p.me);
                        }
                    }
                    spoken::keeping_asked(&mut c.mentions, |m| self.language.note_mentions(m, &plan.utt));
                    c.last = Some(plan.utt.clone());
                    if let Some(content) = &plan.utt.content {
                        for arg in [&content.thing, &content.agent] {
                            if let Arg::Thing { concept, referent: Some(id), .. } = arg {
                                c.ctx.mention(RefKind::Thing(*id));
                                c.refs.retain(|r| r.id != *id);
                                c.refs.push(Referent { id: *id, concept: *concept, person: false, name: None });
                                if c.refs.len() > 6 {
                                    c.refs.remove(0);
                                }
                            }
                        }
                    }
                }
            }
            let fresh_prices = complete_parts().filter_map(|(part, _)| part.price)
                .filter(|q| reply::sale_stands(&g, q.me, q.thing, q.qty));
            if self.mode == SpeechMode::Organic {
                let mut fresh_prices = fresh_prices.peekable();
                // a mended request: the new quote takes the place of the last one that stood between the two
                if p.before.replaces && fresh_prices.peek().is_some() {
                    if let Some(at) = c.open.iter().rposition(|o| o.me == p.me && o.asker == p.speaker) {
                        c.open.remove(at);
                    }
                }
                for q in fresh_prices {
                    c.open.retain(|o| o.thing != q.thing);
                    c.open.push(q);
                    if c.open.len() > 4 {
                        c.open.remove(0);
                    }
                    c.quote = Some(q);
                }
                if self.organic.episodes {
                    self.episodes.keep_quotes(p.conv, p.me, &c.open);
                }
            } else {
                c.quote = fresh_prices.last();
            }
            if let Some(question) = remembered {
                let answer = if !received || p.report != Report::None || g.resident(p.speaker) || has_deed {
                    None
                } else if plain && plan.utt.content.is_some() && matches!(plan.utt.act, Act::Assert | Act::Refuse) {
                    main_meaning()
                } else if !repaired && !worded && !reminder && parts.len() > 1 {
                    self.language.asserted_together(&complete_plans())
                } else { None };
                let pair = first_question.filter(|_| answered_both && received && p.report == Report::None && !g.resident(p.speaker)
                    && !repaired && !reminder && !has_deed && parts.len() > 1 && complete_parts().count() == parts.len()
                    && parts.iter().all(|s| matches!(s.said.plan.utt.act, Act::Assert | Act::Refuse | Act::Offer)))
                    .map(|first| (first, p.line.clone()));
                c.exchange = (answer.is_some() || pair.is_some()).then(|| Exchange { by: p.me, to: p.speaker, latest: true, pair,
                    question, answer, words: line_text.to_string(), in_focus: false });
            } else if let Some(e) = c.exchange.as_mut() {
                e.latest &= received && matches!(p.report, Report::Answer { explicit_report: false, .. });
            }
        }
    }

    /// The claim, the anchor, the story, the topic and the open trouble of the talk after a delivered reply.
    pub(super) fn record_claim(&mut self, p: &Pending, now: GameTime, g: &Ground<'_>, told: &Told<'_>, gap: Option<Trouble>) {
        let Told { parts, worded_parts, plan, main, fresh, received, visible_main, plain, repaired, worded, reminder, lied, remembered, recalled_question, loan_ground, .. } = *told;
        let main_meaning = || told.main_meaning();
        let complete_plans = || told.complete_plans();
        if received {
            if self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(p.speaker) {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    let assertion = p.report == Report::None && plan.utt.act == Act::Assert && (plan.utt.content.is_some() || worded)
                        && !reminder && !matches!(p.dialogue, reply::Dialogue::Challenge { .. } | reply::Dialogue::UnresolvedRecall);
                    c.claim = if assertion {
                        let proposition = if plain {
                            main_meaning()
                        } else if !repaired && !worded {
                            self.language.asserted_together(&complete_plans())
                        } else { None };
                        // What the resident now claims is newer than what the visitor claimed; who told it is no claim of its own.
                        if proposition.is_some() && !matches!(p.dialogue, reply::Dialogue::Family(reply::Family::Known(_))) {
                            self.last_claim.remove(&(p.me.0, p.speaker.0));
                        }
                        Some(interpret::Claim { by: p.me, to: p.speaker, question: remembered, lied, interrupted: false,
                            reminded: false, proposition: proposition.map(Box::new) })
                    } else {
                        c.claim.take().filter(|last| last.shared(p.me, p.speaker))
                            .and_then(|last| last.after(p.dialogue, recalled_question, c.anchor == interpret::Anchor::Dispute))
                    };
                    let legend = matches!(p.dialogue, reply::Dialogue::Legend { .. }) ||
                        parts.iter().any(|part| matches!(part.basis, crate::basis::Basis::Tale { .. }));
                    if legend {
                        let resume = match p.dialogue {
                            reply::Dialogue::Legend { cursor, another: false } => Some(cursor),
                            _ => None,
                        };
                        let heard = told.complete_parts().map(|(worded, _)| parts[worded.id].basis);
                        story::Story::hear_tale(&mut c.story, p.me, p.speaker, resume, heard, now);
                    }
                    let repeated_place = matches!(p.report, Report::Answer { explicit_report: false, .. }) &&
                        matches!(c.anchor, interpret::Anchor::Place { .. });
                    if !repeated_place && visible_main {
                        if let Some(part) = worded_parts.iter().find(|part| fresh && part.complete && part.id == main) {
                            let said = &parts[part.id].said.plan;
                            c.dispute = parts[part.id].source.filter(|_| crate::line::has_pred(said, &[Concept::Quarrel, Concept::Attack]))
                                .map(|source| (p.me, p.speaker, source));
                        }
                        let before = c.anchor;
                        c.anchor = interpret::Anchor::delivered(before, p.dialogue, &plan, lied, loan_ground);
                        let settled = matches!(p.dialogue, reply::Dialogue::DeclineItem(_))
                            || p.understood && p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Refuse | Act::Farewell));
                        // A day is told by its memories; anything else asked to be told, by the meaning of each part.
                        let telling = match p.dialogue {
                            _ if legend => None,
                            reply::Dialogue::DayAccount(Some(day)) => Some((day, true, None)),
                            reply::Dialogue::DayMore(day) => Some((day, false, None)),
                            reply::Dialogue::ToldMore => c.story.as_ref().and_then(|s| s.topic.clone()).map(|topic| (0, false, Some(topic))),
                            reply::Dialogue::Ordinary => p.heard.readings.first().map(|r| self.language.heard(r).0)
                                .filter(crate::answers::telling::open)
                                .map(|topic| (0, true, Some(crate::answers::telling::anchor_topic(topic, p.heard_at)))),
                            _ => None,
                        };
                        let complete = worded_parts.iter().filter(|part| fresh && part.complete);
                        let mut heard = complete.clone().filter_map(|part| parts[part.id].source);
                        if let Some((day, anew, topic)) = telling {
                            let told: Vec<u64> = match topic {
                                Some(_) => complete.filter_map(|part| crate::answers::telling::key_of(&parts[part.id].said.plan)).collect(),
                                None => heard.collect(),
                            };
                            c.story = story::Story::after(c.story.take(), day, told.into_iter(), anew, topic, now);
                        } else if let Some(story) = c.story.as_mut().filter(|_| !legend) {
                            if matches!(p.dialogue, reply::Dialogue::Story(lingua::asked::Story::Stop)) { c.story = None; }
                            else if matches!(p.dialogue, reply::Dialogue::Story(_) | reply::Dialogue::StoryOf(_)) { story.asked(heard.next(), now); }
                            else { story.aside = true; }
                        }
                        c.suspended = expect::Suspended::after(c.suspended, before, c.anchor, settled, now);
                    }
                    for (worded, _) in told.complete_parts() {
                        if let Some(event) = &parts[worded.id].event {
                            event.remember(&mut c.delivered_news);
                        }
                    }
                    let sharing = matches!(p.dialogue, reply::Dialogue::Notice(_)) ||
                        p.heard.readings.first().is_some_and(|r| crate::answers::news::asks(r.utt.act, r.utt.content.as_ref()));
                    let shared = (!legend && sharing && plan.utt.act == Act::Assert && plan.utt.content.is_some())
                        .then(|| crate::answers::news::report_id(&plan));
                    // Every piece of news said counts as told, the main part and the ones beside it.
                    let beside = worded_parts.iter().filter(|w| w.complete).map(|w| &parts[w.id])
                        .filter(|part| part.basis == crate::basis::Basis::Inferred("news"))
                        .map(|part| crate::answers::news::report_id(&part.said.plan));
                    for id in shared.into_iter().chain(beside) {
                        if !c.reports.contains(&id) {
                            if c.reports.len() == 8 { c.reports.remove(0); }
                            c.reports.push(id);
                        }
                    }
                    if shared.is_some() {
                        // A report told is what "Tell me more." and "What else?" go on from, however the news was asked.
                        c.anchor = interpret::Anchor::News;
                    }
                    if p.understood && p.before.question.is_none() {
                        // Only the question just answered can have been taken for the wrong one of the two.
                        c.asked = match p.heard.sentences.as_slice() {
                            [r] if matches!(r.utt.act, Act::AskIf | Act::AskWh(_)) && r.utt.content.is_some() =>
                                Some(self.language.heard(r).0),
                            _ => None,
                        };
                    }
                    c.which = match p.heard.sentences.first() {
                        Some(r) if plan.utt.act == Act::Clarify => {
                            let asked = self.language.heard(r).0;
                            asked.names.iter().any(|n| !crate::answers::which::bearers(&g, p.me, n).is_empty()).then_some((p.me, p.speaker, asked))
                        }
                        _ => None,
                    };
                    c.follow_topic = if self.organic.focus && p.understood && plan.utt.act != Act::Clarify {
                        interpret::follow_topic(&p.heard, reminder)
                    } else { None };
                }
            }
            if let Some(fp) = recalled_question {
                if let Some(e) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed).and_then(|c| c.exchange.as_mut()) {
                    e.in_focus = e.question == fp || e.pair.as_ref().is_some_and(|(first, _)| *first == fp);
                }
            }
            if let Some(trouble) = gap {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    c.clarification = Some(Clarification { player: p.speaker, listener: p.me, original: p.line.clone(), trouble });
                }
            }
        }
    }

    /// What the reply taught about the stock, and the turn it ends.
    pub(super) fn note_replied(&mut self, p: &Pending, line: &Utter, now: GameTime, g: &Ground<'_>, told: &Told<'_>) {
        let Told { plan, received, .. } = *told;
        let complete_parts = || told.complete_parts();
        if received && self.organic.turns && self.mode == SpeechMode::Organic && !g.resident(p.speaker) {
            // Counts can be the main answer or one part of it. Only what was delivered is shared.
            for (_, answer) in complete_parts() {
                let part = &answer.plan;
                if part.utt.act != Act::Assert { continue; }
                let Some(c) = part.utt.content.as_ref() else { continue };
                if c.pred == Concept::Have && c.agent == Arg::Speaker {
                    let count = match (c.neg, c.qty) {
                        (true, None) if part.certainty == lingua::marks::Certainty::Sure => Some(0),
                        (false, qty) => qty,
                        _ => None,
                    };
                    if let (Some(item), Some(qty)) = (crate::line::thing_concept(part), count) {
                        if reply::kind_of(item).is_none() { continue; }
                        self.turns.note_stock(p.me, p.speaker, item, qty, now.day());
                    }
                }
            }
            let said: Vec<_> = complete_parts().map(|(w, answer)| (&answer.plan, told.parts[w.id].basis)).collect();
            let missed = self.convs.iter().find(|c| c.id == p.conv).is_some_and(|c| c.manner.misses(p.me) > 0);
            let asked = p.heard.sentences.iter().any(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_)));
            if !crate::turns::return_fits(&said, missed, asked) {
                self.turns.drop_return(p.me, p.speaker);
            }
            self.turns_replied(&p, &line, &plan, now, &g);
        }
    }

    /// The watch on the reply and the counts of what was said.
    pub(super) fn tally_reply(&mut self, p: &Pending, plan: &SpeechPlan, now: GameTime) {
        if let Some(decision) = p.decision {
            self.watches.push(Watch { me: p.me, speaker: p.speaker, decision, at: now });
        }
        self.counters.replies += 1;
        self.counters.refusals += u32::from(plan.utt.act == Act::Refuse);
        self.count_act(&plan.utt.act);
        self.counters.curt += u32::from(plan.register == Register::Curt);
    }
}
