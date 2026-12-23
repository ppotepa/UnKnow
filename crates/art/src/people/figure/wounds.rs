//! The hurts of a person on their figure: a dark red mark when fresh, linen when dressed, then a dark
//! scab, a pink trace and a pale scar. A hurt on an arm, a leg or the body shows on the clothes.

use super::super::head::View;
use super::super::{Healing, Hurt, HurtKind, HurtPart, Person};
use super::headbox::{block, put, span, HeadBox};
use crate::cell::Cell;
use present::palette as p;

const LINEN: u8 = p::PAPER;
const LINEN_SHADE: u8 = p::ROCK_LIGHT;

/// The hurts there are to see.
fn each(person: &Person) -> impl Iterator<Item = Hurt> + '_ {
    person.marks.hurts.iter().copied().filter(|h| h.depth > 0)
}

/// The colour of a hurt that is not under linen.
fn colour(h: Hurt) -> u8 {
    match h.healing {
        Healing::Fresh | Healing::Dressed if h.kind == HurtKind::Bruise => p::CLOTH_DARK + 6,
        Healing::Fresh | Healing::Dressed => p::ROOF_ALT,
        Healing::Scab => p::DOOR,
        Healing::Fading => p::CLOTH + 7,
        Healing::Scar => p::SKIN2,
    }
}

/// Which way the hurt side lies in the picture: -1 its left, 1 its right.
fn toward(h: Hurt, view: View) -> i32 {
    if h.right == (view != View::Back) {
        -1
    } else {
        1
    }
}

/// The mark or patch on the cheek: on the face, under the hair.
pub fn face(c: &mut Cell, person: &Person, b: &HeadBox) {
    for h in each(person) {
        // From behind no cheek is seen; from the side only the near one, which is the right.
        if b.view == View::Back || (b.view == View::Side && !h.right) {
            continue;
        }
        if h.part != HurtPart::Cheek {
            continue;
        }
        let y = b.eye + 2;
        let out = ((b.r - b.l + 1) / 4).max(2);
        let x = match (b.view, toward(h, b.view)) {
            (View::Side, _) => b.r - 2,
            (_, -1) => b.cx - out - 1,
            _ => b.cx + out - 1,
        };
        if h.healing == Healing::Dressed {
            block(c, x, x + 1, y, y + 1, LINEN);
            put(c, x + 1, y + 1, LINEN_SHADE);
        } else {
            put(c, x, y, colour(h));
            if h.depth > 1 {
                put(c, x + 1, y + 1, colour(h));
            }
        }
    }
}

/// The jaw: over the collar, so that the chin keeps it.
fn jaw(c: &mut Cell, h: Hurt, b: &HeadBox) {
    if b.view == View::Back || (b.view == View::Side && !h.right) {
        return;
    }
    // From the side the near jaw is toward the front of the head.
    let s = if b.view == View::Side { 1 } else { toward(h, b.view) };
    let (a, z) = b.row(b.mouth);
    // The pixel at the edge of the face, and the step inward from it.
    let (edge, step) = if s < 0 { (a + 1, 1) } else { (z - 1, -1) };
    let row = b.mouth;
    if h.healing == Healing::Dressed {
        for i in 0..2 {
            put(c, edge + i * step, row, LINEN);
            put(c, edge + i * step, row + 1, LINEN);
        }
        // The linen runs on under the chin.
        for i in 1..=(b.cx - edge).abs().max(2) {
            put(c, edge + i * step, b.chin, LINEN);
            put(c, edge + i * step, b.chin + 1, LINEN_SHADE);
        }
    } else {
        put(c, edge, row, colour(h));
        put(c, edge + step, row + 1, colour(h));
        put(c, edge, row + 1, colour(h));
        if h.depth > 1 {
            put(c, edge + 2 * step, row + 2, colour(h));
        }
    }
}

