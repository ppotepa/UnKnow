//! The headgear of a figure by its exact kind.

use super::super::head::{self, Head, View};
use super::super::{Gear, HeadWear, Person};
use super::headbox::{block, cap, put, span, HeadBox};
use crate::cell::{Cell, Pen, CLEAR};
use present::palette as p;

/// The gear that is drawn: the exact one, or the plainest of its kind when only the kind was set.
pub fn of(person: &Person) -> Gear {
    if person.gear.wear() == person.head {
        person.gear
    } else {
        Gear::of(person.head)
    }
}

/// Whether the gear hides the hair but for a line at the brow.
fn covers(gear: Gear) -> bool {
    matches!(gear, Gear::Coif | Gear::Headscarf | Gear::Hood)
}

/// Fits the hair to the gear: hidden under a closed one, pressed under the brim of the rest.
pub fn press(hair: &mut Cell, person: &Person, b: &HeadBox) {
    let gear = of(person);
    if gear == Gear::None {
        return;
    }
    let col = person.hair_color();
    for y in 0..hair.h {
        for x in 0..hair.w {
            let brow = y == b.fore && b.view != View::Back && x >= b.row(y).0 && x <= b.row(y).1 && hair.get(x, y) == col;
            if (covers(gear) && !brow) || y < b.fore {
                hair.set(x, y, CLEAR);
            }
        }
    }
}

/// Whether hair still falls before the shoulders under this gear.
pub fn lets_fall(person: &Person) -> bool {
    !covers(of(person))
}

