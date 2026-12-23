//! The hair of a figure by its exact cut, in three parts: what lies behind the head, what lies on it
//! and what falls before the shoulders, over the garment.

use super::super::head::View;
use super::super::{Cut, HairStyle, Person};
use super::headbox::{block, cap, put, span, HeadBox};
use crate::cell::Cell;
use present::palette as p;

/// The cut that is drawn: the exact one, or the plainest of the style when only the style was set.
pub fn of(person: &Person) -> Cut {
    if person.cut.style() == person.hair_style {
        person.cut
    } else {
        Cut::of(person.hair_style)
    }
}

/// A second tone of the hair, for partings, plaits and curls.
fn tone(col: u8) -> u8 {
    if col == p::HAIR || col == p::HAIR + 2 {
        p::HAIR + 1
    } else if col == p::HAIR + 1 {
        p::HAIR
    } else if col >= p::HAIR_AGE {
        p::ROCK_DARK
    } else if col >= p::HAIR + 6 {
        p::ROCK_LIGHT
    } else {
        p::HAIR + 2
    }
}

/// How far down loose hair reaches.
fn long_end(b: &HeadBox) -> i32 {
    b.shoulder + (b.chin - b.top) / 3
}

/// A plait: a lock whose rows alternate in tone, from `y0` to `y1`, with a band and a tuft at the end.
fn plait(c: &mut Cell, x: i32, thick: i32, y0: i32, y1: i32, col: u8) {
    for y in y0..=y1 {
        for i in 0..thick {
            put(c, x + i, y, if (y + i) % 2 == 0 { col } else { tone(col) });
        }
    }
    span(c, x, x + thick - 1, y1 + 1, p::ACCENT);
    span(c, x, x + thick - 1, y1 + 2, col);
}

/// What lies behind the head: the mass of long hair, the tails, knots and the plait down the back.
pub fn behind(c: &mut Cell, person: &Person, b: &HeadBox) {
    let col = person.hair_color();
    let (l, r, t) = (b.l, b.r, b.thick());
    let side = b.view == View::Side;
    let front = b.view == View::Front;
    // From the side the back of the head is on the left, and hair behind stays there.
    let right = if side { b.cx } else { r + 1 };
    match of(person) {
        Cut::Long | Cut::CentrePart | Cut::HalfUp => block(c, l - 1, right, b.fore, long_end(b), col),
        Cut::Waves | Cut::Ringlets => {
            for y in b.fore..=long_end(b) {
                let out = ((y / 2) % 2 == 0) as i32;
                span(c, l - 1 - out, if side { right } else { right + out }, y, col);
            }
        }
        Cut::Bob => block(c, l - 1, right, b.fore, b.mouth + 1, col),
        Cut::Ponytail if front => block(c, l - t, l, b.eye + 1, b.shoulder + 1, col),
        Cut::Ponytail if side => {
            block(c, l - t, l, b.eye, b.mouth, col);
            block(c, l - t - 1, l - 2, b.mouth - 1, b.shoulder + 2, col);
        }
        Cut::HighTail if front => {
            block(c, l - t, l + 1, b.top - 1, b.fore, col);
            block(c, l - t - 1, l - 1, b.fore, b.mouth, col);
        }
        Cut::HighTail if side => {
            block(c, l - t, l + 1, b.top, b.top + 2, col);
            block(c, l - t - 1, l - 1, b.top + 1, b.mouth, col);
        }
        // A low knot: from the front only its sides show past the neck.
        Cut::LowBun if front => {
            for x in [l - 1, r] {
                block(c, x, x + 1, b.mouth - 1, b.chin, col);
            }
        }
        Cut::LowBun if side => block(c, l - t, l + 1, b.mouth - 2, b.chin, col),
        _ => {}
    }
}

/// The hair on the head.
pub fn front(c: &mut Cell, person: &Person, b: &HeadBox) {
    let col = person.hair_color();
    let two = tone(col);
    let cut = of(person);
    match b.view {
        View::Back => back(c, cut, col, b),
        View::Front => face_side(c, cut, col, two, b),
        View::Side => profile(c, cut, col, two, b),
    }
}

