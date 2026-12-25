//! One picture of a resident per tick. The three deciders (the `overmind` `Policy` for
//! exchanges, `Will` for daily intents, and the organic speech motives and heads) read the
//! same `Snapshot`, built the first time anyone asks in a given instant and dropped when time
//! moves on, so a resident does not decide from three different pictures of itself.
//!
//! The snapshot is a cache, not state: it is never saved or hashed. The rule arm stays the
//! control: `Will` reads the snapshot only when a mind other than the rules is set, and the
//! `Policy` adapter decides exactly as `Rules` does.

use kernel::{GameTime, PersonId};
use know::state::StateConflict;
use overmind::affect::Affect;
use overmind::{Op, Policy, Rules, Situation};
use world::{Activity, Tension};

use crate::{asleep, drive, Ctx, Life};

/// Who is reading a snapshot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reader {
    Policy,
    Will,
    Motive,
}

/// What a resident is, at one instant, as every decider sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Snapshot {
    pub who: PersonId,
    pub at: GameTime,
    /// Which build of the cache this is; equal serials mean the very same picture.
    pub serial: u32,
    pub tension: Tension,
    /// How hard each drive presses, 0 to 100 (`drive::pressure`).
    pub pressure: [u8; 5],
    /// Hunger, 0 to 100, when the living world is on.
    pub hunger: Option<u8>,
    pub affect: Option<Affect>,
    pub asleep: bool,
    /// On an errand, or walking one.
    pub busy: bool,
    pub working: bool,
    /// State conflicts found by the last review of the day.
    pub conflicts: u8,
}

/// The cache of snapshots and the last day's review of state conflicts.
#[derive(Default)]
#[derive(Clone)]
pub struct Snapshots {
    at: Option<GameTime>,
    serial: u32,
    cache: Vec<Option<Snapshot>>,
    /// Whether the cached picture of each resident still lacks its drive pressures.
    bare: Vec<bool>,
    reviewed: Option<u32>,
    conflicts: Vec<StateConflict>,
    #[cfg(test)]
    pub(crate) reads: Vec<(Reader, PersonId, GameTime, Snapshot)>,
}

impl Snapshots {
    /// The state conflicts the last review of the day found, for every resident.
    pub fn conflicts(&self) -> &[StateConflict] {
        &self.conflicts
    }
}

impl Life {
    /// The snapshot of `who` now, built once per instant.
    pub(crate) fn snap(&mut self, who: PersonId, #[cfg_attr(not(test), allow(unused_variables))] reader: Reader, cx: &Ctx) -> Snapshot {
        let now = cx.sim.now();
        if self.snaps.at != Some(now) {
            self.snaps.at = Some(now);
            self.snaps.cache.iter_mut().for_each(|s| *s = None);
        }
        if self.snaps.cache.len() <= who.index() {
            self.snaps.cache.resize(who.index() + 1, None);
        }
        if self.snaps.bare.len() <= who.index() {
            self.snaps.bare.resize(who.index() + 1, false);
        }
        // The drive pressures are a scan of every relation of the resident. The motive rules never
        // read them, so a picture they build first is left without, and the first reader that
        // wants them (the will) has them added to that same picture.
        let lazy = reader == Reader::Motive && !cfg!(test);
        let s = match self.snaps.cache[who.index()] {
            Some(mut s) => {
                if self.snaps.bare[who.index()] && !lazy {
                    s.pressure = drive::pressure(who, cx.sim, cx.soc);
                    self.snaps.cache[who.index()] = Some(s);
                    self.snaps.bare[who.index()] = false;
                }
                s
            }
            None => {
                self.snaps.serial += 1;
                let b = cx.sim.bodies().get(who.index()).copied();
                let tension = cx.sim.tension(who);
                let s = Snapshot {
                    who,
                    at: now,
                    serial: self.snaps.serial,
                    tension,
                    pressure: if lazy { [0; 5] } else { drive::pressure(who, cx.sim, cx.soc) },
                    hunger: self.living.as_ref().map(|l| l.hunger(who)),
                    affect: cx.soc.affect_of(who, tension),
                    asleep: asleep(cx.sim, who),
                    busy: cx.sim.errand(who).is_some() || b.is_some_and(|b| b.activity == Activity::Errand),
                    working: b.is_some_and(|b| b.activity == Activity::Work),
                    conflicts: self.snaps.conflicts.iter().filter(|c| c.who == who).count().min(255) as u8,
                };
                self.snaps.cache[who.index()] = Some(s);
                self.snaps.bare[who.index()] = lazy;
                s
            }
        };
        #[cfg(test)]
        self.snaps.reads.push((reader, who, now, s));
        s
    }

    /// Drops the picture of `who`: they have learnt something, and the next reader sees it.
    pub(crate) fn forget_picture(&mut self, who: PersonId) {
        if let Some(s) = self.snaps.cache.get_mut(who.index()) {
            *s = None;
        }
    }

    /// True when a mind other than the rules is set for `who`: only then do `Will` and the
    /// organic heads read the shared snapshot. The rule arm reads the world itself.
    pub(crate) fn shared_picture(&self, who: PersonId) -> bool {
        self.minds.as_ref().is_some_and(|m| m.heads_on(who))
    }

    /// A `Policy` for exchanges among `people`, deciding as the rules do, which reads the
    /// snapshot of each of them.
    pub fn policy_for(&mut self, people: &[PersonId], cx: &Ctx) -> SnapPolicy {
        let snaps = people.iter().map(|&p| self.snap(p, Reader::Policy, cx)).collect();
        SnapPolicy { snaps, read: 0, tension_differs: 0 }
    }

    /// Once a day, each resident's review of the day: the state conflicts that began since
    /// the day before and still stand. Recorded here only; nothing in the town changes.
    pub(crate) fn review_conflicts(&mut self, cx: &Ctx) {
        let now = cx.sim.now();
        let day = now.day() as u32;
        if self.snaps.reviewed == Some(day) {
            return;
        }
        self.snaps.reviewed = Some(day);
        let since = GameTime(u64::from(day.saturating_sub(1)) * GameTime::DAY);
        self.snaps.conflicts = (0..self.folk).flat_map(|i| cx.soc.minds.conflicts_since(PersonId(i as u32), since, now)).collect();
        self.snaps.cache.iter_mut().for_each(|s| *s = None);
    }
}

/// The exchange policy over snapshots: the rules decide, and the snapshot of the one deciding
/// is read (and compared with the situation's tension) each time.
pub struct SnapPolicy {
    snaps: Vec<Snapshot>,
    /// How many decisions found their snapshot.
    pub read: u32,
    /// How many times the situation's tension was not the snapshot's.
    pub tension_differs: u32,
}

impl SnapPolicy {
    fn note(&mut self, s: &Situation) {
        if let Some(snap) = self.snaps.iter().find(|x| x.who == s.me) {
            self.read += 1;
            if snap.tension != s.tension {
                self.tension_differs += 1;
            }
        }
    }
}

impl Policy for SnapPolicy {
    fn decide(&mut self, s: &Situation) -> Vec<Op> {
        self.note(s);
        Rules.decide(s)
    }

    fn react(&mut self, s: &Situation, reply: Option<talk::Act>) -> Vec<Op> {
        self.note(s);
        Rules.react(s, reply)
    }
}
