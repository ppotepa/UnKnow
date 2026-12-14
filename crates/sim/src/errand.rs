//! What a person does besides their daily round: an errand to a person or a
//! place, places they keep away from, and the beast of the wild that goes for
//! people near it.
//!
//! The round of the day stays the rule. An errand takes the place of the
//! round's slots until it is ended or runs out, except for sleep; an avoided
//! place is replaced by home in every slot that would lead there.

use kernel::{chance, draw_below, stream, GameTime, Hash64, PersonId, PlaceId, Unit};
use world::{beast, Activity, PlaceKind, Pos, Slot};

use crate::path::{spot, tile_of};
use crate::{pct, Event, Happening, Sim, StoresWhy};

/// Seconds between the beast's prowls along the edge of the wild.
pub(crate) const PROWL_EVERY: u64 = 10 * GameTime::MINUTE;
/// How near the wild, in steps, a person must be for the beast to reach them.
const PROWL_REACH: u32 = 3;
/// Chance of an attack at one prowl, in percent per step of severity above none.
const PROWL_CHANCE: u8 = 4;
/// Chance, in percent, that an attack hurts the person instead of their getting away.
const HURT_CHANCE: u8 = 35;
/// Separates the prowl's draws from the other draws of the affect stream.
const PROWL: u64 = 0x5052_4F57;

/// Where an errand leads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    /// To a place: its door for a building, a spot in it otherwise.
    Place(PlaceId),
    /// To a person, wherever they are when the walk is planned.
    Person(PersonId),
}

/// A walk a person makes besides their round, until it is ended or runs out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Errand {
    pub goal: Goal,
    pub until: GameTime,
}

impl Sim {
    /// Sends a person on an errand until a time: they walk to it now unless
    /// asleep, and each slot of their round that begins before `until` (other
    /// than sleep) leads to it again.
    pub fn send(&mut self, who: PersonId, goal: Goal, until: GameTime) {
        let i = who.index();
        self.errands[i] = Some(Errand { goal, until });
        if self.bodies[i].activity != Activity::Sleep {
            self.walk_to(i, goal);
        }
    }

    /// A person's errand, while it lasts.
    pub fn errand(&self, who: PersonId) -> Option<Errand> {
        self.errands[who.index()].filter(|e| e.until > self.now)
    }

    /// Ends a person's errand; they go back to what their round has them do now.
    pub fn end_errand(&mut self, who: PersonId) {
        let i = who.index();
        if self.errands[i].take().is_none() {
            return;
        }
        let person = &self.world.people[i];
        let minute = (self.now.second_of_day() / 60) as u16;
        let slot = self.shun(i, person.slot_at(minute));
        self.bodies[i].activity = slot.activity;
        let place = self.world.place(slot.place);
        let target = if place.indoor { place.entry } else { spot(&self.world, place, who.0, self.now.day() * 1000) };
        self.plan(i, slot.place, target);
    }

    /// A person keeps away from a place until the end of a day: each slot that
    /// would take them there keeps them home instead, and if they are there or
    /// on the way, they go home now.
    pub fn avoid(&mut self, who: PersonId, place: PlaceId, until_day: u64) {
        let i = who.index();
        let list = &mut self.avoided[i];
        list.retain(|(p, _)| *p != place);
        list.push((place, until_day));
        let heading = self.walkers[i].as_ref().map(|w| w.place).or(self.at_place[i]);
        if heading == Some(place) && self.errands[i].is_none() {
            let slot = self.world.people[i].slot_at((self.now.second_of_day() / 60) as u16);
            let slot = self.shun(i, Slot { place, ..slot });
            self.bodies[i].activity = slot.activity;
            let home = self.world.place(slot.place).entry;
            self.plan(i, slot.place, home);
        }
    }

    /// True when the person keeps away from the place today.
    pub fn avoids(&self, who: PersonId, place: PlaceId) -> bool {
        let today = self.now.day();
        self.avoided[who.index()].iter().any(|&(p, until)| p == place && today <= until)
    }

    /// True when two people are near enough to talk: a few steps apart
    /// outdoors, or inside the same building.
    pub fn close(&self, a: PersonId, b: PersonId) -> bool {
        self.near(a.index(), b.index())
    }

    /// The place a person is at or walking to.
    pub fn bound_for(&self, who: PersonId) -> Option<PlaceId> {
        let i = who.index();
        self.walkers[i].as_ref().map(|w| w.place).or(self.at_place[i])
    }

    /// When a slot begins during an errand, the person walks to the errand
    /// instead. Sleep still wins. Returns true when the errand took the slot.
    pub(crate) fn on_errand(&mut self, i: usize, activity: Activity) -> bool {
        let Some(e) = self.errands[i] else { return false };
        if e.until <= self.now {
            self.errands[i] = None;
            return false;
        }
        if activity == Activity::Sleep {
            return false;
        }
        self.bodies[i].activity = Activity::Errand;
        self.walk_to(i, e.goal);
        true
    }