/// From the front: the hairline, the parting and the locks at the sides of the face.
fn face_side(c: &mut Cell, cut: Cut, col: u8, two: u8, b: &HeadBox) {
    let (l, r, top, fore, cx) = (b.l, b.r, b.top, b.fore, b.cx);
    let w = r - l + 1;
    match cut {
        Cut::Shaved => {
            for y in top..=top + 1 {
                for x in b.row(y).0..=b.row(y).1 {
                    if (x + y) % 2 == 0 && b.size >= 24 {
                        put(c, x, y, col);
                    }
                }
            }
        }
        Cut::Buzz => {
            cap(c, b, 0, top, (top + fore) / 2, col);
            for x in [l, r] {
                put(c, x, fore, col);
            }
        }
        Cut::Crop => {
            cap(c, b, 0, top - 1, fore - 1, col);
            for x in [l, r] {
                block(c, x, x, fore - 1, b.eye - 1, col);
            }
        }
        Cut::SidePart => {
            cap(c, b, 0, top - 1, fore - 1, col);
            span(c, cx, r, fore, col);
            block(c, r, r + 1, top + 1, b.eye - 1, col);
            put(c, l, fore, col);
            // The parting shows the skin, on the picture's left.
            block(c, l + w / 3, l + w / 3, top - 1, top + 1, two);
        }
        Cut::Tousled => {
            cap(c, b, 1, top, fore - 1, col);
            for x in (l + 1..r).step_by(2) {
                put(c, x, top - 1, col);
                put(c, x + 1, fore, col);
            }
            for (x, y) in [(l - 1, top + 2), (r + 1, top + 1), (l - 1, b.eye - 1), (r + 1, b.eye - 1)] {
                put(c, x, y, col);
            }
        }
        Cut::CloseCurls => {
            cap(c, b, 0, top - 1, fore, col);
            for y in top - 1..=fore {
                for x in (l - 1..=r + 1).filter(|x| (x + y) % 2 == 0) {
                    if c.get(x, y) == col {
                        put(c, x, y, two);
                    } else if y <= top + 1 && x >= b.row(y).0 - 1 && x <= b.row(y).1 + 1 {
                        put(c, x, y, col);
                    }
                }
            }
            for x in [l, r] {
                block(c, x, x, fore, b.eye - 1, col);
            }
        }
        Cut::Curls => {
            cap(c, b, 2, top, fore - 1, col);
            cap(c, b, 0, top - 2, top - 1, col);
            for x in (l - 1..=r).step_by(3) {
                span(c, x, x + 1, top - 2, col);
                put(c, x, fore, col);
                put(c, x + 1, top, two);
            }
            for x in [l - 2, r] {
                block(c, x, x + 2, fore, b.mouth, col);
                for y in (fore + 1..=b.mouth).step_by(3) {
                    put(c, x + 1, y, two);
                    put(c, if x < cx { x } else { x + 2 }, y + 1, crate::cell::CLEAR);
                }
            }
        }
        Cut::Bowl => {
            // A level edge down to the brows, all the way round.
            cap(c, b, 1, top - 1, b.eye - 2, col);
            for x in [l - 1, r] {
                block(c, x, x + 1, b.eye - 2, b.eye + 1, col);
            }
            span(c, l, r, b.eye - 2, two);
        }
        Cut::ShavedSides => {
            let inset = w / 4;
            block(c, l + inset, r - inset, top - 2, fore, col);
            for y in top + 1..=b.eye {
                for x in [b.row(y).0, b.row(y).1] {
                    if y % 2 == 0 {
                        put(c, x, y, col);
                    }
                }
            }
        }
        Cut::Long | Cut::Waves | Cut::Ringlets | Cut::Bob | Cut::HalfUp | Cut::CentrePart => {
            cap(c, b, 1, top - 1, fore - 1, col);
            let end = if cut == Cut::Bob { b.mouth + 1 } else { b.chin };
            for y in fore..=end {
                let out = if matches!(cut, Cut::Waves | Cut::Ringlets) { ((y / 2) % 2 == 0) as i32 } else { 0 };
                span(c, l - 1 - out, l - out, y, col);
                span(c, r + out, r + 1 + out, y, col);
                if cut == Cut::Ringlets && y % 2 == 0 {
                    put(c, l - 1 - out, y, two);
                    put(c, r + 1 + out, y, two);
                }
            }
            match cut {
                Cut::Bob => {
                    for x in [l - 2, r + 1] {
                        block(c, x, x + 1, b.mouth - 1, b.mouth + 1, col);
                    }
                    span(c, l, r, fore, col);
                }
                Cut::CentrePart => {
                    // Two wings from a parting in the middle.
                    block(c, cx, cx, top - 1, top + 1, two);
                    span(c, l, cx - 3, fore, col);
                    span(c, cx + 2, r, fore, col);
                }
                Cut::HalfUp => {
                    block(c, cx - 2, cx + 1, top - 3, top - 2, col);
                    span(c, cx - 2, cx + 1, top - 1, two);
                }
                _ => span(c, l, cx - 1, fore, col),
            }
        }
        Cut::Ponytail => swept(c, col, two, b),
        Cut::HighTail => {
            swept(c, col, two, b);
            block(c, l, l + 2, top - 2, top - 1, col);
        }
        Cut::Braid => {
            swept(c, col, two, b);
            span(c, l, cx - 2, fore, col);
        }
        Cut::TwinBraids => {
            swept(c, col, two, b);
            block(c, cx, cx, top - 1, fore, two);
            put(c, l, fore, col);
            put(c, r, fore, col);
        }
        Cut::Crown => {
            swept(c, col, two, b);
            // The plait laid round the head, standing out past it.
            for y in top - 1..=top + 1 {
                let (a, z) = b.row(y.max(top));
                for x in a - 1..=z + 1 {
                    put(c, x, y, if (x + y) % 2 == 0 { col } else { two });
                }
            }
            block(c, l - 1, l - 1, top + 1, b.eye - 1, col);
            block(c, r + 1, r + 1, top + 1, b.eye - 1, col);
        }
        Cut::LowBun => swept(c, col, two, b),
        Cut::Bun => {
            swept(c, col, two, b);
            block(c, cx - 2, cx + 1, top - 4, top - 2, col);
            span(c, cx - 2, cx + 1, top - 1, two);
        }
        Cut::Receding => {
            span(c, cx - 2, cx + 1, top - 1, col);
            block(c, cx - 1, cx, top, top + 1, col);
            for x in [l, r - 1] {
                block(c, x, x + 1, top + 2, b.eye - 1, col);
            }
        }
        Cut::Tonsure => {
            block(c, l - 1, l, fore - 1, b.eye + 1, col);
            block(c, r, r + 1, fore - 1, b.eye + 1, col);
            span(c, l, r, fore, col);
        }
        Cut::Forelock => {
            block(c, cx - 1, cx, top - 1, fore, col);
            put(c, cx - 2, fore, col);
            for x in [l, r] {
                block(c, x, x, fore, b.eye, col);
            }
        }
    }
}

