//! The work the town offers, as the one asked may tell it (docs/lingua.md 22.16). The list of work of `opportunity.rs` holds
//! every piece of work whatever its origin (a request of the board, the leader's task, the shift, an offer made in talk), each
//! with its issuer, place, wants, pay and standing. This file reads the pieces the one asked may tell as messages with the
//! world's ids, each a row of one table (field, event, roles), and gives them to the one query (`query::ask`) as a source:
//!
//! | field | event and roles |
//! |---|---|
//! | the need | Need: the issuer needs a hand, or the thing wanted and how many (a request: the line of `news::work_line`) |
//! | where | Be: the job is at the place |
//! | the pay | Pay: the job pays coins |
//! | the standing | Take: whoever took the job (past) |
//! | whom to ask | Ask: the asker should ask the issuer |
//!
//! Nothing here words a line: every answer is a message the writer words, and no branch tells one origin from another.

use kernel::PersonId;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::mcl::{Message, Modality, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::news::{work_line, Ask};
use super::query::{Found, Query};
use crate::basis::Basis;
use crate::opportunity::{Channels, Opportunity, OpportunityStatus, Origin};

/// Whether the one asked may tell this offer: its issuer; one who backs the request or holds its wish; anyone, when it is
/// posted (a posting is public, `notice.rs`).
pub(crate) fn tells(q: &Query, op: &Opportunity) -> bool {
    if op.issuer == q.me {
        return true;
    }
    if op.channels.has(Channels::BOARD) {
        return true;
    }
    match op.origin {
        Origin::Request(rid) => q.g.requests.iter().any(|r| r.id == rid && (r.backs(q.me) || q.g.soc.minds.held_of(q.me).iter().any(|h| h.claim == r.want))),
        _ => false,
    }
}

/// The offers the one asked may tell and that still stand: not lapsed.
pub(crate) fn told<'a>(q: &'a Query, offers: &'a [Opportunity]) -> impl Iterator<Item = &'a Opportunity> {
    offers.iter().filter(move |op| op.status != OpportunityStatus::Lapsed && tells(q, op))
}

/// A person as the one asked says them: "you" for the asker, "I" for themself, else the name the world gives.
fn person(q: &Query, p: PersonId) -> Option<Np> {
    if p == q.asker {
        return Some(Np::Addressee);
    }
    if p == q.me {
        return Some(Np::Speaker);
    }
    q.g.sim.world().people.get(p.index()).map(|x| Np::Name(x.name.clone()))
}

/// The thing an item is said by.
fn item_np(item: world::items::Item) -> Option<Np> {
    lingua::concepts::from_mcl(crate::concepts::mcl_of_item(item)).map(Np::Bare)
}

/// The need of an offer as a line: what is wanted and how many, else a need of help (the wish of a request as `work_line`
/// says it).
pub(crate) fn need_line(q: &Query, op: &Opportunity) -> Option<Say> {
    let issuer = person(q, op.issuer)?;
    let thing = match op.wants.first() {
        Some(&(item, n)) => (item_np(item)?, Some(u32::from(n))),
        None => (Np::Bare(Concept::Help), None),
    };
    Some(Say::new(Act::Assert, Concept::Need).agent(issuer).thing(thing.0).qty_if(thing.1))
}

/// Offers are told to a visitor only: the list is shown by the game for the player's talk, so a talk between two residents
/// must not depend on it.
fn visitor(q: &Query) -> bool {
    q.asker.index() >= q.g.sim.bodies().len()
}

/// The first offer that stands open and that the one asked may tell to the asker: not their own.
pub(crate) fn first_to_tell<'a>(q: &'a Query) -> Option<&'a Opportunity> {
    if !visitor(q) {
        return None;
    }
    told(q, q.tr.offers).find(|op| op.status == OpportunityStatus::Open && op.issuer != q.asker)
}

