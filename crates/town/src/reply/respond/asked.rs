//! Questions about places, people, the time, the one asked and the news.

use super::*;

pub(super) fn asked_group(a: &mut Arm) -> Option<Out> {
    let Arm { tr, c, utt, .. } = *a;
    if tr.organic {
        if let Some(done) = office_asked(a) {
            return Some(done);
        }
    }
    // Where one comes from and what one does, asked by one who told it: what they told last answers, before the
    // records of every telling (`facts.rs`).
    if tr.organic {
        if let Some(done) = facts::own_told_asked(a).or_else(|| facts::itself(a)) {
            return Some(done);
        }
    }
    if tr.organic {
        if let Some(done) = town_asked(a) {
            return Some(done);
        }
    }
    // "Where is the boar?", "Where did the boar attack?": where the newest deed held of it was done.
    if tr.organic && utt.act == Act::AskWh(Wh::Where) && c.is_some_and(|c| matches!(c.pred, Concept::Be | Concept::Attack) && !c.neg && matches!(c.agent, Arg::Thing { concept: Concept::Boar, .. })) {
        let ask = answers::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: direct(a.reg), g: a.g, mentioned: &[] };
        if let Some((said, key)) = answers::news::whereabouts(&ask) {
            resting_on(tr, crate::basis::Basis::Held(key));
            return Some(Some((said, None, 3 + a.slow)));
        }
    }
    match utt.act {
        // Organic: where a place or a person is, where to sleep or eat, what this place is called: from what the
        // listener knows (answers/place.rs); the other families of questions get their own arms beside it.
        Act::AskWh(Wh::Where | Wh::What) | Act::AskIf if tr.organic && answers::place::asks(utt.act, c) => Some(where_asked(a)),
        // Organic: who someone is, whether they are known, what is thought of them (answers/people.rs).
        Act::AskWh(Wh::Who | Wh::What) | Act::AskIf | Act::Request if tr.organic && answers::people::asks(utt.act, c) => Some(who_asked(a)),
        // Organic: the time, the day, whether it is late, the season and the weather, from what the world models (answers/time.rs).
        Act::AskWh(Wh::What | Wh::When) | Act::AskIf if tr.organic && answers::time::asks(utt.act, c, tr.intent) => Some(time_asked(a)),
        // Organic: a statement about the weather ("It is cold today.") is met from the same day's table (answers/time.rs).
        Act::Assert if tr.organic && answers::time::tells(utt.act, c) => Some(time_asked(a)),
        // Organic: the one asked, about themselves: trade, home, workplace, kin (answers/own.rs).
        Act::AskWh(Wh::What | Wh::Where | Wh::HowMuch | Wh::HowMany | Wh::Why) | Act::AskIf if tr.organic && answers::own::asks(utt.act, c) => Some(own_asked(a)),
        // Organic: what happened, who needs help, what there is to do: from what the listener holds (answers/news.rs).
        Act::AskWh(Wh::What | Wh::Who) | Act::AskIf if tr.organic && answers::news::asks(utt.act, c) => Some(news_asked(a)),
        _ => None,
    }
}

/// "What do you think of the mayor?", "Do you like the mayor?", "Do you know the mayor?": the office is the one who holds it.
fn office_asked(a: &mut Arm) -> Option<Out> {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let c = c?;
    let told = utt.act == Act::Request && c.pred == Concept::Tell;
    if !(told || utt.act == Act::AskIf && matches!(c.pred, Concept::Like | Concept::Know)) || c.agent != Arg::Addressee
        || ![&c.thing, &c.patient].into_iter().any(|x| matches!(x, Arg::Thing { concept: Concept::Mayor, .. }))
    {
        return None;
    }
    let q = answers::query::Query { me, asker, now, g, tr };
    let holder = answers::townmodel::leader(&q).filter(|&w| w != me && w != asker)?;
    let name = g.sim.world().people.get(holder.index())?.name.clone();
    let mut named = c.clone();
    if told {
        named.thing = Arg::Name(name);
    } else {
        named.patient = Arg::Name(name);
        named.thing = Arg::None;
    }
    let ask = answers::people::Ask { me, asker, now, reg, g };
    let mut said = answers::people::reply_with(&ask, utt.act, &named, tr.ladder.then_some(tr.again))?;
    if !answers::nonanswer::is_not_told(&said) {
        said.register = direct(reg);
    }
    resting_on(tr, crate::basis::Basis::Inferred("people"));
    Some(Some((said, None, 3 + slow)))
}

/// The town as any resident knows it (answers/townmodel.rs): its places, trades, leader and people.
fn town_asked(a: &mut Arm) -> Option<Out> {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let q = answers::query::Query { me, asker, now, g, tr };
    let told = answers::place::town_reply(&q, direct(reg), utt.act, c, a.message.as_ref())?;
    // Nothing to tell: the older arms, and the ladder after them, answer.
    let basis = told.basis?;
    resting_on(tr, basis);
    if let (Some(out), false) = (tr.beside, told.more.is_empty()) {
        out.borrow_mut().get_or_insert_with(Default::default).more = told.more.into_iter().map(|plan| (plan, basis)).collect();
    }
    Some(Some((told.plan, None, 3 + slow)))
}

