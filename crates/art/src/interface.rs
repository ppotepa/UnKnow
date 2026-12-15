//! Interface pieces: a window frame with a title bar, a button, and an icon. These are the kinds the
//! pane crate draws (its window frame with an icon in the title bar, its buttons, its 8 by 8 icons
//! made from a seed and a word); the drawing here is art's own, and pane's code is not changed.
//! Pieces take the shared style: the frame and the button have one outline line of `style::OUTLINE`.
//! The seed chooses the colours and the marks; the size only changes the detail.

use crate::cell::{tier, Cell, Dice, Pen};
use crate::style::OUTLINE;
use present::palette as p;

/// The kinds of interface piece.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Frame,
    Button,
    Icon,
}

/// Every kind of interface piece.
pub const ALL: [Piece; 3] = [Piece::Frame, Piece::Button, Piece::Icon];

/// Draws one interface piece, `size` pixels square.
pub fn draw(piece: Piece, seed: u64, size: i32) -> Cell {
    match piece {
        Piece::Frame => frame(seed, size),
        Piece::Button => button(seed, size),
        Piece::Icon => icon(seed, size),
    }
}

/// A window frame: paper inside, a title bar in one of the cloth colours with a small mark in it,
/// a shadow under the bar, and an ink border.
fn frame(seed: u64, size: i32) -> Cell {
    let mut c = Cell::filled(size, size, p::PAPER);
    let mut d = Dice::new(seed, 90);
    let bar = 20 + 2 * d.below(3) as i32;
    let title = p::CLOTH + d.below(8) as u8;
    {
        let mut pen = Pen::new(&mut c, 64, 64);
        pen.rect(0, 0, 64, bar, title);
        pen.rect(0, bar, 64, bar + 2, p::SHADE);
        mark(&mut pen, seed, 4, 4, 2, p::PAPER);
        pen.rect(0, 0, 64, 1, OUTLINE);
        pen.rect(0, 63, 64, 64, OUTLINE);
        pen.rect(0, 0, 1, 64, OUTLINE);
        pen.rect(63, 0, 64, 64, OUTLINE);
    }
    c
}

/// A button: a raised face in one of the cloth colours, with a light top edge and a dark bottom
/// edge; a pressed button swaps the edges and is a shade darker.
fn button(seed: u64, size: i32) -> Cell {
    let mut c = Cell::new(size, size);
    let mut d = Dice::new(seed, 91);
    let face = p::CLOTH + d.below(8) as u8;
    let pressed = d.chance(1, 3);
    {
        let mut pen = Pen::new(&mut c, 64, 64);
        pen.rect(6, 10, 58, 54, if pressed { p::CLOTH_DARK + (face - p::CLOTH) } else { face });
        let (top, bottom) = if pressed { (p::ROCK_DARK, p::PAPER) } else { (p::PAPER, p::ROCK_DARK) };
        pen.rect(6, 10, 58, 13, top);
        pen.rect(6, 51, 58, 54, bottom);
        if tier(size) >= 2 {
            pen.rect(12, 26, 52, 30, p::PAPER);
        }
    }
    c.outline(OUTLINE);
    c
}

/// An icon: the 8 by 8 mark of the pane crate, made from the seed, in ink on a paper tile. The
/// mark is mirrored from left to right: three columns of random cells and the mirror of each.
fn icon(seed: u64, size: i32) -> Cell {
    let mut c = Cell::filled(size, size, p::PAPER);
    {
        let mut pen = Pen::new(&mut c, 8, 8);
        mark(&mut pen, seed, 0, 0, 1, p::INK);
    }
    c
}

/// The mark: seven rows of three random cells, mirrored about its middle, drawn with its top
/// left corner at unit (x0, y0), each cell `unit` units wide. A cell is on for about half the
/// rolls; the middle column of every third row is always on so that no mark is blank.
fn mark(pen: &mut Pen, seed: u64, x0: i32, y0: i32, unit: i32, colour: u8) {
    let mut d = Dice::new(seed, 92);
    for row in 0..7 {
        for col in 0..3 {
            let on = d.below(100) < 52 || (col == 2 && row % 3 == 1);
            if on {
                // The cell at column `col` and its mirror, in the six middle columns of the mark.
                for cx in [col + 1, 6 - col] {
                    let (ux, uy) = (x0 + cx * unit, y0 + row * unit);
                    pen.rect(ux, uy, ux + unit, uy + unit, colour);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style;

    #[test]
    fn a_frame_has_a_title_bar_and_an_ink_border() {
        let c = draw(Piece::Frame, 4, 32);
        assert!(c.count(OUTLINE) > 0);
        assert!(style::in_palette(&c));
    }

    #[test]
    fn an_icon_is_ink_on_paper() {
        let c = draw(Piece::Icon, 4, 16);
        assert!(c.count(p::INK) > 0 && c.count(p::PAPER) > 0);
        assert_eq!(style::colours(&c), vec![p::INK, p::PAPER]);
    }
}
