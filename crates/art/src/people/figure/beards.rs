//! The facial hair of a figure by its exact kind: most of it on the face, the long beards hanging before
//! the garment. Under a size of 24 every chin beard is the same patch.

use super::super::head::View;
use super::super::{FacialHair, Person};
use super::headbox::{block, put, span, HeadBox};
use crate::cell::Cell;
use present::palette as p;

/// The kind that is drawn: `beard` decides whether the chin is covered, `facial` how.
fn of(person: &Person) -> FacialHair {
    if person.facial.is_beard() == person.beard {
        person.facial
    } else if person.beard {
        FacialHair::Beard
    } else {
        FacialHair::None
    }
}

/// The hair on the face, from the front or the side.
pub fn face(c: &mut Cell, person: &Person, b: &HeadBox) {
    let kind = of(person);
    if b.view == View::Back || kind == FacialHair::None {
        return;
    }
    let col = person.hair_color();
    let (chin, mouth, cx) = (b.chin, b.mouth, b.cx);
    let front = b.view == View::Front;
    // From the side only the right half of the face is seen, about a column near the profile.
    let mid = if front { cx } else { b.r - 2 };
    let half = ((b.r - b.l) / 4).max(1);
    let lip = |c: &mut Cell, extra: i32| span(c, mid - half - extra, mid + half - 1 + extra, mouth - 1, col);
    // The jaw from the row `from` down to the chin, its whole width.
    let jaw = |c: &mut Cell, from: i32| {
        for y in from..=chin {
            let (a, z) = b.row(y);
            span(c, if front { a } else { cx - 1 }, z, y, col);
        }
    };
    let small = b.size < 24;
    match kind {
        FacialHair::None => {}
        FacialHair::Stubble => {
            for y in (mouth..=chin).step_by(2) {
                let (a, z) = b.row(y);
                for x in ((if front { a + 1 } else { cx })..z).step_by(2) {
                    put(c, x, y, col);
                }
            }
        }
        FacialHair::Moustache => lip(c, 0),
        FacialHair::LongMoustache => {
            lip(c, 1);
            if !small {
                for x in [mid - half - 1, mid + half] {
                    block(c, x, x, mouth - 1, chin, col);
                }
            }
        }
        FacialHair::Sideburns => {
            // Broad patches in from the edge of the face, so that the hair beside them does not swallow them.
            for y in b.eye + 1..=mouth {
                let (a, z) = b.row(y);
                if front {
                    span(c, a, a + b.thick() + (y >= mouth - 1) as i32, y, col);
                    span(c, z - b.thick() - (y >= mouth - 1) as i32, z, y, col);
                } else {
                    span(c, cx - 1, cx + (y >= mouth - 1) as i32, y, col);
                }
            }
        }
        FacialHair::Goatee if !small => {
            lip(c, 0);
            block(c, mid - half + 1, mid + half - 2, mouth + 1, chin + 1, col);
            put(c, mid - half, mouth, col);
            put(c, mid + half - 1, mouth, col);
        }
        FacialHair::Trimmed if !small => {
            // A thin edge along the jaw, its two bottom rows solid.
            for y in b.eye + 1..=chin {
                let (a, z) = b.row(y);
                put(c, if front { a } else { cx - 1 }, y, col);
                put(c, z, y, col);
            }
            jaw(c, chin - 1);
        }
        FacialHair::Beard | FacialHair::Goatee | FacialHair::Trimmed | FacialHair::LongBeard | FacialHair::BraidedBeard => {
            for y in b.eye + 1..mouth {
                let (a, z) = b.row(y);
                put(c, if front { a } else { cx - 1 }, y, col);
                put(c, z, y, col);
            }
            lip(c, 0);
            jaw(c, mouth);
            if front {
                span(c, mid - half, mid + half - 1, chin + 1, col);
            }
        }
    }
}

/// The part of a long or plaited beard below the chin, drawn over the garment.
pub fn fall(c: &mut Cell, person: &Person, b: &HeadBox) {
    let kind = of(person);
    if b.view == View::Back || !matches!(kind, FacialHair::LongBeard | FacialHair::BraidedBeard) {
        return;
    }
    let col = person.hair_color();
    let mid = if b.view == View::Front { b.cx } else { b.r - 2 };
    let half = ((b.r - b.l) / 3).max(2);
    let end = b.shoulder + (b.chin - b.top) / 2;
    let y0 = b.chin + 1;
    if kind == FacialHair::LongBeard {
        for y in y0..=end {
            let w = (half - (y - y0) / 3).max(1);
            span(c, mid - w, mid + w - 1, y, col);
        }
    } else {
        block(c, mid - half, mid + half - 1, y0, y0 + 1, col);
        for y in y0 + 2..=end {
            let two = if col == p::HAIR + 1 { p::HAIR } else { p::HAIR + 1 };
            put(c, mid - 1, y, if y % 2 == 0 { col } else { two });
            put(c, mid, y, if y % 2 == 0 { two } else { col });
        }
        span(c, mid - 1, mid, end + 1, p::ACCENT);
        span(c, mid - 1, mid, end + 2, col);
    }
}
