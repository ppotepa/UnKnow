//! What tells the garments and the clothes of trades apart, over the body of the garment: collars, seams,
//! a waistcoat's fronts, and the tape or chain round the neck.

use super::super::head::View;
use super::super::{Accessory, BodyWear, Garment, Outfit, Person};
use super::headbox::{block, put, span};
use crate::cell::Cell;
use present::palette as p;

/// The garment's front in pixels: the row of the shoulders and of the hem, the column right of the middle
/// and the half width.
#[derive(Clone, Copy)]
pub struct Chest {
    pub top: i32,
    pub hem: i32,
    pub cx: i32,
    pub half: i32,
    pub size: i32,
}

/// The garment that is drawn: the exact one, or the plainest of its kind when only the kind was set.
pub fn of(person: &Person) -> Garment {
    if person.garment.clothing() == person.clothing {
        person.garment
    } else {
        Garment::of(person.clothing)
    }
}

/// The marks of the garment and the trade, from the front; the fur collar shows from every side.
pub fn draw(c: &mut Cell, person: &Person, at: &Chest, view: View) {
    let Chest { top, hem, cx, half, size } = *at;
    let (shade, skin) = (person.cloth_shade(), person.skin_color());
    let trim = if person.trim == 0 { p::PAPER } else { person.trim };
    let front = view == View::Front;
    let belt = top + (hem - top) * 55 / 100;
    let garment = of(person);
    if garment == Garment::FurCoat {
        fur(c, at, view);
    }
    if front && person.body == BodyWear::Nothing {
        // The body's own slit of skin is a dash at this size: each garment cuts its own neck.
        for y in top..top + 7 {
            for x in cx - half..cx + half {
                if c.get(x, y) == skin {
                    put(c, x, y, person.cloth_color());
                }
            }
        }
        match garment {
            Garment::Shirt => span(c, cx - 2, cx + 1, top + 1, skin),
            Garment::FurCoat => {}
            Garment::Tunic => {
                // A slit neck with a border.
                span(c, cx - 3, cx + 2, top + 1, trim);
                block(c, cx - 2, cx + 1, top + 2, top + 2, trim);
                block(c, cx - 1, cx, top + 1, top + 3, skin);
            }
            Garment::LacedShirt => {
                block(c, cx - 2, cx + 1, top + 1, belt - 1, p::PAPER);
                if size >= 32 {
                    for y in top + 2..belt {
                        put(c, cx - 1 + (y % 2), y, p::INK);
                    }
                } else {
                    block(c, cx - 1, cx, top + 1, top + 2, skin);
                }
            }
            Garment::Kaftan => {
                // A standing collar, and closed down the middle with clasps.
                block(c, cx - 3, cx + 2, top, top + 1, shade);
                block(c, cx - 1, cx, top + 1, hem - 2, shade);
                for y in (top + 3..hem - 2).step_by(3) {
                    span(c, cx - 1, cx, y, p::CROP);
                }
            }
            Garment::Gown => {
                // A low wide neck over a white shift.
                span(c, cx - half + 2, cx + half - 3, top + 1, skin);
                span(c, cx - half + 3, cx + half - 4, top + 2, skin);
                span(c, cx - half + 2, cx + half - 3, top + 3, p::PAPER);
            }
            Garment::Robe => {
                // Folds crossed in front.
                for i in 0..belt - top {
                    let x = cx - half / 2 - 1 + i * (half + 2) / (belt - top).max(1);
                    span(c, x, x + 1, top + 1 + i, trim);
                    put(c, 2 * cx - 1 - x, top + 1 + i, shade);
                }
                block(c, cx - 1, cx, top + 1, top + 2, skin);
            }
        }
    }
    if person.outfit == Outfit::Waistcoat {
        waistcoat(c, person, at, view);
    }
    match person.accessory {
        Accessory::Tape if front => {
            span(c, cx - 3, cx + 2, top + 1, p::PAPER);
            block(c, cx - 3, cx - 3, top + 2, belt, p::PAPER);
            block(c, cx + 2, cx + 2, top + 2, belt - 2, p::PAPER);
        }
        Accessory::Chain if front => {
            for (i, y) in (top + 1..top + 5).enumerate() {
                let i = i as i32;
                put(c, cx - 4 + i, y, p::CROP);
                put(c, cx + 3 - i, y, p::CROP);
            }
            block(c, cx - 1, cx, top + 5, top + 6, p::CROP);
        }
        Accessory::Tape | Accessory::Chain if view == View::Side => span(c, cx - 2, cx + 2, top + 1, if person.accessory == Accessory::Tape { p::PAPER } else { p::CROP }),
        _ => {}
    }
}

/// A broad collar of fur over the shoulders and down the fronts.
fn fur(c: &mut Cell, at: &Chest, view: View) {
    let Chest { top, cx, half, .. } = *at;
    let dot = |c: &mut Cell, a: i32, z: i32, y: i32| {
        for x in a..=z {
            put(c, x, y, if (x + 2 * y) % 3 == 0 { p::TRUNK } else { p::FIELD });
        }
    };
    for y in top..=top + 2 {
        dot(c, cx - half - 1 + (y == top) as i32, cx + half - (y == top) as i32, y);
    }
    if view == View::Front {
        for i in 0..5 {
            dot(c, cx - half / 2 - 1 + i / 3, cx - 1, top + 3 + i);
            dot(c, cx, cx + half / 2 - i / 3, top + 3 + i);
        }
    }
}

/// Two dark open fronts over the garment, which shows between them.
fn waistcoat(c: &mut Cell, person: &Person, at: &Chest, view: View) {
    let Chest { top, hem, cx, half, .. } = *at;
    let col = p::CLOTH_DARK + (person.cloth + 4) % 8;
    let end = top + (hem - top) * 60 / 100;
    for y in top + 1..=end {
        // The opening narrows to the buttons.
        let gap = (3 - (y - top) / 3).max(1);
        match view {
            View::Front => {
                span(c, cx - half + 1, cx - gap - 1, y, col);
                span(c, cx + gap, cx + half - 2, y, col);
            }
            _ => span(c, cx - half + 1, cx + half - 2, y, col),
        }
    }
    if view == View::Front {
        for y in [end - 1, end - 3] {
            put(c, cx - 2, y, p::CROP);
        }
    }
}
