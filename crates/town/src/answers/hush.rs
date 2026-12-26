//! What a resident promised to keep to itself (packet C-6): while it answers one asker, a claim under silence is as if
//! it were not held. Every answer reads what is held through [`held_of`] or [`held`]. The switch is scoped to one reply,
//! like the one of `projection.rs`, and is off outside a talk.
use std::cell::RefCell;

use kernel::PersonId;
use know::claim::Claim;
use know::{Held, Minds};

/// Who answers, who asks, and the claims the one who answers keeps.
#[derive(Default)]
struct Hush {
    me: Option<PersonId>,
    asker: Option<PersonId>,
    claims: Vec<Claim>,
}

thread_local! {
    static HUSH: RefCell<Hush> = RefCell::new(Hush::default());
}

/// Holds the silence while it lives; what was set before comes back when it is dropped.
pub(crate) struct Quiet(Hush);

impl Drop for Quiet {
    fn drop(&mut self) {
        HUSH.with(|h| h.replace(std::mem::take(&mut self.0)));
    }
}

/// Sets the silence of `me` toward `asker` for one reply.
pub(crate) fn quiet(me: PersonId, asker: Option<PersonId>, claims: &[Claim]) -> Quiet {
    Quiet(HUSH.with(|h| h.replace(Hush { me: Some(me), asker, claims: claims.to_vec() })))
}

/// Whether what `who` holds is under silence now: a kept claim equals or covers it, and the asker did not tell it.
fn silent(who: PersonId, held: &Held) -> bool {
    HUSH.with(|h| {
        let h = h.borrow();
        h.me == Some(who)
            && (held.teller.is_none() || held.teller != h.asker)
            && h.claims.iter().any(|c| *c == held.claim || c.covers(&held.claim) || held.claim.covers(c))
    })
}

/// Retain the position of each permitted view for indexed evidence lookup.
pub(crate) fn indexed(minds: &Minds, who: PersonId) -> impl Iterator<Item = (usize, &Held)> {
    minds.held_of(who).iter().enumerate().filter(move |(_, h)| !silent(who, h))
}

/// `Minds::held_of` without what is under silence.
pub(crate) fn held_of(minds: &Minds, who: PersonId) -> impl DoubleEndedIterator<Item = &Held> {
    minds.held_of(who).iter().filter(move |h| !silent(who, h))
}

/// `Minds::held` without what is under silence.
pub(crate) fn held<'a>(minds: &'a Minds, who: PersonId, claim: &Claim) -> Option<&'a Held> {
    minds.held(who, claim).filter(|h| !silent(who, h))
}
