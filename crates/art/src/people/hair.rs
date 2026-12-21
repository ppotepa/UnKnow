//! The hair styles beyond the first five: a plait down the back, a bun on the crown, a fringe down
//! over the brow, a receding hairline with locks at the temples. Shaved sides are the hair's own
//! code (`head::hair_front`), which leaves the locks out.

use super::head::{Head, View};
use super::{HairStyle, Person};
use crate::cell::Pen;

/// The plait of a braided head: down the back from the nape, from behind or from the side.
pub fn behind(pen: &mut Pen, person: &Person, g: &Head) {
    if g.view == View::Front {
        return;
    }
    let col = person.hair_color();
    let x = if g.view == View::Side { g.cx - g.r - 1 } else { g.cx };
    pen.rect(x - 1, g.cy + g.r / 2, x + 2, g.cy + g.r * 2, col);
}

/// What lies on the head of these styles: a bun on the crown, a fringe to the brow, the locks at
/// the temples of a receding hairline.
pub fn extras(pen: &mut Pen, person: &Person, g: &Head) {
    let col = person.hair_color();
    match person.hair_style {
        HairStyle::Bun => {
            let y = if g.view == View::Back { g.cy - g.ry() / 2 } else { g.cy - g.ry() - g.r / 5 };
            pen.ellipse(g.cx, y, (g.r / 3).max(1), (g.r / 3).max(1), col);
        }
        HairStyle::LongFringe if g.view == View::Front => {
            pen.rect(g.cx - g.r, g.cy - g.r * 3 / 10, g.cx + g.r + 1, g.cy - g.r / 8, col);
        }
        HairStyle::Receding if g.view != View::Back => {
            for s in [-1, 1] {
                pen.ellipse(g.cx + s * g.r, g.cy - g.r / 6, (g.r / 4).max(1), (g.r / 3).max(1), col);
            }
        }
        _ => {}
    }
}
