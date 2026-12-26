//! The entries of a reply: the choice of path for a heard line, the join of the sentences answered, and the reading of each sentence.

use super::*;

pub fn respond(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    respond_to(Dialogue::Ordinary, me, heard, ctx, g, now, bias, tr)
}

pub(crate) fn respond_to(dialogue: Dialogue, me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    // what was promised silence is, for this reply, as if not held
    let _quiet = answers::hush::quiet(me, ctx.owner, tr.hushed);
    // The context of this decision, built and fingerprinted; the decision does not read it yet (3S6).
    let print = {
        let facing = ctx.owner.filter(|&a| a != me);
        let mut quotes = tr.open.to_vec();
        if let Some(q) = g.quote.filter(|q| !quotes.contains(q)) {
            quotes.push(q);
        }
        let suspicion = |o: PersonId| if Some(o) == facing { tr.suspicion } else { 0 };
        let input = crate::context::Input::of_ground(g, me, now, facing, crate::context::readings_of(heard), &quotes, &suspicion);
        crate::context::decide(&input)
    };
    let to = ctx.owner.filter(|&a| a != me).map(|_| FACING_RECORD);
    // A lie told in this decision is carried by the turn (packet OG); with the switch off nothing is collected.
    let told = std::cell::RefCell::new(Vec::new());
    let line = std::cell::RefCell::new(None);
    let beside = std::cell::RefCell::new(None);
    let wrapped = Trade { og: crate::deceit::Og { out: tr.og.deceit.then_some(&told), ..tr.og }, recalled: tr.memory.map(|_| &line), beside: Some(&beside), ..*tr };
    let selected = match dialogue {
        Dialogue::Take(q) if g.quote == Some(q) && tr.open == [q] => Some(q),
        Dialogue::Select(q) if tr.open.contains(&q) => Some(q),
        _ => None,
    }.filter(|q| ctx.owner == Some(q.asker) && q.me == me && sale_stands(g, me, q.thing, q.qty));
    let family = match dialogue {
        Dialogue::Family(question) => Some(question.answer_family()),
        Dialogue::AskedToBuy => Some(AnswerFamily::Exchange),
        _ => None,
    };
    let by_family = family.is_some();
    let mut turn = if let Some(q) = selected {
        respond_inner(me, heard, ctx, &g.with_quote(Some(q)), now, bias, &wrapped)
    } else if dialogue == Dialogue::Unquoted {
        respond_inner(me, heard, ctx, &g.with_quote(None), now, bias, &wrapped)
    } else if dialogue == Dialogue::Ordinary {
        respond_inner(me, heard, ctx, g, now, bias, &wrapped)
    } else if dialogue == Dialogue::Truth {
        let asker = ctx.owner.filter(|&a| a != me)?;
        let reg = direct(register_for(me, asker, g));
        let hearing_at = tr.heard.unwrap_or(now);
        let ask = families::Ask { me, asker, now, heard: hearing_at, reg, g, memory: tr.memory,
            debts: tr.debts, tr, chain: tr.chain, episodes: tr.episodes, tongue: crate::speech::default_tongue() };
        let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
        let hearing = crate::hear::Hearing { listener: me, speaker: asker,
            trust: g.soc.minds.relation(me, asker).trust, now: hearing_at, known: &known, places: &g.sim.world().places, likely: None };
        let answer = families::choose(AnswerFamily::Sources, &tr.modes, tr.family_trace, || {
            let claim = crate::hear::proposition(heard.readings.first()?, &hearing, tr.wide_memory)?;
            answers::sources::is_it_true(&ask, &claim)
        });
        let latency = 2 + slowness(me, g); mark(tr.trace, "truth");
        Some(match answer {
            Some(answer) => {
                let mut turn = Turn::one(answer.plan, None, latency);
                turn.parts[0].source = answer.source;
                turn.parts[0].response = answer.words.map(Into::into);
                turn
            }
            None => Turn::one(answers::nonanswer::not_known(None, reg), None, latency),
        })
    } else if family.is_some() && (!heard.unknown.is_empty() || !heard.class_only.is_empty() || heard.unsupported.is_some()) {
        crate::trace::gate(tr.trace, "family-form-unknown-word"); mark(tr.trace, "family-form/word");
        Some(Turn::one(answers::nonanswer::word_unknown(), None, 2 + slowness(me, g)).with_basis(crate::basis::Basis::Inferred("word")))
    } else if family.is_some_and(|family| tr.modes.get(family) != Mode::Selected) {
        let asker = ctx.owner.filter(|&a| a != me)?;
        conversation(dialogue, me, asker, ctx, g, now, bias, &wrapped);
        // An older route for a question can supply wording, but cannot open a bargain or perform an operation.
        respond_inner(me, heard, ctx, &g.with_quote(None), now, bias, &Trade { modes: Modes::LEGACY, family_trace: None, ..wrapped })
            .filter(|turn| turn.deed().is_none() && turn.parts.iter().all(|part|
                matches!(part.said.plan.utt.act, Act::Assert | Act::Clarify | Act::Refuse)))
    } else {
        let asker = ctx.owner.filter(|&a| a != me)?;
        Some(conversation(dialogue, me, asker, ctx, g, now, bias, &wrapped))
    };
    if let Some(t) = turn.as_mut() {
        if tr.guard_sales {
            if let Some(Deed::Sell { thing, .. }) = t.deed() {
                if selected.is_none_or(|q| q.thing != *thing) {
                    // This covers ordinary readings and multi-clause turns too.
                    mark(tr.trace, "sale-guard"); *t = conversation(Dialogue::WhichItem, me, ctx.owner?, ctx, g, now, bias, &wrapped);
                }
            }
        }
        // What is said on a condition binds nobody: no sale, loan, debt or pledge comes of it.
        if supposed(heard) && t.deed().is_some_and(|d| !matches!(d, Deed::Leave)) {
            mark(tr.trace, "supposed-binds-nobody"); let response = lingua::response::Response::WhenItComes;
            let reg = t.plan().register;
            let mut open = Turn::one(response.plan(reg), None, t.latency);
            open.parts[open.main].response = Some(response.into());
            *t = open;
        }
        if let Some(asker) = ctx.owner.filter(|&a| a != me) {
            t.loan_ground = loan_ground(t.plan(), me, asker, g);
        }
        t.lies = told.into_inner();
        t.recalled = line.into_inner();
        // Only for the reply of one part: of several sentences it is not known here which one it belongs to.
        if let (Some(extra), [part]) = (beside.into_inner(), t.parts.as_mut_slice()) {
            part.source = extra.source;
            part.response = extra.words.map(Into::into);
            if extra.basis != crate::basis::Basis::Unset {
                part.basis = extra.basis;
            }
            part.why = extra.why;
            // The parts after the main one, built as `Turn::of` builds them; with none, the turn is as it was.
            if !extra.more.is_empty() {
                let (plans, bases): (Vec<_>, Vec<_>) = extra.more.into_iter().unzip();
                let mut tail = Turn::of(plans, usize::MAX, None, 0);
                let after = t.parts.len();
                for (at, (part, basis)) in tail.parts.iter_mut().zip(bases).enumerate() {
                    part.basis = basis;
                    if let Some((_, event)) = extra.extra_event.as_ref().filter(|(index, _)| *index == at) {
                        part.event = Some(event.clone());
                    }
                    part.link = Link::Next;
                    // The parts after the main one are numbered after it, in the same sentence.
                    part.id = PartId::of(t.parts[0].id.sentence, after + at);
                }
                t.parts.append(&mut tail.parts);
            }
        }
        // An answer made from the memory says what it rests on in its line (`answers::recall::Line`).
        if let Some(basis) = t.recalled.as_ref().map(|line| line.basis).filter(|b| *b != crate::basis::Basis::Unset) {
            let main = t.main;
            t.parts[main].basis = basis;
        }
        // Every part says what it rests on (docs/lingua.md 22.16). What states nothing (a greeting, a refusal, a question, an
        // "I don't know.") rests on `Formula`; what the engine did (a deed, a fixed answer of the trade) on the engine; a
        // statement beyond these has to name its ground in its arm. A lie is a lie whatever the arm says it rests on.
        if tr.basis {
            for part in &mut t.parts {
                if !t.lies.is_empty() && matches!(part.role, Role::Main) {
                    part.basis = crate::basis::Basis::Lie("deceit");
                }
                if part.basis != crate::basis::Basis::Unset {
                    continue;
                }
                let plan = &part.said.plan;
                part.basis = if part.deed.is_some() {
                    crate::basis::Basis::World("deed")
                } else if part.response.is_some() {
                    crate::basis::Basis::World("trade")
                } else if plan.utt.act != Act::Assert || plan.certainty == Certainty::DontKnow {
                    crate::basis::Basis::Formula
                } else {
                    continue;
                };
            }
            // A missing ground never stops the game: the statement stays `Unset` and the `source` stage of the trace shows it.
        }
        if tr.guard_sales && t.parts[t.main].response.is_none() && alone(t) && t.deed().is_none()
            && t.lies.is_empty() && t.recalled.is_none() {
            t.parts[t.main].response = trade_response(dialogue, heard, t.plan(), g, tr).map(Into::into);
        }
        crate::reply::compose::settle_manner(t, heard, tr);
        t.print = print;
        for part in &mut t.parts {
            if let lingua::mcl::Operation::Say { to: addressee, .. } = &mut part.said.op {
                *addressee = to;
            }
        }
        #[cfg(test)]
        TURNS.with(|c| c.borrow_mut().push((t.clone(), to.is_some())));
    }
    crate::trace::arm_or(tr.trace, format_args!("conversation/{dialogue:?}"));
    if let (Some(cell), Some(t)) = (tr.trace, turn.as_ref()) {
        let by = if t.recalled.is_some() { "recalled" } else if by_family { "family" } else { "arm" };
        write_stages(&mut cell.borrow_mut(), dialogue, me, heard, ctx.owner, g, t, by, tr);
    }
    turn
}

