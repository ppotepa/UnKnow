//! Goods that change hands without a sale: taken, handed over, or a tool that breaks.

use super::*;
use crate::handle::shut_in;
use crate::sight::Sight;
use world::things::{reachable, Stand};

/// What was taken: the kind, how many, and whose it was.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Taken {
    pub kind: Kind,
    pub qty: u16,
    pub owner: Owner,
    /// Where it lay: the floor or the tile under whatever held it.
    pub lay: At,
}

fn portable(kind: Kind) -> bool {
    !matches!(kind, Kind::Table | Kind::Shelf | Kind::Counter | Kind::Barrel | Kind::Chest)
}

/// Meals first, then other food, then goods.
fn rank(kind: Kind) -> u8 {
    if edible(kind) { 0 } else if kind.info().food { 1 } else { 2 }
}

fn household_ware(kind: Kind) -> bool {
    matches!(kind, Kind::Cup | Kind::Basket | Kind::Bowl | Kind::Lamp)
}

impl Living {
    /// One portable thing lying at `from` that is not the thief's goes into the hands of `thief`, unpaid: the best of
    /// what they can reach or see from where they stand. A step or two to it is part of the deed; what lies on another
    /// level or behind a wall is safe from them.
    pub(crate) fn taken(&mut self, world: &World, from: PlaceId, thief: &Stand, sight: &Sight) -> Option<Taken> {
        world.places.get(from.index())?;
        let by = thief.who;
        let (_, id) = self
            .things
            .ids()
            .into_iter()
            .filter_map(|id| {
                let t = self.things.get(id)?;
                let here = lies_at(world, &self.things, id) == Some(from);
                let there = || reachable(world, &self.things, thief, id) || !shut_in(&self.things, id) && sight.sees_root(thief, self.things.root(id));
                (here && portable(t.kind) && t.owner != Owner::Person(by) && self.things.contents(id).is_empty() && there()).then_some((rank(t.kind), id))
            })
            .min()?;
        let was = *self.things.get(id)?;
        let lay = self.things.root(id);
        let moved = self.lift_one(id, by)?;
        self.ledger.record_taken(moved, 1, was.owner, by);
        Some(Taken { kind: was.kind, qty: 1, owner: was.owner, lay })
    }

    /// One piece of food, or else a household thing to spare, given for nothing: from the giver's hands, or fetched for
    /// it from anywhere in their home.
    pub(crate) fn hand_over(&mut self, world: &World, from: PersonId, to: PersonId, _day: u32) -> Option<Kind> {
        let home = world.people.get(from.index())?.home;
        world.people.get(to.index())?;
        let near = |l: &Living, id: ThingId| l.things.root(id) == At::Held(from) || lies_at(world, &l.things, id) == Some(home);
        let own = |l: &Living, kind: Kind| {
            l.things.ids().into_iter().filter(|&i| l.things.get(i).is_some_and(|t| t.kind == kind && t.owner == Owner::Person(from))).count()
        };
        let found = self
            .things
            .ids()
            .into_iter()
            .filter(|&id| {
                let Some(t) = self.things.get(id) else { return false };
                if !near(self, id) || !self.things.contents(id).is_empty() {
                    return false;
                }
                let mine = t.owner == Owner::Person(from);
                (edible(t.kind) && (mine || t.owner == Owner::Place(home))) || (mine && household_ware(t.kind) && own(self, t.kind) >= 2)
            })
            .min_by_key(|&id| (self.things.get(id).map_or(2, |t| rank(t.kind)), id))?;
        let was = *self.things.get(found)?;
        let moved = self.lift_one(found, to)?;
        self.ledger.record_move(moved, 1, was.owner, Owner::Person(to));
        Some(was.kind)
    }

    /// A tool `who` works with is worn to the end.
    pub(crate) fn breaks(&mut self, who: PersonId) -> Option<Kind> {
        let (id, kind) = self
            .things
            .held_by(who)
            .into_iter()
            .filter_map(|id| self.things.get(id).map(|t| (id, *t)))
            .find(|(_, t)| t.kind.info().tool && t.condition > 0)
            .map(|(id, t)| (id, t.kind))?;
        self.things.wear(id, 100);
        Some(kind)
    }

    /// One of a thing into `by`'s hands and ownership, out of a shut chest if need be.
    fn lift_one(&mut self, id: ThingId, by: PersonId) -> Option<ThingId> {
        let closed = self.closed_around(id)?;
        for &c in &closed {
            let _ = self.things.set_open(c, true);
        }
        let one = self.take_one(id, by);
        for &c in &closed {
            let _ = self.things.set_open(c, false);
        }
        let one = one?;
        self.things.set_owner(one, Owner::Person(by)).ok()?;
        Some(one)
    }
}
