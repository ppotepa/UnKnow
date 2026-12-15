//! The doors of `overmind` over readings (docs/lingua.md 13.9, step 4L1h3): the public calls that
//! take or give a reading of a claim (`Gist`), for the tests that still hold one. Every one is the
//! claim form of its name wrapped in `claim_of`. The module is built only with the feature `fx` (a
//! dependant's dev-dependencies ask for it); no shipped code calls it.
use crate::group::{group_catch_claim, group_correction_claim, group_hear_claim};
use crate::{Op, Society, Town};
use know::claim::Claim;
use kernel::{AccountId, GameTime, PersonId};
use know::Told;
use world::{Gist, Namer};

/// Return what `who` catches of a public frame, if they hear it.
///
/// This shares the legacy distance and muffling rules without changing the
/// one-to-one `Society::exchange` path.
pub fn group_catch(
    society: &Society,
    frame: &Gist,
    who: PersonId,
    steps: u32,
    now: GameTime,
    seed: u64,
    salt: u64,
) -> Option<Gist> {
    group_catch_claim(society, &claim_of(frame), who, steps, now, seed, salt).map(|c| *c.gist())
}

pub fn group_hear(
    society: &mut Society,
    from: PersonId,
    to: PersonId,
    original: Gist,
    heard: Gist,
    now: GameTime,
) -> Option<Told> {
    group_hear_claim(society, from, to, &claim_of(&original), &claim_of(&heard), now)
}

/// Choose the best firsthand frame that corrects or fills out this report.
///
/// Moment an account is supplied it identifies the occurrence. Without one,
/// the report must carry an exact day and place so nearby events cannot be
/// conflated. Compatible refinements sort before contradictions, then stronger
/// firsthand evidence and confidence win, with frame order as a stable tie.
pub fn group_correction(
    society: &Society,
    listener: PersonId,
    report: Gist,
    account: Option<AccountId>,
) -> Option<Gist> {
    group_correction_claim(society, listener, &claim_of(&report), account).map(|c| *c.gist())
}

/// `thanks_claim` for a gift held as a frame.
pub fn thanks(me: PersonId, giver: PersonId, gift: Gist, to_me: bool) -> Vec<Op> {
    crate::hunt::thanks_claim(me, giver, &claim_of(&gift), to_me)
}

/// True when a frame of a deed is false as far as the engine knows: nobody
/// holds it as their own doing or undergoing.
impl Society {
    pub fn known_false(&self, claim: &Gist) -> bool {
        self.known_false_claim(&claim_of(claim))
    }
}

impl Town {
    /// `strength_of` for a frame (a door for callers that still hold one).
    pub fn strength(&self, claim: &Gist) -> u8 {
        self.strength_of(&Claim::from_gist(claim))
    }

    /// `add_claim` for a frame (a door for callers that still hold one).
    pub fn add(&mut self, claim: Gist, by: i8) -> u8 {
        self.add_claim(&Claim::from_gist(&claim), by)
    }
}

/// A frame as a claim: the one door.
pub fn claim_of(f: &Gist) -> Claim {
    Claim::from_gist(f)
}

/// A frame in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say
/// nothing are left out; a mode other than fact wraps the frame, as in
/// `not(...)`, `maybe(...)`, `wants(edda kill(...))`, `ask(agent attack(...))`.
pub fn spell_frame(f: &Gist, n: &dyn Namer) -> String {
    crate::spell::spell_message(&f.message(), n)
}
