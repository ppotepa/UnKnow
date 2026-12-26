//! People drawn by the character engine: the whole figure in the world (`figure`), and the portraits, which are pictures
//! of the figure's own head (`head_shot`).
//!
//! The picture is only shown: nothing of the simulation reads it, so the engine's floating point stays here.

mod figure;
/// The people of a moment as solids, for the world.
pub mod folk;
mod hair;
mod head;
mod person;
mod retro;

pub use figure::{builds, figure, room, After, Drawn, Moment, Pace, Stance};
pub use head::head_shot;

/// What of the person is in the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shot {
    /// Head and shoulders.
    Bust,
    /// The head alone, for the smallest pictures.
    Face,
}

#[cfg(test)]
mod tests;
