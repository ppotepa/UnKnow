//! How much room a thing takes.
#[cfg(feature = "mockup")]
use crate::kinds::kind_of;
#[cfg(feature = "mockup")]
use crate::scene::solid_of;
#[cfg(feature = "mockup")]
use solid::math::{V3, RAD};
#[cfg(feature = "mockup")]
use solid::Val;
#[cfg(feature = "mockup")]
use std::collections::HashMap;
#[cfg(feature = "mockup")]
use std::sync::{Mutex, OnceLock, PoisonError};

#[cfg(feature = "mockup")]
/// A thing at a wall keeps this far from it.
pub const EDGE: f64 = 0.015;
#[cfg(feature = "mockup")]
/// Half the width of a person.
pub const BODY: f64 = 0.24;
#[cfg(feature = "mockup")]
/// The step of the net of places on the floor.
pub const CELL: f64 = 0.1;

#[cfg(feature = "mockup")]
/// `a` between two bounds; where they have crossed the lower one wins (unlike `solid::math::clamp`).
pub fn cap(a: f64, lo: f64, hi: f64) -> f64 {
    a.min(hi).max(lo)
}

#[cfg(feature = "mockup")]
/// The box round a solid that stands at the origin and is not turned.
#[derive(Clone, Copy, Debug)]
pub struct Extent {
    pub lo: V3,
    pub hi: V3,
}
#[cfg(feature = "mockup")]
/// How many extents are kept.
const KEPT: usize = 4000;

#[cfg(feature = "mockup")]
/// Measured on the built solid; `None` when there is no such kind.
pub fn extent_of(t: &Val) -> Option<Extent> {
    static EXTENTS: OnceLock<Mutex<HashMap<String, Extent>>> = OnceLock::new();
    let extents = EXTENTS.get_or_init(Mutex::default);
    let mut d = t.clone();
    for key in ["at", "turn", "inside"] {
        d.remove(key);
    }
    let key = d.write();
    if let Some(e) = extents.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return Some(*e);
    }
    let k = solid_of(&d)?;
    let mut e = Extent { lo: [1e9; 3], hi: [-1e9; 3] };
    for n in 0..k.nv() {
        let p = k.place(n);
        e.lo = std::array::from_fn(|a| e.lo[a].min(p[a]));
        e.hi = std::array::from_fn(|a| e.hi[a].max(p[a]));
    }
    let mut extents = extents.lock().unwrap_or_else(PoisonError::into_inner);
    if extents.len() > KEPT {
        extents.clear();
    }
    extents.insert(key, e);
    Some(e)
}

/// The box a thing takes in the room, heights over the floor, and how it stands there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Block {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub y0: f64,
    pub y1: f64,
    /// The kind of the thing, or `chimney` or `person`.
    pub kind: &'static str,
    /// Where its origin is.
    pub x: f64,
    pub z: f64,
    /// Degrees.
    pub turn: f64,
    /// Hangs on a wall.
    pub on_wall: bool,
    /// Hangs from the ceiling.
    pub hung: bool,
    /// Holds the fire of the house.
    pub fire: bool,
}
#[cfg(feature = "mockup")]
/// The box a turned thing takes with its origin at x, z.
pub fn box_at(e: &Extent, x: f64, z: f64, turn: f64) -> Block {
    let (s, c) = (turn * RAD).sin_cos();
    let mut b = Block { x0: f64::INFINITY, x1: f64::NEG_INFINITY, z0: f64::INFINITY, z1: f64::NEG_INFINITY, y0: e.lo[1], y1: e.hi[1], x, z, turn, ..Block::default() };
    for p in [e.lo[0], e.hi[0]] {
        for q in [e.lo[2], e.hi[2]] {
            let (px, pz) = (x + p * c + q * s, z + q * c - p * s);
            b.x0 = b.x0.min(px);
            b.x1 = b.x1.max(px);
            b.z0 = b.z0.min(pz);
            b.z1 = b.z1.max(pz);
        }
    }
    b
}
#[cfg(feature = "mockup")]
/// Whether two boxes lie nearer than `gap` on the floor.
pub fn meet(a: &Block, b: &Block, gap: f64) -> bool {
    a.x0 < b.x1 + gap && a.x1 > b.x0 - gap && a.z0 < b.z1 + gap && a.z1 > b.z0 - gap
}
#[cfg(feature = "mockup")]
/// The name of the kind of a thing; empty when there is no such kind.
pub fn name_of(t: &Val) -> &'static str {
    kind_of(t.s("kind")).map_or("", |k| k.name)
}
