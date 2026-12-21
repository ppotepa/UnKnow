//! Lamps: a post with a lantern at its top, a lantern on a bracket, or a brazier on legs. Each is one tile
//! wide and two tiles tall, see-through around it, and stands on the bottom edge of its cell on a plinth.
//! Lit, the glass or the basket burns, and the flame has four frames.

use crate::cell::{Cell, Pen};
use present::palette as p;

/// The kinds of lamp.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LampArt {
    Post,
    Lantern,
    Brazier,
}

/// A lamp `size` pixels wide and twice as tall. Its flame is frame `flame` (0 to 3, others wrap) when lit.
pub fn lamp(kind: LampArt, lit: bool, flame: u8, size: i32) -> Cell {
    let mut c = Cell::new(size, size * 2);
    let mut pen = Pen::new(&mut c, 32, 64);
    pen.rect(12, 60, 20, 64, p::ROCK);
    match kind {
        LampArt::Post => post(&mut pen, lit, flame),
        LampArt::Lantern => lantern(&mut pen, lit, flame),
        LampArt::Brazier => brazier(&mut pen, lit, flame),
    }
    c
}

/// The foot of a lamp: the middle of the bottom edge of its cell, where it stands and casts from.
pub fn lamp_foot(_kind: LampArt, size: i32) -> (i32, i32) {
    (size / 2, size * 2)
}

/// A post of wood with its shaded side, a bar across its top, and a lantern hanging from the bar.
fn post(pen: &mut Pen, lit: bool, frame: u8) {
    pen.rect(14, 14, 18, 60, p::WOOD);
    pen.rect(17, 14, 18, 60, p::TRUNK);
    pen.rect(8, 14, 24, 16, p::TRUNK);
    pen.rect(15, 16, 17, 20, p::INK);
    glass_box(pen, 11, 20, 21, 30, lit, frame);
}

/// A short post with a bracket arm, and a lantern hanging from the end of the arm.
fn lantern(pen: &mut Pen, lit: bool, frame: u8) {
    pen.rect(14, 30, 18, 60, p::WOOD);
    pen.rect(17, 30, 18, 60, p::TRUNK);
    pen.rect(18, 28, 26, 30, p::TRUNK);
    pen.rect(24, 30, 26, 32, p::INK);
    glass_box(pen, 21, 32, 29, 44, lit, frame);
}

/// An iron basket on three legs. Lit, a flame stands in it.
fn brazier(pen: &mut Pen, lit: bool, frame: u8) {
    pen.trapezoid(16, 34, 8, 40, 5, p::ROCK_DARK);
    pen.rect(7, 33, 25, 35, p::INK);
    pen.line(12, 40, 9, 60, 2, p::ROCK_DARK);
    pen.line(16, 40, 16, 60, 2, p::ROCK_DARK);
    pen.line(20, 40, 23, 60, 2, p::ROCK_DARK);
    if lit {
        flame(pen, 16, 33, frame);
    }
}

/// A lantern box, outlined in ink: its glass is lit warm and holds a flame, or it is dark glass.
fn glass_box(pen: &mut Pen, x0: i32, y0: i32, x1: i32, y1: i32, lit: bool, frame: u8) {
    pen.rect(x0, y0, x1, y1, p::INK);
    if lit {
        pen.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, p::WINDOW_LIT);
        flame(pen, (x0 + x1) / 2, y1 - 2, frame);
    } else {
        pen.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1, p::WINDOW);
    }
}

/// A flame standing on `base`, centred on `cx`: an outer tongue and a bright core. Each frame lifts the
/// tongue a little and takes another of the three fire colours.
fn flame(pen: &mut Pen, cx: i32, base: i32, frame: u8) {
    let f = (frame % 4) as usize;
    let lift = [0, 1, 0, 2][f];
    pen.ellipse(cx, base - 3 - lift, 2, 3, p::FIRE + [0, 1, 2, 1][f]);
    pen.ellipse(cx, base - 2 - lift, 1, 2, p::FIRE + 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CLEAR;

    const KINDS: [LampArt; 3] = [LampArt::Post, LampArt::Lantern, LampArt::Brazier];

    #[test]
    fn every_lamp_kind_is_drawn_and_has_its_foot() {
        for kind in KINDS {
            for lit in [false, true] {
                let c = lamp(kind, lit, 0, 32);
                assert_eq!((c.w, c.h), (32, 64), "{kind:?} is one tile wide and two tall");
                assert!(c.px.iter().filter(|&&v| v != CLEAR).count() > 100, "{kind:?} is drawn");
                let (fx, fy) = lamp_foot(kind, 32);
                assert_ne!(c.get(fx, fy - 1), CLEAR, "{kind:?} stands on its foot");
            }
            assert_ne!(lamp(kind, true, 0, 32), lamp(kind, false, 0, 32), "{kind:?} looks different lit");
            assert_ne!(lamp(kind, true, 0, 32), lamp(kind, true, 1, 32), "{kind:?} flickers");
        }
    }
}
