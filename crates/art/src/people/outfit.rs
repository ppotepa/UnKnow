//! What a trade wears over the garment, the cloth's pattern, and the straw hat of a farmer. The
//! garment itself is `torso::garment`; the trim of its hem is set there from `Person::trim`.

use super::head::{Head, View};
use super::torso::Region;
use super::{Outfit, Pattern, Person};
use crate::cell::Pen;
use present::palette as p;

/// The cloth pattern: the garment's cloth taken to its shade in stripes, a check or patches, inside
/// the garment's region.
pub fn pattern(pen: &mut Pen, person: &Person, r: &Region, main: u8, shade: u8) {
    let (x0, x1) = (pen.x(r.cx - r.hw), pen.x(r.cx + r.hw));
    let (y0, y1) = (pen.y(r.y0), pen.y(r.y1));
    let mark: fn(i32, i32) -> bool = match person.pattern {
        Pattern::Plain => return,
        Pattern::Stripes => |x, _| (x / 2) % 2 == 0,
        Pattern::Check => |x, y| (x / 2 + y / 2) % 2 == 0,
        Pattern::Patches => |x, y| (x * 7 + y * 3) % 11 < 2,
    };
    pen.cell.recolor_if(main, shade, |x, y| x >= x0 && x < x1 && y >= y0 && y < y1 && mark(x, y));
}

/// What is worn over the garment for the trade: a linen or leather apron over the front, a tabard
/// with its trim, a smock's yoke and collar, a hood's cape over the shoulders.
pub fn over(pen: &mut Pen, person: &Person, r: &Region, view: View) {
    let len = r.y1 - r.y0;
    let front = view == View::Front;
    let panel = (r.cx - r.hw / 2, r.cx + r.hw / 2 + 1);
    match person.outfit {
        Outfit::Plain | Outfit::StrawHat | Outfit::Waistcoat => {}
        Outfit::Apron | Outfit::LeatherApron if view != View::Back => {
            let col = if person.outfit == Outfit::Apron { p::PLASTER } else { p::DOOR };
            pen.rect(panel.0, r.y0 + len * 35 / 100, panel.1, r.y1 - 1, col);
            if front {
                pen.rect(r.cx - 1, r.y0 + len / 5, r.cx + 2, r.y0 + len * 35 / 100, col);
            }
        }
        Outfit::Tabard if front => {
            let col = if person.trim == 0 { p::PAPER } else { person.trim };
            pen.rect(r.cx - 1, r.y0 + r.hw / 2, r.cx + 2, r.y1 - 1, col);
            pen.rect(r.cx - r.hw / 2, r.y0 + len * 55 / 100, r.cx + r.hw / 2 + 1, r.y0 + len * 55 / 100 + 2, col);
        }
        Outfit::Smock => {
            pen.rect(r.cx - r.hw + 1, r.y0 + 1, r.cx + r.hw, r.y0 + r.hw * 3 / 4, p::PLASTER);
            if front {
                pen.rect(r.cx - 2, r.y0, r.cx + 3, r.y0 + 2, p::PAPER);
            }
        }
        Outfit::Hood => {
            pen.rect(r.cx - r.hw, r.y0, r.cx + r.hw + 1, r.y0 + 6, person.cloth_shade());
        }
        Outfit::Apron | Outfit::LeatherApron | Outfit::Tabard => {}
    }
}

/// A farmer's straw hat, wide in the brim, on a head with no other headwear.
pub fn straw_hat(pen: &mut Pen, g: &Head, rp: i32) {
    let top = g.cy - g.ry() * 6 / 10;
    pen.ellipse(g.cx, top, g.r * 16 / 10, g.r * 3 / 10 + 1, p::THATCH + 1);
    pen.ellipse(g.cx, top - 1, g.r * 7 / 10, g.r * 4 / 10 + 1, p::THATCH);
    if rp >= 5 {
        pen.rect(g.cx - g.r * 7 / 10, top, g.cx + g.r * 7 / 10 + 1, top + 1, p::THATCH + 2);
    }
}
