//! What the world looks like: every kind of thing as a solid made from a description and a seed (decision 466,
//! `docs/gameplay.md` section 10).
//!
//! A translation of the mock-up `spikes/world-2d5`, one module for each of its files, made to give the same solids:
//! the same seed and the same settings give the same corners. A kind draws its numbers in the order the mock-up draws
//! them (in JavaScript the arguments of a call are worked out from left to right, before the call).

pub mod check;
pub mod extra;
pub mod furniture;
pub mod goods;
pub mod ground;
pub mod houses;
pub mod inside;
pub mod kinds;
mod materials;
pub mod nature;
pub mod plan;
pub mod roofs;
pub mod rooms;
pub mod scene;
mod shapes;
pub mod street;
#[cfg(feature = "mockup")]
pub mod town;
pub mod usable;

pub use kinds::{build, kind_of, kinds, plain_of, whole_of, Choice, Group, Kind, Range};