/// The gear on the head.
pub fn draw(c: &mut Cell, person: &Person, g: &Head, b: &HeadBox, rp: i32) {
    let (main, dark) = (p::CLOTH + person.head_color.min(7), p::CLOTH_DARK + person.head_color.min(7));
    let (l, r, top, fore, cx) = (b.l, b.r, b.top, b.fore, b.cx);
    // How far a broad brim stands out.
    let brim = if b.size >= 24 { 4 } else { 2 };
    match of(person) {
        Gear::None => {}
        Gear::Coif => {
            wrap(c, b, p::PAPER, p::ROCK_LIGHT, 0, b.mouth);
            // Tied under the chin.
            if b.view != View::Back {
                for y in b.mouth + 1..=b.chin {
                    put(c, b.row(y).0, y, p::PAPER);
                    put(c, b.row(y).1, y, p::PAPER);
                }
                span(c, cx - 2, cx + 1, b.chin + 1, p::PAPER);
            }
        }
        Gear::Kerchief => {
            cap(c, b, 1, top - 1, fore - 1, main);
            span(c, l - 1, r + 1, fore - 1, dark);
            match b.view {
                // The knot and its ends at the nape.
                View::Front => {
                    block(c, l - 2, l - 1, b.eye, b.eye + 1, main);
                    put(c, l - 2, b.eye + 2, dark);
                }
                View::Side => {
                    cap(c, b, 1, fore, b.eye - 1, main);
                    for y in fore..=b.eye {
                        span(c, cx, b.row(y).1 + 1, y, CLEAR);
                    }
                    block(c, l - 2, l, b.eye, b.mouth, main);
                    block(c, l - 2, l - 2, b.mouth, b.mouth + 2, dark);
                }
                View::Back => {
                    cap(c, b, 1, fore, b.eye, main);
                    block(c, cx - 2, cx + 1, b.eye + 1, b.eye + 2, dark);
                    block(c, cx - 1, cx, b.eye + 3, b.mouth + 1, main);
                }
            }
        }
        Gear::Headscarf => {
            wrap(c, b, main, dark, 1, b.chin);
            // It falls on the shoulders and is knotted under the chin.
            let y = b.chin + 1;
            match b.view {
                View::Front => {
                    for (i, y) in (y - 1..=b.shoulder + 2).enumerate() {
                        let i = i as i32;
                        span(c, l - 1 - i / 2, l + 1 - i / 3, y, main);
                        span(c, r - 1 + i / 3, r + 1 + i / 2, y, main);
                    }
                    block(c, cx - 2, cx + 1, y, y, dark);
                    block(c, cx - 1, cx, y + 1, y + 2, main);
                }
                View::Side => block(c, l - 2, cx, y - 1, b.shoulder + 3, main),
                View::Back => {
                    for (i, y) in (y - 1..=b.shoulder + 4).enumerate() {
                        let i = i as i32;
                        span(c, l - 1 + i.max(0), r + 1 - i, y, main);
                    }
                }
            }
        }
        Gear::Hood => {
            if b.view == View::Back {
                // The dome in the pen's own units, which follows the smallest nod of the head.
                head::hood(&mut Pen::new(c, 64, 96), person, g, false);
            } else {
                wrap(c, b, main, dark, 2, b.chin);
            }
            put(c, cx - 1, top - 3, main);
            put(c, cx, top - 3, main);
            // Its cape over the shoulders.
            for (i, y) in (b.chin + 1..=b.shoulder + 1).enumerate() {
                let i = if b.size >= 24 { (i as i32).min(2 - (b.view == View::Back) as i32) } else { 0 };
                if b.view == View::Front {
                    span(c, l - 2 - i, l + 2, y, main);
                    span(c, r - 2, r + 2 + i, y, main);
                } else {
                    span(c, l - 2 - i, if b.view == View::Back { r + 2 + i } else { cx + 1 }, y, main);
                }
            }
            if b.view == View::Front {
                span(c, l, r, b.shoulder + 1, dark);
            }
        }
        Gear::FeltCap => {
            // Tall and soft, leaning back, with a turned-up edge.
            let lean = if b.view == View::Side { 2 } else { 0 };
            cap(c, b, 0, top - 1, fore - 2, main);
            block(c, l + 2 - lean, r - 2 - lean, top - 3, top - 2, main);
            block(c, l + 3 - lean, r - 4 - lean, top - 4, top - 4, main);
            block(c, l - 1, r + 1, fore - 1, fore, dark);
        }
        Gear::Beret => {
            // Flat and wide, slid to one side.
            span(c, l - 1, r - 2, top - 2, main);
            block(c, l - 3, r, top - 1, top + 1, main);
            span(c, l - 2, r + 1, top + 2, main);
            span(c, l, r, top + 3, dark);
            put(c, l + 2, top - 3, dark);
        }
        Gear::Brimmed => {
            cap(c, b, 0, top - 2, fore - 2, main);
            span(c, l, r, fore - 2, p::INK);
            span(c, l - brim, r + brim, fore - 1, main);
            span(c, l - brim + 1, r + brim - 1, fore, dark);
        }
        Gear::Straw => {
            let (straw, shade) = (p::THATCH + 3, p::THATCH + 1);
            cap(c, b, 0, top - 2, fore - 2, straw);
            span(c, l, r, fore - 2, p::ACCENT);
            span(c, l - brim, r + brim, fore - 1, straw);
            span(c, l - brim + 1, r + brim - 1, fore, shade);
        }
        Gear::Helmet => {
            head::helmet(&mut Pen::new(c, 64, 96), g, rp);
            if b.view != View::Back && b.size >= 24 {
                let x = if b.view == View::Side { r - 1 } else { cx };
                block(c, x, x, fore, b.mouth - 2, p::ROCK_DARK);
            }
        }
    }
}

/// A cloth or hood closed round the head: over the top down to the brow, and down both sides to `end`.
/// `e` is how far it stands out from the skull.
fn wrap(c: &mut Cell, b: &HeadBox, main: u8, dark: u8, e: i32, end: i32) {
    let (top, fore, cx) = (b.top, b.fore, b.cx);
    cap(c, b, e, top - 1, fore - 1, main);
    if e > 0 {
        cap(c, b, 0, top - 2, top - 2, main);
    }
    for y in fore..=end {
        let (a, z) = b.row(y);
        // Below the widest row the cloth hangs straight, so that the chin does not pinch it.
        let (a, z) = if e > 0 && y > b.eye { (b.l, b.r) } else { (a, z) };
        match b.view {
            View::Front => {
                span(c, a - e, a + 1, y, main);
                span(c, z - 1, z + e, y, main);
            }
            View::Side => span(c, a - e, cx, y, main),
            View::Back => span(c, a - e, z + e, y, main),
        }
    }
    if b.view != View::Back {
        span(c, b.row(fore).0, if b.view == View::Side { b.row(fore).1 + 1 } else { b.row(fore).1 }, fore - 1, dark);
    }
}

/// Whether the head is bare, so that a farmer's straw hat of the trade may sit on it.
pub fn bare(person: &Person) -> bool {
    person.head == HeadWear::Bare
}
