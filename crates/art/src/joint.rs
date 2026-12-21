//! Joined pieces, one neighbour rule for all of them: fences, walls, roads, rivers and shores.
//!
//! Each kind is drawn from a 4-bit mask of its neighbours (`world::joint`: `NORTH`, `EAST`, `SOUTH`,
//! `WEST`). A side in the mask gets an arm that reaches the cell edge, so an end, a straight, a corner,
//! a T-joint and a crossing come from the same code and meet without gaps: the arm of one cell ends
//! where the arm of its neighbour begins. Corners need no eighth bit: a corner joins two sides.
//! Fences keep their own picture in `buildings` (posts, rails, gates, broken parts) and read the rule
//! from here.

use crate::buildings::{self, Part};
use crate::cell::{Cell, Dice};
use present::palette as p;
use world::joint::{EAST, MASKS, NORTH, SOUTH, WEST};
use std::collections::BTreeMap;
use std::rc::Rc;

/// The joined kinds of piece.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Fence,
    Road,
    Wall,
    River,
    Shore,
}

/// Every joined kind, in the order of the sheets.
pub const ALL: [Kind; 5] = [Kind::Fence, Kind::Road, Kind::Wall, Kind::River, Kind::Shore];

impl Kind {
    /// The name of the kind as the studio writes it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Fence => "fence",
            Kind::Road => "road",
            Kind::Wall => "wall",
            Kind::River => "river",
            Kind::Shore => "shore",
        }
    }
}

/// Whether the mask has this side.
fn has(mask: u8, side: u8) -> bool {
    mask & side != 0
}

/// Draws one cell of a joined kind for a mask, `size` pixels square. `seed` varies the detail.
pub fn draw(kind: Kind, mask: u8, seed: u64, size: i32) -> Cell {
    match kind {
        Kind::Fence => {
            let (n, e, s, w) = (has(mask, NORTH), has(mask, EAST), has(mask, SOUTH), has(mask, WEST));
            buildings::draw(Part::Fence { north: n, east: e, south: s, west: w }, seed, size)
        }
        Kind::Road => road(mask, seed, size),
        Kind::Wall => wall(mask, seed, size),
        Kind::River => river(mask, seed, size),
        Kind::Shore => shore(mask, seed, size),
    }
}

/// A gate in a fence line, by the mask of its fence neighbours (the same rule as the fence's): drawn
/// across an east-west line, turned when the line runs north to south (a join north or south and
/// none east or west).
pub fn gate(mask: u8, open: bool, seed: u64, size: i32) -> Cell {
    let cell = buildings::draw(if open { Part::GateOpen } else { Part::Gate }, seed, size);
    if (has(mask, NORTH) || has(mask, SOUTH)) && !has(mask, EAST) && !has(mask, WEST) {
        cell.transposed()
    } else {
        cell
    }
}

/// The sheet of a kind: one cell for each mask in `world::joint::MASKS`, in order. A fence adds
/// the gate closed and open, and two broken fences and two whole ones on a straight.
pub fn sheet(kind: Kind, seed: u64, size: i32) -> Vec<Cell> {
    let mut out: Vec<Cell> = MASKS.map(|m| draw(kind, m, seed, size)).collect();
    if kind == Kind::Fence {
        out.push(buildings::draw(Part::Gate, seed, size));
        out.push(buildings::draw(Part::GateOpen, seed, size));
        let straight = EAST | WEST;
        let broken: Vec<u64> = (1..).filter(|&s| buildings::fence_is_broken(s)).take(2).collect();
        let whole: Vec<u64> = (1..).filter(|&s| !buildings::fence_is_broken(s)).take(2).collect();
        for s in broken.into_iter().chain(whole) {
            out.push(draw(kind, straight, s, size));
        }
    }
    out
}

/// Most joint cells kept: when full, the oldest half is dropped.
const LIMIT: usize = 1024;

/// Joint cells kept by their key (kind, mask, seed, size). A key is drawn once and every later ask
/// returns the same cell; ages are counted by first use, so the cut is deterministic.
#[derive(Default)]
pub struct JointCache {
    cells: BTreeMap<(u8, u8, u64, i32), (u64, Rc<Cell>)>,
    next: u64,
    draws: usize,
}

impl JointCache {
    /// An empty cache.
    pub fn new() -> JointCache {
        JointCache::default()
    }

