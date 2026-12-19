//! Things: the authoritative store of physical objects with identity.
//!
//! A thing has a kind, a place (on the map, in a room, inside or on another
//! thing, or in a person's hands), a quantity, a condition and an owner.
//! Every move is checked: no cycles, no overfull containers, no entry into a
//! closed container. Quantities are conserved by splits and merges and fall
//! only through `consume`. The contents index is a cache rebuilt from `at`;
//! it is never part of the digest or of the encoding.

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
    pub fn info(self) -> KindInfo {
        use Kind::*;
        let mut i = KindInfo {
            container: false,
            surface: false,
            capacity: 0,
            stacks: false,
            openable: false,
            tool: false,
            food: false,
            material: Material::Wood,
        };
        match self {
            Table | Counter => {
                i.surface = true;
                i.capacity = 8;
            }
            Shelf => {
                i.surface = true;
                i.capacity = 12;
            }
            Barrel => {
                i.container = true;
                i.openable = true;
                i.capacity = 8;
            }
            Chest => {
                i.container = true;
                i.openable = true;
                i.capacity = 12;
            }
            Basket => {
                i.container = true;
                i.capacity = 6;
                i.material = Material::Cloth;
            }
            Bowl => {
                i.container = true;
                i.capacity = 4;
                i.material = Material::Clay;
            }
            Cup => {
                i.container = true;
                i.capacity = 2;
                i.material = Material::Clay;
            }
            Loaf => {
                i.stacks = true;
                i.food = true;
                i.material = Material::Food;
            }
            Stew => {
                i.stacks = true;
                i.food = true;
                i.material = Material::Food;
            }
            Grain | Flour => {
                i.stacks = true;
                i.food = true;
                i.material = Material::Grain;
            }
            Seed => {
                i.stacks = true;
                i.material = Material::Grain;
            }
            Wood | Plank => i.stacks = true,
            Axe | Saw | Hammer | Spade => {
                i.tool = true;
                i.material = Material::Iron;
            }
            Notebook => i.material = Material::Paper,
            Key => i.material = Material::Iron,
            Lamp => i.material = Material::Clay,
        }
        // What a thing holds, whether things go on it and whether it can be shut are lines of its entry
        // in the files of the world; the rest of the properties stay with the code.
        if let Some(&(room, surface, opens)) = file_lines().get(self as usize) {
            if let Some(room) = room {
                i.capacity = room;
                i.surface = surface;
                i.openable = opens;
            }
        }
        i
    }

    /// The name the code gives the kind in `world/packs/core/game.txt` (list `thing`).
    pub const fn graph_name(self) -> &'static str {
        use Kind::*;
        match self {
            Table => "Table", Shelf => "Shelf", Counter => "Counter", Barrel => "Barrel", Chest => "Chest",
            Basket => "Basket", Bowl => "Bowl", Cup => "Cup", Loaf => "Loaf", Stew => "Stew", Grain => "Grain",
            Flour => "Flour", Seed => "Seed", Wood => "Wood", Plank => "Plank", Axe => "Axe", Saw => "Saw",
            Hammer => "Hammer", Spade => "Spade", Notebook => "Notebook", Key => "Key", Lamp => "Lamp",
        }
    }

    fn from_u8(v: u8) -> Option<Kind> {
        ALL_KINDS.get(v as usize).copied()
    }
}

/// Where a thing is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum At {
    /// On a map tile outdoors.
    Tile(Pos),
    /// On a tile of a room.
    Room(PlaceId, Pos),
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
            let v = self.index.entry(p.0).or_default();
            if let Err(i) = v.binary_search(&id.0) {
                v.insert(i, id.0);
            }
        }
    }

    fn unlink(&mut self, id: ThingId, at: At) {
        if let Some(p) = parent(at) {
            if let Some(v) = self.index.get_mut(&p.0) {
                if let Ok(i) = v.binary_search(&id.0) {
                    v.remove(i);
                }
                if v.is_empty() {
                    self.index.remove(&p.0);
                }
            }
        }
    }

    fn rebuild_index(&mut self) {
        self.index.clear();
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

    /// Things lying directly on a tile (not inside or on other things).
    pub fn at_tile(&self, place: Option<PlaceId>, p: Pos) -> Vec<ThingId> {
        self.slots
            .iter()
            .flatten()
            .filter(|t| match (t.at, place) {
                (At::Tile(q), None) => q == p,
                (At::Room(pl, q), Some(want)) => pl == want && q == p,
                _ => false,
            })
            .map(|t| t.id)
            .collect()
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
        if fresh.index != self.index {
            return Err("contents index is stale");
        }
        Ok(())
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.u32(self.slots.len() as u32);
        for t in self.slots.iter().flatten() {
            h.u32(t.id.0).u8(t.kind as u8);
            put_at(t.at, &mut |b| {
                h.u8(b);
            });
            h.u16(t.qty).u8(t.condition).u8(t.open as u8);
            put_owner(t.owner, &mut |b| {
                h.u8(b);
            });
        }
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&(self.slots.len() as u32).to_le_bytes());
        for s in &self.slots {
            match s {
                None => out.push(0),
                Some(t) => {
                    out.push(1);
                    out.push(t.kind as u8);
                    put_at(t.at, &mut |b| out.push(b));
                    out.extend_from_slice(&t.qty.to_le_bytes());
                    out.push(t.condition);
                    out.push(t.open as u8);
                    put_owner(t.owner, &mut |b| out.push(b));
                }
            }
        }
    }

    pub fn decode(b: &[u8]) -> Option<Things> {
        let mut r = Reader { b, i: 0 };
        let n = r.u32()? as usize;
        let mut things = Things::new();
        for i in 0..n {
            match r.u8()? {
                0 => things.slots.push(None),
                1 => {
                    let kind = Kind::from_u8(r.u8()?)?;
                    let at = match r.u8()? {
                        0 => At::Tile(Pos::new(r.i32()?, r.i32()?)),
                        1 => At::Room(PlaceId(r.u32()?), Pos::new(r.i32()?, r.i32()?)),
                        2 => At::In(ThingId(r.u32()?)),
                        3 => At::On(ThingId(r.u32()?)),
                        4 => At::Held(PersonId(r.u32()?)),
                        _ => return None,
                    };
                    let qty = r.u16()?;
                    let condition = r.u8()?;
                    let open = match r.u8()? {
                        0 => false,
                        1 => true,
                        _ => return None,
                    };
                    let owner = match r.u8()? {
                        0 => Owner::Nobody,
                        1 => Owner::Person(PersonId(r.u32()?)),
                        2 => Owner::Place(PlaceId(r.u32()?)),
                        _ => return None,
                    };
                    things.slots.push(Some(Thing { id: ThingId(i as u32), kind, at, qty, condition, owner, open }));
                }
                _ => return None,
            }
        }
        if r.i != b.len() {
            return None;
        }
        things.rebuild_index();
        things.check().ok()?;
        Some(things)
    }
}

