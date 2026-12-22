//! The compiler of a language package (docs/lingua.md 22.22): it reads the RON files of `languages/<code>/`, checks
//! them, and emits what the engine reads today: Rust tables and the texts of the grammars.
//!
//! It runs when `lingua` is built and inside the `lingua` tool. It is never linked into the game.
#![forbid(unsafe_code)]

mod check;
mod diag;
pub mod emit;
mod legend;
mod load;
mod parts;
pub mod schema;
#[cfg(test)]
mod tests;

pub use check::check;
pub use diag::{locate, Diag};
pub use legend::Legend;
pub use load::{inputs, load, parse, Grammar, Package};
