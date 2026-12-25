//! Things: the authoritative store of physical objects with identity.
//!
//! A thing has a kind, a place (on the map, on a floor, inside or on another
//! thing, or in a person's hands), a quantity, a condition and an owner.
//! Every move is checked: no cycles, no overfull containers, no entry into a
//! closed container. Quantities are conserved by splits and merges and fall
//! only through `consume`. The contents index is a cache rebuilt from `at`;
//! it is never part of the digest or of the encoding.

use crate::built::{tile_of, units_of_tile, Rect};
use crate::items::{Holdings, Item, Kind as ItemKind};
use crate::{PlaceKind, Pos, World};
use kernel::hash::Hash64;
use kernel::id::{PersonId, PlaceId};
use std::collections::BTreeMap;

/// Identifies one thing. Ids are handed out in order and never reused.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ThingId(pub u32);

/// What a thing is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Kind {
    Table,
    Shelf,
    Counter,
    Barrel,
    Chest,
    Basket,
    Bowl,
    Cup,
    Loaf,
    Stew,
    Grain,
    Flour,
    Seed,
    Wood,
    Plank,
    Axe,
    Saw,
    Hammer,
    Spade,
    Notebook,
    Key,
    Lamp,
}

/// What a thing is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Material {
    Wood,
    Iron,
    Clay,
    Cloth,
    Paper,
    Food,
    Grain,
}

/// The fixed properties of a kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KindInfo {
    pub container: bool,
    pub surface: bool,
    /// How many things it holds directly, whether inside or on top.
    pub capacity: u16,
    pub stacks: bool,
    pub openable: bool,
    pub tool: bool,
    pub food: bool,
    pub material: Material,
}

/// The `room`, `surface` and `opens` lines of every kind of thing, read once from the graph of the world
/// and kept in the order of `ALL_KINDS`; none for a kind the files do not know.
fn file_lines() -> &'static [(Option<u16>, bool, bool)] {
    static LINES: std::sync::OnceLock<Vec<(Option<u16>, bool, bool)>> = std::sync::OnceLock::new();
    LINES.get_or_init(|| {
        let g = worldgraph::graph();
        ALL_KINDS
            .iter()
            .map(|k| match g.named("thing", k.graph_name()) {
                Some(worldgraph::Named::Concept(n)) => {
                    (g.number(n, "room").map(|r| u16::try_from(r).unwrap_or(u16::MAX)), g.yes(n, "surface"), g.yes(n, "opens"))
                }
                _ => (None, false, false),
            })
            .collect()
    })
}

const ALL_KINDS: [Kind; 22] = [
    Kind::Table,
    Kind::Shelf,
    Kind::Counter,
    Kind::Barrel,
    Kind::Chest,
    Kind::Basket,
    Kind::Bowl,
    Kind::Cup,
    Kind::Loaf,
    Kind::Stew,
    Kind::Grain,
    Kind::Flour,
    Kind::Seed,
    Kind::Wood,
    Kind::Plank,
    Kind::Axe,
    Kind::Saw,
    Kind::Hammer,
    Kind::Spade,
    Kind::Notebook,
    Kind::Key,
    Kind::Lamp,
];

impl Kind {
    fn from_u8(v: u8) -> Option<Kind> {
        ALL_KINDS.get(v as usize).copied()
    }
}

mod kindinfo;
#[allow(unused_imports)]
use kindinfo::*;


/// Where a thing is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum At {
    /// On a map tile outdoors.
    Tile(Pos),
    /// On a level of a building, at a position in units (1/256 of a tile, the map's own measure).
    Floor { place: PlaceId, level: i8, x: i32, y: i32 },
    /// Inside a container.
    In(ThingId),
    /// On top of a surface.
    On(ThingId),
    /// In a person's hands.
    Held(PersonId),
}

/// Who a thing belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Owner {
    Nobody,
    Person(PersonId),
    Place(PlaceId),
}

/// One thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Thing {
    pub id: ThingId,
    pub kind: Kind,
    pub at: At,
    pub qty: u16,
    /// 100 is new, 0 is ruined.
    pub condition: u8,
    pub owner: Owner,
    pub open: bool,
}

/// Why a change was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refuse {
    Missing,
    Cycle,
    NotContainer,
    NotSurface,
    Closed,
    /// No room, a stack that would overflow, or removing a thing that still holds others.
    Full,
    NotStackable,
    TooFew,
    Different,
}

