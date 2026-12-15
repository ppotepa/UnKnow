//! One layered generator for everything that is drawn, a first form for study.
//!
//! The tree of kinds: `ground` (grass, water, soil, field, road), `plants` (tree, bush, flower),
//! `buildings` (wall, roof, door, window, fence), `people` (figure and portrait, built from one
//! description in the layers of `people::layers`: skin, face, hair, clothing, armour, headwear,
//! accessory, held item), `beasts`,
//! `things` and `effects`. Every leaf takes a description, a seed and a native size and returns a
//! `Cell` of palette indexes. Detail follows the size by rules (see `cell::tier` and the pixel
//! measures used in the leaves): larger sizes get more features, never an enlarged small picture.
//! Nothing here uses floating point or image files; all colours are indexes of `present::palette`.
#![forbid(unsafe_code)]

pub mod beasts;
pub mod buildings;
pub mod cell;
pub mod effects;
pub mod ground;
pub mod people;
pub mod plants;
pub mod png;
pub mod scene;
pub mod sheet;
pub mod things;

pub use cell::{Cell, CLEAR};

/// Every leaf of the tree, as a value, for drawing and for tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leaf {
    Ground(ground::Ground),
    Plant(plants::Plant),
    Building(buildings::Part),
    Figure(people::Person, people::Facing, u8),
    Portrait(people::Person),
    Beast(beasts::Beast, u8),
    Thing(things::Thing),
    Effect(effects::Effect, u8),
}

/// Draws a leaf at a native tile size.
pub fn draw(leaf: Leaf, seed: u64, size: i32) -> Cell {
    match leaf {
        Leaf::Ground(g) => ground::draw(g, seed, size),
        Leaf::Plant(k) => plants::draw(k, seed, size),
        Leaf::Building(k) => buildings::draw(k, seed, size),
        Leaf::Figure(who, facing, step) => people::figure(&who, facing, step, seed, size),
        Leaf::Portrait(who) => people::portrait(&who, seed, size * 2),
        Leaf::Beast(k, step) => beasts::draw(k, seed, step, size),
        Leaf::Thing(k) => things::draw(k, seed, size),
        Leaf::Effect(k, step) => effects::draw(k, step, size),
    }
}

/// Every leaf kind once (people from a fixed seed), for tests and sheets.
pub fn all_leaves() -> Vec<Leaf> {
    let who = people::Person::from_seed(7);
    let mut v: Vec<Leaf> = Vec::new();
    v.extend(ground::ALL.iter().map(|&g| Leaf::Ground(g)));
    v.extend(plants::ALL.iter().map(|&g| Leaf::Plant(g)));
    v.extend(buildings::ALL.iter().map(|&g| Leaf::Building(g)));
    v.extend(people::FACINGS.iter().map(|&f| Leaf::Figure(who, f, 1)));
    v.push(Leaf::Portrait(who));
    v.extend(beasts::ALL.iter().map(|&g| Leaf::Beast(g, 1)));
    v.extend(things::ALL.iter().map(|&g| Leaf::Thing(g)));
    v.extend(effects::ALL.iter().map(|&g| Leaf::Effect(g, 1)));
    v
}

#[cfg(test)]
mod tests;