    /// The slot as kept: home in place of an avoided place, which is reported.
    pub(crate) fn shun(&mut self, i: usize, slot: Slot) -> Slot {
        if !self.avoids(kernel::PersonId(i as u32), slot.place) {
            return slot;
        }
        self.emit(Happening::Shunned { who: PersonId(i as u32), place: slot.place });
        Slot { activity: Activity::Home, place: self.world.people[i].home, ..slot }
    }

    /// Plans the walk of an errand: to a place, or to where a person is now.
    fn walk_to(&mut self, i: usize, goal: Goal) {
        let (place, target) = match goal {
            Goal::Place(p) => {
                let place = self.world.place(p);
                let at = if place.indoor { place.entry } else { spot(&self.world, place, i as u32, self.now.day()) };
                (p, at)
            }
            Goal::Person(q) => {
                let b = self.bodies[q.index()];
                match b.inside {
                    Some(p) => (p, self.world.place(p).entry),
                    None => {
                        let at = tile_of(b.x, b.y);
                        (self.outdoor_place_near(at), at)
                    }
                }
            }
        };
        self.plan(i, place, target);
    }

    /// The outdoor place nearest a tile, ties by id; the first place when there is none.
    fn outdoor_place_near(&self, at: Pos) -> PlaceId {
        let places = &self.world.places;
        places.iter().filter(|p| !p.indoor).min_by_key(|p| (p.entry.steps_to(at), p.id.0)).map_or(PlaceId(0), |p| p.id)
    }

    /// Each morning, the fields whose hands keep away yield less: one unit of
    /// the stores for each hand of a farm who avoids it today.
    pub(crate) fn unworked(&mut self, _day: u64) {
        let idle = (0..self.world.people.len())
            .filter(|&i| {
                let work = self.world.people[i].work;
                self.world.place(work).kind == PlaceKind::Farm && self.avoids(PersonId(i as u32), work)
            })
            .count() as u16;
        if idle > 0 {
            let before = self.stores;
            self.stores = self.stores.saturating_sub(idle);
            self.moved_stores(before, StoresWhy::Unworked);
        }
    }

    /// The beast prowls the edge of the wild every ten minutes while the
    /// trouble lasts. In the daytime, at most once a day, it may go for one of
    /// the people outdoors within three steps of the wild: a chance of 4% per
    /// step of the trouble's severity plus one. They get away, or one time in
    /// three or so are hurt by 5 to 19 points of health. Either way they run
    /// home, frightened.
    pub(crate) fn prowl(&mut self, n: u64) {
        let Some(t) = self.trouble else { return };
        self.push(self.now.0 + PROWL_EVERY, Event::Prowl { n: n + 1 });
        let day = self.now.day();
        if !(7..19).contains(&self.now.hour()) || self.last_attack == Some(day) {
            return;
        }
        let near = self.near_the_wild();
        let seed = self.world.params.seed;
        let odds = Unit::from_percent(PROWL_CHANCE * (t.severity + 1));
        if near.is_empty() || !chance(seed, stream::AFFECT, PROWL, n, 0, odds) {
            return;
        }
        let i = near[draw_below(seed, stream::AFFECT, PROWL, n, 1, near.len() as u32) as usize];
        let hurt = if chance(seed, stream::AFFECT, PROWL, n, 2, pct(HURT_CHANCE)) { 5 + draw_below(seed, stream::AFFECT, PROWL, n, 3, 15) as u8 } else { 0 };
        self.last_attack = Some(day);
        let b = self.bodies[i];
        self.emit(Happening::Attacked { who: PersonId(i as u32), beast: beast::BOAR, at: tile_of(b.x, b.y), hurt });
        self.settle_all();
        self.jolt(i, crate::ShockKind::Fright, pct(if hurt > 0 { 60 } else { 45 }));
        self.hurry[i] = true;
        let home = self.world.people[i].home;
        self.plan(i, home, self.world.place(home).entry);
    }

    /// The people awake and outdoors within reach of the wild, by id.
    fn near_the_wild(&self) -> Vec<usize> {
        (0..self.bodies.len())
            .filter(|&i| {
                let b = self.bodies[i];
                let at = tile_of(b.x, b.y);
                b.inside.is_none() && b.activity != Activity::Sleep && self.world.wild.iter().any(|w| w.steps_to(at) <= PROWL_REACH)
            })
            .collect()
    }

    /// Feeds errands, avoided places and the day of the last attack into the state hash.
    pub(crate) fn hash_errands(&self, h: &mut Hash64) {
        for (e, list) in self.errands.iter().zip(&self.avoided) {
            match e {
                None => h.u8(0),
                Some(Errand { goal: Goal::Place(p), until }) => h.u8(1).u32(p.0).u64(until.0),
                Some(Errand { goal: Goal::Person(q), until }) => h.u8(2).u32(q.0).u64(until.0),
            };
            for (p, until) in list {
                h.u32(p.0).u64(*until);
            }
        }
        h.u64(self.last_attack.unwrap_or(u64::MAX));
    }
}
