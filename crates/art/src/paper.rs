//! The notice board's own pieces: cork to pin on, a paper to pin, and the pin. Pure functions of a
//! seed and a size, in palette indexes only; the game draws the board's screen with them
//! (`app-game/src/board_screen.rs`). They are not part of the studio's tree.

use crate::cell::{Cell, Dice};
use crate::style::{dither, OUTLINE};
use present::palette as p;

/// A cork board `w` by `h` pixels: a brown ground flecked with darker and lighter specks, a wooden
/// frame of two pixels round it.
pub fn cork(seed: u64, w: i32, h: i32) -> Cell {
    let mut c = Cell::filled(w, h, p::DIRT);
    let mut d = Dice::new(seed, 120);
    for y in 0..c.h {
        for x in 0..c.w {
            let v = d.below(23);
            if v == 0 {
                c.set(x, y, p::TRUNK);
            } else if v == 1 {
                c.set(x, y, p::PATH);
            }
        }
    }
    for i in 0..2 {
        let col = if i == 0 { p::TRUNK } else { dither(p::TRUNK, p::DIRT, i, i) };
        let (x0, y0, x1, y1) = (i, i, c.w - 1 - i, c.h - 1 - i);
        for x in x0..=x1 {
            c.set(x, y0, col);
            c.set(x, y1, col);
        }
        for y in y0..=y1 {
            c.set(x0, y, col);
            c.set(x1, y, col);
        }
    }
    c
}

/// A sheet of paper `w` by `h` pixels: paper colour, a dark line round it, a shadow of shade to the
/// right and below (outside the sheet, drawn over see-through), and a bent corner at the top right.
/// `warm` gives a paper of the shade colour instead, for a paper already read.
pub fn paper(seed: u64, w: i32, h: i32, warm: bool) -> Cell {
    let (w, h) = (w.max(8), h.max(8));
    let mut c = Cell::new(w + 2, h + 2);
    c.rect(2, 2, w, h, p::SHADE);
    c.rect(0, 0, w, h, if warm { p::WALL_ALT } else { p::PAPER });
    for x in 0..w {
        c.set(x, 0, OUTLINE);
        c.set(x, h - 1, OUTLINE);
    }
    for y in 0..h {
        c.set(0, y, OUTLINE);
        c.set(w - 1, y, OUTLINE);
    }
    // A bent corner, its size from the seed.
    let k = 4 + Dice::new(seed, 121).below(2);
    for j in 0..k {
        for i in 0..k {
            if i + j >= k - 1 {
                let (x, y) = (w - k + i, j);
                c.set(x, y, if i + j == k - 1 { OUTLINE } else { p::SHADE });
            }
        }
    }
    c
}

/// A pin 6 pixels wide and tall: a round head in one of the cloth colours, lit at the top left,
/// with a dark rim.
pub fn pin(seed: u64) -> Cell {
    let head = p::CLOTH + Dice::new(seed, 122).below(8) as u8;
    let mut c = Cell::new(6, 6);
    for (x, y) in [(2, 0), (3, 0), (1, 1), (4, 1), (0, 2), (5, 2), (0, 3), (5, 3), (1, 4), (4, 4), (2, 5), (3, 5)] {
        c.set(x, y, OUTLINE);
    }
    for (x, y) in [(2, 1), (3, 1), (1, 2), (2, 2), (3, 2), (4, 2), (1, 3), (2, 3), (3, 3), (4, 3), (2, 4), (3, 4)] {
        c.set(x, y, head);
    }
    c.set(2, 1, p::PAPER);
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CLEAR;
    use crate::style::in_palette;

    #[test]
    fn the_pieces_are_in_the_palette_and_the_same_for_a_seed() {
        for seed in 0..20 {
            assert_eq!(cork(seed, 90, 50), cork(seed, 90, 50));
            for c in [cork(seed, 90, 50), paper(seed, 40, 30, false), paper(seed, 40, 30, true), pin(seed)] {
                assert!(in_palette(&c));
            }
        }
        assert_ne!(cork(1, 90, 50), cork(2, 90, 50));
    }

    #[test]
    fn a_paper_keeps_its_size_and_leaves_room_for_the_shadow() {
        let c = paper(3, 40, 30, false);
        assert_eq!((c.w, c.h), (42, 32));
        assert_eq!(c.get(41, 31), p::SHADE);
        assert_eq!(c.get(20, 15), p::PAPER);
        assert_eq!(c.get(0, 31), CLEAR);
    }
}
