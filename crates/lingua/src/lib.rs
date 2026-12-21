//! Meaning for the game: MCL (the `mcl` module), its English reader and composer (`english`), the
//! acts, the concepts and the plan.
//!
//! This is a core crate: no floats, no clock, no files, no hash maps. It knows nothing of screens
//! or of the simulation. The old frame of meaning is gone (docs/lingua.md 13.9, packet 4L1): a
//! claim is a message, and `mcl::gist::Gist` is how the town reads one.
#![forbid(unsafe_code)]

pub mod acts;
pub mod concepts;
pub mod english;
pub mod marks;
pub mod mcl;
pub mod plan;
pub mod say;
pub mod speech_plan;
#[cfg(test)]
pub(crate) mod testpar;


#[cfg(test)]
mod inventory_tests;