    /// The cell `draw(kind, mask, seed, size)`, drawn on the first ask only.
    pub fn get(&mut self, kind: Kind, mask: u8, seed: u64, size: i32) -> Rc<Cell> {
        let key = (kind as u8, mask, seed, size);
        let age = self.next;
        self.next += 1;
        if let Some(entry) = self.cells.get_mut(&key) {
            entry.0 = age;
            return entry.1.clone();
        }
        if self.cells.len() >= LIMIT {
            let mut ages: Vec<u64> = self.cells.values().map(|v| v.0).collect();
            ages.sort_unstable();
            let cut = ages[ages.len() / 2];
            self.cells.retain(|_, v| v.0 >= cut);
        }
        self.draws += 1;
        let cell = Rc::new(draw(kind, mask, seed, size));
        self.cells.insert(key, (age, cell.clone()));
        cell
    }

    /// How many draws have been made: one for each key drawn, never more.
    pub fn draws(&self) -> usize {
        self.draws
    }
}

/// The width of an arm: about three eighths of the cell, and even.
fn arm_width(s: i32) -> i32 {
    ((s * 3 / 8).max(2)) & !1
}

/// Paints an arm from the middle of the cell to one edge: a band `w` wide, centred.
fn arm(c: &mut Cell, side: u8, s: i32, w: i32, colour: u8) {
    let a = (s - w) / 2;
    match side {
        NORTH => c.rect(a, 0, w, a + w, colour),
        SOUTH => c.rect(a, a, w, s - a, colour),
        EAST => c.rect(a, a, s - a, w, colour),
        _ => c.rect(0, a, a + w, w, colour),
    }
}

/// The middle square where the arms meet; it is drawn whatever the mask, so a lone piece has one.
fn hub(c: &mut Cell, s: i32, w: i32, colour: u8) {
    let a = (s - w) / 2;
    c.rect(a, a, w, w, colour);
}

/// A dirt road: a worn path on grass, its arms to the joined sides.
fn road(mask: u8, seed: u64, s: i32) -> Cell {
    let (mut c, mut d) = (Cell::filled(s, s, p::GRASS), Dice::new(seed, 30));
    let w = arm_width(s);
    for side in [NORTH, EAST, SOUTH, WEST] {
        if has(mask, side) {
            arm(&mut c, side, s, w, p::PATH);
        }
    }
    hub(&mut c, s, w, p::PATH);
    for _ in 0..s / 4 {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        c.set(x, y, p::DIRT);
    }
    c
}

/// A stone wall between two plots: a band of stone with mortar dots, its arms to the joined sides.
fn wall(mask: u8, seed: u64, s: i32) -> Cell {
    let (mut c, mut d) = (Cell::filled(s, s, p::GRASS), Dice::new(seed, 31));
    let w = arm_width(s);
    for side in [NORTH, EAST, SOUTH, WEST] {
        if has(mask, side) {
            arm(&mut c, side, s, w, p::WALL);
        }
    }
    hub(&mut c, s, w, p::WALL);
    // Mortar: short lines across the stone, a little different in each cell.
    let a = (s - w) / 2;
    for k in 0..(s / 6).max(1) {
        let (x, y) = (a + d.below(w as u32), a + d.below(w as u32));
        c.set(x, y, p::WALL_ALT);
        if k % 2 == 0 {
            c.set(x + 1, y, p::ROCK_LIGHT);
        }
    }
    c
}

/// A river: water across the cell, with a bank of earth along each side that is not joined.
/// Two joined sides make a straight channel, three a bend into a branch, four open water.
fn river(mask: u8, seed: u64, s: i32) -> Cell {
    let (mut c, mut d) = (Cell::filled(s, s, p::WATER), Dice::new(seed, 32));
    let bank = (s / 8).max(1);
    for side in [NORTH, EAST, SOUTH, WEST] {
        if has(mask, side) {
            continue;
        }
        match side {
            NORTH => c.rect(0, 0, s, bank, p::DIRT),
            SOUTH => c.rect(0, s - bank, s, bank, p::DIRT),
            EAST => c.rect(s - bank, 0, bank, s, p::DIRT),
            _ => c.rect(0, 0, bank, s, p::DIRT),
        }
    }
    for _ in 0..(s / 5).max(1) {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        c.set(x, y, p::WATER_ALT);
    }
    c
}

