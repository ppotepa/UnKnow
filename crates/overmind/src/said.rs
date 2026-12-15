//! Small shared helpers on claims: the one door from a frame, and the comparisons the
//! policy and the society make, each equal to the frame function it replaces
//! (docs/lingua.md 13.2, step 3S2a).

// The helpers have no caller until 3S2c to 3S2f move onto them.
#![allow(dead_code)]

use kernel::PersonId;
use know::claim::Claim;
use know::Minds;
use world::{About, Frame};

/// The one door: a frame as a claim.
pub fn claim_of(f: &Frame) -> Claim {
    Claim::from_frame(f)
}

/// The claim of a message a `world::social` builder made: those messages are exact (a test of
/// `world` proves each equal to its frame's), so the view is read back from the message.
pub fn claim_from(m: &lingua::mcl::Message) -> Claim {
    Claim::try_from_message(m).expect("a builder's message is one a frame holds")
}

/// True when what I hold says what was asked, with as much detail or more.
pub(crate) fn says(held: &Claim, asked: &Claim) -> bool {
    held == asked || held.covers(asked)
}

/// True when `seen` shows a claimed kill (`said`) false: a game rule over roles.
pub(crate) fn belies(seen: &Claim, said: &Claim) -> bool {
    seen.view().belies(said.view())
}

/// True for a harmful deed done by `me`.
pub(crate) fn own_wrong(me: PersonId, c: &Claim) -> bool {
    let v = c.view();
    v.doer() == Some(me) && v.is_deed() && v.wrong()
}

/// Two claims that cannot both be so: the frame's rule and the game's rival rules.
pub(crate) fn clashes(a: &Claim, b: &Claim) -> bool {
    know::contradicts_claims(a, b)
}

/// True when a held belief bears on a topic: it fits it, the topic covers it, they clash,
/// it belies the topic, or it involves the person asked about.
pub(crate) fn bears_on(minds: &Minds, held: &Claim, topic: &Claim, about: Option<PersonId>) -> bool {
    minds.fits(held.view(), topic.view()) || topic.covers(held) || clashes(held, topic) || belies(held, topic) || about.is_some_and(|p| held.view().involves(p))
}
