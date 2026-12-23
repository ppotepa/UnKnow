//! Wounds: where a hurt sits, how deep it is, how it heals from day to day and the scar it leaves (decision 389).
//!
//! A person's health falls with the wound and comes back as it closes. Nothing here kills: health stays at one or more.
//! Every draw is a pure function of the seed, the person and the second of the blow.

use crate::society::Society;
use kernel::{draw_below, stream, GameTime, Hash64, PersonId};

/// Separates the draws of a wound from every other use of the talk stream.
const WOUND: u64 = 0x574F_554E_4400;
/// The most open wounds one person carries.
const MAX_OPEN: usize = 4;
/// The most scars remembered; the oldest goes first.
const MAX_SCARS: usize = 4;

/// What made the hurt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Bruise,
    Cut,
    /// A tusk's tear.
    Gore,
}

/// Where it sits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    /// The skull and the brow.
    Head,
    /// The cheek or the jaw.
    Face,
    Arm,
    Body,
    Leg,
}

/// How far it has healed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    /// Open, until it is a quarter healed or dressed.
    Fresh,
    /// Under a dressing, up to half.
    Dressed,
    /// A scab, up to three quarters.
    Scab,
    /// A red mark, until it is gone.
    Fading,
}

/// One open wound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wound {
    pub kind: Kind,
    pub part: Part,
    /// On the person's right side.
    pub right: bool,
    /// 1 light, 2 middling, 3 heavy.
    pub depth: u8,
    pub since: GameTime,
    /// The health it took, given back as it heals.
    pub took: u8,
    /// How much of `took` has come back.
    pub back: u8,
    /// Healing done, in points of `need`.
    pub healed: u32,
    pub dressed: bool,
}

/// What a heavy wound leaves for good.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Scar {
    pub kind: Kind,
    pub part: Part,
    pub right: bool,
    pub since: GameTime,
}

/// The wounds and scars of one person, the oldest first.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Wounds {
    pub open: Vec<Wound>,
    pub scars: Vec<Scar>,
}

/// How a person spends the hour that has passed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Care {
    /// Asleep or at rest.
    pub resting: bool,
    pub working: bool,
    pub hungry: bool,
}

impl Wound {
    /// The points of healing that close it: some 2.5, 7 and 14 ordinary days.
    pub fn need(&self) -> u32 {
        match self.depth {
            0 | 1 => 240,
            2 => 672,
            _ => 1344,
        }
    }

    pub fn stage(&self) -> Stage {
        let (done, need) = (self.healed, self.need());
        if done * 4 >= need * 3 {
            Stage::Fading
        } else if self.dressed && done * 2 < need {
            Stage::Dressed
        } else if !self.dressed && done * 4 < need {
            Stage::Fresh
        } else {
            Stage::Scab
        }
    }

    /// The health not yet given back.
    fn owed(&self) -> u8 {
        self.took.saturating_sub(self.back)
    }
}

impl Care {
    /// Points of healing an hour brings to one wound.
    fn points(self, dressed: bool) -> u32 {
        let up = 4 + if self.resting { 2 } else { 0 } + u32::from(dressed);
        let down = if self.working { 2 } else { 0 } + u32::from(self.hungry);
        up.saturating_sub(down).max(1)
    }
}

impl Wounds {
    /// Takes a new wound. One past the fourth merges with the lightest: the deeper of the two
    /// stays, open anew, owing what both still owed.
    pub fn add(&mut self, wound: Wound) {
        if self.open.len() < MAX_OPEN {
            self.open.push(wound);
            return;
        }
        let Some(at) = (0..self.open.len()).min_by_key(|&i| (self.open[i].depth, self.open[i].owed())) else { return };
        let old = self.open[at];
        let mut kept = if wound.depth >= old.depth { wound } else { old };
        kept.took = old.owed().saturating_add(wound.owed());
        kept.back = 0;
        kept.healed = 0;
        kept.dressed = false;
        self.open[at] = kept;
    }

    /// One hour of healing for every open wound; returns the health given back.
    pub fn hour(&mut self, care: Care) -> u8 {
        let mut given = 0u8;
        for w in &mut self.open {
            let need = w.need();
            w.healed = (w.healed + care.points(w.dressed)).min(need);
            let due = (u32::from(w.took) * w.healed / need) as u8;
            given = given.saturating_add(due.saturating_sub(w.back));
            w.back = w.back.max(due);
        }
        let scars = &mut self.scars;
        self.open.retain(|w| {
            let closed = w.healed >= w.need();
            if closed && w.depth >= 3 {
                scars.push(Scar { kind: w.kind, part: w.part, right: w.right, since: w.since });
            }
            !closed
        });
        let extra = self.scars.len().saturating_sub(MAX_SCARS);
        self.scars.drain(..extra);
        given
    }

