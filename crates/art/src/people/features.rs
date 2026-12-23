//! The marks and features of a face beyond its shape: stubble and a moustache, freckles, a scar and
//! a bandage. The freckles and the scar are drawn only from a figure's width of 24 pixels up (see
//! `head::FINE`); the facial hair and the bandage at every size where they show at all.

use super::head::{Head, View};
use super::{FacialHair, Person};
use crate::cell::{Cell, Dice, Pen};
use present::palette as p;

/// Stubble along the jaw, or a moustache over the mouth, in the hair colour. Seen from the front
/// (the moustache) or from either side (the stubble); none from behind.
pub fn facial(pen: &mut Pen, person: &Person, g: &Head, rp: i32) {
    let col = person.hair_color();
    match person.facial {
        FacialHair::Stubble if g.view != View::Back && rp >= 4 => {
            let reach = g.r * 5 / 10;
            for i in (-reach..=reach).step_by(2) {
                pen.dot(g.cx + i, g.cy + g.r * 7 / 10, col);
            }
        }
        FacialHair::Moustache if g.view == View::Front && rp >= 4 => {
            pen.rect(g.cx - g.r * 3 / 10, g.cy + g.r * 4 / 10, g.cx + g.r * 3 / 10 + 1, g.cy + g.r * 4 / 10 + 1, col);
        }
        _ => {}
    }
}

/// The freckles and the scar of a face seen from the front, at the head's pixel centre `(cx, cy)` and
/// radius `rp`: a few freckles across the cheeks, and a pale line across one cheek when the person
/// has a scar.
pub fn fine(c: &mut Cell, person: &Person, cx: i32, cy: i32, rp: i32, d: &mut Dice) {
    if person.freckles {
        for _ in 0..4 {
            c.set(cx - rp / 2 + d.below(rp as u32), cy + rp / 4 + d.below(2), person.skin_shade());
        }
    }
    // A pale line down the cheek on the picture's right, longer for a worse scar.
    if person.marks.scar > 0 {
        for i in 0..1 + person.marks.scar.min(3) as i32 {
            let x = cx + rp * 2 / 5 + 1 - i / 2;
            c.set(x, cy + rp / 8 + 1 + i, if i % 2 == 0 { p::ACCENT } else { p::PAPER });
        }
    }
}

/// A bandage round the head at the brow: a plaster band across the forehead.
pub fn bandage(pen: &mut Pen, g: &Head, rp: i32) {
    if rp < 3 {
        return;
    }
    pen.rect(g.cx - g.r, g.cy - g.r * 4 / 10 - 1, g.cx + g.r + 1, g.cy - g.r * 3 / 10 + 1, p::PLASTER);
}
