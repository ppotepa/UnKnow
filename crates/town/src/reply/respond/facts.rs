//! Questions about what the asker told, and the speaker's own name.

use super::*;

/// "Where am I from?", "What do I do?", "Do you remember what I do?" from one who told it, by the message of the line:
/// the reader takes the first as a question of who or of where, and the last as a question of remembering.
pub(super) fn own_told_asked(a: &mut Arm) -> Option<Out> {
    use crate::player_facts::Kind;
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let message = a.message.as_ref().filter(|m| m.act == MAct::AskWh)?;
    let Some(Node::Ev { concept, roles, .. }) = message.nodes.first() else { return None };
    let is = |role: Role, ent: Ent| roles.iter().any(|(r, id)| *r == role && message.nodes.get(usize::from(id.0)) == Some(&Node::En(ent.clone())));
    let told = |kind| a.tr.facts.iter().any(|f| f.said.kind == kind);
    match legend::name_of(*concept) {
        "Come" | "Live" if is(Role::Agent, Ent::Speaker) && (is(Role::Source, Ent::Asked) || is(Role::Place, Ent::Asked)) && told(Kind::Origin) => Some(origin_asked(a)),
        "Do" if is(Role::Agent, Ent::Speaker) && is(Role::Theme, Ent::Asked) && told(Kind::Trade) => Some(living_asked(a)),
        _ => None,
    }
}

pub(super) fn facts_group(a: &mut Arm) -> Option<Out> {
    let Arm { tr, c, utt, .. } = *a;
    match utt.act {
        // "What is my name?": from what the asker told this resident (PlayerFacts or wide memory), never invented.
        Act::AskWh(Wh::What | Wh::Who) if tr.organic && c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Speaker) => Some(name_asked(a)),
        // "Do you know my name?" / "Do you remember my name?": the name the asker told, if held (the name is the thing).
        Act::AskIf if tr.organic && c.is_some_and(|c| matches!(c.pred, Concept::Know | Concept::Remember) && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept: Concept::Name, .. })) => Some(name_known_asked(a)),
        // "What do I do for a living?": the trade the asker told.
        Act::AskWh(Wh::What) if tr.organic && c.is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked) => Some(living_asked(a)),
        // "Where am I from?", "Where do I come from?": the origin the asker told (decision 307).
        Act::AskWh(Wh::Where) if tr.organic && c.is_some_and(|c| matches!(c.pred, Concept::Come | Concept::Live) && c.agent == Arg::Speaker) => Some(origin_asked(a)),
        // "Why am I here?": the purpose the asker told.
        Act::AskWh(Wh::Why) if tr.organic && c.is_some_and(|c| c.pred == Concept::Be && c.agent == Arg::Speaker) => Some(purpose_asked(a)),
        // "How old am I?": the age the asker told.
        Act::AskWh(Wh::HowMany) if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { concept: Concept::Year, .. })) => Some(age_asked(a)),
        Act::Thank | Act::Apologize => Some(thanks_returned(a)),
        Act::AskWh(Wh::What | Wh::Who) if c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Addressee) => Some(your_name_asked(a)),
        _ => None,
    }
}

pub(super) fn name_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    if tr.wide_memory {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 2 + slow));
        }
    }
    let said = told_name(tr.facts, reg, dont_know);
    told_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn name_known_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    if tr.wide_memory {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 2 + slow));
        }
    }
    let said = told_name(tr.facts, reg, dont_know);
    told_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn living_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, reading, .. } = *a;
    let ctx = &mut *a.ctx;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    // Work told as a clause is said back as told: the older records hold the trade told before it.
    let clause = held(tr.facts, crate::player_facts::Kind::Trade).is_some_and(|f| f.said.concept.is_none());
    if tr.wide_memory && !clause {
        if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
            resting_on(tr, crate::basis::Basis::Inferred("combined"));
            return Some((p, None, 2 + slow));
        }
    }
    let said = told_trade(tr.facts, reg, dont_know);
    told_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn origin_asked(a: &mut Arm) -> Out {
    let Arm { asker, reg, slow, tr, .. } = *a;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let said = told_origin(tr.facts, reg, dont_know);
    told_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn purpose_asked(a: &mut Arm) -> Out {
    let Arm { asker, reg, slow, tr, .. } = *a;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let said = told_purpose(tr.facts, reg, dont_know);
    told_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn age_asked(a: &mut Arm) -> Out {
    let Arm { asker, reg, slow, tr, .. } = *a;
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let said = told_age(tr.facts, reg, dont_know);
    told_ground(tr, &said, asker);
    Some((said, None, 2 + slow))
}

pub(super) fn thanks_returned(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    Some((sure(Act::Accept, None), None, 1 + slow))
}

pub(super) fn your_name_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, w, utt, .. } = *a;
    let rel = g.soc.minds.relation(me, asker);
    let who = g.sim.world().people.get(me.index())?;
    resting_on(tr, crate::basis::Basis::SelfModel);
    let sociable = u32::from(who.temperament.sociability.0) * 100 / 65_535 >= 35;
    let tells = w >= 45 && (rel.familiarity >= 10 || sociable);
    // "Who are you?" (with `peel`): the trade or the workplace first, always; then the name, or why not, beside it.
    if let (true, true, Act::AskWh(Wh::Who), Some(out)) = (tr.peel, tr.intent, utt.act, tr.beside) {
        let first = answers::own::trade(&answers::own::Ask { me, asker, now, reg: direct(reg), g, intent: true });
        let second = if tells {
            let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
            answers::Said::said(said)
        } else {
            decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
            if tr.organic {
                answers::own::refusal(&answers::own::Ask { me, asker, now, reg: Register::Polite, g, intent: true })
            } else {
                plan(Act::Refuse, None, Certainty::Sure, Register::Curt)
            }
        };
        out.borrow_mut().get_or_insert_with(Default::default).more = vec![(second, crate::basis::Basis::SelfModel)];
        return Some((first, None, 2 + slow));
    }
    if tells {
        let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
        Some((answers::Said::said(said), None, 2 + slow))
    } else if tr.organic && tr.intent {
        // Packet O4a: the refusal says why (a stranger: "I don't know you."), by what decides it.
        decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
        Some((answers::own::refusal(&answers::own::Ask { me, asker, now, reg: Register::Polite, g, intent: true }), None, 2 + slow))
    } else {
        decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
        Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow))
    }
}