/// The brow, over the hair and under a hat, and the jaw.
pub fn brow(c: &mut Cell, person: &Person, b: &HeadBox) {
    for h in each(person).filter(|h| h.part == HurtPart::Jaw) {
        jaw(c, h, b);
    }
    for h in each(person).filter(|h| h.part == HurtPart::Brow) {
        if h.healing == Healing::Dressed {
            // A band round the forehead, with a patch over the hurt.
            span(c, b.row(b.fore).0, b.row(b.fore).1, b.fore, LINEN);
            let x = if toward(h, b.view) < 0 { b.l + 1 } else { b.r - 2 };
            if b.view != View::Back && (b.view == View::Front || h.right) {
                block(c, x, x + 1, b.fore - 1, b.fore, LINEN);
                put(c, x, b.fore, p::ROOF_ALT);
            }
        } else if b.view == View::Front || (b.view == View::Side && h.right) {
            let x = match (b.view, toward(h, b.view)) {
                (View::Side, _) => b.r - 2,
                (_, -1) => b.l + 2,
                _ => b.r - 3,
            };
            // Above the brow, clear of the eye.
            put(c, x, b.fore, colour(h));
            put(c, x + 1, b.fore, colour(h));
            if h.depth > 1 {
                put(c, x, b.fore - 1, colour(h));
            }
        }
    }
}

/// The trunk of a figure in pixels: the rows of the shoulders and the hips, the column right of the
/// middle and the half width.
#[derive(Clone, Copy)]
pub struct Trunk {
    pub top: i32,
    pub hip: i32,
    pub cx: i32,
    pub half: i32,
}

/// The arm and the body, over garment and armour.
pub fn trunk(c: &mut Cell, person: &Person, t: &Trunk, view: View) {
    let Trunk { top, hip, cx, half } = *t;
    let waist = top + (hip - top) * 6 / 10;
    for h in each(person) {
        let s = toward(h, view);
        let near = view != View::Side || h.right;
        match h.part {
            // A sling from the far shoulder to the forearm, which lies across the breast.
            HurtPart::Arm if h.healing == Healing::Dressed => {
                let low = waist - 1;
                for y in top..=low {
                    let x = match view {
                        View::Side => cx + (y - top) * half / (low - top).max(1) - half / 2,
                        _ => cx - s * (half - 1) + s * (y - top) * (2 * half - 3) / (low - top).max(1),
                    };
                    span(c, x - 1, x, y, LINEN);
                }
                if view != View::Back {
                    let (a, z) = if view == View::Side { (cx - 2, cx + half) } else { (cx - half + 1, cx + half - 2) };
                    block(c, a, z, low, low + 2, LINEN);
                    span(c, a, z, low + 2, LINEN_SHADE);
                    let hand = if s < 0 { z } else { a };
                    block(c, hand, hand + 1, low, low + 1, person.skin_color());
                }
            }
            HurtPart::Arm if near => {
                let x = if view == View::Side { cx } else { cx + s * (half + (s < 0) as i32) - (s > 0) as i32 };
                spot(c, x, top + (hip - top) / 3, h);
            }
            HurtPart::Body if h.healing == Healing::Dressed => {
                block(c, cx - half, cx + half - 1, waist - 2, waist, LINEN);
                span(c, cx - half, cx + half - 1, waist, LINEN_SHADE);
            }
            HurtPart::Body => {
                let x = if view == View::Side { cx - 1 } else { cx + s * half / 2 - 1 };
                spot(c, x, waist - 2, h);
            }
            _ => {}
        }
    }
}

/// One leg's hurt, at its column `x` and the row of its foot.
pub fn leg(c: &mut Cell, h: Hurt, x: i32, foot: i32, width: i32) {
    let half = (width / 2).max(1);
    let y = foot - (foot / 9).max(3);
    if h.healing == Healing::Dressed {
        block(c, x - half, x + half - 1, y - 1, y, LINEN);
        put(c, x + half - 1, y, LINEN_SHADE);
    } else {
        spot(c, x - 1, y - 1, h);
    }
}

/// A small mark on the cloth, larger for a deeper hurt.
fn spot(c: &mut Cell, x: i32, y: i32, h: Hurt) {
    let col = colour(h);
    span(c, x, x + 1, y, col);
    if h.depth > 1 {
        span(c, x, x + 1, y + 1, col);
    }
    if h.depth > 2 {
        put(c, x, y - 1, col);
    }
}
