//! The frame doors of `overmind` (docs/lingua.md 13.9, step 4L1h2): the public calls that take or
//! give a frame, for the tests that still hold one. Every one is the claim form of its name
//! wrapped in `claim_of`. The module is built only with the feature `fx` (a dependant's
//! dev-dependencies ask for it); no shipped code calls it. 4L1h3 deletes it.
use crate::group::{group_catch_claim, group_correction_claim, group_hear_claim};
use crate::{Op, Society, Town};
use know::claim::Claim;
use kernel::{AccountId, GameTime, PersonId};
use know::Told;
use world::{Frame, Names};

/// Return what `who` catches of a public frame, if they hear it.
///
/// This shares the legacy distance and muffling rules without changing the
/// one-to-one `Society::exchange` path.
pub fn group_catch(
    society: &Society,
    frame: &Frame,
    who: PersonId,
    steps: u32,
    now: GameTime,
    seed: u64,
    salt: u64,
) -> Option<Frame> {
    group_catch_claim(society, &claim_of(frame), who, steps, now, seed, salt).map(|c| *c.view())
}

pub fn group_hear(
    society: &mut Society,
    from: PersonId,
    to: PersonId,
    original: Frame,
    heard: Frame,
    now: GameTime,
) -> Option<Told> {
    group_hear_claim(society, from, to, &claim_of(&original), &claim_of(&heard), now)
}

/// Choose the best firsthand frame that corrects or fills out this report.
///
/// When an account is supplied it identifies the occurrence. Without one,
/// the report must carry an exact day and place so nearby events cannot be
/// conflated. Compatible refinements sort before contradictions, then stronger
/// firsthand evidence and confidence win, with frame order as a stable tie.
pub fn group_correction(
    society: &Society,
    listener: PersonId,
    report: Frame,
    account: Option<AccountId>,
) -> Option<Frame> {
    group_correction_claim(society, listener, &claim_of(&report), account).map(|c| *c.view())
}

/// `thanks_claim` for a gift held as a frame.
pub fn thanks(me: PersonId, giver: PersonId, gift: Frame, to_me: bool) -> Vec<Op> {
    crate::hunt::thanks_claim(me, giver, &claim_of(&gift), to_me)
}

/// True when a frame of a deed is false as far as the engine knows: nobody
/// holds it as their own doing or undergoing.
impl Society {
    pub fn known_false(&self, claim: &Frame) -> bool {
        self.known_false_claim(&claim_of(claim))
    }
}

impl Town {
    /// `strength_of` for a frame (a door for callers that still hold one).
    pub fn strength(&self, claim: &Frame) -> u8 {
        self.strength_of(&Claim::from_frame(claim))
    }

    /// `add_claim` for a frame (a door for callers that still hold one).
    pub fn add(&mut self, claim: Frame, by: i8) -> u8 {
        self.add_claim(&Claim::from_frame(&claim), by)
    }
}

/// A frame as a claim: the one door.
pub fn claim_of(f: &Frame) -> Claim {
    Claim::from_frame(f)
}

/// A frame in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say
/// nothing are left out; a mode other than fact wraps the frame, as in
/// `not(...)`, `maybe(...)`, `wants(edda kill(...))`, `ask(agent attack(...))`.
pub fn spell_frame(f: &Frame, n: &dyn Names) -> String {
    crate::spell::spell_view(f, n)
}