fn put_at(at: At, f: &mut dyn FnMut(u8)) {
    let mut w = |v: &[u8]| v.iter().for_each(|&b| f(b));
    match at {
        At::Tile(p) => {
            w(&[0]);
            w(&p.x.to_le_bytes());
            w(&p.y.to_le_bytes());
        }
        At::Room(pl, p) => {
            w(&[1]);
            w(&pl.0.to_le_bytes());
            w(&p.x.to_le_bytes());
            w(&p.y.to_le_bytes());
        }
        At::In(t) => {
            w(&[2]);
            w(&t.0.to_le_bytes());
        }
        At::On(t) => {
            w(&[3]);
            w(&t.0.to_le_bytes());
        }
        At::Held(pe) => {
            w(&[4]);
            w(&pe.0.to_le_bytes());
        }
    }
}

fn put_owner(o: Owner, f: &mut dyn FnMut(u8)) {
    let mut w = |v: &[u8]| v.iter().for_each(|&b| f(b));
    match o {
        Owner::Nobody => w(&[0]),
        Owner::Person(p) => {
            w(&[1]);
            w(&p.0.to_le_bytes());
        }
        Owner::Place(p) => {
            w(&[2]);
            w(&p.0.to_le_bytes());
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.b.get(self.i..self.i + N)?;
        self.i += N;
        s.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take::<1>()?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.take()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take()?))
    }
}

/// Where a person stands: `place` is `None` outdoors; `tile` is in whole tiles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stand {
    pub who: PersonId,
    pub place: Option<PlaceId>,
    pub tile: Pos,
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

const REACH: i32 = 1;

fn near(a: Pos, b: Pos, d: i32) -> bool {
    (a.x - b.x).abs().max((a.y - b.y).abs()) <= d
}

/// Whether `who` can lay a hand on a thing: its root is within reach in the same
/// place, or it is held by `who`. Same rule as `town::handle::reachable`.
fn reachable(things: &Things, who: &Stand, id: ThingId) -> bool {
    match things.root(id) {
        At::Room(pl, p) => who.place == Some(pl) && near(p, who.tile, REACH),
        At::Tile(p) => who.place.is_none() && near(p, who.tile, REACH),
        At::Held(w) => w == who.who,
        _ => false,
    }
}

/// Whether `who` may take a thing: nobody owns it, or `who` owns it, or a place
/// owns it and it lies on one of its surfaces with `who` there.
fn may_take(things: &Things, who: &Stand, id: ThingId) -> bool {
    things.get(id).is_some_and(|t| match t.owner {
        Owner::Nobody => true,
        Owner::Person(p) => p == who.who,
        Owner::Place(pl) => who.place == Some(pl) && matches!(t.at, At::On(_)),
    })
}

/// The nearest closed container the thing is inside, if any.
fn hidden_by(things: &Things, id: ThingId) -> Option<ThingId> {
    let mut cur = things.get(id)?.at;
    for _ in 0..=things.slots.len() {
        match cur {
            At::In(p) => {
                let pt = things.get(p)?;
                if pt.kind.info().openable && !pt.open {
                    return Some(p);
                }
                cur = pt.at;
            }
            At::On(p) => cur = things.get(p)?.at,
            _ => return None,
        }
    }
    None
}

/// The closed container a thing would go into: itself, or one it is inside.
fn sealed(things: &Things, id: ThingId) -> Option<ThingId> {
    let t = things.get(id)?;
    if t.kind.info().openable && !t.open {
        Some(id)
    } else {
        hidden_by(things, id)
    }
}

