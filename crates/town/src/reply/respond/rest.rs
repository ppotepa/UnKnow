//! The arms of last resort: held beliefs, open questions, brought goods, told prices, names and the plain clarification.

use super::*;

pub(super) fn rest_group(a: &mut Arm) -> Option<Out> {
    let Arm { tr, w, c, utt, message, reg, slow, .. } = *a;
    // "Tell me about wolves.": told of a kind from the files of the world, before it is taken for a request.
    if a.message.as_ref().is_some_and(|m| matches!(m.act, lingua::mcl::Act::Order | lingua::mcl::Act::Request)) {
        if let Some(done) = kinds_answer(a) {
            return Some(Some(done));
        }
    }
    let stance = c.and_then(|c| answers::requests::stance(utt.act, c));
    match utt.act {
        // A request taken back ("Never mind.") is closed with a word, never met with silence.
        _ if tr.organic && message.as_ref().is_some_and(|m| m.act == lingua::mcl::Act::Cancel) => {
            if let Some(out) = tr.beside {
                out.borrow_mut().get_or_insert_with(Default::default).words = Some(lingua::response::Response::Agreed);
            }
            Some(Some((cancelled(reg), None, 2 + slow)))
        }
        // Organic: what another asked, told to the listener, asks nothing of them: no deed, no refusal (typed stance).
        _ if tr.organic && stance == Some(answers::requests::Stance::Report) => Some(told_nothing(a)),
        // Organic: "Are you able to bring me bread?" asks whether, and is answered from what is held; it settles nothing.
        Act::AskIf if tr.organic && stance == Some(answers::requests::Stance::Ability) => Some(ability_asked(a)),
        // Organic: a request to bring with no one said to bring it to is asked about, never done or refused on a guess.
        Act::Request if tr.organic && stance == Some(answers::requests::Stance::Open) => Some(beneficiary_asked(a)),
        // Organic: a yes-or-no question about what the listener was told is answered from their memory (lingua.md
        // 13.7, section 4); nothing held that covers it is "I don't know", as before.
        Act::AskIf if tr.organic => Some(yes_no_held(a)),
        Act::AskWh(_) | Act::AskIf => Some(open_question(a)),
        // Organic: a request to bring a thing is answered with an offer, a gift or the reason it cannot be met.
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Bring && c.patient == Arg::Speaker) => Some(bring_asked(a)),
        // Organic: a price said to one who is short of the thing is taken or called too much; what another says it holds
        // is taken in, and a buyer asks its price. An understood statement is never answered with "Pardon?".
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Cost && c.coins.is_some()) => Some(price_told(a)),
        // Only a good the town trades is asked its price; "I have a brother." and "I have time." are told, not offered (`answers/telling.rs`).
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg && told_good(c)) => Some(holds_told(a)),
        // "Can I have bread?": a request to have a thing is the buyer's question of the price (as "Give me bread.").
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { .. })) => Some(have_requested(a)),
        // A request that parsed but nothing grounds is refused with the reason the hour or the body gives; with none, the
        // resident says they did not understand it (F5c step 3): nothing is refused for no reason.
        Act::Request if tr.organic && w >= 25 => Some(request_not_grounded(a)),
        Act::Request if w >= 25 => Some(request_refused(a)),
        // "I see.", "Great.": a word on what was told is closed with one, never asked about.
        Act::Exclaim if tr.organic && c.is_some_and(|c| c.pred == Concept::See && c.agent == Arg::Speaker) => {
            // the words are kept beside the plan: a bare acceptance is worded as any agreement is
            if let Some(out) = tr.beside {
                out.borrow_mut().get_or_insert_with(Default::default).words = Some(lingua::response::Response::Agreed);
            }
            Some(Some((cancelled(Register::Plain), None, 2 + slow)))
        }
        Act::Assert if c.is_some_and(|c| c.pred == Concept::Name && matches!(c.owner, Arg::Speaker | Arg::None)) => Some(name_told(a)),
        Act::Assert | Act::Exclaim | Act::Warn if tr.organic => Some(told_nothing(a)),
        // Packet O7: a promise of the speaker that nothing above takes ("I will go to the mill.") is heard as any told thing.
        Act::Promise if tr.organic && tr.intent && c.is_some_and(|c| c.agent == Arg::Speaker) => Some(promise_told(a)),
        Act::Assert | Act::Exclaim | Act::Warn | Act::Offer | Act::Request | Act::Propose | Act::Promise | Act::Clarify | Act::Refuse => Some(not_understood(a)),
        _ => None,
    }
}

