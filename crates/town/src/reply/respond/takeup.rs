//! Offers taken up, notices, countered sums, grudges and bids: the arms that come first.

use super::*;

pub(super) fn takeup_group(a: &mut Arm) -> Option<Out> {
    let Arm { me, asker, g, tr, c, utt, player, grudge, .. } = *a;
    match utt.act {
        // "I will kill the boar for 15 coins.": taken up, weighed and answered as the menu would (answers/takeup.rs).
        Act::Promise | Act::Offer if player && c.is_some_and(|c| answers::takeup::asks(utt.act, c)) => Some(takeup_taken(a)),
        Act::Promise | Act::Offer if player && c.is_some_and(|c| answers::takeup::slays_in_talk(&answers::takeup::Ask { me, asker, now: a.now, reg: direct(a.reg), g, again: tr.again }, utt.act, c)) => Some(takeup_taken(a)),
        Act::Promise | Act::Offer if player && c.is_some_and(|c| answers::takeup::takes_unbacked(&answers::takeup::Ask { me, asker, now: a.now, reg: direct(a.reg), g, again: tr.again }, utt.act, c)) => Some(referred(a)),
        // "I can bring you timber." to one short of it: welcomed with what it would pay.
        Act::Offer if player && c.is_some_and(|c| c.pred == Concept::Bring && c.agent == Arg::Speaker && !c.neg
            && matches!(c.thing, Arg::Thing { concept, .. } if answers::selfmodel::wants::needs(me, concept, g, a.now))) => Some(bid_asked(a)),
        // Only a gift from someone carrying the meat can propose a transfer.
        Act::Offer | Act::Assert | Act::Propose | Act::Request
            if player && c.is_some_and(|c| answers::takeup::meat_gift(utt.act, c)) && g.soc.goods.get(asker.index()).is_some_and(|h| h.count(Item::Meat) > 0) => Some(meat_gift(a)),
        // "Did you post a notice?", "What is the reward?": from the request book (answers/takeup.rs).
        Act::AskIf | Act::AskWh(Wh::What | Wh::HowMuch) if player && c.is_some_and(|c| answers::takeup::asks_posted(utt.act, c)) => Some(posted_notice(a)),
        // "Will you pay me now?": from the request's state (answers/takeup_done.rs).
        Act::Request | Act::AskIf | Act::AskWh(Wh::When) if player && !tr.debts.iter().any(|d| d.by == me && d.to == asker && d.state != answers::families::DebtState::Kept)
            && c.is_some_and(|c| answers::takeup_done::asks_pay(&answers::takeup::Ask { me, asker, now: a.now, reg: direct(a.reg), g, again: tr.again }, utt.act, c)) => Some(pay_me(a)),
        // "Make it fifteen.": a sum put as a counter of the request in talk, weighed as the menu's offer of terms is.
        Act::Propose if player && c.is_some_and(|c| answers::takeup::counters(utt.act, c)) && open_quote(g, me, asker).is_none() && {
            let ask = answers::takeup::Ask { me, asker, now: a.now, reg: direct(a.reg), g, again: tr.again };
            c.is_some_and(|c| answers::takeup::counters_a_request(&ask, utt.act, c))
        } => Some(takeup_taken(a)),
        // "Yes." to the sum a request was countered with: the terms are agreed.
        Act::Accept if player && c.is_none() && open_quote(g, me, asker).is_none() && answers::takeup::counter_in_talk(me, asker, g.requests, tr.again).is_some() => Some(counter_agreed(a)),
        // A grudge refuses what is asked or offered, outright and curtly. The refusal is an answer: a keeper at
        // the counter who bears a grudge still says it to the face of the one who stands there.
        Act::Request | Act::Offer | Act::Propose if grudge => Some(grudge_refuses(a)),
        Act::AskIf | Act::Offer if player && tr.organic && c.is_some_and(|c| !c.neg &&
            matches!((&c.agent, &c.patient, c.pred, utt.act),
                (Arg::Addressee, Arg::Speaker, Concept::Buy, Act::AskIf) |
                (Arg::Speaker, Arg::Addressee, Concept::Sell, Act::Offer))) => Some(bid_asked(a)),
        _ => None,
    }
}

pub(super) fn takeup_taken(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    let (said, deed) = answers::takeup::reply(&ask, utt.act, c?)?;
    resting_on(tr, crate::basis::Basis::World("requests"));
    // "Sounds good, I'll do it.": agreed to, never a bare "yes" to no question
    if let (Act::Accept, None, None, Some(out)) = (said.utt.act, &said.utt.content, &deed, tr.beside) {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(lingua::response::Response::Agreed);
    }
    decided_because(tr, answers::takeup::decline_reason(&ask, &said, deed.as_ref()));
    with_pay(tr, &ask, &said);
    Some((said, deed, 3 + slow))
}

/// The pay beside a referral.
fn with_pay(tr: &Trade, ask: &answers::takeup::Ask, said: &SpeechPlan) {
    if let (Some(out), Some(pay)) = (tr.beside, answers::takeup::referral_pay(ask, said)) {
        out.borrow_mut().get_or_insert_with(Default::default).more = vec![(pay, crate::basis::Basis::World("requests"))];
    }
}

/// "I will take the job." to one who backs nothing: whom to ask, and the pay.
pub(super) fn referred(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    let said = answers::takeup::job_said(&ask).and_then(|r| answers::takeup::referral(&ask, r))?;
    resting_on(tr, crate::basis::Basis::World("requests"));
    with_pay(tr, &ask, &said);
    Some((said, None, 3 + slow))
}

pub(super) fn meat_gift(a: &mut Arm) -> Out {
    let Arm { reg, slow, .. } = *a;
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    let said = sure(Act::Thank, None);
    Some((said, Some(Deed::TakeMeat), 2 + slow))
}

pub(super) fn posted_notice(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    resting_on(tr, crate::basis::Basis::World("requests"));
    let said = answers::takeup::reply_posted(&ask, utt.act, c?)?;
    // The one question back of this path is "Which job?".
    if said.utt.act == Act::Clarify {
        if let Some(out) = tr.beside {
            out.borrow_mut().get_or_insert_with(Default::default).words = Some(lingua::response::Response::WhichJob);
        }
    }
    Some((said, None, 3 + slow))
}

pub(super) fn counter_agreed(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    let (said, deed) = answers::takeup::accept(&ask)?;
    resting_on(tr, crate::basis::Basis::World("requests"));
    Some((said, Some(deed), 2 + slow))
}

pub(super) fn grudge_refuses(a: &mut Arm) -> Out {
    let Arm { slow, .. } = *a;
    Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow))
}

pub(super) fn bid_asked(a: &mut Arm) -> Out {
    let Arm { me, g, now, reg, slow, tr, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("stock"));
    bid_for(me, c?, g, now, reg, slow)
}

pub(super) fn pay_me(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    resting_on(tr, crate::basis::Basis::World("requests"));
    let said = answers::takeup_done::pay_reply(&ask)?;
    with_pay(tr, &ask, &said);
    Some((said, None, 3 + slow))
}
