//! The frame of meaning: what is said or thought, as a concept with roles.
//!
//! A [`Frame`] holds one concept (a [`Verb`]) with who did it, to whom, what
//! was given or felt, where and when, and how it is held (as so, as not so,
//! as perhaps so, as wished, as asked). Knowing less is the same frame with
//! less exact roles: see `Frame::blur`. Who believes a frame, from whom and
//! how firmly is not here; that stays with memory.
//!
//! This is a core crate: no floats, no clock, no files, no hash maps. It
//! knows nothing of screens or of the simulation; the game's own codes (kinds,
//! beasts, items, feelings) are named through the [`Names`] trait.
//!
//! One frame spells as one line, roles that are unknown left out:
//!
//! ```text
//! attack(agent:beast0 patient:P12 place:near(p4) time:d61)
//! not(...)  maybe(...)  askif(...)
//! wants(P12 kill(agent:someone patient:beast0))
//! ask(agent attack(patient:P12))
//! ```
#![forbid(unsafe_code)]

pub mod acts;
pub mod concepts;
pub mod english;
pub mod mcl;
pub mod plan;
mod blur;
mod compare;
mod frame;
mod names;
mod parse;
mod parts;
mod spell;
mod verb;

pub use frame::{Frame, Mode};
pub use names::{Names, PlainNames};
pub use parts::{Ref, Thing, When, Where};
pub use verb::{Role, Verb};

#[cfg(test)]
mod tests;
#[cfg(test)]
mod inventory_tests;
