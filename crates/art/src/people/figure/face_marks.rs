//! The marks of a life on a figure's face and head: a bandage, a bruise, dirt, pallor and a flush. The
//! scar is one of the face's fine features (`features::fine`).

use super::super::head::View;
use super::super::{Dirt, Person};
use super::headbox::{put, span, HeadBox};
use crate::cell::Cell;
use present::palette as p;

/// A paler skin than the person's own.
fn pale(skin: u8) -> u8 {
    match skin {
        0 => p::SKIN2,
        s => p::SKIN + s.min(3) - 1,
    }
}

/// Pallor: the skin of the face and neck turns a tone paler.
pub fn pallor(skin: &mut Cell, person: &Person, b: &HeadBox) {
    if person.marks.pallor == 0 {
        return;
    }
    let (own, to) = (person.skin_color(), pale(person.skin));
    skin.recolor_if(own, to, |_, y| y <= b.chin + 2);
}

/// What lies on the skin of the face.
pub fn face(c: &mut Cell, person: &Person, b: &HeadBox) {
    if b.view == View::Back || b.size < 24 {
        return;
    }
    let (marks, cx, eye) = (person.marks, b.cx, b.eye);
    let front = b.view == View::Front;
    // The cheeks, on the picture's left and right; from the side only the near one.
    let gap = ((b.r - b.l + 1) / 4).max(2);
    let cheeks: &[i32] = if front { &[cx - gap - 1, cx + gap] } else { &[b.r - 2] };
    if marks.flush > 0 {
        for &x in cheeks {
            put(c, x, eye + 2, p::ACCENT);
        }
    }
    if marks.bruise > 0 {
        // Under the eye on the picture's left.
        let x = cheeks[0];
        let col = p::CLOTH_DARK + 6;
        span(c, x, x + 1, eye + 2, col);
        if marks.bruise >= 2 {
            span(c, x, x + 1, eye + 3, col);
        }
    }
    if marks.dirt > 0 && b.size >= 32 {
        let col = match marks.dirt_kind {
            Dirt::Soot => p::ROCK_DARK,
            Dirt::Flour => p::PAPER,
            Dirt::Clay => p::ROOF,
            Dirt::Sawdust => p::THATCH + 3,
            Dirt::Ink => p::WATER,
            Dirt::Soil => p::DIRT,
        };
        let spots = [(cheeks[0], eye + 3), (cheeks[cheeks.len() - 1], eye + 2), (cx + 1, b.fore + 1)];
        for &(x, y) in spots.iter().take(marks.dirt as usize) {
            put(c, x, y, col);
            put(c, x + 1, y, col);
        }
    }
}

/// A linen band round the forehead, over the hair and under a hat.
pub fn bandage(c: &mut Cell, person: &Person, b: &HeadBox) {
    if person.marks.bandage == 0 {
        return;
    }
    let rows = 1 + (b.size >= 32) as i32;
    for y in b.fore + 1 - rows..=b.fore {
        let (a, z) = b.row(y);
        span(c, a, z, y, p::PAPER);
    }
    // The loose end.
    if b.view != View::Back {
        put(c, b.l - 1, b.fore + 1, p::PAPER);
    } else {
        put(c, b.cx, b.fore + 1, p::PAPER);
    }
}