/// The store. Slot `i` holds the thing with id `i`, or `None` once removed.
#[derive(Clone, Debug, Default)]
pub struct Things {
    slots: Vec<Option<Thing>>,
    /// Parent id to children, kept sorted. A cache of `at`.
    index: BTreeMap<u32, Vec<u32>>,
    /// Place and level to the things standing directly on its floor, kept sorted. A cache of `at`.
    floors: BTreeMap<(u32, i8), Vec<u32>>,
}

/// Takes an id into the list of a key of a cache.
fn enter<K: Ord>(cache: &mut BTreeMap<K, Vec<u32>>, key: K, id: u32) {
    let v = cache.entry(key).or_default();
    if let Err(i) = v.binary_search(&id) {
        v.insert(i, id);
    }
}

/// Takes an id out of the list of a key of a cache; a list left empty goes.
fn leave<K: Ord>(cache: &mut BTreeMap<K, Vec<u32>>, key: K, id: u32) {
    if let Some(v) = cache.get_mut(&key) {
        if let Ok(i) = v.binary_search(&id) {
            v.remove(i);
        }
        if v.is_empty() {
            cache.remove(&key);
        }
    }
}

fn parent(at: At) -> Option<ThingId> {
    match at {
        At::In(p) | At::On(p) => Some(p),
        _ => None,
    }
}

impl Things {
    pub fn new() -> Things {
        Things::default()
    }

    fn slot(&self, id: ThingId) -> Option<&Thing> {
        self.slots.get(id.0 as usize).and_then(|s| s.as_ref())
    }

    fn link(&mut self, id: ThingId, at: At) {
        if let Some(p) = parent(at) {
            enter(&mut self.index, p.0, id.0);
        } else if let At::Floor { place, level, .. } = at {
            enter(&mut self.floors, (place.0, level), id.0);
        }
    }

    fn unlink(&mut self, id: ThingId, at: At) {
        if let Some(p) = parent(at) {
            leave(&mut self.index, p.0, id.0);
        } else if let At::Floor { place, level, .. } = at {
            leave(&mut self.floors, (place.0, level), id.0);
        }
    }

    fn rebuild_index(&mut self) {
        self.index.clear();
        self.floors.clear();
        let all: Vec<(ThingId, At)> = self.slots.iter().flatten().map(|t| (t.id, t.at)).collect();
        for (id, at) in all {
            self.link(id, at);
        }
    }

    fn count_children(&self, id: ThingId) -> usize {
        self.index.get(&id.0).map_or(0, |v| v.len())
    }

    /// Whether `id` could sit at `to`, ignoring capacity of its current parent.
    fn check_dest(&self, id: Option<ThingId>, to: At) -> Result<(), Refuse> {
        let (p, on) = match to {
            At::In(p) => (p, false),
            At::On(p) => (p, true),
            _ => return Ok(()),
        };
        let pt = self.slot(p).ok_or(Refuse::Missing)?;
        let info = pt.kind.info();
        if on {
            if !info.surface {
                return Err(Refuse::NotSurface);
            }
        } else {
            if !info.container {
                return Err(Refuse::NotContainer);
            }
            if info.openable && !pt.open {
                return Err(Refuse::Closed);
            }
        }
        if let Some(id) = id {
            let mut cur = Some(p);
            while let Some(c) = cur {
                if c == id {
                    return Err(Refuse::Cycle);
                }
                cur = self.slot(c).and_then(|t| parent(t.at));
            }
            if self.slot(id).map(|t| t.at) == Some(to) {
                return Ok(());
            }
        }
        if self.count_children(p) >= info.capacity as usize {
            return Err(Refuse::Full);
        }
        Ok(())
    }

    pub fn spawn(&mut self, kind: Kind, at: At, qty: u16, owner: Owner) -> Result<ThingId, Refuse> {
        if qty == 0 {
            return Err(Refuse::TooFew);
        }
        if qty > 1 && !kind.info().stacks {
            return Err(Refuse::NotStackable);
        }
        self.check_dest(None, at)?;
        let id = ThingId(self.slots.len() as u32);
        self.slots.push(Some(Thing { id, kind, at, qty, condition: 100, owner, open: true }));
        self.link(id, at);
        Ok(id)
    }

    pub fn get(&self, id: ThingId) -> Option<&Thing> {
        self.slot(id)
    }

    /// Every live id, in id order.
    pub fn ids(&self) -> Vec<ThingId> {
        self.slots.iter().enumerate().filter(|(_, s)| s.is_some()).map(|(i, _)| ThingId(i as u32)).collect()
    }

    /// Things directly inside or on top of `id`, in id order.
    pub fn contents(&self, id: ThingId) -> Vec<ThingId> {
        self.index.get(&id.0).map_or_else(Vec::new, |v| v.iter().map(|&i| ThingId(i)).collect())
    }

