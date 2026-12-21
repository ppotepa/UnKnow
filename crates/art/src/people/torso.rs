//! The garment on the upper body, shared by the figure and the portrait: cut, shade, belt,
//! collar and buttons (the clothing layer), and what is worn over it (the armour layer: a leather
//! jerkin, a mail shirt).

use super::head::View;
use super::{outfit, BodyWear, Clothing, Person};
use crate::cell::Pen;
use present::palette as p;

/// The part of the body the garment covers, in pen units: it hangs from `y0` to `y1`,
/// is `hw` wide to each side of `cx` and flares by `flare` more at the bottom.
#[derive(Clone, Copy)]
pub struct Region {
    pub cx: i32,
    pub y0: i32,
    pub y1: i32,
    pub hw: i32,
    pub flare: i32,
}

/// Draws the garment: the cut, its shade, and its belt, hem, collar and buttons.
pub fn garment(pen: &mut Pen, person: &Person, r: &Region, view: View) {
    let (main, shade) = (person.cloth_color(), person.cloth_shade());
    let wp = pen.wpx(2 * r.hw);
    let flare = match person.clothing {
        Clothing::Dress => r.flare + r.hw / 2,
        Clothing::Robe => r.flare + r.hw / 3,
        _ => r.flare,
    };
    cut(pen, r, flare, main);
    let (x0, x1) = (pen.y(r.y0), pen.y(r.y1));
    let split = pen.x(r.cx + r.hw / 2);
    if wp >= 6 {
        pen.cell.recolor_if(main, shade, |x, y| x >= split && y >= x0 && y < x1);
        outfit::pattern(pen, person, r, main, shade);
    }
    garment_details(pen, person, r, flare, wp, view);
}

/// Draws what is worn over the garment, if anything: a jerkin or a mail shirt.
pub fn armour(pen: &mut Pen, person: &Person, r: &Region, view: View) {
    let wp = pen.wpx(2 * r.hw);
    match person.body {
        BodyWear::Nothing => {}
        BodyWear::Jerkin => jerkin(pen, r, wp, view),
        BodyWear::Mail => mail(pen, r, wp),
    }
}

/// The silhouette: rounded shoulders on a body that widens to the hem. The garment starts at the
/// shoulder line, not above it, so it never covers the chin or the mouth of the face layer.
fn cut(pen: &mut Pen, r: &Region, flare: i32, col: u8) {
    pen.ellipse(r.cx, r.y0 + r.hw * 6 / 10 + 1, r.hw, r.hw * 6 / 10 + 1, col);
    pen.trapezoid(r.cx, r.y0 + r.hw * 6 / 10 + 1, r.hw, r.y1, r.hw + flare, col);
}

/// Belt, hem, collar and buttons, depending on the garment and on how wide it is in pixels.
fn garment_details(pen: &mut Pen, person: &Person, r: &Region, flare: i32, wp: i32, view: View) {
    let len = r.y1 - r.y0;
    let skin = person.skin_color();
    let hw_at = |frac: i32| r.hw + flare * frac / 100;
    if wp >= 7 {
        let hem = if person.trim == 0 { person.cloth_shade() } else { person.trim };
        pen.rect(r.cx - hw_at(100), r.y1 - 2, r.cx + hw_at(100), r.y1, hem);
    }
    if wp >= 7 && matches!(person.clothing, Clothing::Tunic | Clothing::Robe | Clothing::Dress) && person.body != BodyWear::Mail {
        let y = r.y0 + len * 55 / 100;
        let belt = if person.clothing == Clothing::Dress { person.cloth_shade() } else { p::TRUNK };
        pen.rect(r.cx - hw_at(40), y, r.cx + hw_at(40), y + 2, belt);
        if wp >= 11 && view == View::Front && person.clothing != Clothing::Dress {
            pen.rect(r.cx - 1, y, r.cx + 2, y + 2, p::CROP);
        }
    }
    if view == View::Front && wp >= 8 && person.body != BodyWear::Mail {
        pen.trapezoid(r.cx, r.y0 + r.hw / 2, (r.hw / 3).max(2), r.y0 + r.hw * 7 / 10, 0, skin);
    }
    if person.clothing == Clothing::Coat && view == View::Front && wp >= 9 {
        pen.rect(r.cx, r.y0 + r.hw / 2, r.cx + 1, r.y1, person.cloth_shade());
        if wp >= 12 {
            for k in 1..=3 {
                pen.dot(r.cx - 2, r.y0 + len * k / 4, p::CROP);
            }
        }
    }
    if wp >= 15 && view != View::Back {
        pen.rect(r.cx - r.hw + 2, r.y0 + len / 3, r.cx - r.hw + 5, r.y0 + len / 3 + 1, p::PAPER);
    }
}

/// A leather jerkin over the upper body: a lighter hide with dark straps and lacing.
fn jerkin(pen: &mut Pen, r: &Region, wp: i32, view: View) {
    let bottom = r.y0 + (r.y1 - r.y0) * 7 / 10;
    pen.ellipse(r.cx, r.y0 + r.hw * 6 / 10 + 1, r.hw, r.hw * 6 / 10 + 1, p::FENCE);
    pen.trapezoid(r.cx, r.y0 + r.hw * 6 / 10 + 1, r.hw, bottom, r.hw, p::FENCE);
    let split = pen.x(r.cx + r.hw / 2);
    let (a, b) = (pen.y(r.y0), pen.y(bottom));
    pen.cell.recolor_if(p::FENCE, p::DOOR, |x, y| x >= split && y >= a && y < b);
    if wp >= 6 {
        pen.rect(r.cx - r.hw, bottom - 2, r.cx + r.hw, bottom, p::TRUNK);
    }
    if wp >= 8 && view == View::Front {
        pen.rect(r.cx, r.y0 + r.hw / 2, r.cx + 1, bottom, p::TRUNK);
    }
    if wp >= 12 && view == View::Front {
        for k in 0..4 {
            let y = r.y0 + r.hw / 2 + k * (bottom - r.y0 - r.hw / 2) / 4;
            pen.rect(r.cx - 3, y, r.cx + 4, y + 1, p::TRUNK);
        }
    }
}

/// A mail shirt: steel with a dotted pattern, bright shoulders and a dark hem.
fn mail(pen: &mut Pen, r: &Region, wp: i32) {
    let bottom = r.y0 + (r.y1 - r.y0) * 8 / 10;
    pen.ellipse(r.cx, r.y0 + r.hw * 6 / 10 + 1, r.hw, r.hw * 6 / 10 + 1, p::ROCK);
    pen.trapezoid(r.cx, r.y0 + r.hw * 6 / 10 + 1, r.hw, bottom, r.hw + 1, p::ROCK);
    let (a, b) = (pen.y(r.y0), pen.y(bottom));
    let split = pen.x(r.cx + r.hw / 2);
    pen.cell.recolor_if(p::ROCK, p::ROCK_DARK, |x, y| x >= split && y >= a && y < b);
    if wp >= 7 {
        let l = pen.x(r.cx - r.hw);
        for y in a..b {
            for x in l..(l + wp + 1) {
                if (x + y) % 2 == 0 && pen.cell.get(x, y) == p::ROCK {
                    pen.cell.set(x, y, p::ROCK_LIGHT);
                }
            }
        }
        pen.rect(r.cx - r.hw, bottom - 2, r.cx + r.hw + 1, bottom, p::ROCK_DARK);
    }
}
