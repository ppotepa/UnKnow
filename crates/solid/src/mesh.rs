//! The triangles of one thing, and what they are made of.
//!
//! Metres. x goes east (right on the screen), y up, z south (toward who looks from the street). A corner is eight
//! numbers: place, slope, and its place on the surface (u, w) in metres. They are kept in 32 bits, as the mock-up
//! keeps them, and worked out in 64.
use crate::math::V3;
use std::sync::Arc;

/// What a surface is made of: it says how the light shapes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stuff {
    Wood,
    Stone,
    Plaster,
    Tile,
    Thatch,
    Leaf,
    Bark,
    Earth,
    Grass,
    Water,
    Glass,
    Metal,
    Cloth,
    Leather,
    Paper,
    Glow,
    Skin,
    Hair,
}
impl Stuff {
    pub const ALL: [Stuff; 18] = [
        Stuff::Wood,
        Stuff::Stone,
        Stuff::Plaster,
        Stuff::Tile,
        Stuff::Thatch,
        Stuff::Leaf,
        Stuff::Bark,
        Stuff::Earth,
        Stuff::Grass,
        Stuff::Water,
        Stuff::Glass,
        Stuff::Metal,
        Stuff::Cloth,
        Stuff::Leather,
        Stuff::Paper,
        Stuff::Glow,
        Stuff::Skin,
        Stuff::Hair,
    ];
    /// The name the mock-up gives it.
    pub fn name(self) -> &'static str {
        match self {
            Stuff::Wood => "wood",
            Stuff::Stone => "stone",
            Stuff::Plaster => "plaster",
            Stuff::Tile => "tile",
            Stuff::Thatch => "thatch",
            Stuff::Leaf => "leaf",
            Stuff::Bark => "bark",
            Stuff::Earth => "earth",
            Stuff::Grass => "grass",
            Stuff::Water => "water",
            Stuff::Glass => "glass",
            Stuff::Metal => "metal",
            Stuff::Cloth => "cloth",
            Stuff::Leather => "leather",
            Stuff::Paper => "paper",
            Stuff::Glow => "glow",
            Stuff::Skin => "skin",
            Stuff::Hair => "hair",
        }
    }
    pub fn named(name: &str) -> Option<Stuff> {
        Stuff::ALL.into_iter().find(|s| s.name() == name)
    }
    /// What lets light through or gives it throws no shadow.
    pub fn clear(self) -> bool {
        matches!(self, Stuff::Glass | Stuff::Glow)
    }
}

/// What a texture is asked and what it answers for one point of a surface.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hit {
    /// The material of the point, counted within its own thing; a texture may name another one.
    pub m: usize,
    /// Added to the light, about -0.3 to 0.3.
    pub l: f64,
    /// How many metres a point of the picture covers there: what is finer is left out.
    pub px: f64,
    /// The place in the world.
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// What is drawn on a surface: called with the place on it (u, w) in metres.
pub type Tex = Arc<dyn Fn(f64, f64, &mut Hit) + Send + Sync>;

/// Makes a texture of a function.
pub fn tex(f: impl Fn(f64, f64, &mut Hit) + Send + Sync + 'static) -> Tex {
    Arc::new(f)
}

#[derive(Clone)]
pub struct Material {
    /// Colour, each part 0 to 255.
    pub c: [f64; 3],
    pub kind: Stuff,
    pub tex: Option<Tex>,
    /// How much it counts where a point of the picture holds several materials.
    pub weight: f64,
    /// 0 to 1: shines by itself, by night (`always`: by day too).
    pub glow: f64,
    pub always: bool,
    /// Throws no shadow though it is not glass.
    pub through: bool,
    /// In a world: where the materials of its thing begin.
    pub base: usize,
}
impl std::fmt::Debug for Material {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Material({:?} {:?} tex:{} glow:{})", self.c, self.kind, self.tex.is_some(), self.glow)
    }
}

/// When a lamp gives light. `Day` is the light of a window, set by a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Night,
    Always,
    Day,
}
impl When {
    pub fn name(self) -> &'static str {
        match self {
            When::Night => "night",
            When::Always => "always",
            When::Day => "day",
        }
    }
}

/// A light: colour about 0 to 1.4, reach in metres.
#[derive(Clone, Copy, Debug)]
pub struct Lamp {
    pub p: V3,
    pub color: [f64; 3],
    pub reach: f64,
    pub strength: f64,
    pub when: When,
}
impl Default for Lamp {
    fn default() -> Lamp {
        Lamp { p: [0.0; 3], color: [1.25, 0.82, 0.42], reach: 6.0, strength: 1.0, when: When::Night }
    }
}

/// The triangles of one thing, round its own origin on the ground, its front toward +z.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    /// Eight numbers a corner: place, slope, u, w.
    pub v: Vec<f32>,
    /// Three corners a triangle.
    pub i: Vec<u32>,
    /// The material of each triangle.
    pub tm: Vec<u16>,
    /// The part of each triangle.
    pub tp: Vec<u16>,
    pub mats: Vec<Material>,
    /// Names of the parts, each with its tag: `name|tag`.
    pub parts: Vec<String>,
    /// The tag of each part, so that a view may leave it out: `roof`, `front`, `upper`, `inside`.
    pub tag_of: Vec<String>,
    pub lamps: Vec<Lamp>,
}
impl Mesh {
    pub fn nv(&self) -> usize {
        self.v.len() / 8
    }
    pub fn nt(&self) -> usize {
        self.tm.len()
    }
    /// The place of a corner.
    pub fn place(&self, n: usize) -> V3 {
        let o = n * 8;
        [f64::from(self.v[o]), f64::from(self.v[o + 1]), f64::from(self.v[o + 2])]
    }
}