/// Writes the stages of one decision for the lab (`trace.rs`): the message the line was read as, what it was taken to mean,
/// the kind of dialogue, what the first part of the reply rests on and how it was reached, and the plan.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn write_stages(t: &mut crate::trace::Trace, dialogue: Dialogue, me: PersonId, heard: &Analysis, asker: Option<PersonId>, g: &Ground, turn: &Turn, by: &str, tr: &Trade) {
    let first = heard.readings.first();
    t.push("message", first.map_or_else(|| "none".to_string(), |r| crate::speech::default_tongue().heard(r).0.spell()));
    let meant = match (tr.intent, first, asker.filter(|&a| a != me)) {
        (true, Some(r), Some(a)) if a.index() >= g.sim.bodies().len() => crate::intention::meant(r, me, a, g, tr),
        _ => None,
    };
    t.push("intention", meant.map_or_else(|| "none".to_string(), |r| crate::speech::default_tongue().heard(&r).0.spell()));
    t.push("dialogue", format!("{dialogue:?}"));
    let basis = turn.parts.first().map_or("unset", |part| part.basis.name());
    t.push("source", format!("basis={basis} by={by}"));
    let plan = turn.plan();
    t.push("plan", format!("{:?} {:?}", plan.utt.act, plan.utt.content.as_ref().map(|c| c.pred)));
}

