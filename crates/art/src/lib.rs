//! One layered generator for everything that is drawn, a first form for study.
//!
//! The hierarchy has ten categories, each a set of leaves (see `Category`): `ground` (terrain),
//! `plants` (vegetation), `buildings` (architecture: wall, roof, door, window, fence), `people`
//! (characters, built from one description in the layers of `people::layers`: skin, face, hair,
//! clothing, armour, headwear, accessory, held item), `beasts` (creatures), `things` (items),
//! `effects` (flame and sparkle), `lighting` (lamp, torch, window glow, fire), `particles` (smoke,
//! sparks, dust, falling leaves, rain) and `interface` (frame, button, icon). Every leaf takes a
//! description, a seed and a native size and returns a `Cell` of palette indexes. The shared style
//! is in `style`. Detail follows the size by rules (see `cell::tier` and the pixel measures used in
//! the leaves): larger sizes get more features, never an enlarged small picture.
//! Nothing here uses floating point or image files; all colours are indexes of `present::palette`.
//!
//! ## The asset studio
//!
//! `crates/art/examples/studio.rs` shows any asset by category, kind, seed and parameters, and writes
//! it as a PNG (default `studio.png`) on the category's usual background, with a caption line of what
//! was drawn. Usage:
//!
//! `cargo run -p art --example studio -- <category> <kind> [--seed N] [--seeds A..B] [--lod L|all] [--scale K] [--night] [--param name=value ...] [--out PATH]`
//!
//! - `--seeds A..B` draws a row of seeds (at most 64); `--lod all` draws the levels of detail of the
//!   category: 16 and 32, and 64 for the characters, side by side; `--scale` is an integer from 1 to 16 (default 4).
//! - A kind with frames draws frame 0 unless `--param step=all` gives all four or `--param step=N` one.
//! - A figure takes `facing` and the person's parameters (`build`, `age`, `hair_style`, `held`, ...); a
//!   portrait takes the person's parameters. The same parameters draw both.
//! - `--night` draws in the night palette.
//! - With no arguments, or `--list`, it prints every category, kind and parameter with its allowed values.
//!   A bad name or value prints that list and exits with status 2.
//!
//! For example: `cargo run -p art --example studio -- lighting lamp --seeds 1..6 --night`. The studio's
//! tests run with `cargo test -p art`.
//!
//! ## Keys, the cache and atlases
//!
//! `asset::Key` names one asset: its category, kind, seed, level of detail and parameters, ordered
//! in that sequence (parameters by name). `asset::draw` draws a key and nothing else; `cache::Cache`
//! draws each key once and returns the same cells after; `atlas::pack` packs keys into one picture by
//! shelves in key order, so the same set gives the same bytes in any order. `studio --atlas <category>
//! --out DIR` writes `<category>.png` and `<category>.txt` (key -> rectangle).
#![forbid(unsafe_code)]

pub mod asset;
pub mod atlas;
pub mod beasts;
pub mod buildings;
pub mod cache;
pub mod cell;
pub mod effects;
pub mod ground;
pub mod interface;
pub mod paper;
pub mod joint;
pub mod lighting;
pub mod particles;
pub mod people;
pub mod plants;
pub mod png;
pub mod scene;
pub mod shadow;
pub mod sheet;
pub mod style;
pub mod things;

pub use cell::{Cell, CLEAR};

/// Every leaf of the tree, as a value, for drawing and for tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leaf {
    Ground(ground::Ground),
    Plant(plants::Plant),
    Building(buildings::Part),
    /// A person made from the seed, at a facing and a walk step.
    Figure(people::Facing, u8),
    /// The portrait of the person made from the seed.
    Portrait,
    Beast(beasts::Beast, u8),
    Thing(things::Thing),
    Effect(effects::Effect, u8),
    Light(lighting::Light, u8),
    Particle(particles::Particle, u8),
    Piece(interface::Piece),
}

