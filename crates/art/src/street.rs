//! The standing things of a street at the fine tile (decision 434): fence, gate, well, market stall,
//! rock and bridge. Each is one cell of `size` pixels square, authored on a grid of 64 units, lit from
//! the upper left, seen from about 45 degrees above, its foot at the bottom middle.

pub(crate) mod brush;
mod bridge;
mod fence;
mod gate;
mod rock;
mod stall;
mod well;

pub use bridge::bridge;
pub use fence::fence;
pub use gate::gate;
pub use rock::rock;
pub use stall::stall;
pub use well::well;

#[cfg(test)]
mod tests;