/// An offer told in one turn: who needs a hand or the thing wanted, where, and what it pays ("Kana Brantham needs help at
/// Sarner Goods for 4 coins."). A request is told as the book of requests tells it (`work_line`).
pub(crate) fn tell_line(q: &Query, op: &Opportunity, reg: lingua::marks::Register) -> Option<SpeechPlan> {
    if let Origin::Request(rid) = op.origin {
        let r = q.g.requests.iter().find(|r| r.id == rid)?;
        return Some(work_line(&Ask { me: q.me, asker: q.asker, now: q.now, reg, g: q.g, mentioned: &[] }, r));
    }
    let mut say = need_line(q, op)?;
    if let Some(p) = op.place {
        say = say.place(Np::site(q.g.sim.world().place(p).name.clone(), p.0));
    }
    if op.reward > 0 {
        say = say.coins(op.reward);
    }
    Some(say.certainty(Certainty::Sure).register(reg).plan())
}

/// The facts of one offer as lines to say, with the field each is the row of.
fn lines(q: &Query, op: &Opportunity, need: bool) -> Vec<Say> {
    let mut out: Vec<Say> = Vec::new();
    let job = Np::The(Concept::Job);
    if need {
        out.extend(need_line(q, op));
    }
    // What the told line names ("Kana needs help at the farm") is what "it" means after it: help, when no goods are wanted.
    let named = op.wants.is_empty().then_some(Np::Bare(Concept::Help));
    if let Some(p) = op.place {
        let name = q.g.sim.world().place(p).name.clone();
        for theme in std::iter::once(job.clone()).chain(named) {
            out.push(Say::new(Act::Assert, Concept::Be).agent(theme).place(Np::site(name.clone(), p.0)));
        }
    }
    if op.reward > 0 {
        out.push(Say::new(Act::Assert, Concept::Pay).agent(job.clone()).coins(op.reward));
    }
    if let OpportunityStatus::Taken(by) | OpportunityStatus::TakenByOther(by) = op.status {
        if let Some(who) = person(q, by) {
            out.push(Say::new(Act::Assert, Concept::Take).agent(who).thing(job.clone()).verb_group(Some(Tense::Past), None, Modality::None));
        }
    }
    if op.status == OpportunityStatus::Open && op.issuer != q.asker && op.issuer != q.me {
        if let Some(issuer) = person(q, op.issuer) {
            out.push(Say::new(Act::Assert, Concept::Ask).agent(Np::Addressee).patient(issuer).verb_group(None, None, Modality::Should));
        }
    }
    out
}

/// The facts of the offers the one asked may tell, as messages bound to the world's ids.
pub(crate) fn facts(q: &Query) -> Vec<Found> {
    let mut out = Vec::new();
    if !visitor(q) {
        return out;
    }
    for op in told(q, q.tr.offers) {
        // A request says its wish as the book of requests does.
        let wish = match op.origin {
            Origin::Request(rid) => q.g.requests.iter().find(|r| r.id == rid).and_then(|r| {
                let a = Ask { me: q.me, asker: q.asker, now: q.now, reg: lingua::marks::Register::Plain, g: q.g, mentioned: &[] };
                work_line(&a, r).utt.content.and_then(|c| c.frame).and_then(|f| f.message)
            }),
            _ => None,
        };
        let wish = wish.and_then(|m| bound(*m, q));
        let need = wish.is_none();
        out.extend(wish.map(found));
        let says = lines(q, op, need);
        for say in says.into_iter().filter(Say::lossless) {
            if let Some(message) = bound(say.message(), q) {
                out.push(found(message));
            }
        }
    }
    out
}

fn bound(m: Message, q: &Query) -> Option<Message> {
    crate::memory::bound(&m, q.me, q.asker)
}

fn found(message: Message) -> Found {
    Found { message, basis: Basis::World("offers"), certainty: Certainty::Sure }
}

#[cfg(test)]
#[path = "offers_tests.rs"]
mod tests;