/// Whether a place's own stock is the actor's to take where it lies: the actor works at that
/// place (`Person::work`) and stands inside it, and the thing lies in its room, inside a
/// container or on a surface. Such a keeper reaches their own stock from anywhere in the place.
fn keepers_stock(world: &World, things: &Things, who: &Stand, id: ThingId) -> bool {
    let Some(t) = things.get(id) else { return false };
    let Owner::Place(pl) = t.owner else { return false };
    let works = world.people.get(who.who.index()).is_some_and(|p| p.work == pl);
    works && who.place == Some(pl) && matches!(t.at, At::In(_) | At::On(_)) && matches!(things.root(id), At::Room(r, _) if r == pl)
}

/// The lot must be in the actor's hands; when `take` is set it may instead lie
/// within reach and be one the actor may take, or be the place's own stock kept by its
/// keeper (see `keepers_stock`). Counts are only ever in hands.
fn grip(world: &World, stock: &Stock<'_>, who: &Stand, lot: Lot, take: bool) -> Result<(), Reason> {
    match lot {
        Lot::Count(item, n) => {
            let have = stock.holds.get(who.who.index()).map_or(0, |h| h.count(item));
            if n == 0 {
                return Err(Reason::TooFew);
            }
            if have == 0 {
                return Err(Reason::NotHeld);
            }
            if have < n {
                return Err(Reason::TooFew);
            }
            Ok(())
        }
        Lot::Thing(id, n) => {
            let t = stock.things.get(id).ok_or(Reason::Missing)?;
            // A keeper opens their own place's closed container to take from it, so `Closed` does not refuse them.
            let keeps = take && keepers_stock(world, stock.things, who, id);
            match t.at {
                At::Held(h) if h == who.who => {}
                At::Held(_) => return Err(Reason::NotYours),
                _ if !take => return Err(Reason::NotHeld),
                _ if keeps => {}
                _ => {
                    if !reachable(stock.things, who, id) {
                        return Err(Reason::OutOfReach);
                    }
                    if !may_take(stock.things, who, id) {
                        return Err(Reason::NotYours);
                    }
                }
            }
            if !keeps {
                if let Some(c) = hidden_by(stock.things, id) {
                    return Err(Reason::Closed(c));
                }
            }
            if n == 0 || n > t.qty {
                return Err(Reason::TooFew);
            }
            Ok(())
        }
    }
}

/// Whether a thing may be set at `to`: a container or surface within reach that is not
/// sealed, or a tile or room spot within reach, or the actor's own hands.
fn place_ok(stock: &Stock<'_>, who: &Stand, to: At) -> Result<(), Reason> {
    match to {
        At::In(p) | At::On(p) => {
            stock.things.get(p).ok_or(Reason::Missing)?;
            if !reachable(stock.things, who, p) {
                return Err(Reason::OutOfReach);
            }
            match sealed(stock.things, p) {
                Some(c) => Err(Reason::Closed(c)),
                None => Ok(()),
            }
        }
        At::Room(pl, q) if who.place == Some(pl) && near(q, who.tile, REACH) => Ok(()),
        At::Tile(q) if who.place.is_none() && near(q, who.tile, REACH) => Ok(()),
        At::Held(w) if w == who.who => Ok(()),
        _ => Err(Reason::OutOfReach),
    }
}

/// A lot that can be equipped: a weapon or armour, or a tool that is not ruined.
fn equippable(stock: &Stock<'_>, lot: Lot) -> Result<(), Reason> {
    match lot {
        Lot::Count(item, _) => match item.kind() {
            ItemKind::Weapon | ItemKind::Armour => Ok(()),
            _ => Err(Reason::NotEquippable),
        },
        Lot::Thing(id, _) => {
            let t = stock.things.get(id).ok_or(Reason::Missing)?;
            if t.condition == 0 {
                Err(Reason::Ruined(id))
            } else if t.kind.info().tool {
                Ok(())
            } else {
                Err(Reason::NotEquippable)
            }
        }
    }
}

/// A lot that can be used up: food or a potion; goods are not usable, and a ruined thing is not.
fn usable(stock: &Stock<'_>, lot: Lot) -> Result<(), Reason> {
    match lot {
        Lot::Count(item, _) => match item.kind() {
            ItemKind::Food | ItemKind::Potion => Ok(()),
            ItemKind::Goods => Err(Reason::NotUsable),
            ItemKind::Weapon | ItemKind::Armour => Err(Reason::NotFood),
        },
        Lot::Thing(id, _) => {
            let t = stock.things.get(id).ok_or(Reason::Missing)?;
            if t.condition == 0 {
                Err(Reason::Ruined(id))
            } else if t.kind.info().food {
                Ok(())
            } else {
                Err(Reason::NotFood)
            }
        }
    }
}

/// Whether two people in one room, two tiles apart in a straight line, have a counter
/// between them: a hand can pass over a counter, as speech does (fault W6). A wall or open
/// floor between does not count. Only the room's plan is read, and only when the line is straight.
fn across_counter(world: &World, place: PlaceId, a: Pos, b: Pos) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let straight = (dx == 0 && dy.abs() == 2) || (dy == 0 && dx.abs() == 2);
    if !straight || world.places.get(place.index()).is_none() {
        return false;
    }
    let mid = Pos::new(a.x + dx / 2, a.y + dy / 2);
    crate::rooms::lay(world, place).furniture.iter().any(|&(f, p)| p == mid && f == crate::rooms::Furn::Counter)
}