/// Whether a sentence of the line stands under a condition ("If you pay me, I'll bring you bread.").
pub(in crate::reply) fn supposed(heard: &Analysis) -> bool {
    let conditional = |r: &Reading| r.utt.content.as_ref().and_then(|c| c.link.as_ref())
        .is_some_and(|l| matches!(l.op, lingua::mcl::Op::If(_)));
    heard.sentences.iter().any(conditional) || heard.readings.first().is_some_and(conditional)
}

/// The answer to a line. A line of a visitor always has one: what no arm answers is not known, when it is a question read whole, and
/// was else not followed, which the ladder of `speech/repair.rs` counts as a miss.
pub(in crate::reply) fn respond_inner(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    let visitor = ctx.owner.filter(|&a| tr.organic && tr.intent && a != me && a.index() >= g.sim.bodies().len());
    respond_line(me, heard, ctx, g, now, bias, tr).or_else(|| {
        let reg = direct(register_for(me, visitor?, g));
        let reading = heard.readings.first();
        let asked = reading.is_some_and(|r| r.confidence >= 50 && matches!(r.utt.act, Act::AskIf | Act::AskWh(_))) && !left_unread(heard);
        crate::trace::gate(tr.trace, "no-arm");
        mark(tr.trace, if asked { "last/not-known" } else { "last/not-followed" });
        let plan = if asked { answers::nonanswer::not_known(None, reg) } else { answers::nonanswer::not_followed(None, reg) };
        Some(Turn::one(plan, None, 2 + slowness(me, g)).with_basis(crate::basis::Basis::Formula))
    })
}