/// Hair drawn back from the face.
fn swept(c: &mut Cell, col: u8, two: u8, b: &HeadBox) {
    cap(c, b, 0, b.top - 1, b.fore - 1, col);
    for x in [b.l, b.r] {
        block(c, x, x, b.fore - 1, b.eye - 1, col);
    }
    put(c, b.cx + 1, b.top, two);
}

/// From behind: the whole skull, and what each cut shows of its length.
fn back(c: &mut Cell, cut: Cut, col: u8, b: &HeadBox) {
    let (l, r, top, cx) = (b.l, b.r, b.top, b.cx);
    let two = tone(col);
    let nape = b.chin - 2;
    match cut {
        Cut::Shaved => cap(c, b, 0, top, top, two),
        Cut::Buzz => cap(c, b, 0, top, b.eye, col),
        Cut::Crop | Cut::SidePart | Cut::Tousled | Cut::CloseCurls => {
            cap(c, b, 0, top - 1, nape, col);
            if cut == Cut::Tousled {
                for x in (l + 1..r).step_by(2) {
                    put(c, x, top - 2, col);
                }
            }
            if cut == Cut::CloseCurls {
                for y in top..=nape {
                    for x in l..=r {
                        if (x + y) % 2 == 0 && c.get(x, y) == col {
                            put(c, x, y, two);
                        }
                    }
                }
            }
        }
        Cut::Curls => {
            cap(c, b, 2, top, b.chin, col);
            cap(c, b, 0, top - 2, top - 1, col);
            for y in (top..=b.chin).step_by(3) {
                for x in (l..=r).step_by(3) {
                    put(c, x + (y % 2), y, two);
                }
            }
        }
        Cut::Bowl => {
            cap(c, b, 1, top - 1, b.eye + 1, col);
            span(c, l - 1, r + 1, b.eye + 1, two);
        }
        Cut::ShavedSides => block(c, l + (r - l) / 4, r - (r - l) / 4, top - 2, nape, col),
        Cut::Long | Cut::CentrePart | Cut::HalfUp | Cut::Waves | Cut::Ringlets => {
            cap(c, b, 1, top - 1, b.chin, col);
            for y in b.chin..=long_end(b) {
                let out = (matches!(cut, Cut::Waves | Cut::Ringlets) && (y / 2) % 2 == 0) as i32;
                span(c, l - 1 - out, r + 1 + out, y, col);
            }
            if matches!(cut, Cut::Waves | Cut::Ringlets) {
                for y in (b.fore..=long_end(b)).step_by(2) {
                    for x in (l..=r).step_by(3) {
                        put(c, x + (y / 2) % 2, y, two);
                    }
                }
            }
            if cut == Cut::CentrePart {
                block(c, cx, cx, top - 1, top + 2, two);
            }
            if cut == Cut::HalfUp {
                block(c, cx - 2, cx + 1, top + 2, top + 4, col);
                span(c, cx - 2, cx + 1, top + 5, two);
            }
        }
        Cut::Bob => cap(c, b, 1, top - 1, b.mouth + 1, col),
        Cut::Ponytail => {
            cap(c, b, 0, top - 1, nape, col);
        }
        Cut::HighTail => {
            cap(c, b, 0, top - 1, nape, col);
            block(c, cx - 2, cx + 1, top - 2, top, col);
            span(c, cx - 1, cx, top + 1, p::ACCENT);
        }
        Cut::Braid => cap(c, b, 0, top - 1, nape, col),
        Cut::TwinBraids => {
            cap(c, b, 0, top - 1, nape, col);
            block(c, cx, cx, top - 1, nape, two);
        }
        Cut::Crown => {
            cap(c, b, 0, top - 1, nape, col);
            for y in b.fore..=b.fore + 2 {
                for x in l - 1..=r + 1 {
                    put(c, x, y, if (x + y) % 2 == 0 { col } else { two });
                }
            }
        }
        Cut::LowBun | Cut::Bun => {
            cap(c, b, 0, top - 1, nape, col);
            let y = if cut == Cut::Bun { top - 3 } else { b.mouth - 1 };
            block(c, cx - 3, cx + 2, y, y + 3, col);
            span(c, cx - 2, cx + 1, y, two);
            span(c, cx - 2, cx + 1, y + 3, two);
        }
        Cut::Receding => block(c, l, r, b.fore, nape, col),
        Cut::Tonsure => cap(c, b, 1, b.fore - 1, b.mouth - 1, col),
        Cut::Forelock => block(c, l, r, b.eye, nape, col),
    }
}

