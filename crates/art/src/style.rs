//! The shared style of every asset, as the existing categories already draw it:
//!
//! - **Palette only.** A cell holds indexes of the 64 colours of `present::palette`, or `CLEAR`
//!   for see-through pixels. There is no anti-aliasing and no blending of colours.
//! - **Outline.** Creatures, people and the pieces of the interface get one line of `OUTLINE`
//!   (`INK`) round every visible pixel (`Cell::outline`). Scenery (ground, plants, buildings, things)
//!   and particles are not outlined.
//! - **Gradients by dither.** Where a colour steps to the next, the two colours alternate in a
//!   checkerboard (`dither`), never in a mix.
//! - **Seeds.** Every choice is a pure function of the seed and of the kind (see `cell::Dice`).

use crate::cell::{Cell, CLEAR};
use present::palette as p;

/// The colour of outlines: the palette's ink.
pub const OUTLINE: u8 = p::INK;

/// Count of colours in a palette.
pub const COLOURS: u8 = 64;

/// `a` or `b` by the checkerboard at (x, y): a gradient of two palette colours.
pub fn dither(a: u8, b: u8, x: i32, y: i32) -> u8 {
    if (x + y).rem_euclid(2) == 0 {
        a
    } else {
        b
    }
}

/// Whether every visible pixel of a cell is one of the palette's colours.
pub fn in_palette(cell: &Cell) -> bool {
    cell.px.iter().all(|&v| v == CLEAR || v < COLOURS)
}

/// The colours a cell uses: sorted, without repeats, see-through left out.
pub fn colours(cell: &Cell) -> Vec<u8> {
    let mut v: Vec<u8> = cell.px.iter().copied().filter(|&v| v != CLEAR).collect();
    v.sort_unstable();
    v.dedup();
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dither_alternates_in_a_checkerboard() {
        assert_eq!(dither(5, 9, 0, 0), 5);
        assert_eq!(dither(5, 9, 1, 0), 9);
        assert_eq!(dither(5, 9, 1, 1), 5);
        assert_eq!(dither(5, 9, -1, 0), 9);
    }

    #[test]
    fn the_outline_is_the_ink_and_a_palette_colour() {
        assert_eq!(OUTLINE, p::INK);
        assert!(OUTLINE < COLOURS);
    }
}