pub(super) fn yes_no_held(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, player, reading, message, .. } = *a;
    let ctx = &mut *a.ctx;
    let rel = g.soc.minds.relation(me, asker);
    let dont_know = |reg| answers::nonanswer::not_known(None, reg);
    let no_answer = |old: SpeechPlan| ladder_or(me, asker, now, reg, g, tr, utt, c, old);
    let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
    let h = crate::hear::Hearing { listener: me, speaker: asker, trust: rel.trust, now, known: &known, places: &g.sim.world().places, likely: None };
    if let Some((content, certainty)) = reading.and_then(|r| crate::hear::recall_plan(r, &h, &g.soc.minds)) {
        resting_on(tr, crate::basis::Basis::Inferred("held"));
        return Some((plan(Act::Assert, Some(content), certainty, reg), None, 3 + slow));
    }
    if tr.wide_memory {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 3 + slow));
        }
    }
    if let Some(p) = last_resort(me, asker, now, reg, g, tr, message.as_ref(), player && tr.intent) {
        resting_on(tr, crate::basis::Basis::Formula);
        return Some((p, None, 3 + slow));
    }
    if let Some(done) = facts::deed_not_held(a) {
        return done;
    }
    if let Some(done) = kinds_answer(a) {
        return Some(done);
    }
    // "What are the sheep kept for, wool or meat?": things offered as the answer to an open question, or beside words that were not
    // read, belong to that question and ask for no taste; only of two things to eat or drink is it clear by themselves
    let belongs = |m: &Message| answers::query::wants_either(m) && (a.beside_open || a.beside_unread && !answers::query::eaten_or_drunk(m));
    if player && message.as_ref().is_some_and(belongs) {
        return None;
    }
    Some((no_answer(dont_know(reg)), None, 3 + slow))
}

/// With `worldgraph`: a question about a kind of thing (what it is, what it does, what it is like) from the files of the world
/// (`answers/kinds.rs`), where nothing that names a person, a place or a thing of the town has answered.
fn kinds_answer(a: &Arm) -> Out {
    let Arm { asker, g, reg, slow, tr, message, .. } = *a;
    if !(tr.worldgraph && tr.organic && asker.index() >= g.sim.bodies().len()) {
        return None;
    }
    let (first, more, basis) = answers::kinds::read_reply(message.as_ref()?, direct(reg))?;
    resting_on(tr, basis);
    // then what the town holds of that kind, when it is a trade or a kind of place
    let q = answers::query::Query { me: a.me, asker, now: a.now, g, tr };
    let held = answers::kinds::kind_told(message.as_ref()?).and_then(|k| answers::place::holdings(&q, k, direct(reg)));
    // the reply stays within three sentences: what the town holds takes the place of the last told
    let room = if held.is_some() { 1 } else { more.len() };
    let more: Vec<_> = more.into_iter().take(room).chain(held).collect();
    if let (Some(out), false) = (tr.beside, more.is_empty()) {
        out.borrow_mut().get_or_insert_with(Default::default).more = more.into_iter().map(|plan| (plan, basis)).collect();
    }
    Some((first, None, 3 + slow))
}