    /// Dresses the worst wound without a dressing; false when there is none.
    pub fn dress(&mut self) -> bool {
        let worst = self.open.iter_mut().filter(|w| !w.dressed).max_by_key(|w| (w.depth, w.owed()));
        worst.map(|w| w.dressed = true).is_some()
    }

    /// The deepest open wound, among equals the one that still owes most.
    pub fn worst(&self) -> Option<&Wound> {
        self.open.iter().max_by_key(|w| (w.depth, w.owed()))
    }

    /// True when there is neither a wound nor a scar.
    pub fn is_empty(&self) -> bool {
        self.open.is_empty() && self.scars.is_empty()
    }

    fn hash_into(&self, h: &mut Hash64) {
        h.u64(self.open.len() as u64).u64(self.scars.len() as u64);
        for w in &self.open {
            h.u8(w.kind as u8).u8(w.part as u8).u8(w.right as u8).u8(w.depth).u64(w.since.0);
            h.u8(w.took).u8(w.back).u64(u64::from(w.healed)).u8(w.dressed as u8);
        }
        for s in &self.scars {
            h.u8(s.kind as u8).u8(s.part as u8).u8(s.right as u8).u64(s.since.0);
        }
    }
}

/// The wound a blow leaves: drawn from the seed, the person and the second.
/// Up to 11 health lost is light, up to 19 middling, more is heavy.
pub fn from_blow(who: PersonId, by: u8, now: GameTime, seed: u64) -> Wound {
    let roll = |what: u64, n: u32| draw_below(seed, stream::TALK, WOUND + what, who.0 as u64, now.0, n);
    let depth = match by {
        0..=11 => 1,
        12..=19 => 2,
        _ => 3,
    };
    let kind = match (depth, roll(0, 3)) {
        (3, _) | (_, 0) => Kind::Gore,
        (_, 1) => Kind::Cut,
        _ => Kind::Bruise,
    };
    let part = match roll(1, 100) {
        0..=27 => Part::Leg,
        28..=54 => Part::Body,
        55..=74 => Part::Arm,
        75..=87 => Part::Face,
        _ => Part::Head,
    };
    Wound { kind, part, right: roll(2, 2) == 1, depth, since: now, took: by, back: 0, healed: 0, dressed: false }
}

/// Takes the health of a blow, never below one, and leaves its wound; returns what was lost.
pub(crate) fn blow(health: &mut u8, wounds: &mut Wounds, who: PersonId, by: u8, now: GameTime, seed: u64) -> u8 {
    if by == 0 {
        return 0;
    }
    let before = *health;
    *health = before.saturating_sub(by).max(1);
    let took = before.saturating_sub(*health);
    wounds.add(Wound { took, ..from_blow(who, by, now, seed) });
    took
}

/// Hashes the wounds, behind a tag, only when somebody has a wound or a scar.
pub(crate) fn hash_all(all: &[Wounds], h: &mut Hash64) {
    if all.iter().all(Wounds::is_empty) {
        return;
    }
    h.bytes(b"wounds");
    for (i, w) in all.iter().enumerate().filter(|(_, w)| !w.is_empty()) {
        h.u64(i as u64);
        w.hash_into(h);
    }
}

impl Society {
    /// The one way to be hurt: takes the health and adds the wound; returns the health lost.
    pub fn hurt(&mut self, who: PersonId, by: u8, now: GameTime, seed: u64) -> u8 {
        let i = who.index();
        match (self.health.get_mut(i), self.wounds.get_mut(i)) {
            (Some(h), Some(w)) => blow(h, w, who, by, now, seed),
            _ => 0,
        }
    }

    /// An hour of healing for one person; returns the health they got back, up to 100 in all.
    pub fn hour_of_healing(&mut self, who: PersonId, care: Care) -> u8 {
        let i = who.index();
        let (Some(h), Some(w)) = (self.health.get_mut(i), self.wounds.get_mut(i)) else { return 0 };
        let before = *h;
        *h = before.saturating_add(w.hour(care)).min(100).max(before);
        *h - before
    }
}

#[cfg(test)]
mod tests;