fn respond_line(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    // One part of the line read and another not ("Goodbye, I am leaving at dawn somehow.", "Do you sell bread? Quux blah."): the read part
    // is answered, as it is alone, and the unread part is let go (written in `left`, not asked about). A line none of whose parts is read
    // has no sentence here and is asked about as a whole.
    let unread = heard.unsupported.is_some() && heard.seq.messages.iter().any(|m| !m.clear());
    let lead_only = matches!(heard.sentences.as_slice(), [r] if unread && r.confidence >= 50) && !heard.ambiguous_ref;
    // One act over things joined by "and" ("Do you sell bread and candles?"): each joined event is a part of its own.
    let events: Vec<Reading> = match heard.sentences.as_slice() {
        [] => heard.readings.first().map(joined_events).unwrap_or_default(),
        [one] => joined_events(one),
        _ => Vec::new(),
    };
    let joined = events.len() > 1;
    // Two things asked in one ("Did you go to the farm or stay home?"), and a who with an answer offered (`reply/halves.rs`).
    if tr.organic {
        let turn = crate::reply::halves::answer(heard, |heard, r| {
            let mut turn = reply_to(me, heard, Some(r), true, ctx, g, now, bias, tr);
            // the words kept beside the plan are this half's own, not the line's
            let words = tr.beside.and_then(|out| out.borrow_mut().take()).and_then(|extra| extra.words);
            if let (Some(t), Some(words)) = (turn.as_mut(), words) {
                t.parts[t.main].response = Some(words.into());
            }
            turn
        });
        if turn.is_some() {
            return turn;
        }
    }
    if tr.organic && (heard.sentences.len() >= 2 || lead_only || joined) {
        let mut parts: Vec<(u8, Turn)> = Vec::new();
        // What of the line is not answered is written down, with the reason, and never dropped without a trace.
        let mut left: Vec<(u8, Omitted)> = Vec::new();
        if unread {
            left.push((u8::try_from(heard.sentences.len()).unwrap_or(u8::MAX), Omitted::Unread));
        }
        let sentences: &[Reading] = if joined { &events } else { &heard.sentences };
        for (ordinal, r) in sentences.iter().enumerate() {
            let sentence = u8::try_from(ordinal).unwrap_or(u8::MAX);
            if ordinal >= PARTS {
                left.push((sentence, Omitted::OverBudget));
                continue;
            }
            // "I'm fine, thanks.": thanks beside a word on how one is thanks for the asking, not for a thing given
            if r.utt.act == Act::Thank && r.utt.content.is_none() && sentences.iter().any(|o| o.utt.act == Act::Assert
                && o.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && c.agent == lingua::say::Arg::Speaker && !c.neg && c.quality.is_some()))
            {
                left.push((sentence, Omitted::Redundant));
                continue;
            }
            let Some(part) = reply_to(me, heard, Some(r), joined, ctx, g, now, bias, tr) else {
                left.push((sentence, Omitted::NoAnswer));
                continue;
            };
            // One deed to a turn: a part that would do a second thing is left unsaid.
            if part.deed().is_some() && parts.iter().any(|(_, p)| p.deed().is_some()) {
                left.push((sentence, Omitted::SecondDeed));
                continue;
            }
            parts.push((sentence, part)); crate::trace::seal(tr.trace);
        }
        let parts = settle_parts(parts, &mut left);
        // A request, and any line of a visitor, is never met with silence: with no part of it answered, the line is answered as a whole.
        let visitor = tr.intent && ctx.owner.is_some_and(|a| a != me && a.index() >= g.sim.bodies().len());
        if !parts.is_empty() || !visitor && !sentences.iter().any(|r| r.utt.act == Act::Request) {
            return join_sentence_answers_of(parts, left);
        }
    }
    reply_to(me, heard, heard.readings.first(), true, ctx, g, now, bias, tr)
}

/// The events of a reading of one act over things joined by "and": the reading itself for anything else. The events share the act, the
/// predicate and the agent and differ in what they are about; each is a reading of its own, as typed alone. A statement that the engine
/// answers as one whole ("I sell bread and candles.") is not split.
fn joined_events(r: &Reading) -> Vec<Reading> {
    let whole = || vec![r.clone()];
    let Some(c) = r.utt.content.as_ref() else { return whole() };
    let Some(link) = c.link.as_deref().filter(|l| l.op == lingua::mcl::Op::And && !l.others.is_empty() && l.others.len() <= 2) else { return whole() };
    let asks = matches!(r.utt.act, Act::AskIf | Act::AskWh(_));
    if !(asks || (r.utt.act == Act::Assert && c.pred != Concept::Sell)) {
        return whole();
    }
    if !link.others.iter().all(|o| o.pred == c.pred && o.agent == c.agent && o.neg == c.neg && o.link.is_none()) {
        return whole();
    }
    let alone = |content: &lingua::speech_plan::Content| {
        let mut part = r.clone();
        let mut own = content.clone();
        own.link = None;
        part.utt.content = Some(own);
        part
    };
    std::iter::once(c).chain(&link.others).map(alone).collect()
}

/// The answers to the sentences of a line, with nothing said twice and nothing said to no use: of two answers of the same plan the
/// first is kept, and a plain acknowledgement or a request to say it again gives way when another sentence was answered. The
/// answer of a sentence that does a deed is never dropped. What is dropped is written in `left`.
fn settle_parts(parts: Vec<(u8, Turn)>, left: &mut Vec<(u8, Omitted)>) -> Vec<(u8, Turn)> {
    let plain = |t: &Turn| t.parts.iter().all(|p| {
        let plan = &p.said.plan;
        Disposition::of_plan(plan) == Disposition::NeedsClarification
            || (plan.utt.act == Act::Exclaim && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::See))
    });
    let substantive = parts.iter().any(|(_, t)| !plain(t));
    let mut kept: Vec<(u8, Turn)> = Vec::new();
    for (sentence, turn) in parts {
        let same = turn.deed().is_none() && kept.iter().any(|(_, k)| k.parts.len() == turn.parts.len()
            && k.parts.iter().zip(&turn.parts).all(|(a, b)| a.said.plan == b.said.plan));
        if same || (substantive && turn.deed().is_none() && plain(&turn)) {
            left.push((sentence, Omitted::Redundant));
            continue;
        }
        kept.push((sentence, turn));
    }
    kept
}

/// Keep one answer per accepted sentence before spending space on extras (answers numbered in the order given).
#[cfg(test)]
pub(in crate::reply) fn join_sentence_answers(parts: Vec<Turn>) -> Option<Turn> {
    let numbered = parts.into_iter().enumerate().map(|(i, part)| (u8::try_from(i).unwrap_or(u8::MAX), part)).collect();
    join_sentence_answers_of(numbered, Vec::new())
}