/// A shore: land on grass, with water reaching in from each joined side. The water's edge is a
/// line of earth, drawn where land meets water inside the cell.
fn shore(mask: u8, seed: u64, s: i32) -> Cell {
    let mut c = Cell::filled(s, s, p::GRASS);
    let mut d = Dice::new(seed, 33);
    let depth = (s * 3 / 8).max(2);
    let water_at = |x: i32, y: i32| {
        (has(mask, NORTH) && y < depth)
            || (has(mask, SOUTH) && y >= s - depth)
            || (has(mask, EAST) && x >= s - depth)
            || (has(mask, WEST) && x < depth)
    };
    for y in 0..s {
        for x in 0..s {
            if water_at(x, y) {
                c.set(x, y, p::WATER);
            }
        }
    }
    for y in 0..s {
        for x in 0..s {
            let near = [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)]
                .iter()
                .any(|&(nx, ny)| nx >= 0 && ny >= 0 && nx < s && ny < s && water_at(nx, ny));
            if near && !water_at(x, y) {
                c.set(x, y, p::DIRT);
            }
        }
    }
    for _ in 0..(s / 6).max(1) {
        let (x, y) = (d.below(s as u32), d.below(s as u32));
        if water_at(x, y) {
            c.set(x, y, p::WATER_ALT);
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CLEAR;

    /// The pixel a side's arm would cross, one pixel in from that edge.
    fn probe(side: u8, s: i32) -> (i32, i32) {
        match side {
            NORTH => (s / 2, 1),
            EAST => (s - 2, s / 2),
            SOUTH => (s / 2, s - 2),
            _ => (1, s / 2),
        }
    }

    const SIZE: i32 = 32;

    #[test]
    fn every_mask_has_a_piece() {
        for kind in ALL {
            let empty = draw(kind, 0, 1, SIZE);
            for m in MASKS {
                let cell = draw(kind, m, 1, SIZE);
                assert_eq!((cell.w, cell.h), (SIZE, SIZE), "{} mask {m}", kind.name());
                assert!(cell.visible() > 0 || kind == Kind::Fence && m == 0, "{} mask {m} draws nothing", kind.name());
                assert_eq!(world::joint::Joint::of(m).arms(), m.count_ones(), "{} mask {m}", kind.name());
            }
            assert!(empty.visible() > 0 || kind == Kind::Fence, "{} alone draws nothing", kind.name());
        }
    }

    #[test]
    fn every_kind_reaches_each_joined_edge_and_only_that_edge() {
        for kind in ALL {
            for m in MASKS {
                let cell = draw(kind, m, 1, SIZE);
                let alone = draw(kind, 0, 1, SIZE);
                for side in [NORTH, EAST, SOUTH, WEST] {
                    let (x, y) = probe(side, SIZE);
                    let joined = has(m, side);
                    assert_eq!(
                        cell.get(x, y) != alone.get(x, y),
                        joined,
                        "{} mask {m}: side {side} should {} an arm",
                        kind.name(),
                        if joined { "have" } else { "not have" }
                    );
                }
            }
        }
    }

    #[test]
    fn the_rule_is_shared() {
        // The bits are the ones `present` reads for its fences, so one rule draws both pictures.
        assert_eq!((present::tiles::NORTH, present::tiles::EAST, present::tiles::SOUTH, present::tiles::WEST), (NORTH, EAST, SOUTH, WEST));
        // Every kind takes its arms from the same mask and the same probes (the test above); a
        // kind's sheet is one cell per mask, in mask order, plus the fence's gates and variants.
        for kind in ALL {
            let want = if kind == Kind::Fence { 16 + 6 } else { 16 };
            assert_eq!(sheet(kind, 1, SIZE).len(), want, "{}", kind.name());
        }
    }

    #[test]
    fn a_gate_has_two_states() {
        let closed = buildings::draw(Part::Gate, 1, SIZE);
        let open = buildings::draw(Part::GateOpen, 1, SIZE);
        assert_ne!(closed, open, "closed and open gates look the same");
        assert!(closed.count(p::FENCE) > open.count(p::FENCE), "closed planks fill the opening");
        assert!(open.count(CLEAR) > closed.count(CLEAR), "the open opening is clear");
        assert!(open.visible() > 0 && closed.visible() > 0);
    }

    #[test]
    fn fences_break_by_seed_in_about_one_case_of_three() {
        let broken = (1..=300).filter(|&s| buildings::fence_is_broken(s)).count();
        assert!((60..=120).contains(&broken), "{broken} of 300 seeds");
        let a = draw(Kind::Fence, EAST | WEST, 2, SIZE);
        let b = draw(Kind::Fence, EAST | WEST, 2, SIZE);
        assert_eq!(a, b, "the same seed draws the same fence");
    }

    #[test]
    fn a_joint_is_drawn_once_per_key() {
        let mut cache = JointCache::new();
        let a = cache.get(Kind::Road, 5, 3, 16);
        let b = cache.get(Kind::Road, 5, 3, 16);
        assert!(Rc::ptr_eq(&a, &b), "the same key gives the same cell");
        assert_eq!(cache.draws(), 1, "the key was drawn more than once");
        assert_eq!(*a, draw(Kind::Road, 5, 3, 16), "the cached cell is the drawn one");
        cache.get(Kind::River, 5, 3, 16);
        assert_eq!(cache.draws(), 2, "another kind is another key");
    }
}