pub(super) fn where_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let ask = answers::place::Ask { me, asker, now, reg, g };
    if tr.wide_memory && answers::place::reply(&ask, utt.act, c?).is_none_or(|p| p.certainty == Certainty::DontKnow) {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 3 + slow));
        }
    }
    let mut said = answers::place::reply_with(&ask, utt.act, c?, tr.ladder)?;
    said.register = direct(reg);
    resting_on(tr, if said.certainty == Certainty::DontKnow { crate::basis::Basis::Formula } else { crate::basis::Basis::Inferred("place") });
    Some((said, None, 3 + slow))
}

pub(super) fn who_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let ask = answers::people::Ask { me, asker, now, reg, g };
    if tr.wide_memory && answers::people::reply(&ask, utt.act, c?).is_none_or(|p| p.certainty == Certainty::DontKnow) {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 3 + slow));
        }
    }
    let mut said = answers::people::reply_with(&ask, utt.act, c?, tr.ladder.then_some(tr.again))?;
    // What is kept back is worded politely whatever the manner.
    let declined = answers::nonanswer::is_not_told(&said);
    if !declined {
        said.register = direct(reg);
    }
    // What the old arm says of people rests on what the one asked holds of them: told, else not known at all.
    let nothing_held = c.is_some_and(|k| answers::people::gossip_empty(&ask, utt.act, k));
    if said.utt.act == Act::Refuse {
        decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
    }
    resting_on(tr, if declined {
        crate::basis::Basis::Inferred("telling")
    } else if nothing_held {
        crate::basis::Basis::Inferred("nothing-held")
    } else if said.certainty == Certainty::DontKnow || said.utt.act == Act::Refuse {
        crate::basis::Basis::Formula
    } else {
        crate::basis::Basis::Inferred("people")
    });
    if let (Some(k), Some(out)) = (c, tr.beside) {
        if let Some(more) = answers::people::also_held(&ask, utt.act, k).filter(|_| said.utt.act == Act::Assert) {
            out.borrow_mut().get_or_insert_with(Default::default).more.push((more, crate::basis::Basis::Inferred("people")));
        }
    }
    Some((said, None, 3 + slow))
}

pub(super) fn time_asked(a: &mut Arm) -> Out {
    let Arm { g, now, reg, slow, tr, c, utt, .. } = *a;
    let ask = answers::time::Ask { now, reg, calendar: tr.intent };
    let mut said = answers::time::reply_in(g.sim.world().params.seed, &ask, utt.act, c?)?;
    said.register = direct(reg);
    resting_on(tr, if said.certainty == Certainty::DontKnow { crate::basis::Basis::Inferred("nothing-held") } else { crate::basis::Basis::World("calendar") });
    // A "no" about the weather is followed by the weather as it is.
    if let (Some(out), Some(more)) = (tr.beside, answers::time::sky_more(g.sim.world().params.seed, &ask, utt.act, c?)) {
        out.borrow_mut().get_or_insert_with(Default::default).more = vec![(more, crate::basis::Basis::World("calendar"))];
    }
    Some((said, None, 3 + slow))
}

pub(super) fn own_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let ask = answers::own::Ask { me, asker, now, reg, g };
    let mut said = answers::own::reply(&ask, utt.act, c?)?;
    said.register = direct(reg);
    resting_on(tr, if said.certainty == Certainty::DontKnow { crate::basis::Basis::Inferred("nothing-held") } else { crate::basis::Basis::SelfModel });
    if answers::own::refused(&said) {
        decided_because(tr, answers::own::refusal_reason(me, asker, g, true));
    }
    // With `peel`: the routine of the day is told in two sentences ("What do you usually do?"); the second goes beside.
    if let (true, Some(out)) = (tr.peel, tr.beside) {
        let more: Vec<_> = answers::own::routine_more(&ask, utt.act, c?).into_iter().map(|mut p| {
            p.register = direct(reg);
            (p, crate::basis::Basis::SelfModel)
        }).collect();
        if !more.is_empty() {
            out.borrow_mut().get_or_insert_with(Default::default).more = more;
        }
    }
    Some((said, None, 3 + slow))
}