/// From the side, facing right: the back of the head is on the left.
fn profile(c: &mut Cell, cut: Cut, col: u8, two: u8, b: &HeadBox) {
    let (l, r, top, fore, cx) = (b.l, b.r, b.top, b.fore, b.cx);
    let nape = b.chin - 2;
    // The top of the head down to the hairline, then the back of it down to `to`.
    let mass = |c: &mut Cell, e: i32, to: i32| {
        cap(c, b, e, top - 1, fore - 1, col);
        for y in fore..=to {
            span(c, b.row(y).0 - e, cx - 1, y, col);
        }
    };
    match cut {
        Cut::Shaved => {}
        Cut::Buzz => mass(c, 0, b.eye - 1),
        Cut::Crop | Cut::SidePart => {
            mass(c, 0, b.mouth - 1);
            if cut == Cut::SidePart {
                span(c, cx, r, fore, col);
            }
        }
        Cut::Tousled | Cut::CloseCurls => {
            mass(c, 1, b.mouth - 1);
            for x in (l + 1..r).step_by(2) {
                put(c, x, top - 2, col);
                if cut == Cut::CloseCurls {
                    put(c, x, top, two);
                    put(c, x, fore, two);
                }
            }
        }
        Cut::Curls => {
            mass(c, 2, b.mouth + 1);
            cap(c, b, 0, top - 2, top - 1, col);
            for y in (top..=b.mouth).step_by(3) {
                for x in (l..cx).step_by(3) {
                    put(c, x + (y % 2), y, two);
                }
            }
        }
        Cut::Bowl => {
            cap(c, b, 1, top - 1, b.eye - 2, col);
            block(c, l - 1, cx - 1, b.eye - 2, b.eye + 1, col);
            span(c, l - 1, r + 1, b.eye - 2, two);
        }
        Cut::ShavedSides => {
            cap(c, b, 0, top - 2, top + 1, col);
            span(c, l, cx, top + 2, two);
        }
        Cut::Long | Cut::Waves | Cut::Ringlets | Cut::CentrePart | Cut::HalfUp => {
            mass(c, 1, b.chin);
            for y in b.chin..=long_end(b) {
                let out = (matches!(cut, Cut::Waves | Cut::Ringlets) && (y / 2) % 2 == 0) as i32;
                span(c, l - 1 - out, cx - 2, y, col);
            }
            if matches!(cut, Cut::Waves | Cut::Ringlets) {
                for y in (fore..=b.chin).step_by(2) {
                    put(c, l + 1 + (y / 2) % 2, y, two);
                }
            }
            if cut == Cut::HalfUp {
                block(c, l - 1, l + 1, top, top + 2, col);
                put(c, l + 1, top + 3, two);
            }
        }
        Cut::Bob => {
            mass(c, 1, b.mouth + 1);
            span(c, l - 2, cx - 1, b.mouth + 1, col);
        }
        Cut::Ponytail | Cut::HighTail | Cut::Braid | Cut::TwinBraids => mass(c, 0, b.mouth - 2),
        Cut::Crown => {
            mass(c, 0, b.mouth - 2);
            for y in top - 1..=top + 1 {
                let (a, z) = b.row(y.max(top));
                for x in a - 1..=z + 1 {
                    put(c, x, y, if (x + y) % 2 == 0 { col } else { two });
                }
            }
        }
        Cut::LowBun => mass(c, 0, b.mouth - 2),
        Cut::Bun => {
            mass(c, 0, b.mouth - 2);
            block(c, l, l + 3, top - 4, top - 2, col);
            span(c, l, l + 3, top - 1, two);
        }
        Cut::Receding => {
            span(c, l + 1, cx, top - 1, col);
            block(c, l, cx - 1, fore, nape, col);
        }
        Cut::Tonsure => {
            for y in fore - 1..=b.eye + 1 {
                span(c, b.row(y).0 - 1, cx, y, col);
            }
            span(c, cx, r, fore, col);
        }
        Cut::Forelock => {
            block(c, r - 3, r - 1, top - 1, top, col);
            block(c, r - 1, r, top, fore, col);
            block(c, l, cx - 1, b.eye - 1, nape, col);
        }
    }
}

