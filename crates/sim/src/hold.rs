//! A hold on one person (packet LIVE): while the player talks to them they stop where they
//! stand and face the player; everyone else goes on. A walk under way is paused, not lost,
//! and a new walk the round or an errand asks for in the meantime is kept until the hold
//! ends. A walk to bed or on an errand is a call of the town: the hold says so, and the
//! one who keeps the hold decides when to let the person go.

use kernel::{Hash64, PersonId, PlaceId};
use world::Activity;

use super::spots::Aim;
use super::{look_toward, Sim};

/// What the town calls a held person to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Call {
    /// Their round sends them to bed.
    Sleep,
    /// An errand with a deadline wants them elsewhere.
    Errand,
}

/// One person held in place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Hold {
    who: u32,
    /// The position they face, in units: where the player stands.
    face: (i32, i32),
    /// The latest walk asked for while held: the place and what for.
    pending: Option<(PlaceId, Aim)>,
    /// The first call of the town while held.
    called: Option<Call>,
}

impl Sim {
    /// Holds a person where they stand, facing a position (in units), until `release`. A walk
    /// under way pauses where it is. Holding one already held turns them to the new position.
    pub fn hold(&mut self, who: PersonId, x: i32, y: i32) {
        let face = (x, y);
        let i = who.index();
        if i >= self.bodies.len() {
            return;
        }
        match self.holds.iter_mut().find(|h| h.who == who.0) {
            Some(h) => h.face = face,
            None => self.holds.push(Hold { who: who.0, face, pending: None, called: None }),
        }
        let b = &mut self.bodies[i];
        b.moving = false;
        b.facing = look_toward(x - b.x, y - b.y, b.facing);
    }

    /// Lets a held person go: a paused walk goes on, and a walk asked for while they were
    /// held starts now, so they take up their round where it stands.
    pub fn release(&mut self, who: PersonId) {
        let Some(k) = self.holds.iter().position(|h| h.who == who.0) else { return };
        let h = self.holds.remove(k);
        let i = who.index();
        if let Some((place, aim)) = h.pending {
            self.plan(i, place, aim);
        } else if self.walkers[i].is_some() {
            self.bodies[i].moving = true;
        }
    }

    /// True while a person is held.
    pub fn held(&self, who: PersonId) -> bool {
        self.holds.iter().any(|h| h.who == who.0)
    }

    /// What the town called a held person to, if it did.
    pub fn called(&self, who: PersonId) -> Option<Call> {
        self.holds.iter().find(|h| h.who == who.0).and_then(|h| h.called)
    }

    /// True when the person at this index stands still for a hold.
    pub(crate) fn is_held(&self, i: usize) -> bool {
        !self.holds.is_empty() && self.holds.iter().any(|h| h.who as usize == i)
    }

    /// A walk asked for a held person is kept for later. True when it was kept.
    pub(crate) fn defer_plan(&mut self, i: usize, place: PlaceId, aim: Aim) -> bool {
        if self.holds.is_empty() {
            return false;
        }
        let call = if self.bodies[i].activity == Activity::Sleep {
            Some(Call::Sleep)
        } else if self.errands[i].is_some_and(|e| e.until > self.now) {
            Some(Call::Errand)
        } else {
            None
        };
        let Some(h) = self.holds.iter_mut().find(|h| h.who as usize == i) else { return false };
        h.pending = Some((place, aim));
        h.called = h.called.or(call);
        true
    }

    /// The holds in the digest. Nothing is written while nobody is held, so a run without a
    /// talk keeps the digest it had before holds existed.
    pub(crate) fn hash_holds(&self, h: &mut Hash64) {
        if self.holds.is_empty() {
            return;
        }
        h.bytes(b"holds").u64(self.holds.len() as u64);
        for k in &self.holds {
            h.u32(k.who);
            h.i32(k.face.0).i32(k.face.1);
            match k.pending {
                None => h.u8(0),
                Some((place, aim)) => {
                    h.u8(1).u32(place.0);
                    aim.hash_into(h);
                    h.u8(1)
                }
            };
            h.u8(k.called.map_or(0, |c| c as u8 + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::path::{center, tile_of};
    use crate::Goal;
    use kernel::GameTime;
    use world::{PlaceKind, Pos, Slot};

    /// One person whose round sends them to work at once, and the square.
    fn walker() -> (Sim, PersonId, PlaceId, PlaceId) {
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
        // They start at work; send them home, a walk under way.
        let home = sim.world.people[0].home;
        sim.bodies[0].activity = Activity::Home;
        let aim = sim.aim(0, home, Activity::Home, 0);
        sim.plan(0, home, aim);
        (sim, who, home, square)
    }

    #[test]
    fn a_held_walker_stands_facing_the_player_and_walks_on_when_let_go() {
        let (mut sim, who, home, _) = walker();
        sim.advance(30);
        assert!(sim.walkers[who.index()].is_some(), "on the way home");
        let before = sim.bodies[who.index()];
        let at = tile_of(before.x, before.y);
        let (x, y) = center(Pos::new(at.x + 1, at.y));
        sim.hold(who, x, y);
        assert!(sim.held(who));
        sim.advance(GameTime::HOUR as u32);
        let b = sim.bodies[who.index()];
        assert_eq!((b.x, b.y, b.moving, b.facing), (before.x, before.y, false, super::super::Facing::Right));
        assert_eq!(sim.called(who), None);
        sim.release(who);
        assert!(!sim.held(who));
        sim.advance(GameTime::HOUR as u32);
        assert_eq!(sim.bound_for(who), Some(home));
        assert!(sim.walkers[who.index()].is_none(), "they arrived");
    }

    #[test]
    fn a_walk_asked_for_while_held_waits_and_an_errand_is_a_call() {
        let (mut sim, who, _, square) = walker();
        sim.hold(who, 0, 0);
        let held = sim.hash();
        sim.send(who, Goal::Place(square), sim.now().plus(GameTime::HOUR));
        assert_eq!(sim.called(who), Some(Call::Errand));
        assert_ne!(sim.hash(), held, "the kept walk is in the digest");
        sim.release(who);
        assert_eq!(sim.bound_for(who), Some(square), "the errand starts once let go");
    }

    #[test]
    fn being_sent_to_bed_while_held_is_a_call() {
        let (mut sim, who, _, _) = walker();
        sim.hold(who, 0, 0);
        sim.bodies[who.index()].activity = Activity::Sleep;
        let home = sim.world.people[who.index()].home;
        let aim = sim.aim(who.index(), home, Activity::Sleep, 0);
        sim.plan(who.index(), home, aim);
        assert_eq!(sim.called(who), Some(Call::Sleep));
    }

    #[test]
    fn nobody_held_writes_nothing_into_the_digest() {
        let (mut sim, who, _, _) = walker();
        let mut h = Hash64::new();
        sim.hash_holds(&mut h);
        assert_eq!(h.finish(), Hash64::new().finish());
        sim.hold(who, 0, 0);
        let mut h = Hash64::new();
        sim.hash_holds(&mut h);
        assert_ne!(h.finish(), Hash64::new().finish());
    }
}