pub(super) fn news_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, player, .. } = *a;
    let ctx = &mut *a.ctx;
    let content = c?;
    // "Is there work on the farm?": a job that is not of that place is told beside the answer, and is not the answer.
    let elsewhere = |said: &SpeechPlan| player && answers::news::want(utt.act, content) == Some(answers::news::Want::Work)
        && a.message.as_ref().is_some_and(|m| !crate::reply::covering::of_the_place(m, &crate::speech::default_tongue().said(said).0));
    let beside = |said: SpeechPlan, basis: crate::basis::Basis| {
        let ask = answers::news::Ask { me, asker, now, reg: direct(reg), g, mentioned: &[] };
        let pay = answers::news::job_pay(&ask, &said).map(|pay| (pay, basis));
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).more = std::iter::once((said, basis)).chain(pay).collect();
        }
        resting_on(tr, crate::basis::Basis::Formula); mark(tr.trace, "work-elsewhere");
        Some((lingua::response::Response::NoJobs.plan(direct(reg)), None, 3 + slow))
    };
    if player && matches!(answers::news::want(utt.act, content), Some(answers::news::Want::Help | answers::news::Want::Work)) {
        if let Some(said) = posted_hands(me, asker, g, tr, reg) {
            if elsewhere(&said) {
                return beside(said, crate::basis::Basis::World("board"));
            }
            resting_on(tr, crate::basis::Basis::World("board"));
            return Some((said, None, 3 + slow));
        }
        if let Some(who) = needs_a_hand(me, asker, g, tr) {
            let said = Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan();
            resting_on(tr, crate::basis::Basis::World("needs"));
            return Some((said, None, 3 + slow));
        }
    }
    let seen = mentioned_kinds(ctx, tr);
    let ask = answers::news::Ask { me, asker, now, reg, g, mentioned: &seen };
    // With `memory` the news is told by weight and not twice in one talk (answers/news/weight.rs).
    let weighed = tr.memory.is_some();
    let persons = answers::news::spoken_of(ctx, me, asker);
    let weights = weighed.then_some(persons.as_slice());
    let (mut said, event) = if weighed && answers::news::want(utt.act, content) == Some(answers::news::Want::News) {
        match answers::news::next_event(&ask, false, tr.delivered_news, None, weights) {
            Some((plan, stamp)) => (plan, Some(stamp)),
            None => (answers::news::nothing_much(ask.reg), None),
        }
    } else {
        (answers::news::reply(&ask, utt.act, content)?, None)
    };
    if let (Some(stamp), Some(out)) = (&event, tr.beside) {
        out.borrow_mut().get_or_insert_with(Default::default).event = Some(stamp.clone());
    }
    // Work asked of one who knows of none is said so, not left a bare "I don't know.".
    if said.certainty == Certainty::DontKnow && answers::news::want(utt.act, content) == Some(answers::news::Want::Work) {
        said = lingua::response::Response::NoJobs.plan(reg);
    }
    if tr.ladder && said.certainty == Certainty::DontKnow && content.pred == Concept::Need {
        // "Who needs help?": the one asked counts itself when it is short of something.
        said = answers::news::own_need(&ask).unwrap_or_else(|| answers::fallback::nobody_needs(reg));
    }
    said.register = direct(reg);
    if said.certainty != Certainty::DontKnow && said.utt.act == Act::Assert && elsewhere(&said) {
        return beside(said, crate::basis::Basis::Inferred("news"));
    }
    resting_on(tr, if said.certainty == Certainty::DontKnow { crate::basis::Basis::Formula } else { crate::basis::Basis::Inferred("news") });
    // With `memory`: a word of what the teller thinks of those in a wrong it has told, in place of a second piece.
    if let (true, true, Some(out)) = (weighed && player, answers::news::want(utt.act, content) == Some(answers::news::Want::News), tr.beside) {
        if let Some(mut own) = answers::news::stance(&ask, &said) {
            own.register = direct(reg);
            out.borrow_mut().get_or_insert_with(Default::default).more.push((own, crate::basis::Basis::Inferred("people")));
            return Some((said, None, 3 + slow));
        }
    }
    // One who adds to what is asked tells a second piece of news.
    if player && said.utt.act == Act::Assert && said.certainty != Certainty::DontKnow
        && answers::news::want(utt.act, content) == Some(answers::news::Want::News)
        && tr.listening.is_none_or(|l| l >= 60)
        && kernel::draw_below(g.sim.world().params.seed, kernel::stream::TALK, u64::from(me.0), answers::news::report_id(&said), 0, 100)
            < u32::from(crate::idiolect::bearing_toward(me, asker, g).adds)
    {
        let next = if weighed {
            answers::news::next_event(&ask, false, tr.delivered_news, event.as_ref(), weights).map(|(plan, stamp)| (plan, Some(stamp)))
        } else {
            let told_ids: Vec<u64> = tr.reports.iter().copied().chain([answers::news::report_id(&said)]).collect();
            answers::news::another(&ask, lingua::asked::Notice::More, &told_ids).map(|plan| (plan, None))
        };
        if let (Some((mut next, stamp)), Some(out)) = (next, tr.beside) {
            next.register = direct(reg);
            let mut slot = out.borrow_mut();
            let extra = slot.get_or_insert_with(Default::default);
            extra.extra_event = stamp.map(|stamp| (extra.more.len(), stamp));
            extra.more.push((next, crate::basis::Basis::Inferred("news")));
        }
    }
    Some((said, None, 3 + slow))
}
