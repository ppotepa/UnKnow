//! How a claim stands for the one who holds it (packet P29a): told by one person, agreed by several origins, disputed,
//! or withdrawn by its own teller. Read only: it changes nothing a mind holds and raises no certainty.
//!
//! What a claim carries here is what `know::Held` carries: its teller, the one the teller had it from (`via`) and its
//! evidence. A claim that comes back to a person who passed it on adds no second origin: two people who had it from
//! the same teller are one origin (the `via` of both, else the teller). `Minds` keeps the full roots of each source
//! (`Origins`, private to `know`), which `Held` does not show; this read uses the one origin `Held` does show, and
//! says "Agreed" only for origins it can tell apart.
#![allow(dead_code)]

use kernel::PersonId;
use know::claim::Claim;

use crate::speech::Ground;

/// How a claim stands.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Stands {
    /// One person says so, and nobody else.
    Alone(PersonId),
    /// Held from this many origins (the resident's own sight counts as one). Never fewer than one.
    Agreed(u8),
    /// Some say so and some say otherwise; each list is of tellers, by id. The resident's own witness is the resident.
    Disputed { says: Vec<PersonId>, denies: Vec<PersonId> },
    /// The teller gave it and then said the opposite: it is said once and withdrawn.
    Withdrawn(PersonId),
    /// Nothing held bears on it.
    Unknown,
}

/// Where a held claim comes from, as `Held` shows it: who the teller had it from, else the teller, else the holder.
fn sorted(mut v: Vec<PersonId>) -> Vec<PersonId> {
    v.sort();
    v.dedup();
    v
}

/// How `claim` stands for `me`, from what `me` holds. Tellers are in the order of their ids. A claim that was repeated
/// by someone it was told to (it comes back through the teller) is still one origin, so repeating it changes nothing
/// here, and there is no witness in the answer who is not in a held record.
pub(crate) fn stands(me: PersonId, claim: &Claim, g: &Ground) -> Stands {
    let minds = &g.soc.minds;
    let mut origins: Vec<PersonId> = Vec::new();
    let mut says: Vec<PersonId> = Vec::new();
    let mut denies: Vec<PersonId> = Vec::new();
    // The sources of the claim itself (P29b): live ones count, a withdrawn one never does.
    // of a claim under silence no source is named either
    let kept = minds.held(me, claim).is_some() && crate::answers::hush::held(minds, me, claim).is_none();
    let views = if kept { Vec::new() } else { minds.sources_of(me, claim) };
    for s in views.iter().filter(|s| !s.withdrawn) {
        origins.push(s.via.or(s.teller).unwrap_or(me));
        says.push(s.teller.unwrap_or(me));
    }
    for h in crate::answers::hush::held_of(minds, me) {
        if !minds.fits_claims(&h.claim, claim) && h.claim.contradicts(claim) {
            denies.push(h.teller.unwrap_or(me));
        }
    }
    if says.is_empty() {
        if let Some(w) = views.iter().find(|s| s.withdrawn).and_then(|s| s.teller) {
            return Stands::Withdrawn(w);
        }
    }
    let (origins, says, denies) = (sorted(origins), sorted(says), sorted(denies));
    if let Some(&both) = says.iter().find(|t| denies.contains(t) && **t != me) {
        return Stands::Withdrawn(both);
    }
    match (says.is_empty(), denies.is_empty()) {
        (true, true) => Stands::Unknown,
        (_, false) => Stands::Disputed { says, denies },
        (false, true) => match (origins.len(), says.as_slice()) {
            (1, [only]) if *only != me => Stands::Alone(*only),
            (n, _) => Stands::Agreed(u8::try_from(n).unwrap_or(u8::MAX).max(1)),
        },
    }
}

