//! One small recurrent mind per person.
//!
//! A [`Topology`] is built once and shared, immutable, by every mind. Each person owns a
//! [`MindState`]: activations, a few learned readout deltas and the bookkeeping of online
//! learning. Fixed point only (`kernel::Fx`); no floating point, no clock, no hidden state.
//! A mind proposes scores; it never writes the world.

#![deny(clippy::float_arithmetic)]

pub mod heads;
pub mod pointer;
mod learn;
mod mask;
mod net;
mod state;
mod topo;

#[cfg(test)]
mod tests;

pub mod predict;
pub mod train;
pub use learn::{Learner, Outcome, Prediction, Update};
pub use mask::Mask;
pub use net::Explain;
pub use state::{Bad, MindId, MindState};
pub use topo::{Module, Profile, Topology};
