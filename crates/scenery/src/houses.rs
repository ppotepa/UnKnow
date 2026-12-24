//! Houses (`houses.js` of `spikes/world-2d5`): the outside and the shell of the inside, all read from the plan.
//!
//! Each side is built in its own frame: x from left to right for who looks at it from outside, z = 0 the outer face of
//! the wall, +z outward.
mod door;
mod dressing;
mod gable;
mod gate;
mod house;
pub(crate) mod materials;
mod openings;
pub(crate) mod parts;
mod shed;
mod signs;
pub(crate) mod walls;

pub use door::{door_parts, door_parts_with};
pub use gate::gate_parts;
pub use house::house_with;
pub use shed::shed_parts;

use crate::kinds::Kind;

/// Adds the kinds of this file, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    all.push(door::kind());
    all.push(house::kind());
    all.push(shed::kind());
    all.push(gate::kind());
}