/// The most items of one kind a single take of a count yields from the land.
pub const MAX_TAKE: u16 = 4;

/// Whether the operation may run, and if not, why. Pure: it reads `world` and
/// `stock` and changes nothing. `others` are the other people standing about.
pub fn check(world: &World, stock: &Stock<'_>, who: Stand, others: &[Stand], op: &Operation) -> Result<(), Reason> {
    match *op {
        Operation::Drop(lot) => grip(world, stock, &who, lot, false),
        Operation::Place(lot, to) => {
            grip(world, stock, &who, lot, true)?;
            place_ok(stock, &who, to)
        }
        Operation::Give(lot, to) => {
            grip(world, stock, &who, lot, false)?;
            let taker = others.iter().any(|o| {
                o.who == to && o.who != who.who && o.place == who.place && (near(o.tile, who.tile, REACH) || who.place.is_some_and(|pl| across_counter(world, pl, who.tile, o.tile)))
            });
            if taker {
                Ok(())
            } else {
                Err(Reason::NoTaker)
            }
        }
        Operation::Store(lot, p) => {
            let place = world.places.get(p.index()).filter(|pl| pl.kind == PlaceKind::Store).ok_or(Reason::NotAStore)?;
            let at_door = who.place == Some(p) || (who.place.is_none() && place.entry.steps_to(who.tile) <= 1);
            if !at_door {
                return Err(Reason::OutOfReach);
            }
            grip(world, stock, &who, lot, false)
        }
        Operation::Equip(lot) => {
            grip(world, stock, &who, lot, false)?;
            equippable(stock, lot)
        }
        Operation::Use(lot) | Operation::Consume(lot) => {
            grip(world, stock, &who, lot, false)?;
            usable(stock, lot)
        }
        // A count taken is what the land yields (the spoils of a kill): it is not in hand yet, so
        // it is bounded, not held. Only a thing is taken from where it lies.
        Operation::Take(Lot::Count(_, n)) if n == 0 || n > MAX_TAKE => Err(Reason::TooFew),
        Operation::Take(Lot::Count(..)) => Ok(()),
        Operation::Take(lot) => grip(world, stock, &who, lot, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dig(t: &Things) -> u64 {
        let mut h = Hash64::new();
        t.digest(&mut h);
        h.finish()
    }

    const ROOM: At = At::Room(PlaceId(1), Pos { x: 2, y: 3 });

    #[test]
    fn table_with_things_and_a_move() {
        let mut t = Things::new();
        let who = PersonId(7);
        let table = t.spawn(Kind::Table, ROOM, 1, Owner::Place(PlaceId(1))).unwrap();
        let bowl = t.spawn(Kind::Bowl, At::On(table), 1, Owner::Nobody).unwrap();
        let loaf = t.spawn(Kind::Loaf, At::On(table), 1, Owner::Person(who)).unwrap();
        let book = t.spawn(Kind::Notebook, At::On(table), 1, Owner::Nobody).unwrap();
        assert_eq!(t.contents(table), vec![bowl, loaf, book]);
        assert_eq!(t.at_tile(Some(PlaceId(1)), Pos::new(2, 3)), vec![table]);
        assert_eq!(t.root(loaf), ROOM);
        t.move_to(loaf, At::Held(who)).unwrap();
        assert_eq!(t.contents(table), vec![bowl, book]);
        assert_eq!(t.held_by(who), vec![loaf]);
        assert_eq!(t.get(loaf).unwrap().owner, Owner::Person(who));
        assert_eq!(t.root(loaf), At::Held(who));
        // Moving the table carries what is on it.
        t.move_to(table, At::Tile(Pos::new(9, 9))).unwrap();
        assert_eq!(t.root(bowl), At::Tile(Pos::new(9, 9)));
        t.check().unwrap();
    }

    #[test]
    fn refusals() {
        let mut t = Things::new();
        let basket = t.spawn(Kind::Basket, ROOM, 1, Owner::Nobody).unwrap();
        let cup = t.spawn(Kind::Cup, At::In(basket), 1, Owner::Nobody).unwrap();
        assert_eq!(t.move_to(basket, At::In(cup)), Err(Refuse::Cycle));
        assert_eq!(t.move_to(basket, At::In(basket)), Err(Refuse::Cycle));
        t.spawn(Kind::Key, At::In(cup), 1, Owner::Nobody).unwrap();
        t.spawn(Kind::Key, At::In(cup), 1, Owner::Nobody).unwrap();
        assert_eq!(t.spawn(Kind::Key, At::In(cup), 1, Owner::Nobody), Err(Refuse::Full));
        let lamp = t.spawn(Kind::Lamp, ROOM, 1, Owner::Nobody).unwrap();
        assert_eq!(t.move_to(lamp, At::In(cup)), Err(Refuse::Full));
        assert_eq!(t.move_to(lamp, At::On(cup)), Err(Refuse::NotSurface));
        assert_eq!(t.move_to(lamp, At::In(lamp)), Err(Refuse::NotContainer));
        let chest = t.spawn(Kind::Chest, ROOM, 1, Owner::Nobody).unwrap();
        t.set_open(chest, false).unwrap();
        assert_eq!(t.move_to(lamp, At::In(chest)), Err(Refuse::Closed));
        t.set_open(chest, true).unwrap();
        t.move_to(lamp, At::In(chest)).unwrap();
        assert_eq!(t.set_open(lamp, false), Err(Refuse::NotContainer));
        assert_eq!(t.move_to(ThingId(99), ROOM), Err(Refuse::Missing));
        t.check().unwrap();
    }

    #[test]
    fn split_merge_consume() {
        let mut t = Things::new();
        let a = t.spawn(Kind::Grain, ROOM, 10, Owner::Nobody).unwrap();
        assert_eq!(t.spawn(Kind::Axe, ROOM, 2, Owner::Nobody), Err(Refuse::NotStackable));
        let b = t.split(a, 4, At::Tile(Pos::new(1, 1))).unwrap();
        assert_eq!((t.get(a).unwrap().qty, t.get(b).unwrap().qty), (6, 4));
        assert_eq!(t.total(Kind::Grain), 10);
        assert_eq!(t.split(a, 6, ROOM), Err(Refuse::TooFew));
        assert_eq!(t.split(a, 0, ROOM), Err(Refuse::TooFew));
        t.merge(b, a).unwrap();
        assert_eq!(t.total(Kind::Grain), 10);
        assert!(t.get(b).is_none());
        t.consume(a, 3).unwrap();
        assert_eq!(t.total(Kind::Grain), 7);
        assert_eq!(t.consume(a, 8), Err(Refuse::TooFew));
        t.consume(a, 7).unwrap();
        assert!(t.get(a).is_none());
        assert_eq!(t.total(Kind::Grain), 0);
        let c = t.spawn(Kind::Grain, ROOM, 1, Owner::Nobody).unwrap();
        assert_eq!(c, ThingId(2), "ids are never reused");
        let w = t.spawn(Kind::Wood, ROOM, 1, Owner::Nobody).unwrap();
        assert_eq!(t.merge(w, c), Err(Refuse::Different));
        t.check().unwrap();
    }

    fn build_random(seed: u64) -> (Things, [u32; 22]) {
        let mut t = Things::new();
        let mut expect = [0u32; 22];
        let places = [ROOM, At::Tile(Pos::new(0, 0)), At::Held(PersonId(1)), At::Held(PersonId(2))];
        for step in 0..5000u64 {
            let r = |k: u64, n: u32| kernel::draw_below(seed, 99, step, k, 0, n);
            let n = t.slots.len() as u32;
            let pick = ThingId(r(1, n.max(1)));
            let dest = match r(2, 6) {
                0 | 1 => places[r(3, 4) as usize],
                2 => At::In(ThingId(r(3, n.max(1)))),
                3 => At::On(ThingId(r(3, n.max(1)))),
                4 => At::In(ThingId(r(3, n.max(1)))),
                _ => places[0],
            };
            match r(0, 7) {
                0 | 1 => {
                    let kind = ALL_KINDS[r(4, 22) as usize];
                    let q = 1 + r(5, 9) as u16;
                    let q = if kind.info().stacks { q } else { 1 };
                    if t.spawn(kind, dest, q, Owner::Nobody).is_ok() {
                        expect[kind as usize] += q as u32;
                    }
                }
                2 | 3 => {
                    let _ = t.move_to(pick, dest);
                }
                4 => {
                    let _ = t.split(pick, 1 + r(5, 5) as u16, dest);
                }
                5 => {
                    let other = ThingId(r(6, n.max(1)));
                    let _ = t.merge(pick, other);
                }
                _ => {
                    let q = 1 + r(5, 3) as u16;
                    if let Some(k) = t.get(pick).map(|x| x.kind) {
                        if t.consume(pick, q).is_ok() {
                            expect[k as usize] -= q as u32;
                        }
                    }
                }
            }
            if step % 100 == 0 {
                t.check().unwrap();
            }
        }
        (t, expect)
    }

    #[test]
    fn random_operations_hold_invariants() {
        let (t, expect) = build_random(5);
        t.check().unwrap();
        for k in ALL_KINDS {
            assert_eq!(t.total(k), expect[k as usize], "{k:?}");
        }
        assert!(t.slots.iter().flatten().count() > 20);
    }

    #[test]
    fn digest_encode_and_cache() {
        let (t, _) = build_random(11);
        let mut bytes = Vec::new();
        t.encode(&mut bytes);
        let back = Things::decode(&bytes).unwrap();
        assert_eq!(dig(&t), dig(&back));
        let mut again = Vec::new();
        back.encode(&mut again);
        assert_eq!(bytes, again);
        let mut cleared = t.clone();
        cleared.index.clear();
        assert_eq!(dig(&t), dig(&cleared));
        cleared.rebuild_index();
        assert_eq!(dig(&t), dig(&cleared));
        assert!(cleared.check().is_ok());
        assert!(Things::decode(&bytes[..bytes.len() - 1]).is_none());
        let mut w = t.clone();
        w.wear(ThingId(0), 5);
        if w.get(ThingId(0)).is_some() {
            assert_ne!(dig(&t), dig(&w));
        }
    }

    use crate::{Map, Params, Place, Tile};

    /// Place 0 is a store with its door at (5, 7); place 1 is an inn with its door at (11, 7).
    fn town() -> World {
        let place = |id: u32, kind: PlaceKind, corner: Pos, entry: Pos| Place {
            id: PlaceId(id),
            kind,
            name: format!("place {id}"),
            corner,
            width: 3,
            height: 3,
            entry,
            indoor: true,
        };
        World {
            params: Params::default(),
            name: "test".to_string(),
            map: Map::new(16, Tile::Grass),
            places: vec![
                place(0, PlaceKind::Store, Pos::new(4, 4), Pos::new(5, 7)),
                place(1, PlaceKind::Tavern, Pos::new(10, 4), Pos::new(11, 7)),
            ],
            people: Vec::new(),
            bios: Vec::new(),
            lair: None,
            wild: Vec::new(),
            canon: Default::default(),
        }
    }

    /// Holdings for four people, with `n` of `item` held by person `who`.
    fn holds(who: u32, item: Item, n: u16) -> Vec<Holdings> {
        let mut v = vec![Holdings::default(); 4];
        v[who as usize].add(item, n);
        v
    }

    fn stand(who: u32, place: Option<u32>, x: i32, y: i32) -> Stand {
        Stand { who: PersonId(who), place: place.map(PlaceId), tile: Pos::new(x, y) }
    }

    #[test]
    fn check_refuses_a_give_to_nobody_in_reach() {
        let w = town();
        let things = Things::new();
        let h = holds(1, Item::Bread, 2);
        let stock = Stock { things: &things, holds: &h };
        let me = stand(1, None, 3, 3);
        let give = Operation::Give(Lot::Count(Item::Bread, 1), PersonId(2));
        assert_eq!(check(&w, &stock, me, &[], &give), Err(Reason::NoTaker));
        assert_eq!(check(&w, &stock, me, &[stand(2, None, 9, 9)], &give), Err(Reason::NoTaker));
        assert_eq!(check(&w, &stock, me, &[stand(2, Some(1), 4, 3)], &give), Err(Reason::NoTaker));
        assert_eq!(check(&w, &stock, me, &[stand(2, None, 4, 4)], &give), Ok(()));
        let two = Operation::Give(Lot::Count(Item::Bread, 3), PersonId(2));
        assert_eq!(check(&w, &stock, me, &[stand(2, None, 4, 4)], &two), Err(Reason::TooFew));
    }

    #[test]
    fn check_allows_a_give_across_a_counter() {
        let w = town();
        let things = Things::new();
        let h = holds(1, Item::Bread, 2);
        let stock = Stock { things: &things, holds: &h };
        let give = Operation::Give(Lot::Count(Item::Bread, 1), PersonId(2));
        // The inn's counter is the row y = 2: the keeper stands behind it at (2, 1), the player in front at (2, 3).
        assert_eq!(check(&w, &stock, stand(1, Some(1), 2, 3), &[stand(2, Some(1), 2, 1)], &give), Ok(()));
        // A wall between them, or open floor, still refuses: the tile between is no counter.
        assert_eq!(check(&w, &stock, stand(1, Some(1), 2, 1), &[stand(2, Some(1), 2, -1)], &give), Err(Reason::NoTaker));
        assert_eq!(check(&w, &stock, stand(1, Some(1), 6, 3), &[stand(2, Some(1), 8, 3)], &give), Err(Reason::NoTaker));
        // Two tiles apart but not in a straight line: no counter can be between them.
        assert_eq!(check(&w, &stock, stand(1, Some(1), 2, 3), &[stand(2, Some(1), 4, 1)], &give), Err(Reason::NoTaker));
    }

    #[test]
    fn check_refuses_goods_to_use() {
        let w = town();
        let things = Things::new();
        let mut h = holds(1, Item::Hide, 1);
        h[1].add(Item::Knife, 1);
        h[1].add(Item::Bread, 1);
        let stock = Stock { things: &things, holds: &h };
        let me = stand(1, None, 3, 3);
        assert_eq!(check(&w, &stock, me, &[], &Operation::Use(Lot::Count(Item::Hide, 1))), Err(Reason::NotUsable));
        assert_eq!(check(&w, &stock, me, &[], &Operation::Use(Lot::Count(Item::Knife, 1))), Err(Reason::NotFood));
        assert_eq!(check(&w, &stock, me, &[], &Operation::Use(Lot::Count(Item::Bread, 1))), Ok(()));
    }

    #[test]
    fn check_refuses_ruined_food_to_eat() {
        let w = town();
        let mut things = Things::new();
        let loaf = things.spawn(Kind::Loaf, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
        let cup = things.spawn(Kind::Cup, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
        let h = vec![Holdings::default(); 4];
        let me = stand(1, None, 3, 3);
        let eat = Operation::Consume(Lot::Thing(loaf, 1));
        {
            let stock = Stock { things: &things, holds: &h };
            assert_eq!(check(&w, &stock, me, &[], &eat), Ok(()));
            assert_eq!(check(&w, &stock, me, &[], &Operation::Consume(Lot::Thing(cup, 1))), Err(Reason::NotFood));
        }
        things.wear(loaf, 100);
        let stock = Stock { things: &things, holds: &h };
        assert_eq!(check(&w, &stock, me, &[], &eat), Err(Reason::Ruined(loaf)));
    }

    #[test]
    fn check_refuses_a_store_away_from_its_door() {
        let w = town();
        let things = Things::new();
        let h = holds(1, Item::Meat, 2);
        let stock = Stock { things: &things, holds: &h };
        let store = Operation::Store(Lot::Count(Item::Meat, 1), PlaceId(0));
        let outside = stand(1, None, 20, 20);
        assert_eq!(check(&w, &stock, outside, &[], &store), Err(Reason::OutOfReach));
        assert_eq!(check(&w, &stock, stand(1, None, 5, 7), &[], &store), Ok(()));
        assert_eq!(check(&w, &stock, stand(1, Some(0), 5, 5), &[], &store), Ok(()));
        assert_eq!(check(&w, &stock, stand(1, Some(1), 11, 7), &[], &store), Err(Reason::OutOfReach));
        let inn = Operation::Store(Lot::Count(Item::Meat, 1), PlaceId(1));
        assert_eq!(check(&w, &stock, stand(1, None, 11, 7), &[], &inn), Err(Reason::NotAStore));
        assert_eq!(check(&w, &stock, stand(1, None, 5, 7), &[], &Operation::Store(Lot::Count(Item::Meat, 1), PlaceId(9))), Err(Reason::NotAStore));
    }

    #[test]
    fn check_refuses_a_take_from_a_closed_chest() {
        let w = town();
        let mut things = Things::new();
        let room = At::Room(PlaceId(1), Pos::new(11, 8));
        let chest = things.spawn(Kind::Chest, room, 1, Owner::Nobody).unwrap();
        let cup = things.spawn(Kind::Cup, At::In(chest), 1, Owner::Nobody).unwrap();
        things.set_open(chest, false).unwrap();
        let h = vec![Holdings::default(); 4];
        let me = stand(1, Some(1), 11, 9);
        let take = Operation::Take(Lot::Thing(cup, 1));
        {
            let stock = Stock { things: &things, holds: &h };
            assert_eq!(check(&w, &stock, me, &[], &take), Err(Reason::Closed(chest)));
            assert_eq!(check(&w, &stock, me, &[], &Operation::Take(Lot::Thing(chest, 1))), Ok(()));
        }
        things.set_open(chest, true).unwrap();
        let stock = Stock { things: &things, holds: &h };
        assert_eq!(check(&w, &stock, me, &[], &take), Ok(()));
    }

    /// Person 0 works at the inn (place 1), person 1 at the store (place 0); nobody else has a record.
    fn keeper_town() -> World {
        use crate::{Activity, Look, Person, Sheet, Skill, Slot, Temperament, Tension};
        use kernel::Unit;
        let person = |id: u32, work: u32| Person {
            id: PersonId(id),
            name: String::new(),
            trade: String::new(),
            age: 30,
            look: Look::default(),
            temperament: Temperament { openness: Unit::HALF, discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF },
            home: PlaceId(work),
            work: PlaceId(work),
            routine: vec![Slot { minute: 0, activity: Activity::Work, place: PlaceId(work) }],
            rest: Tension::ZERO,
            sheet: Sheet::new([5; 7], [Skill::Read, Skill::Speak, Skill::Charm]),
            character: crate::Character::MID,
        };
        let mut w = town();
        w.people = vec![person(0, 1), person(1, 0)];
        w
    }

    /// The inn's barrel of grain, owned by the inn, in its room.
    fn inn_barrel() -> (Things, ThingId, ThingId) {
        let mut things = Things::new();
        let barrel = things.spawn(Kind::Barrel, At::Room(PlaceId(1), Pos::new(11, 8)), 1, Owner::Place(PlaceId(1))).unwrap();
        let grain = things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Place(PlaceId(1))).unwrap();
        (things, barrel, grain)
    }

    #[test]
    fn a_keeper_takes_the_places_stock_from_a_barrel() {
        let w = keeper_town();
        let (things, _, grain) = inn_barrel();
        let h = vec![Holdings::default(); 4];
        let stock = Stock { things: &things, holds: &h };
        let take = Operation::Take(Lot::Thing(grain, 2));
        // The keeper stands inside the inn, far from the barrel: the stock is theirs wherever they stand there.
        assert_eq!(check(&w, &stock, stand(0, Some(1), 3, 3), &[], &take), Ok(()));
        // Outside the inn the keeper cannot reach it.
        assert_eq!(check(&w, &stock, stand(0, None, 11, 9), &[], &take), Err(Reason::OutOfReach));
    }

    #[test]
    fn a_keeper_takes_from_a_closed_barrel_of_their_place() {
        let w = keeper_town();
        let (mut things, barrel, grain) = inn_barrel();
        things.set_open(barrel, false).unwrap();
        let h = vec![Holdings::default(); 4];
        let take = Operation::Take(Lot::Thing(grain, 2));
        let stock = Stock { things: &things, holds: &h };
        assert_eq!(check(&w, &stock, stand(0, Some(1), 3, 3), &[], &take), Ok(()));
        // A stranger is refused by ownership before the lid is read.
        assert_eq!(check(&w, &stock, stand(9, Some(1), 11, 9), &[], &take), Err(Reason::NotYours));
        // The worker of another place is refused the same way.
        assert_eq!(check(&w, &stock, stand(1, Some(1), 11, 9), &[], &take), Err(Reason::NotYours));
    }

    #[test]
    fn a_closed_container_of_another_owner_still_refuses() {
        let w = keeper_town();
        let mut things = Things::new();
        let room = At::Room(PlaceId(1), Pos::new(11, 8));
        let chest = things.spawn(Kind::Chest, room, 1, Owner::Person(PersonId(0))).unwrap();
        let cup = things.spawn(Kind::Cup, At::In(chest), 1, Owner::Person(PersonId(0))).unwrap();
        things.set_open(chest, false).unwrap();
        let h = vec![Holdings::default(); 4];
        let stock = Stock { things: &things, holds: &h };
        // The keeper owns this chest, not the place: the lid is not theirs to open for the place's stock.
        assert_eq!(check(&w, &stock, stand(0, Some(1), 11, 9), &[], &Operation::Take(Lot::Thing(cup, 1))), Err(Reason::Closed(chest)));
    }

    #[test]
    fn a_stranger_may_not() {
        let w = keeper_town();
        let (things, _, grain) = inn_barrel();
        let h = vec![Holdings::default(); 4];
        let stock = Stock { things: &things, holds: &h };
        let take = Operation::Take(Lot::Thing(grain, 2));
        // Person 9 has no record in the town: standing in the inn within reach, still not theirs.
        assert_eq!(check(&w, &stock, stand(9, Some(1), 11, 9), &[], &take), Err(Reason::NotYours));
    }

    #[test]
    fn a_worker_of_another_place_may_not() {
        let w = keeper_town();
        let (things, _, grain) = inn_barrel();
        let h = vec![Holdings::default(); 4];
        let stock = Stock { things: &things, holds: &h };
        let take = Operation::Take(Lot::Thing(grain, 2));
        // Person 1 works at the store, and stands in the inn within reach of the barrel.
        assert_eq!(check(&w, &stock, stand(1, Some(1), 11, 9), &[], &take), Err(Reason::NotYours));
    }

    #[test]
    fn check_refuses_what_another_person_holds() {
        let w = town();
        let mut things = Things::new();
        let loaf = things.spawn(Kind::Loaf, At::Held(PersonId(2)), 1, Owner::Nobody).unwrap();
        let mine = things.spawn(Kind::Loaf, At::Held(PersonId(1)), 1, Owner::Nobody).unwrap();
        let h = vec![Holdings::default(); 4];
        let stock = Stock { things: &things, holds: &h };
        let me = stand(1, Some(1), 11, 8);
        let other = stand(3, Some(1), 11, 8);
        let theirs = Lot::Thing(loaf, 1);
        assert_eq!(check(&w, &stock, me, &[other], &Operation::Give(theirs, PersonId(3))), Err(Reason::NotYours));
        assert_eq!(check(&w, &stock, me, &[other], &Operation::Drop(theirs)), Err(Reason::NotYours));
        assert_eq!(check(&w, &stock, me, &[other], &Operation::Take(theirs)), Err(Reason::NotYours));
        assert_eq!(check(&w, &stock, me, &[other], &Operation::Drop(Lot::Thing(mine, 1))), Ok(()));
        assert_eq!(check(&w, &stock, me, &[other], &Operation::Give(Lot::Thing(mine, 1), PersonId(3))), Ok(()));
    }

    #[test]
    fn check_is_pure_over_seeded_random_states() {
        let w = town();
        for seed in 0..8u64 {
            let (things, _) = build_random(seed);
            let n = things.slots.len() as u32;
            let h: Vec<Holdings> = (0..4u64)
                .map(|p| {
                    let mut x = Holdings::default();
                    for (i, item) in Item::ALL.into_iter().enumerate() {
                        x.add(item, kernel::draw_below(seed, 98, p, i as u64, 0, 3) as u16);
                    }
                    x
                })
                .collect();
            let before = dig(&things);
            let stock = Stock { things: &things, holds: &h };
            for step in 0..300u64 {
                let r = |k: u64, m: u32| kernel::draw_below(seed, 97, step, k, 0, m);
                let who = Stand {
                    who: PersonId(r(0, 4)),
                    place: if r(1, 3) == 0 { None } else { Some(PlaceId(r(2, 2))) },
                    tile: Pos::new(r(3, 16) as i32, r(4, 16) as i32),
                };
                let other = Stand { who: PersonId(r(5, 4)), place: who.place, tile: Pos::new(r(6, 16) as i32, r(7, 16) as i32) };
                let lot = if r(8, 2) == 0 {
                    Lot::Thing(ThingId(r(9, n.max(1))), 1 + r(10, 3) as u16)
                } else {
                    Lot::Count(Item::ALL[r(11, 10) as usize], r(12, 4) as u16)
                };
                let to = match r(13, 3) {
                    0 => At::Tile(Pos::new(r(14, 16) as i32, r(15, 16) as i32)),
                    1 => At::Room(PlaceId(r(14, 2)), Pos::new(r(15, 16) as i32, r(16, 16) as i32)),
                    _ => At::In(ThingId(r(14, n.max(1)))),
                };
                let op = match r(17, 8) {
                    0 => Operation::Drop(lot),
                    1 => Operation::Place(lot, to),
                    2 => Operation::Give(lot, PersonId(r(18, 4))),
                    3 => Operation::Store(lot, PlaceId(r(18, 3))),
                    4 => Operation::Equip(lot),
                    5 => Operation::Use(lot),
                    6 => Operation::Consume(lot),
                    _ => Operation::Take(lot),
                };
                let first = check(&w, &stock, who, &[other], &op);
                assert_eq!(first, check(&w, &stock, who, &[other], &op), "seed {seed} step {step}");
            }
            assert_eq!(dig(&things), before, "seed {seed}");
        }
    }
}