pub(super) fn open_question(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, player, reading, message, .. } = *a;
    let no_answer = |old: SpeechPlan| ladder_or(me, asker, now, reg, g, tr, utt, c, old);
    let ctx = &mut *a.ctx;
    let dont_know = |reg| answers::nonanswer::not_known(None, reg);
    if tr.wide_memory {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 3 + slow));
        }
    }
    if let Some(p) = last_resort(me, asker, now, reg, g, tr, message.as_ref(), player && tr.intent) {
        resting_on(tr, crate::basis::Basis::Formula);
        return Some((p, None, 3 + slow));
    }
    if let Some(done) = facts::deed_not_held(a) {
        return done;
    }
    // With `worldgraph`: who does a work, what it needs, where a thing comes from, from the frames of the graph
    // (`answers/frames_q.rs`), after the families and the query, before the ladder.
    if tr.worldgraph && tr.organic && asker.index() >= g.sim.bodies().len() {
        if let Some((p, basis)) = message.as_ref().and_then(|m| answers::frames_q::read_reply(m, me, g, direct(reg))) {
            resting_on(tr, basis);
            return Some((p, None, 3 + slow));
        }
    }
    // "What is near the well?": the nearest other place the resident knows.
    let at = answers::place::Ask { me, asker, now, reg: direct(reg), g };
    if let Some(p) = message.as_ref().filter(|_| player).and_then(|m| answers::place::beside(&at, m)) {
        resting_on(tr, crate::basis::Basis::World("places"));
        return Some((p, None, 3 + slow));
    }
    if let Some(done) = kinds_answer(a) {
        return Some(done);
    }
    Some((no_answer(dont_know(reg)), None, 3 + slow))
}

pub(super) fn bring_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("stock"));
    bring(me, asker, c?, ctx, g, reg, slow, tr)
}

/// "Are you able to bring me bread?": whether the listener holds it, said as an ability; never a deed.
pub(super) fn ability_asked(a: &mut Arm) -> Out {
    let Arm { me, g, reg, slow, tr, c, .. } = *a;
    let c = c?;
    resting_on(tr, crate::basis::Basis::World("stock"));
    let Arg::Thing { concept, .. } = c.thing else { return Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow)) };
    let held = kind_for(concept, me, g, tr.organic).is_some_and(|kind| !own_things(g, me, kind).is_empty());
    if !held {
        return Some((no_have(concept, reg), None, 3 + slow));
    }
    let can = Say::new(Act::Assert, c.pred).agent(Np::Speaker).thing(Np::Bare(concept))
        .verb_group(None, None, lingua::mcl::Modality::Can).register(direct(reg)).plan();
    Some((can, None, 3 + slow))
}

/// "Could you bring bread?" with no one it is for: the listener asks, and nothing is done or refused before that is said.
pub(super) fn beneficiary_asked(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow))
}

pub(super) fn price_told(a: &mut Arm) -> Out {
    let Arm { me, g, now, reg, slow, tr, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("prices"));
    weigh_price(me, c?, g, now, reg, slow)
}

/// Whether what a clause says is held is a good the town trades: the test the selling arms use for a kind of goods.
fn told_good(c: &Content) -> bool {
    matches!(c.thing, Arg::Thing { concept, .. } if crate::reply::kind_of(concept).is_some())
}

pub(super) fn holds_told(a: &mut Arm) -> Out {
    let Arm { me, g, now, reg, slow, c, .. } = *a;
    ask_price(me, c?, g, now, reg, slow)
}

pub(super) fn have_requested(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    price(me, asker, c?, ctx, g, reg, slow, tr.quote())
}

