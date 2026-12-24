//! The report of a deed after the request is settled, or to one who does not back it (RAPORT A1b, A1c). `takeup::reported`
//! answers only one who backs a request still open; "I killed the boar." said to the one who paid for it, or to anyone else, was
//! met with "I see.". Here the author and the backers who paid say "I know. Thank you. I paid you."; one who holds the very
//! claim says "I know."; one who holds the contrary doubts it (`listening::doubt_reply`); another is praised for it. The told claim
//! itself is kept by hearing (`hear.rs`, evidence `Told`), as every told statement is, so nothing is written here.
//! Every line is built with `Say` and worded by the realizer.

use super::takeup::{deed_told, kills_beast, Ask, Report};
use super::Said;
use crate::report::Answer;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::say::Arg;
use lingua::concepts::Concept;
use lingua::speech_plan::{Content, SpeechPlan};
use lingua::mcl::{Modality, Tense};

/// "I know.": the speaker is told what the listener holds already.
fn know(a: &Ask) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).certainty(lingua::marks::Certainty::Sure).register(a.reg).plan()
}

/// "I paid you.": the listener, who put coins into the request, paid the speaker.
fn paid(a: &Ask) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Pay).agent(Np::Speaker).patient(Np::Addressee).verb_group(Some(Tense::Past), None, Modality::None).register(a.reg).said()
}

/// "Well done.": the praise of a deed the listener had not heard of, taken in good faith (`Act::Praise`).
fn praise(a: &Ask) -> SpeechPlan {
    Say::bare(Act::Praise).register(a.reg).plan()
}

/// The answer to "I killed the boar." where `takeup::reported` has none: the request is settled, or the listener backs none.
/// `credulous` is false for a listener whose suspicion of the speaker is high: such a one takes the word in no good faith, and
/// no reaction is made here (the plain acknowledgement follows).
pub fn reported_elsewhere(a: &Ask, c: &Content, credulous: bool) -> Option<Report> {
    if !deed_told(c) {
        return None;
    }
    let r = a.g.requests.iter().filter(|r| kills_beast(r)).find(|r| r.by.as_ref().is_some_and(|(by, _)| *by == a.asker)).or_else(|| a.g.requests.iter().find(|r| kills_beast(r)))?;
    let deed = r.deed_by(a.asker);
    let minds = &a.g.soc.minds;
    // One who backed it and paid the speaker knows: "I know. Thank you. I paid you."
    let paid_by_me = r.done.is_some() && r.backs(a.me) && r.terms_of(a.asker).is_some_and(|t| t.answer == Answer::Paid);
    if paid_by_me {
        return Some(Report::Said(vec![know(a), Say::bare(Act::Thank).register(a.reg).plan(), paid(a)]));
    }
    if r.open() && r.backs(a.me) {
        return None;
    }
    // One who put coins into any request for a kill has a stake: a request someone else was paid for is no news to praise.
    let stake = a.g.requests.iter().any(|q| kills_beast(q) && q.backs(a.me));
    let held = minds.held_of(a.me);
    if held.iter().any(|h| h.evidence >= world::Evidence::Witnessed && crate::claims::belies_kill(&h.claim, &deed)) {
        return Some(Report::Doubt);
    }
    if held.iter().any(|h| crate::claims::does(&h.claim, &deed)) {
        return Some(Report::Said(vec![know(a)]));
    }
    (credulous && !stake).then(|| Report::Said(vec![praise(a)]))
}

/// "Will you pay me?": asked of one who backs a request, answered from its state.
pub fn asks_pay(a: &Ask, act: Act, c: &Content) -> bool {
    matches!(act, Act::Request | Act::AskIf | Act::AskWh(Wh::When)) && c.pred == Concept::Pay && !c.neg && c.link.is_none() && c.coins.is_none()
        && c.agent == Arg::Addressee && c.patient == Arg::Speaker
        && c.frame.as_ref().is_none_or(|f| f.tense != Some(Tense::Past))
        && (a.g.requests.iter().any(|r| answers_for(a, r)) || super::takeup::posted_to(a, |_| true).is_some())
}

/// A request this one can answer a taker of: backed by it, and taken by the asker or still open.
fn answers_for(a: &Ask, r: &crate::request::Request) -> bool {
    r.backs(a.me) && (r.terms_of(a.asker).is_some() || r.open())
}

/// Paid, owed on the deed, owed now, done by another, or never taken.
pub fn pay_reply(a: &Ask) -> Option<SpeechPlan> {
    let Some(r) = a.g.requests.iter().rev().find(|r| answers_for(a, r)) else {
        return super::takeup::posted_to(a, |_| true).and_then(|r| super::takeup::referral(a, r));
    };
    if r.by.as_ref().is_some_and(|(by, _)| *by == a.asker) {
        return Some(paid(a));
    }
    let sure = |k: Say| k.certainty(lingua::marks::Certainty::Sure).register(a.reg).said();
    if let Some((by, _)) = r.by.as_ref().filter(|_| kills_beast(r)) {
        let who = a.g.sim.world().people.get(by.index())?.name.clone();
        return Some(sure(Say::new(Act::Assert, Concept::Kill).agent(Np::Name(who)).patient(Np::The(Concept::Boar)).verb_group(Some(Tense::Past), None, Modality::None)));
    }
    let Some(t) = r.terms_of(a.asker).filter(|t| t.answer == Answer::Agree) else {
        return Some(sure(Say::new(Act::Assert, Concept::Take).agent(Np::Addressee).thing(Np::The(Concept::Job)).no().verb_group(Some(Tense::Past), None, Modality::None)));
    };
    let pay = super::takeup::pay_say(r, u32::from(t.reward));
    if !kills_beast(r) || r.beast_gone(a.g.sim) {
        return Some(sure(pay));
    }
    let deed = Say::new(Act::Assert, Concept::Kill).agent(Np::Addressee).patient(Np::The(Concept::Boar));
    Some(sure(pay.link(lingua::mcl::Op::If(lingua::mcl::IfKind::Open), vec![deed], None)))
}

#[cfg(test)]
#[path = "takeup_done_tests.rs"]
mod tests;
