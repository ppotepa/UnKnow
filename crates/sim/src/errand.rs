//! What a person does besides their daily round: an errand to a person or a
//! place, places they keep away from, and the beast of the wild that goes for
//! people near it.
//!
//! The round of the day stays the rule. An errand takes the place of the
//! round's slots until it is ended or runs out, except for sleep; an avoided
//! place is replaced by home in every slot that would lead there.

use kernel::{chance, draw_below, stream, GameTime, Hash64, PersonId, PlaceId, Unit};
use world::{beast, Activity, PlaceKind, Pos, Slot};

use crate::path::tile_of;
use crate::spots::Aim;
use crate::{pct, Event, Floor, Happening, Sim, StoresWhy, FARM_COUNT_AT};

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
    /// To a place: in a store or a tavern to where one buys, in another building to a free spot, else to a tile of it.
    Place(PlaceId),
    /// To a person, wherever they are when the walk is planned: in a building to the free floor beside them.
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
        self.resume_routine(who, false);
    }

    fn resume_routine(&mut self, who: PersonId, keep_current_route: bool) {
        let i = who.index();
        // A review changes a restriction, not an independently assigned trip.
        if self.errand(who).is_some() { return; }
        let person = &self.world.people[i];
        let minute = (self.now.second_of_day() / 60) as u16;
        let slot = self.shun(i, person.slot_at(minute));
        self.bodies[i].activity = slot.activity;
        if keep_current_route && self.bound_for(who) == Some(slot.place) { return; }
        let aim = self.aim(i, slot.place, slot.activity, self.now.day() * 1000);
        self.plan(i, slot.place, aim);
    }

    /// A person keeps away from a place until the end of a day: each slot that
    /// would take them there keeps them home instead, and if they are there or
    /// on the way, they go home now.
    pub fn avoid(&mut self, who: PersonId, place: PlaceId, until_day: u64) {
        let i = who.index();
        let was_active = self.avoids(who, place);
        let list = &mut self.avoided[i];
        if let Some((_, until)) = list.iter_mut().find(|(p, _)| *p == place) {
            if *until == until_day { return; }
            *until = until_day;
        } else {
            list.push((place, until_day));
        }
        let active = self.avoids(who, place);
        if was_active && !active {
            self.resume_after_avoidance(who, place);
            return;
        }
        let heading = self.walkers[i].as_ref().map(|w| w.place).or(self.at_place[i]);
        if active && heading == Some(place) && self.errand(who).is_none() {
            let slot = self.world.people[i].slot_at((self.now.second_of_day() / 60) as u16);
            let slot = self.shun(i, Slot { place, ..slot });
            self.bodies[i].activity = slot.activity;
            let aim = self.aim(i, slot.place, slot.activity, self.now.day() * 1000);
            self.plan(i, slot.place, aim);
        }
    }

    /// Withdraws this place's restriction only. A resident whose current
    /// routine was blocked resumes it; a live unrelated errand keeps control.
    pub fn clear_avoidance(&mut self, who: PersonId, place: PlaceId) {
        let list = &mut self.avoided[who.index()];
        let before = list.len();
        list.retain(|(p, _)| *p != place);
        if list.len() != before { self.resume_after_avoidance(who, place); }
    }

    fn resume_after_avoidance(&mut self, who: PersonId, place: PlaceId) {
        let person = &self.world.people[who.index()];
        let minute = (self.now.second_of_day() / 60) as u16;
        if person.slot_at(minute).place == place { self.resume_routine(who, true); }
    }

    /// True when the person keeps away from the place today.
    pub fn avoids(&self, who: PersonId, place: PlaceId) -> bool {
        self.avoids_on(who, place, self.now.day())
    }

    /// Whether the current restriction on this place lasts through `day`.
    pub fn avoids_on(&self, who: PersonId, place: PlaceId, day: u64) -> bool {
        self.avoided.get(who.index()).is_some_and(|places| {
            places.iter().any(|&(p, until)| p == place && day <= until)
        })
    }

    /// Credit completed substitute work to one hand's future 07:00 count.
    /// The credit stays attached to the slot if its usual hand returns.
    pub fn cover_farm(&mut self, worker: PersonId, place: PlaceId, day: u64) -> bool {
        let Some(at) = day.checked_mul(GameTime::DAY).and_then(|at| at.checked_add(FARM_COUNT_AT)) else { return false };
        if at <= self.now.0 || self.world.lair.is_none() {
            return false;
        }
        let works_here = self.world.people.get(worker.index()).is_some_and(|p| p.work == place);
        let farm = self.world.places.get(place.index()).is_some_and(|p| p.kind == PlaceKind::Farm);
        works_here && farm && self.farm_coverage.insert((day, worker, place))
    }

    /// Whether completed substitute work is recorded for this production slot.
    pub fn farm_covered(&self, worker: PersonId, place: PlaceId, day: u64) -> bool {
        self.farm_coverage.contains(&(day, worker, place))
    }

    /// True when two people are near enough to talk: a few steps apart,
    /// and in a building on one level and in each other's sight.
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
        let (place, aim) = match goal {
            Goal::Place(p) => (p, self.aim(i, p, Activity::Errand, self.now.day())),
            Goal::Person(q) => {
                let b = self.bodies[q.index()];
                match b.floor {
                    Floor::In { place, level } => (place, Aim::Beside { level, x: b.x, y: b.y }),
                    Floor::Out => {
                        let at = tile_of(b.x, b.y);
                        (self.outdoor_place_near(at), Aim::Tile(at))
                    }
                }
            }
        };
        self.plan(i, place, aim);
    }

    /// The outdoor place nearest a tile, ties by id; the first place when there is none.
    fn outdoor_place_near(&self, at: Pos) -> PlaceId {
        let places = &self.world.places;
        places.iter().filter(|p| !p.indoor).min_by_key(|p| (p.entry.steps_to(at), p.id.0)).map_or(PlaceId(0), |p| p.id)
    }

    /// Each morning, an absent farm hand costs a unit when the slot is uncovered.
    pub(crate) fn unworked(&mut self, day: u64) {
        let idle = (0..self.world.people.len())
            .filter(|&i| {
                let work = self.world.people[i].work;
                let worker = PersonId(i as u32);
                self.world.place(work).kind == PlaceKind::Farm && self.avoids_on(worker, work, day)
                    && !self.farm_covered(worker, work, day)
            })
            .count() as u16;
        if idle > 0 {
            let before = self.stores;
            self.stores = self.stores.saturating_sub(idle);
            self.moved_stores(before, StoresWhy::Unworked);
        }
        self.farm_coverage.retain(|&(covered_day, _, _)| covered_day > day);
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
        let aim = self.aim(i, home, Activity::Home, day * 1000);
        self.plan(i, home, aim);
    }

    /// The people awake and outdoors within reach of the wild, by id.
    fn near_the_wild(&self) -> Vec<usize> {
        (0..self.bodies.len())
            .filter(|&i| {
                let b = self.bodies[i];
                let at = tile_of(b.x, b.y);
                b.inside().is_none() && b.activity != Activity::Sleep && self.world.wild.iter().any(|w| w.steps_to(at) <= PROWL_REACH)
            })
            .collect()
    }

    /// Feeds errands, avoided places and the day of the last attack into the state hash.
    pub(crate) fn hash_errands(&self, h: &mut Hash64) {
        h.u64(self.errands.len() as u64).u64(self.avoided.len() as u64);
        for (e, list) in self.errands.iter().zip(&self.avoided) {
            match e {
                None => h.u8(0),
                Some(Errand { goal: Goal::Place(p), until }) => h.u8(1).u32(p.0).u64(until.0),
                Some(Errand { goal: Goal::Person(q), until }) => h.u8(2).u32(q.0).u64(until.0),
            };
            h.u64(list.len() as u64);
            for (p, until) in list {
                h.u32(p.0).u64(*until);
            }
        }
        h.u8(self.last_attack.is_some() as u8).u64(self.last_attack.unwrap_or(0));
        // Preserve the digest of worlds that have no pending substitute work.
        if !self.farm_coverage.is_empty() {
            h.u64(self.farm_coverage.len() as u64);
            for &(day, worker, place) in &self.farm_coverage {
                h.u64(day).u32(worker.0).u32(place.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resident() -> (Sim, PersonId, PlaceId, PlaceId) {
        let mut world = genesis::generate(&world::Params { seed: 1, size: 44, people: 4, ..world::Params::default() });
        let who = PersonId(0);
        let home = world.people[0].home;
        let work = world.places.iter().find(|p| p.id != home && p.indoor).unwrap().id;
        let square = world.places.iter().find(|p| p.kind == PlaceKind::Square).unwrap().id;
        world.people[0].work = work;
        world.people[0].routine = vec![Slot { minute: 0, activity: Activity::Work, place: work }];
        let mut sim = Sim::new(world);
        sim.queue.clear();
        sim.out.clear();
        (sim, who, work, square)
    }

    #[test]
    fn shortening_or_clearing_an_avoidance_resumes_the_current_routine() {
        for clear in [false, true] {
            let (mut sim, who, work, _) = resident();
            let today = sim.now.day();
            sim.avoid(who, work, today + 3);
            assert!(sim.avoids(who, work));
            assert_eq!(sim.bound_for(who), Some(sim.world.people[who.index()].home));
            sim.advance(1);
            if clear { sim.clear_avoidance(who, work); }
            else { sim.avoid(who, work, today - 1); }
            assert!(!sim.avoids(who, work));
            assert_eq!(sim.bound_for(who), Some(work));
            assert_eq!(sim.bodies[who.index()].activity, Activity::Work);
        }
    }

    #[test]
    fn unchanged_and_still_active_revisions_do_not_restart_the_route() {
        let (mut sim, who, work, _) = resident();
        let today = sim.now.day();
        sim.avoid(who, work, today + 3);
        sim.advance(3);
        let route = format!("{:?}", sim.walkers[who.index()]);
        let out = sim.out.clone();
        let hash = sim.hash();
        sim.avoid(who, work, today + 3);
        assert_eq!(sim.hash(), hash);
        for until in [today + 1, today + 10] {
            sim.avoid(who, work, until);
            assert_eq!(format!("{:?}", sim.walkers[who.index()]), route);
            assert_eq!(sim.out, out);
            assert_eq!(sim.avoided[who.index()], [(work, until)]);
        }
        sim.clear_avoidance(who, work);
        sim.advance(3);
        let route = format!("{:?}", sim.walkers[who.index()]);
        let hash = sim.hash();
        sim.clear_avoidance(who, work);
        assert_eq!(sim.hash(), hash);
        assert_eq!(format!("{:?}", sim.walkers[who.index()]), route);
    }

    #[test]
    fn clearing_one_place_preserves_other_restrictions_and_unrelated_errands() {
        let (mut sim, who, work, square) = resident();
        let today = sim.now.day();
        sim.avoid(who, work, today + 3);
        sim.avoid(who, square, today + 2);
        let deadline = sim.now.plus(GameTime::HOUR);
        sim.send(who, Goal::Place(square), deadline);
        sim.advance(3);
        let errand = sim.errand(who);
        let route = format!("{:?}", sim.walkers[who.index()]);
        sim.clear_avoidance(who, work);
        assert!(!sim.avoids(who, work));
        assert!(sim.avoids(who, square));
        assert_eq!(sim.errand(who), errand);
        assert_eq!(format!("{:?}", sim.walkers[who.index()]), route);
        sim.avoid(who, work, today + 5);
        sim.avoid(who, work, today - 1);
        assert_eq!(sim.errand(who), errand);
        assert_eq!(format!("{:?}", sim.walkers[who.index()]), route);
        sim.end_errand(who);
        assert_eq!(sim.bound_for(who), Some(work));
        assert!(sim.avoids(who, square));
    }

    #[test]
    fn an_expired_errand_does_not_block_reinstated_routine() {
        let (mut sim, who, work, square) = resident();
        sim.avoid(who, work, sim.now.day() + 1);
        sim.send(who, Goal::Place(square), sim.now.plus(1));
        sim.advance(2);
        assert!(sim.errand(who).is_none());
        sim.clear_avoidance(who, work);
        assert_eq!(sim.bound_for(who), Some(work));
    }

    fn farm_town() -> (Sim, PlaceId) {
        let mut world = genesis::generate(&world::Params { seed: 1, size: 44, people: 8, ..world::Params::default() });
        let farm = world.places.iter().find(|p| p.kind == PlaceKind::Farm).unwrap().id;
        for person in &mut world.people[..2] { person.work = farm; }
        assert!(world.lair.is_some());
        (Sim::new(world), farm)
    }

    fn unworked_losses(sim: &Sim) -> Vec<u16> {
        sim.out.iter().filter_map(|timed| match timed.what {
            Happening::Stores { before, after, why: StoresWhy::Unworked } => Some(before - after),
            _ => None,
        }).collect()
    }

    #[test]
    fn covered_farm_hands_skip_only_their_own_dated_loss() {
        let (mut covered, farm) = farm_town();
        let (first, second) = (PersonId(0), PersonId(1));
        let day = covered.now.day();
        covered.avoid(first, farm, day + 1);
        covered.avoid(second, farm, day + 1);
        let mut uncovered = covered.clone();
        assert!(covered.avoids_on(first, farm, day + 1));
        assert!(!covered.avoids_on(first, farm, day + 2));
        assert!(covered.cover_farm(first, farm, day));
        assert!(covered.cover_farm(second, farm, day + 1));
        let expected = covered.hash();
        assert!(!covered.cover_farm(first, farm, day));
        assert_eq!(covered.hash(), expected);
        covered.advance(GameTime::HOUR as u32);
        uncovered.advance(GameTime::HOUR as u32);
        assert_eq!(unworked_losses(&covered), [1]);
        assert_eq!(unworked_losses(&uncovered), [2]);
        assert!(!covered.farm_covered(first, farm, day));
        assert!(covered.farm_covered(second, farm, day + 1));
        assert!(!covered.cover_farm(first, farm, day), "07:00 has already been counted");
        covered.advance(GameTime::DAY as u32);
        uncovered.advance(GameTime::DAY as u32);
        assert_eq!(unworked_losses(&covered), [1, 1]);
        assert_eq!(unworked_losses(&uncovered), [2, 2]);
        assert!(!covered.farm_covered(second, farm, day + 1));
    }

    #[test]
    fn work_completed_after_the_hand_returns_has_no_extra_yield() {
        let (mut covered, farm) = farm_town();
        let worker = PersonId(0);
        let day = covered.now.day();
        covered.avoid(worker, farm, day);
        covered.clear_avoidance(worker, farm);
        let mut uncovered = covered.clone();
        assert!(covered.cover_farm(worker, farm, day));
        assert_ne!(covered.hash(), uncovered.hash());
        covered.advance(GameTime::HOUR as u32);
        uncovered.advance(GameTime::HOUR as u32);
        assert_eq!(covered.out, uncovered.out);
        assert_eq!(covered.hash(), uncovered.hash());
    }

    #[test]
    fn coverage_requires_a_real_farm_slot_and_a_future_count() {
        let (mut sim, farm) = farm_town();
        let worker = PersonId(0);
        let day = sim.now.day();
        let home = sim.world.people[worker.index()].home;
        let hash = sim.hash();
        for (person, place, date) in [(worker, home, day), (worker, farm, day - 1), (worker, farm, u64::MAX),
            (PersonId(u32::MAX), farm, day), (worker, PlaceId(u32::MAX), day)] {
            assert!(!sim.cover_farm(person, place, date));
            assert!(!sim.farm_covered(person, place, date));
        }
        assert!(!sim.avoids_on(PersonId(u32::MAX), farm, day));
        assert_eq!(sim.hash(), hash);

        let mut world = sim.world.clone();
        world.lair = None;
        assert!(!Sim::new(world).cover_farm(worker, farm, day));
    }
}