    /// Things lying directly on a tile outdoors (not inside or on other things), in id order.
    pub fn at_tile(&self, p: Pos) -> Vec<ThingId> {
        self.slots.iter().flatten().filter(|t| t.at == At::Tile(p)).map(|t| t.id).collect()
    }

    /// Things standing directly on a level of a building inside a box of units (a cell, a room or the whole
    /// level), in id order.
    pub fn on_floor(&self, place: PlaceId, level: i8, within: Rect) -> Vec<ThingId> {
        let here = |&id: &ThingId| matches!(self.slot(id).map(|t| t.at), Some(At::Floor { x, y, .. }) if within.holds(x, y));
        self.floors.get(&(place.0, level)).into_iter().flatten().map(|&i| ThingId(i)).filter(here).collect()
    }

    pub fn held_by(&self, who: PersonId) -> Vec<ThingId> {
        self.slots.iter().flatten().filter(|t| t.at == At::Held(who)).map(|t| t.id).collect()
    }

    pub fn move_to(&mut self, id: ThingId, to: At) -> Result<(), Refuse> {
        let old = self.slot(id).ok_or(Refuse::Missing)?.at;
        self.check_dest(Some(id), to)?;
        if old != to {
            self.unlink(id, old);
            self.slots[id.0 as usize].as_mut().unwrap().at = to;
            self.link(id, to);
        }
        Ok(())
    }

    /// Takes `qty` off a stack into a new thing at `to`. `qty` must be less than the stack.
    pub fn split(&mut self, id: ThingId, qty: u16, to: At) -> Result<ThingId, Refuse> {
        let t = *self.slot(id).ok_or(Refuse::Missing)?;
        if !t.kind.info().stacks {
            return Err(Refuse::NotStackable);
        }
        if qty == 0 || qty >= t.qty {
            return Err(Refuse::TooFew);
        }
        self.check_dest(None, to)?;
        let nid = ThingId(self.slots.len() as u32);
        self.slots.push(Some(Thing { id: nid, qty, at: to, ..t }));
        self.slots[id.0 as usize].as_mut().unwrap().qty = t.qty - qty;
        self.link(nid, to);
        Ok(nid)
    }

    /// Pours `from` into `into`; both must be the same stackable kind, condition and owner.
    pub fn merge(&mut self, from: ThingId, into: ThingId) -> Result<(), Refuse> {
        let a = *self.slot(from).ok_or(Refuse::Missing)?;
        let b = *self.slot(into).ok_or(Refuse::Missing)?;
        if from == into || a.kind != b.kind || a.condition != b.condition || a.owner != b.owner {
            return Err(Refuse::Different);
        }
        if !a.kind.info().stacks {
            return Err(Refuse::NotStackable);
        }
        let sum = a.qty.checked_add(b.qty).ok_or(Refuse::Full)?;
        self.slots[into.0 as usize].as_mut().unwrap().qty = sum;
        self.unlink(from, a.at);
        self.slots[from.0 as usize] = None;
        Ok(())
    }

    /// Uses up `qty`; the thing is removed when none is left.
    pub fn consume(&mut self, id: ThingId, qty: u16) -> Result<(), Refuse> {
        let t = *self.slot(id).ok_or(Refuse::Missing)?;
        if qty == 0 || qty > t.qty {
            return Err(Refuse::TooFew);
        }
        if qty == t.qty {
            if self.count_children(id) > 0 {
                return Err(Refuse::Full);
            }
            self.unlink(id, t.at);
            self.slots[id.0 as usize] = None;
        } else {
            self.slots[id.0 as usize].as_mut().unwrap().qty = t.qty - qty;
        }
        Ok(())
    }

    pub fn wear(&mut self, id: ThingId, by: u8) {
        if let Some(Some(t)) = self.slots.get_mut(id.0 as usize) {
            t.condition = t.condition.saturating_sub(by);
        }
    }

    pub fn set_owner(&mut self, id: ThingId, owner: Owner) -> Result<(), Refuse> {
        match self.slots.get_mut(id.0 as usize) {
            Some(Some(t)) => {
                t.owner = owner;
                Ok(())
            }
            _ => Err(Refuse::Missing),
        }
    }

    /// Opens or closes a thing; only openable kinds can be set.
    pub fn set_open(&mut self, id: ThingId, open: bool) -> Result<(), Refuse> {
        match self.slots.get_mut(id.0 as usize) {
            Some(Some(t)) if t.kind.info().openable => {
                t.open = open;
                Ok(())
            }
            Some(Some(_)) => Err(Refuse::NotContainer),
            _ => Err(Refuse::Missing),
        }
    }

