//! `pane`: a prototype of an interface layer of our own (route C of docs/gameplay.md).
//!
//! Windows that stack, take focus and move; tabs, scrolling lists, wrapped
//! proportional text, meters and tooltips; a look generated from a seed and the
//! current palette. Integers only, no allocation of colours, no clock, no
//! threads. The same call draws a widget and answers whether the pointer is on
//! it, so a hit rectangle can never drift from the picture.
#![forbid(unsafe_code)]

pub mod chat;
pub mod hints;
pub mod layout;
pub mod model;
pub mod widgets;

mod geometry;
mod icons;
mod look;
mod surface;
mod text;
mod ui;
mod windows;

pub use geometry::*;
pub use icons::{draw, draw_money, glyph, lit, profession_id, Glyph, IconId, PROFESSIONS};
pub use look::*;
pub use surface::*;
pub use text::*;
pub use ui::*;
pub use windows::*;

#[cfg(test)]
mod buffer_size_tests;
#[cfg(test)]
mod icons_tests;
#[cfg(test)]
mod source_rules;
#[cfg(test)]
mod tests;