/// What hangs before the shoulders, over the garment: loose hair and, from the front, the plaits and
/// the low tail. From the front one plait or tail is on the picture's left.
pub fn fall(c: &mut Cell, person: &Person, b: &HeadBox) {
    if person.hair_style == HairStyle::Bald {
        return;
    }
    let col = person.hair_color();
    let (l, r, t) = (b.l, b.r, b.thick());
    let end = long_end(b);
    let cut = of(person);
    match (b.view, cut) {
        (View::Front, Cut::Long | Cut::CentrePart | Cut::HalfUp | Cut::Waves | Cut::Ringlets) => {
            for y in b.chin..=end {
                let out = (matches!(cut, Cut::Waves | Cut::Ringlets) && (y / 2) % 2 == 0) as i32;
                span(c, l - 1 - out, l + t - 1 - out, y, col);
                span(c, r - t + 1 + out, r + 1 + out, y, col);
                if cut == Cut::Ringlets && y % 2 == 0 {
                    put(c, l - out, y, tone(col));
                    put(c, r + out, y, tone(col));
                }
            }
        }
        (View::Back, Cut::Long | Cut::CentrePart | Cut::HalfUp | Cut::Waves | Cut::Ringlets) => {
            for y in b.chin - 1..=end {
                let out = (matches!(cut, Cut::Waves | Cut::Ringlets) && (y / 2) % 2 == 0) as i32;
                // Below the shoulders it narrows, so that the arms stay in sight.
                let narrow = 2 * (y > b.shoulder) as i32;
                span(c, l - 1 - out + narrow, r + 1 + out - narrow, y, col);
                if out == 1 || (matches!(cut, Cut::Waves | Cut::Ringlets) && y % 2 == 0) {
                    for x in (l + 1..r).step_by(3) {
                        put(c, x + (y / 2) % 2, y, tone(col));
                    }
                }
            }
        }
        (View::Side, Cut::Long | Cut::CentrePart | Cut::HalfUp | Cut::Waves | Cut::Ringlets) => {
            for y in b.chin..=end {
                let out = (matches!(cut, Cut::Waves | Cut::Ringlets) && (y / 2) % 2 == 0) as i32;
                span(c, l - 1 - out, b.cx - 2, y, col);
            }
        }
        (View::Back, Cut::Ponytail) => {
            span(c, b.cx - 2, b.cx + 1, b.mouth - 1, p::ACCENT);
            block(c, b.cx - 1, b.cx, b.mouth, end, col);
            block(c, b.cx - 2, b.cx + 1, b.chin, end - 2, col);
        }
        (View::Back, Cut::HighTail) => {
            block(c, b.cx - t, b.cx + t - 1, b.fore + 1, end, col);
            span(c, b.cx - t, b.cx + t - 1, b.fore + 1, p::ACCENT);
        }
        (View::Side, Cut::Ponytail) => block(c, l - t - 1, l - 2, b.mouth - 1, b.shoulder + 2, col),
        (View::Back, Cut::Braid) => plait(c, b.cx - 1, 2, b.mouth, end + 1, col),
        (View::Back, Cut::TwinBraids) => {
            for x in [l, r - t + 1] {
                plait(c, x, t, b.mouth, end, col);
            }
        }
        (View::Side, Cut::Braid) => plait(c, l - t + 1, t, b.mouth, end, col),
        (View::Side, Cut::TwinBraids) => {
            plait(c, l - t + 1, t, b.mouth, end - 1, col);
            plait(c, b.cx - 1, t, b.chin - 1, end, col);
        }
        (View::Front, Cut::Braid) => plait(c, l, t, b.mouth, end + 1, col),
        (View::Front, Cut::TwinBraids) => {
            for x in [l - 1, r - t + 2] {
                plait(c, x, t, b.mouth - 1, end, col);
            }
        }
        (View::Front, Cut::Ponytail) => {
            block(c, l, l + t - 1, b.chin, b.shoulder + 3, col);
            span(c, l - 1, l + t - 1, b.shoulder + 1, col);
        }
        _ => {}
    }
}