    /// The non-parent place a thing ultimately sits at. A missing thing gives the origin tile.
    pub fn root(&self, id: ThingId) -> At {
        let mut cur = id;
        for _ in 0..=self.slots.len() {
            match self.slot(cur) {
                None => break,
                Some(t) => match parent(t.at) {
                    Some(p) => cur = p,
                    None => return t.at,
                },
            }
        }
        At::Tile(Pos::default())
    }

    pub fn total(&self, kind: Kind) -> u32 {
        self.slots.iter().flatten().filter(|t| t.kind == kind).map(|t| t.qty as u32).sum()
    }

    pub fn check(&self) -> Result<(), &'static str> {
        let n = self.slots.len();
        let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
        for (i, s) in self.slots.iter().enumerate() {
            let Some(t) = s else { continue };
            if t.id.0 as usize != i {
                return Err("id does not match slot");
            }
            if t.qty == 0 {
                return Err("zero quantity");
            }
            if t.qty > 1 && !t.kind.info().stacks {
                return Err("quantity of a non-stackable");
            }
            if let Some(p) = parent(t.at) {
                let pt = self.slot(p).ok_or("parent missing")?;
                let info = pt.kind.info();
                match t.at {
                    At::In(_) if !info.container => return Err("inside a non-container"),
                    At::On(_) if !info.surface => return Err("on a non-surface"),
                    _ => {}
                }
                *counts.entry(p.0).or_default() += 1;
                let mut cur = p;
                for _ in 0..=n {
                    if cur == t.id {
                        return Err("cycle");
                    }
                    match self.slot(cur).and_then(|x| parent(x.at)) {
                        Some(q) => cur = q,
                        None => break,
                    }
                }
                if cur == t.id {
                    return Err("cycle");
                }
            }
        }
        for (p, c) in &counts {
            let cap = self.slot(ThingId(*p)).map_or(0, |t| t.kind.info().capacity);
            if *c > cap as usize {
                return Err("over capacity");
            }
        }
        let mut fresh = self.clone();
        fresh.rebuild_index();
        if fresh.index != self.index || fresh.floors != self.floors {
            return Err("contents index is stale");
        }
        Ok(())
    }

}

mod save;
#[allow(unused_imports)]
use save::*;


/// Where a person stands, as a position in units (1/256 of a tile, the map's own measure): in a building when
/// `place` is set, on its level `level`; else outdoors, where `level` is 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stand {
    pub who: PersonId,
    pub place: Option<PlaceId>,
    pub level: i8,
    pub x: i32,
    pub y: i32,
}

impl Stand {
    /// Outdoors, in the middle of a tile.
    pub const fn outdoors(who: PersonId, tile: Pos) -> Stand {
        let (x, y) = units_of_tile(tile);
        Stand { who, place: None, level: 0, x, y }
    }
    /// On a level of a building, at a position in units.
    pub const fn inside(who: PersonId, place: PlaceId, level: i8, x: i32, y: i32) -> Stand {
        Stand { who, place: Some(place), level, x, y }
    }
    /// The tile of the map the person stands over.
    pub const fn tile(&self) -> Pos {
        tile_of(self.x, self.y)
    }
}

/// What an operation takes: one thing with a quantity, or a count of an item a person holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lot {
    Thing(ThingId, u16),
    Count(Item, u16),
}

/// One operation on items, as the game asks for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Operation {
    Drop(Lot),
    Place(Lot, At),
    Give(Lot, PersonId),
    Store(Lot, PlaceId),
    Equip(Lot),
    Use(Lot),
    Consume(Lot),
    Take(Lot),
}

/// What a check reads: the things of the town, and every person's holdings indexed by `PersonId`.
#[derive(Clone, Copy, Debug)]
pub struct Stock<'a> {
    pub things: &'a Things,
    pub holds: &'a [Holdings],
}

/// Why a check refuses an operation. Carries the id the game needs to word it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    Missing,
    NotHeld,
    NotYours,
    OutOfReach,
    NoTaker,
    NotAStore,
    Closed(ThingId),
    Ruined(ThingId),
    TooFew,
    NotUsable,
    NotFood,
    NotEquippable,
    /// A storage refusal from `Things`, passed on as it is.
    Refused(Refuse),
}

mod rules;
#[allow(unused_imports)]
pub use rules::*;

#[cfg(test)]
mod floor_tests;
#[cfg(test)]
mod tests;