pub(super) fn request_not_grounded(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, w, c, .. } = *a;
    let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
    match c.and_then(|c| answers::requests::generic_refusal(&ask, c)) {
        Some(p) => { resting_on(tr, crate::basis::Basis::World("hours")); Some((p, None, 3 + slow)) }
        // A request to part with goods is refused as before; any other that nothing grounds is not understood.
        None if c.is_some_and(|c| matches!(c.pred, Concept::Sell | Concept::Lend | Concept::Give)) => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)),
        // "Be quiet.", "Keep the change.", "Enjoy your meal.": how the resident is to be, or what is left to them, is heard
        // and needs no doing.
        None if c.is_some_and(|c| c.agent == Arg::Addressee && matches!(c.pred, Concept::Be | Concept::Have | Concept::Like)) => Some((cancelled(reg), None, 2 + slow)),
        // "Can I ...?": read whole; the town holds no rule of what a visitor may do
        None if c.is_some_and(|c| c.agent == Arg::Speaker) => Some((answers::nonanswer::not_known(None, reg), None, 3 + slow)),
        None => Some((answers::nonanswer::not_followed(None, reg), None, 3 + slow)),
    }
}

pub(super) fn request_refused(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
}

pub(super) fn name_told(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let rel = g.soc.minds.relation(me, asker);
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    // Packet O4b: told a name for the first time, the resident gives its own and the bond grows once (`Deed::Named`).
    // A name told is an introduction and is greeted, not recited: a new name as at a first meeting ("Nice to meet you,
    // Anna."), so that the older one is not said again (decision 307), and a name told again with a greeting by name.
    let given = c.filter(|c| c.owner == Arg::Speaker).and_then(|c| match &c.thing { Arg::Name(n) => Some(n.trim()), _ => None });
    // The tree below is for the visitor only, in every organic profile (no `intent` needed).
    let visitor = tr.organic && asker.index() >= g.sim.bodies().len();
    // The name held before: `tr.facts` already has the line's own fact, so another name is the one that differs.
    let other = given.and_then(|n| tr.prev_name.filter(|old| *old != n));
    // Only to one hardly met the resident gives its own name; a name told again after that moves nothing.
    let introduced = rel.familiarity >= 10;
    // A joined line that was not taken in leaves an older name held, and a greeting would use that one: the name is
    // said instead, so that nobody is greeted by another's.
    let stale = given.filter(|n| held(tr.facts, crate::player_facts::Kind::Name).is_some_and(|f| f.said.text != *n));
    match (g.sim.world().people.get(me.index()), given) {
        (Some(who), Some(_)) if visitor => {
            if let Some(name) = stale {
                let said = Say::new(Act::Assert, Concept::Name).owner(Np::Addressee).thing(Np::Name(name.to_string())).register(direct(reg));
                Some((answers::Said::said(said), None, 2 + slow))
            } else if other.is_some() {
                let met = Say::new(Act::Greet, Concept::Meet).agent(Np::Speaker).patient(Np::Addressee).register(direct(reg));
                Some((answers::Said::said(met), None, 2 + slow))
            } else if introduced {
                Some((sure(Act::Greet, None), None, 2 + slow))
            } else {
                // "I am Bedre.": the resident's own name, given once (the greeting before it is in `respond_one`'s caller).
                let said = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
                Some((answers::Said::said(said), Some(Deed::Named), 2 + slow))
            }
        }
        _ => Some((sure(Act::Greet, None), None, 2 + slow)),
    }
}

pub(super) fn told_nothing(_: &mut Arm) -> Out {
    None
}

pub(super) fn promise_told(_: &mut Arm) -> Out {
    None
}

pub(super) fn not_understood(a: &mut Arm) -> Out {
    let Arm { reg, slow, w, .. } = *a;
    if w < 25 {
        None
    } else {
        Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::speech_plan::LanguageContext;

    fn told(text: &str) -> Content {
        let a = crate::test_tongue::tongue().analyze(text, &LanguageContext::everything());
        a.readings.into_iter().next().and_then(|r| r.utt.content).expect(text)
    }

    #[test]
    fn a_told_good_asks_its_price_and_kin_a_question_or_time_do_not() {
        for line in ["I have two loaves.", "I have grain.", "I have bread."] {
            assert!(told_good(&told(line)), "{line}");
        }
        for line in ["I have a brother.", "I have time."] {
            assert!(!told_good(&told(line)), "{line}");
        }
    }
}
