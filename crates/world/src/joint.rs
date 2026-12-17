//! The neighbour rule of joined pieces: fences, walls, roads, rivers and shores.
//!
//! A piece is drawn from a mask of its four neighbours: one bit for each side that joins. The bits
//! are the same for every kind, and so is the classification: no joins (alone), one (an end), two
//! opposite (a straight), two at a corner, three (a T-joint) and four (a crossing). Pictures in `art`
//! and `present` read the same bits; `present::tiles` keeps its own constants, equal to these, because
//! `present` does not depend on `world`.

use crate::{Map, Pos, Tile};

/// The bit of a join to the north.
pub const NORTH: u8 = 1;
/// The bit of a join to the east.
pub const EAST: u8 = 2;
/// The bit of a join to the south.
pub const SOUTH: u8 = 4;
/// The bit of a join to the west.
pub const WEST: u8 = 8;

/// The four sides in mask order, with the offset of the neighbour and its bit.
pub const SIDES: [(i32, i32, u8); 4] = [(0, -1, NORTH), (1, 0, EAST), (0, 1, SOUTH), (-1, 0, WEST)];

/// Every mask, from none to all four sides.
pub const MASKS: std::ops::RangeInclusive<u8> = 0..=15;

/// The mask of the neighbours of the tile at `p` for which `joins(dx, dy)` holds, where (dx, dy) is
/// the offset of the neighbour: `(0, -1)` north, `(1, 0)` east, `(0, 1)` south, `(-1, 0)` west.
pub fn mask(joins: impl Fn(i32, i32) -> bool) -> u8 {
    SIDES.iter().filter(|(dx, dy, _)| joins(*dx, *dy)).fold(0, |m, (_, _, bit)| m | bit)
}

/// The mask of the tile at `p` in `map`: each side whose neighbour's tile passes `is`.
/// A neighbour outside the map does not join.
pub fn mask_at(map: &Map, p: Pos, is: impl Fn(Tile) -> bool) -> u8 {
    mask(|dx, dy| {
        let q = Pos::new(p.x + dx, p.y + dy);
        map.contains(q) && is(map.get(q))
    })
}

/// Whether a tile belongs to a fence line: a fence, or a gate in it, shut or open. Fences and gates
/// join each other by the same rule as every other kind.
pub fn is_fence_line(t: Tile) -> bool {
    matches!(t, Tile::Fence | Tile::Gate | Tile::GateOpen)
}

/// The shape of a piece, from how many of its sides join and which.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Joint {
    /// No side joins.
    Alone,
    /// One side joins.
    End,
    /// Two opposite sides join: across or up and down.
    Straight,
    /// Two adjacent sides join.
    Corner,
    /// Three sides join.
    Tee,
    /// All four sides join.
    Cross,
}

impl Joint {
    /// The shape of a mask. Every mask in `MASKS` has one.
    pub fn of(mask: u8) -> Joint {
        match mask.count_ones() {
            0 => Joint::Alone,
            1 => Joint::End,
            2 if mask == NORTH | SOUTH || mask == EAST | WEST => Joint::Straight,
            2 => Joint::Corner,
            3 => Joint::Tee,
            _ => Joint::Cross,
        }
    }

    /// How many sides of this shape join.
    pub fn arms(self) -> u32 {
        match self {
            Joint::Alone => 0,
            Joint::End => 1,
            Joint::Straight | Joint::Corner => 2,
            Joint::Tee => 3,
            Joint::Cross => 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mask_has_a_shape_with_as_many_arms_as_joins() {
        for m in MASKS {
            assert_eq!(Joint::of(m).arms(), m.count_ones(), "mask {m}");
        }
        let shapes: Vec<Joint> = MASKS.map(Joint::of).collect();
        for j in [Joint::Alone, Joint::End, Joint::Straight, Joint::Corner, Joint::Tee, Joint::Cross] {
            assert!(shapes.contains(&j), "no mask makes {j:?}");
        }
        assert_eq!(MASKS.filter(|&m| Joint::of(m) == Joint::Straight).count(), 2);
        assert_eq!(MASKS.filter(|&m| Joint::of(m) == Joint::Corner).count(), 4);
    }

    #[test]
    fn a_neighbour_joins_only_on_its_own_side() {
        let mut map = Map::new(3, Tile::Grass);
        let centre = Pos::new(1, 1);
        for (x, y, bit) in [(1, 0, NORTH), (2, 1, EAST), (1, 2, SOUTH), (0, 1, WEST)] {
            map.set(Pos::new(x, y), Tile::Fence);
            assert_eq!(mask_at(&map, centre, |t| t == Tile::Fence), bit, "fence at {x},{y}");
            map.set(Pos::new(x, y), Tile::Grass);
        }
        map.set(Pos::new(0, 0), Tile::Fence);
        assert_eq!(mask_at(&map, centre, |t| t == Tile::Fence), 0, "a corner neighbour does not join");
        map.set(Pos::new(0, 1), Tile::Fence);
        map.set(Pos::new(0, 0), Tile::Grass);
        assert_eq!(mask_at(&map, Pos::new(0, 0), |t| t == Tile::Fence), SOUTH, "sides off the map join nothing");
    }
}
