//! Answers about lending and borrowing: what is lent, why not, and on what ground. Split out of `reply.rs` (card D09).

use super::*;

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
pub(super) fn borrow(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, today: u32, player: bool) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let late = 6 + slow;
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_of(concept) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let mine = sale_lots(g, me, kind);
    let lend = Say::new(Act::Refuse, Concept::Lend).agent(Np::Speaker).patient(Np::Addressee).thing(Np::Det(concept, Det::The, mine.first().map(|m| m.0 .0))).register(reg);
    let held = g.living.and_then(|l| mine.iter().find(|m| l.things.get(m.0).is_some_and(|t| t.at == world::things::At::Held(me))).copied());
    let Some((id, _)) = held else {
        if player && !mine.is_empty() {
            return Some((lend.plan(), None, late));
        }
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    ctx.mention(RefKind::Thing(id.0));
    if tool_constraint(me, asker, concept, kind, g).is_some() {
        return Some((lend.plan(), None, late));
    }
    let (Some(me_at), Some(asker_at)) = (g.stands.iter().find(|s| s.who == me), g.stands.iter().find(|s| s.who == asker)) else { return None };
    if me_at.place != asker_at.place || tiles(me_at, asker_at) > 1 {
        return Some((Say::new(Act::Request, Concept::Come).agent(Np::Addressee).register(reg).plan(), None, late));
    }
    let until_day = day_of(&c.time, today);
    Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Lend { thing: id, until_day }), late))
}

/// What `me` has seen of `asker`'s word kept or broken, as points on the willingness to lend: from -20
/// (always broken) to +20 (always kept), nothing without evidence.
pub(crate) fn promise_trust(soc: &overmind::Society, me: PersonId, asker: PersonId) -> i32 {
    let (mean, _) = soc.minds.trust(me, asker, know::other::TrustDomain::Promise).estimate();
    (i64::from(mean.0 - 32768) * 40 / 65536) as i32
}

/// A loan of coins is always refused for now; mention the purse only when it cannot cover the request.
pub(super) fn lend_refusal(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let held = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    coin_lend_refusal(c.coins.unwrap_or(0), held, reg)
}

/// A coin purse explains a refusal only when it cannot cover the requested loan.
pub(super) fn coin_lend_refusal(requested: u32, held: u32, reg: Register) -> SpeechPlan {
    let refusal = Say::new(Act::Refuse, Concept::Lend)
        .agent(Np::Speaker)
        .patient(Np::Addressee)
        .coins(requested);
    let refusal = if held < requested {
        refusal.because(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).coins(held))
    } else {
        refusal
    };
    refusal.register(reg).plan()
}

/// A decision can have a cause even when the first reply did not state it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoanGround { Stated, CoinPolicy, Stored, Needed(Concept), Trust }

pub(super) fn tool_constraint(me: PersonId, asker: PersonId, item: Concept, kind: Kind, g: &Ground) -> Option<LoanGround> {
    if needs_tool(me, kind, g) { return Some(LoanGround::Needed(item)); }
    let r = g.soc.minds.relation(me, asker);
    let trust = i32::from(r.trust) + i32::from(r.liking) / 2 + i32::from(r.familiarity) / 2
        + g.projects.norms().loan_trust(me, asker, r.familiarity < 15) + promise_trust(g.soc, me, asker);
    (trust < 20).then_some(LoanGround::Trust)
}

pub(super) fn refused_loan(plan: &SpeechPlan) -> Option<&Content> {
    plan.utt.content.as_ref().filter(|c| plan.utt.act == Act::Refuse && c.pred == Concept::Lend)
}

pub(super) fn stated_cause(previous: Option<&SpeechPlan>) -> Option<&Content> {
    refused_loan(previous?)?.reason.as_deref()
}

/// Snapshot the same constraint used by borrow, before the next turn can alter it.
pub(super) fn loan_ground(plan: &SpeechPlan, me: PersonId, asker: PersonId, g: &Ground) -> Option<LoanGround> {
    let c = refused_loan(plan)?;
    if c.reason.is_some() { return Some(LoanGround::Stated); }
    if c.coins.is_some() { return Some(LoanGround::CoinPolicy); }
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let kind = kind_of(concept)?;
    let mine = own_things(g, me, kind);
    let living = g.living?;
    if mine.is_empty() { return None; }
    if !mine.iter().any(|m| living.things.get(m.0).is_some_and(|t| t.at == world::things::At::Held(me))) {
        return Some(LoanGround::Stored);
    }
    tool_constraint(me, asker, concept, kind, g)
}
