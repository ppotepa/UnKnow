//! The report of a deed after the request is settled, or to one who does not back it (RAPORT A1b, A1c). `takeup::reported`
//! answers only one who backs a request still open; "I killed the boar." said to the one who paid for it, or to anyone else, was
//! met with "I see.". Here the author and the backers who paid say "I know. Thank you. I paid you."; one who holds the very
//! claim says "I know."; one who holds the contrary doubts it (`listening::doubt_reply`); another is glad of it. The told claim
//! itself is kept by hearing (`hear.rs`, evidence `Told`), as every told statement is, so nothing is written here.
//! Every line is built with `Say` and worded by the realizer.

use super::takeup::{deed_told, kills_beast, Ask, Report};
use super::Said;
use crate::report::Answer;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Concept, Content, Quality, SpeechPlan};
use lingua::mcl::{Modality, Tense};

/// "I know.": the speaker is told what the listener holds already.
fn know(a: &Ask) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).certainty(lingua::english::Certainty::Sure).register(a.reg).plan()
}

/// "I paid you.": the listener, who put coins into the request, paid the speaker.
fn paid(a: &Ask) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Pay).agent(Np::Speaker).patient(Np::Addressee).verb_group(Some(Tense::Past), None, Modality::None).register(a.reg).said()
}

/// A good-news exclamation (`Be` of the dummy subject, quality `Good`; the realizer words it, "I am glad." or the like): a deed the listener had not heard of, taken in good faith.
fn glad(a: &Ask) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(Quality::Good).register(a.reg).plan()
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
    // One who put coins into any request for a kill has a stake: a request someone else was paid for is no news to glad of.
    let stake = a.g.requests.iter().any(|q| kills_beast(q) && q.backs(a.me));
    let held = minds.held_of(a.me);
    if held.iter().any(|h| h.evidence >= world::Evidence::Witnessed && crate::claims::belies_kill(&h.claim, &deed)) {
        return Some(Report::Doubt);
    }
    if held.iter().any(|h| crate::claims::does(&h.claim, &deed)) {
        return Some(Report::Said(vec![know(a)]));
    }
    (credulous && !stake).then(|| Report::Said(vec![glad(a)]))
}

#[cfg(test)]
#[path = "takeup_done_tests.rs"]
mod tests;
