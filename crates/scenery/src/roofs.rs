//! Roofs and chimneys (`roofs.js` of `spikes/world-2d5`): a slope is a solid slab with its covering laid on it.
//!
//! A slope is given by `at(u, a)`: the point of its underside, u along the ridge, a metres down from the ridge; `n` is
//! its outward normal.
mod build;
mod chimney;
mod covers;
mod dormer;
mod slope;
mod thatch;

pub use build::{roof_build, roof_shape, Roof, RoofShape};
pub use chimney::roof_chimney;
pub use covers::{roof_mats, Cover, RoofMats};
pub use dormer::{roof_dormer, DormerMats};
pub use slope::{roof_slope, Slope};