/// As `join_sentence_answers`, for answers numbered by the sentence of the line they answer, with the sentences that have
/// none (`left`, and why). The parts keep their numbers; of the optional parts a greeting is cut first (`Turn::trim_all`).
pub(in crate::reply) fn join_sentence_answers_of(mut parts: Vec<(u8, Turn)>, left: Vec<(u8, Omitted)>) -> Option<Turn> {
    for (sentence, part) in &mut parts {
        part.shift_sentences(*sentence);
    }
    let required = parts.iter().map(|(_, part)| part.required_parts()).sum::<usize>();
    let spare = PLAN_CAP.saturating_sub(required);
    {
        let mut all: Vec<&mut Turn> = parts.iter_mut().map(|(_, part)| part).collect();
        Turn::trim_all(&mut all, spare);
    }
    let mut turn = Turn::of(Vec::new(), 0, None, 0);
    turn.coverage.unanswered = left;
    let mut carries_deed = None;
    for (_, mut part) in parts {
        turn.latency = turn.latency.max(part.latency);
        if part.deed().is_some() {
            carries_deed = Some(turn.parts.len() + part.main);
        }
        turn.coverage.dropped.append(&mut part.coverage.dropped);
        turn.parts.append(&mut part.parts);
    }
    turn.main = carries_deed.or_else(|| turn.parts.iter().position(|p| p.said.plan.utt.act != Act::Greet)).unwrap_or(0);
    (!turn.parts.is_empty()).then_some(turn)
}

/// Whether something of the line was not read: a word nobody knows, or words that are known and that no construction takes
/// (`Analysis::unsupported`), in the line or in a part of it.
pub(crate) fn left_unread(heard: &Analysis) -> bool {
    !heard.unknown.is_empty() || heard.unsupported.is_some() || heard.seq.messages.iter().any(|m| !m.unknown.is_empty() || m.unsupported)
}

/// Whether what was not read of the line (`left_unread`) stands in no main role of the reading (agent, patient, thing, place): none
/// is left unknown or missing, so it is only a side word and blocks no answer.
pub(crate) fn side_words_only(heard: &Analysis, reading: Option<&Reading>) -> bool {
    use lingua::speech_plan::Role as Slot;
    if !left_unread(heard) {
        return true;
    }
    let Some(c) = reading.and_then(|r| r.utt.content.as_ref()) else { return false };
    ![&c.agent, &c.patient, &c.thing, &c.place].contains(&&Arg::Unknown)
        && !heard.missing.iter().any(|r| matches!(r, Slot::Agent | Slot::Patient | Slot::Thing | Slot::Place))
}

#[cfg(test)]
#[path = "side_words_tests.rs"]
mod side_words_tests;

/// What the resident would answer to `reading` and nothing of it done: the plan and the ground it rests on. The talk's context
/// is a copy, the trade leaves nothing beside, and an answer that would do something (sell, promise, ask) is no answer here.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dry_answer(me: PersonId, heard: &Analysis, reading: &Reading, whole: bool, ctx: &Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<(SpeechPlan, crate::basis::Basis)> {
    let ground = std::cell::RefCell::new(None);
    // A lie told while the question is answered dry is kept off the real turn: it goes to a cell of its own, and an answer
    // that lies is no answer here.
    let lies = std::cell::RefCell::new(Vec::new());
    let dry = Trade { recalled: None, beside: Some(&ground), trace: None, family_trace: None, og: crate::deceit::Og { out: Some(&lies), ..tr.og }, ..*tr };
    let turn = reply_to(me, heard, Some(reading), whole, &mut ctx.clone(), g, now, bias, &dry)?;
    let [part] = turn.parts.as_slice() else { return None };
    if !lies.borrow().is_empty() {
        return None;
    }
    if turn.deed().is_some() {
        return None;
    }
    let basis = ground.borrow().as_ref().map_or(crate::basis::Basis::Unset, |b| b.basis);
    let basis = if basis != crate::basis::Basis::Unset { basis } else { part.basis };
    Some((part.said.plan.clone(), if basis == crate::basis::Basis::Unset { crate::basis::Basis::Formula } else { basis }))
}