impl Leaf {
    /// How many frames the leaf has: four for a walk or a loop, one for a still picture.
    pub fn frames(self) -> u8 {
        match self {
            Leaf::Figure(..) | Leaf::Beast(..) | Leaf::Effect(..) | Leaf::Light(..) | Leaf::Particle(..) => 4,
            _ => 1,
        }
    }
}

/// Draws a leaf at a native tile size.
pub fn draw(leaf: Leaf, seed: u64, size: i32) -> Cell {
    match leaf {
        Leaf::Ground(g) => ground::draw(g, seed, size),
        Leaf::Plant(k) => plants::draw(k, seed, size),
        Leaf::Building(k) => buildings::draw(k, seed, size),
        Leaf::Figure(facing, step) => people::figure(&people::Person::from_seed(seed), facing, step, seed, size),
        Leaf::Portrait => people::portrait(&people::Person::from_seed(seed), seed, size * 2),
        Leaf::Beast(k, step) => beasts::draw(k, seed, step, size),
        Leaf::Thing(k) => things::draw(k, seed, size),
        Leaf::Effect(k, step) => effects::draw(k, step, seed, size),
        Leaf::Light(k, step) => lighting::draw(k, step, seed, size),
        Leaf::Particle(k, step) => particles::draw(k, step, seed, size),
        Leaf::Piece(k) => interface::draw(k, seed, size),
    }
}

/// The categories of the hierarchy, named as the brief names them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Category {
    Terrain,
    Vegetation,
    Architecture,
    Characters,
    Creatures,
    Items,
    Effects,
    Lighting,
    Particles,
    Interface,
}

/// Every category, in the order of the sheets.
pub const CATEGORIES: [Category; 10] = [
    Category::Terrain,
    Category::Vegetation,
    Category::Architecture,
    Category::Characters,
    Category::Creatures,
    Category::Items,
    Category::Effects,
    Category::Lighting,
    Category::Particles,
    Category::Interface,
];

impl Category {
    /// The name of the category and of its sheet file.
    pub fn name(self) -> &'static str {
        match self {
            Category::Terrain => "terrain",
            Category::Vegetation => "vegetation",
            Category::Architecture => "architecture",
            Category::Characters => "characters",
            Category::Creatures => "creatures",
            Category::Items => "items",
            Category::Effects => "effects",
            Category::Lighting => "lighting",
            Category::Particles => "particles",
            Category::Interface => "interface",
        }
    }

    /// Every leaf of the category: each kind once, at a walk or loop step of 1 for animated kinds.
    pub fn leaves(self) -> Vec<Leaf> {
        match self {
            Category::Terrain => ground::ALL.iter().map(|&k| Leaf::Ground(k)).collect(),
            Category::Vegetation => plants::ALL.iter().map(|&k| Leaf::Plant(k)).collect(),
            Category::Architecture => buildings::ALL.iter().map(|&k| Leaf::Building(k)).collect(),
            Category::Characters => people::FACINGS.iter().map(|&f| Leaf::Figure(f, 1)).chain([Leaf::Portrait]).collect(),
            Category::Creatures => beasts::ALL.iter().map(|&k| Leaf::Beast(k, 1)).collect(),
            Category::Items => things::ALL.iter().map(|&k| Leaf::Thing(k)).collect(),
            Category::Effects => effects::ALL.iter().map(|&k| Leaf::Effect(k, 1)).collect(),
            Category::Lighting => lighting::ALL.iter().map(|&k| Leaf::Light(k, 1)).collect(),
            Category::Particles => particles::ALL.iter().map(|&k| Leaf::Particle(k, 1)).collect(),
            Category::Interface => interface::ALL.iter().map(|&k| Leaf::Piece(k)).collect(),
        }
    }
}

/// Every leaf of every category, once.
pub fn all_leaves() -> Vec<Leaf> {
    CATEGORIES.iter().flat_map(|c| c.leaves()).collect()
}

#[cfg(test)]
mod tests;
