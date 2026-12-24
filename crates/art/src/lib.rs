//! The flat pictures that are drawn by code: beasts (they have no solids yet), the paper of the notice
//! board, the description of a person (the `faces` crate draws it), the cell they are drawn into and a
//! PNG writer. The world itself is drawn from solids by other crates. A picture is a `Cell` of palette
//! indexes, made from a description, a seed and a native size; nothing here uses floating point or image
//! files, and all colours are indexes of `present::palette`.
#![forbid(unsafe_code)]

pub mod beasts;
pub mod cell;
pub mod paper;
pub mod people;
pub mod png;
pub mod style;

pub use cell::{Cell, CLEAR};

#[cfg(test)]
mod tests;