/// The answer to one reading: the plan of `respond_one`, or for a statement of the player's that
/// the rules above leave unanswered, a reaction.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn reply_to(me: PersonId, heard: &Analysis, reading: Option<&Reading>, whole: bool, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    // What is meant, by a rule over what was said (intention.rs, docs/lingua.md 20.7): the answer is to the intention.
    // For the player's lines only; what residents say to one another is answered as said.
    mark(tr.trace, "");
    // A role the reader reports missing while it stands in another slot of the content (the kin of "I have a brother." is
    // the patient, the thing is left empty) is no gap.
    let covered;
    let heard = match reading.filter(|r| matches!(r.utt.act, Act::Assert | Act::AskIf)).and_then(|r| r.utt.content.as_ref()) {
        Some(c) if whole && heard.missing.contains(&lingua::speech_plan::Role::Thing) && c.thing == Arg::None && matches!(c.patient, Arg::Thing { .. }) => {
            covered = Analysis { missing: heard.missing.iter().copied().filter(|r| *r != lingua::speech_plan::Role::Thing).collect(), ..heard.clone() };
            &covered
        }
        _ => heard,
    };
    let history = tr.intent && tr.memory.is_some() && reading.is_some_and(|r|
        matches!(r.utt.act, Act::AskIf | Act::AskWh(_)) && ctx.owner.is_some_and(|asker|
            answers::recall::asks(g.sim.world(), me, asker, &crate::speech::default_tongue().heard(r).0)));
    let meant = match (tr.intent && !history, reading, ctx.owner.filter(|&a| a != me)) {
        (true, Some(r), Some(asker)) if asker.index() >= g.sim.bodies().len() => crate::intention::meant(r, me, asker, g, tr),
        _ => None,
    };
    let known_words = if whole {
        side_words_only(heard, reading) && heard.class_only.is_empty() && heard.unsupported.is_none()
    } else {
        heard.seq.messages.iter().filter(|part| part.reading.as_ref() == reading).all(|part| {
            part.clear() && !heard.class_only.iter().any(|&(from, to)| from < part.span.1 && part.span.0 < to)
        }) && heard.seq.messages.iter().any(|part| part.reading.as_ref() == reading)
    };
    let reading = meant.as_ref().or(reading);
    // "What should I do?" after a wrong told is about that wrong (reply/compose.rs).
    if let (Some(r), Some(asker)) = (reading, ctx.owner.filter(|&a| a != me)) {
        if let Some(plan) = crate::reply::compose::on_the_wrong_told(me, asker, heard, r, whole, g, now, bias, tr) {
            mark(tr.trace, "wrong-told"); return Some(Turn::one(plan, None, 2 + slowness(me, g)).with_basis(crate::basis::Basis::Told(asker)));
        }
    }
    let said = respond_one(me, heard, reading, whole, known_words, ctx, g, now, bias, tr);
    // The work line of a request is two parts: the deed, then what the job pays (answers/news.rs `job_pay`).
    if let (Some((have, None, latency)), Some(asker)) = (&said, ctx.owner.filter(|&a| a != me)) {
        let seen = mentioned_kinds(ctx, tr);
        let ask = answers::news::Ask { me, asker, now, reg: have.register, g, mentioned: &seen };
        if let Some(pay) = answers::news::job_pay(&ask, have) {
            return Some(Turn::of(vec![have.clone(), pay], 0, None, *latency));
        }
    }
    // "I am Tom.": "Nice to meet you, Tom." and then the resident's own name ("I am Bedre."), as the visitor does not know it yet.
    if let Some((name, Some(Deed::Named), latency)) = &said {
        let greet = Say::new(Act::Greet, Concept::Meet).agent(Np::Speaker).patient(Np::Addressee).register(name.register).plan();
        // The greeting is the main part (the one `plan()` gives): the deed goes with it, and the name follows.
        return Some(Turn::of(vec![greet, name.clone()], 0, Some(Deed::Named), *latency));
    }
    if let Some((have, None, latency)) = &said {
        if let Some(cost) = price_after_stock(me, reading, have, ctx, g, tr) {
            return Some(Turn::stock_and_price(have.clone(), cost, *latency));
        }
    }
    if said.is_some() || !tr.organic {
        return said.map(|(p, d, l)| {
            let mut turn = Turn::one(p, d, l);
            // Take the event with this sentence, before the next sentence is answered.
            turn.parts[0].event = tr.beside.and_then(|out| out.borrow_mut().as_mut()?.event.take());
            turn
        });
    }
    let asker = ctx.owner.filter(|&a| a != me)?;
    let threat = reading.is_some_and(|r| crate::slight::classify(&crate::speech::default_tongue().heard(r).0, asker, me) == Some(crate::slight::Kind::Threat));
    // A promise of the player's that no rule takes ("I will go to the mill.") is heard as a thing told, and so is a threat.
    let told = |r: &Reading| matches!(r.utt.act, Act::Assert | Act::Offer) || threat
        || (tr.intent && r.utt.act == Act::Promise && r.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker));
    let r = reading.filter(|r| told(r) && r.confidence >= 50)?;
    let clear = !whole || (heard.unknown.is_empty() && heard.unsupported.is_none() && heard.missing.is_empty() && !heard.ambiguous_ref);
    let unknown = r.utt.content.as_ref().is_some_and(|c| !super::wish_of_act(c) && [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown))
        // an entry of the world's files ("in the war") is no part left open, though the flat content has no word for it
        && crate::speech::default_tongue().heard(r).0.nodes.contains(&lingua::mcl::Node::En(lingua::mcl::Ent::Unknown));
    if asker.index() >= g.sim.bodies().len() && r.utt.act != Act::Promise && (!whole || (heard.unknown.is_empty() && heard.unsupported.is_none())) {
        let told = answers::statement::Told { me, asker, now, reg: register_for(me, asker, g), g, tr, heard, whole, bias };
        let mut msg = crate::speech::default_tongue().heard(r).0;
        if tr.appraise {
            msg = crate::wrongdoing::normalise(&msg, asker, me, g);
        }
        if let Some(said) = answers::statement::heeds::react(&told, &msg) {
            mark(tr.trace, "statement/heeded");
            match (tr.beside, said.words.clone()) {
                (Some(out), Some(words)) => *out.borrow_mut() = Some(answers::families::Beside { words: Some(words), basis: said.basis, ..Default::default() }),
                _ => resting_on(tr, said.basis),
            }
            return Some(Turn::of(said.plans, 0, None, 2 + slowness(me, g)).with_basis(said.basis));
        }
    }
    if !clear || unknown {
        crate::trace::gates(tr.trace, &[(!clear, "statement-unclear"), (unknown, "statement-unknown-part")]); return None;
    }
    let low_listening = tr.listening.is_some_and(|l| l < 30);
    let reg = if low_listening { Register::Curt } else { cooler(register_for(me, asker, g), tr.suspicion) };
    // "I killed the boar.": thanked, and paid by the terms, to one who took the request up (answers/takeup.rs).
    // Only a told past: "I will kill the boar." is an offer to do it, "Did I kill the boar?" a question.
    let told_past = || matches!(crate::speech::default_tongue().heard(r).0.nodes.first(), Some(lingua::mcl::Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))));
    if tr.intent && r.utt.act == Act::Assert && asker.index() >= g.sim.bodies().len() && told_past() {
        if let Some(c) = r.utt.content.as_ref() {
            let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
            // Not a backer of an open request: the request settled and paid, or a listener who backs none (RAPORT A1b, A1c).
            let report = answers::takeup::reported(&ask, c, tr.norms).or_else(|| answers::takeup_done::reported_elsewhere(&ask, c, tr.suspicion < 50));
            match report {
                Some(answers::takeup::Report::Said(plans)) => {
                    mark(tr.trace, "takeup-report");
                    let main = plans.len() - 1;
                    resting_on(tr, crate::basis::Basis::World("requests"));
                    return Some(Turn::of(plans, main, None, 2 + slowness(me, g)));
                }
                Some(answers::takeup::Report::Doubt) => {
                    if let Some(p) = crate::listening::doubt_reply(me, asker, r, 100, tr.wide_memory, g, now, reg) {
                        resting_on(tr, crate::basis::Basis::Inferred("doubt")); mark(tr.trace, "takeup-doubt");
                        return Some(Turn::one(p, None, 2 + slowness(me, g)));
                    }
                }
                None => {}
            }
        }
    }
    if r.utt.act == Act::Assert && tr.listening.is_some_and(|l| l >= 60) {
        if let Some(doubt_plan) = crate::listening::doubt_reply(me, asker, r, tr.listening.unwrap_or(100), tr.wide_memory, g, now, reg) {
            resting_on(tr, crate::basis::Basis::Inferred("doubt")); mark(tr.trace, "doubt");
            return Some(Turn::one(doubt_plan, None, 2 + slowness(me, g)));
        }
    }
    // A reaction is for the player only: residents do not acknowledge one another's statements.
    if asker.index() < g.sim.bodies().len() {
        return None;
    }
    let told_now = answers::statement::Told { me, asker, now, reg, g, tr, heard, whole, bias };
    if let Some(said) = answers::statement::told(&told_now, r, ctx) {
        mark(tr.trace, "statement/told");
        if let Some(out) = tr.beside {
            *out.borrow_mut() = Some(answers::families::Beside { words: said.words.clone(), basis: said.basis, ..Default::default() });
        } else {
            resting_on(tr, said.basis);
        }
        return Some(Turn::of(said.plans, 0, None, 2 + slowness(me, g)).with_basis(said.basis));
    }
    // What is told is weighed for how likely it is (`plausible.rs`); under a fifth it is doubted aloud and not taken in.
    if (tr.canon || tr.norms) && r.utt.act == Act::Assert {
        let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
        let h = crate::hear::Hearing { listener: me, speaker: asker, trust: 0, now, known: &known, places: &g.sim.world().places, likely: None };
        if let Ok(heard_line) = crate::hear::normalise_with(r, &h, tr.wide_memory, 100) {
            let (percent, rule) = crate::plausible::plausible_with(&heard_line.held.claim, me, asker, g, tr.worldgraph);
            if percent < crate::plausible::DOUBTED_BELOW {
                let latency = 2 + slowness(me, g);
                let contrary = g.soc.minds.contradicting_held(me, &heard_line.held.claim)
                    .filter(|held| rule == crate::plausible::CONTRADICTS_OWN && held.evidence >= world::Evidence::Witnessed);
                let (doubt, words) = match contrary {
                    Some(held) => (crate::listening::plan_for_contrary_held(held, me, asker, g, reg), None),
                    None => (lingua::response::Response::Doubtful.plan(reg), Some(lingua::response::Response::Doubtful)),
                };
                if let Some(out) = tr.beside {
                    *out.borrow_mut() = Some(answers::families::Beside { words, basis: crate::basis::Basis::Inferred(rule), ..Default::default() });
                }
                mark(tr.trace, "doubt-implausible"); return Some(Turn::one(doubt, None, latency));
            }
        }
    }
    if tr.wide_memory {
        let (msg, _) = crate::speech::default_tongue().heard(r);
        let asks_tool = msg.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Tool"));
        if asks_tool {
            if let Some(p) = answers::combine::reply(me, asker, r, ctx, g, now, direct(reg)) {
                resting_on(tr, crate::basis::Basis::Inferred("combined")); mark(tr.trace, "combined");
                return Some(Turn::one(p, None, 3 + slowness(me, g)));
            }
        }
    }
    let w = (i16::from(willing_toward(me, asker, g)) + i16::from(bias) - tr.suspicion.clamp(0, 100) as i16 / 2).clamp(0, 100) as u8;
    let keeper = workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    // Never silence for an understood statement: one unwilling, with a grudge or heated answers curtly. One barely
    // listening still takes in a fact the visitor tells of themself (decision 307), in the curt register.
    let reg = if low_listening { Register::Curt } else { reg };
    if (w < 25 && !keeper) || grudge || heated {
        let work = tr.intent && r.utt.content.as_ref().is_some_and(seeks_work);
        let said = if work { work_step(me, asker, g, tr, Register::Curt) } else { None };
        mark(tr.trace, "cold-ack"); crate::trace::gate(tr.trace, "unwilling");
        return Some(Turn::one(said.unwrap_or_else(|| acknowledgement(r.utt.content.as_ref(), Register::Curt)), None, 2 + slowness(me, g)));
    }
    // The older answers come first (decision 307): the reaction to a fact of the visitor's own (`answers/visitor.rs`)
    // replaces only the bare acknowledgement that the older path would otherwise give ("I see.").
    let older = react(me, asker, r.utt.content.as_ref(), ctx, g, reg, 2 + slowness(me, g), tr);
    let bare = older.parts.len() == 1 && older.parts[0].said.plan.utt.act == Act::Exclaim;
    // A negated statement is not a fact of the visitor's own: it gets the older answer.
    let negated = r.utt.content.as_ref().is_some_and(|c| c.neg);
    if tr.organic && r.utt.act == Act::Assert && bare && !negated {
        // Every clause of a joined line about oneself gives its facts ("I am Tomas, a carpenter from Varn.").
        let told: Vec<crate::player_facts::Said> = if heard.sentences.len() > 1 {
            heard.sentences.iter().flat_map(|s| crate::player_facts::read(s, given_name_of(s))).collect()
        } else {
            crate::player_facts::read(r, given_name_of(r))
        };
        // A state or an arrival the speaker tells leads to an offer only with the switch `infer` on (`infer.rs`).
        let told: Vec<crate::player_facts::Said> = if tr.infer { told } else { told.into_iter().filter(|s| !matches!(s.kind, crate::player_facts::Kind::State | crate::player_facts::Kind::Arrival)).collect() };
        let ask = answers::own::Ask { me, asker, now, reg, g };
        if let Some(plan) = answers::visitor::react(&ask, &told, tr.facts) {
            told_ground(tr, &plan, asker); mark(tr.trace, "visitor-fact");
            return Some(Turn::one(plan, None, 2 + slowness(me, g)));
        }
    }
    // What is told and nothing above took: what the resident holds decides the reaction (`answers/statement.rs`).
    // Only the plain acknowledgement gives way: a line that says a feeling (sorrow, gladness) stays.
    let plain = older.parts.first().and_then(|part| part.said.plan.utt.content.as_ref()).is_some_and(|c| c.pred == Concept::See);
    if tr.organic && r.utt.act == Act::Assert && bare && plain {
        let told = answers::statement::Told { me, asker, now, reg, g, tr, heard, whole, bias };
        if let Some(said) = answers::statement::react(&told, r, ctx) {
            mark(tr.trace, "statement/react");
            match (tr.beside, said.words.clone()) {
                (Some(out), Some(words)) => *out.borrow_mut() = Some(answers::families::Beside { words: Some(words), basis: said.basis, ..Default::default() }),
                _ => resting_on(tr, said.basis),
            }
            return Some(Turn::of(said.plans, 0, None, 2 + slowness(me, g)).with_basis(said.basis));
        }
    }
    mark(tr.trace, "react"); Some(older)
}

/// Whether the answer stands alone for its wording: nothing beside it but that the ware denied is one the speaker makes,
/// so that a price or a sale asked of it is still answered in its own words ("I can't quote a price. I have no wheat.").
fn alone(turn: &Turn) -> bool {
    turn.parts.iter().enumerate().all(|(i, part)| i == turn.main || part.said.plan.utt.act == Act::Assert
        && part.said.plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Make && c.agent == Arg::Speaker && !c.neg))
}
