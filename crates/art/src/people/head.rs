//! The head, shared by the figure and the portrait: skin, hair, face, beard and what is worn on top.
//! Every rule reads the head's size in pixels, so a larger head simply shows more.

use super::{features, hair, Age, HairStyle, Mood, Person};
use crate::cell::{Cell, Dice, Pen};
use present::palette as p;

// The head is drawn in the layers of `layers`: skin (`skin`), face (`beard`, `face`), hair
// (`hair_behind`, then `hair_front`) and headwear (`hat`, `helmet`, `hood`).

/// The figure width in pixels from which the brows, the nose, the freckles and the scar are drawn.
pub const FINE: i32 = 24;

/// How the head is seen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Front,
    Back,
    Side,
}

/// Where the head is, in pen units: centre and half width. The head is a little taller than wide.
/// `size` is the figure's width in pixels, for the rules that begin at `FINE`.
#[derive(Clone, Copy)]
pub struct Head {
    pub cx: i32,
    pub cy: i32,
    pub r: i32,
    pub view: View,
    pub size: i32,
}

impl Head {
    pub fn ry(&self) -> i32 {
        self.r * 11 / 10
    }
}

/// Skin: with a shaded rim at sizes where a rim is wider than nothing, ears, and a neck-side nose bump.
pub fn skin(pen: &mut Pen, person: &Person, g: &Head) {
    let rp = pen.wpx(g.r);
    let (sk, sh) = (person.skin_color(), person.skin_shade());
    let ry = g.ry();
    if rp >= 5 && g.view == View::Front {
        for s in [-1, 1] {
            pen.ellipse(g.cx + s * g.r, g.cy + g.r / 6, (g.r / 5).max(1), g.r / 4 + 1, sk);
        }
    }
    if rp >= 5 {
        pen.ellipse(g.cx, g.cy, g.r, ry, sh);
        pen.ellipse(g.cx - 1, g.cy - 1, g.r - 1, ry - 1, sk);
    } else {
        pen.ellipse(g.cx, g.cy, g.r, ry, sk);
    }
    if g.view == View::Side {
        pen.ellipse(g.cx + g.r, g.cy + g.r / 4, (g.r / 5).max(1), g.r / 5 + 1, sk);
        if rp >= 6 {
            pen.ellipse(g.cx - g.r / 5, g.cy + g.r / 5, (g.r / 6).max(1), g.r / 4, sh);
        }
    }
}

/// The row of the eyes: a child's are lower, and every face's rise with the head's size.
fn eye_row(person: &Person, cyp: i32, rp: i32) -> i32 {
    cyp + if person.age == Age::Child { rp / 4 + 1 } else { rp / 8 }
}

/// The face layer: eyes (shut when `blink`), nose and the marks of age or youth. The brows and the
/// mouth are the expression's (`expression`).
pub fn face(pen: &mut Pen, person: &Person, g: &Head, rp: i32, d: &mut Dice) {
    let (cxp, cyp) = (pen.x(g.cx), pen.y(g.cy));
    let eye_y = eye_row(person, cyp, rp);
    let gap = (rp * 2 / 5).max(1);
    let sh = person.skin_shade();
    let iris = [p::INK, p::TRUNK, p::WATER, p::LEAF_ALT][person.eyes.min(3) as usize];
    let nose_rp = if g.size >= FINE { rp.max(6) } else { rp };
    let c = &mut *pen.cell;
    match g.view {
        View::Front => {
            eye(c, cxp - gap, eye_y, -1, rp, iris, person.blink);
            eye(c, cxp + gap, eye_y, 1, rp, iris, person.blink);
            nose(c, cxp, cyp + rp * 3 / 10, nose_rp, sh, person.nose);
            for x in [cxp - gap, cxp + gap] {
                lids(c, person, x, eye_y, (x - cxp).signum(), rp);
            }
            if g.size >= FINE {
                features::fine(c, person, cxp, cyp, rp, d);
            }
        }
        _ => {
            let ex = cxp + rp / 2;
            eye(c, ex, eye_y, 1, rp, iris, person.blink);
            lids(c, person, ex, eye_y, 1, rp);
            if rp >= 4 {
                c.set(cxp + rp, cyp + rp / 3, person.skin_color());
                c.set(cxp + rp + (rp >= 9) as i32, cyp + rp / 3 + 1, person.skin_color());
            }
        }
    }
    marks(c, person, cxp, cyp, rp);
}

/// The expression layer: the brows and the mouth, as the person's mood draws them.
pub fn expression(pen: &mut Pen, person: &Person, g: &Head, rp: i32, open: bool) {
    let (cxp, cyp) = (pen.x(g.cx), pen.y(g.cy));
    let eye_y = eye_row(person, cyp, rp);
    let gap = (rp * 2 / 5).max(1);
    let mood = person.mood;
    // A speaking mouth is open: the surprised mouth, whatever the mood of the brows.
    let said = if open { Mood::Surprise } else { mood };
    // From a figure of `FINE` pixels up the brows are drawn at the smallest brow size, whatever the head.
    let brow_rp = if g.size >= FINE { rp.max(7) } else { rp };
    let c = &mut *pen.cell;
    match g.view {
        View::Front => {
            brows(c, person, cxp, eye_y, gap, brow_rp, mood);
            let at = cyp + rp * 3 / 5 + if person.age == Age::Child { 0 } else { 1 };
            mouth(c, person, cxp, at, rp, said);
            if open && rp < 5 {
                c.set(cxp, at + 1, p::INK);
            }
        }
        _ => {
            let ex = cxp + rp / 2;
            brows(c, person, ex - 1, eye_y, 0, brow_rp, mood);
            let at = cyp + rp * 3 / 5 + 1;
            mouth(c, person, cxp + rp / 2, at, rp / 2 + 1, said);
            if open && rp / 2 + 1 < 5 {
                c.set(cxp + rp / 2, at + 1, p::INK);
            }
        }
    }
}

/// One eye: a dark dot, then with a white at the outer side, then a lid line, white and iris that
/// grow wider and taller with the head, and a glint in the iris at large sizes. Shut, it is only
/// a line where the lid meets (none at the smallest size, where the eye is a dot).
fn eye(c: &mut Cell, x: i32, y: i32, side: i32, rp: i32, iris: u8, blink: bool) {
    if blink {
        if rp >= 6 {
            let half = if rp < 10 { 1 } else { (3 + (rp - 10) / 5) / 2 };
            for dx in -half..=half {
                c.set(x + dx, y, p::INK);
            }
        }
        return;
    }
    if rp < 6 {
        c.set(x, y, p::INK);
    } else if rp < 10 {
        c.set(x, y, p::INK);
        c.set(x + side, y, p::PAPER);
    } else {
        let half = (3 + (rp - 10) / 5) / 2;
        let rows = 1 + (rp >= 16) as i32;
        for dx in -half..=half {
            c.set(x + dx, y - 1, p::INK);
            for r in 0..rows {
                c.set(x + dx, y + r, p::PAPER);
            }
        }
        let iw = (half + 1) / 2;
        for dx in 0..=iw {
            for r in 0..rows {
                c.set(x + dx - iw / 2, y + r, iris);
            }
        }
        if rp >= 16 {
            c.set(x - iw / 2, y, p::PAPER);
            c.set(x + half + 1, y - 1, p::INK);
            c.set(x - half - 1, y - 1, p::INK);
            c.set(x, y + 2, p::SHADE);
        }
    }
}

/// What a feeling does to the eye: heavy or clenched lids, the white of a wide eye, a look to the ground.
fn lids(c: &mut Cell, person: &Person, x: i32, y: i32, side: i32, rp: i32) {
    if rp < 5 || person.blink {
        return;
    }
    let skin = person.skin_shade();
    match person.mood {
        Mood::Pain | Mood::Tired => {
            c.set(x + side, y, person.skin_color());
            c.set(x, y - 1, skin);
            c.set(x + side, y - 1, skin);
        }
        Mood::Fear => {
            c.set(x + side, y, p::PAPER);
            c.set(x, y - 1, p::PAPER);
        }
        Mood::Ashamed => {
            c.set(x, y, skin);
            c.set(x, y + 1, p::INK);
        }
        _ => {}
    }
}

/// Eyebrows in the hair colour (kept dark enough to read).
fn brows(c: &mut Cell, person: &Person, x: i32, eye_y: i32, gap: i32, rp: i32, mood: Mood) {
    if rp < 7 {
        return;
    }
    let col = if (4..8).contains(&person.hair) && person.hair != 5 { p::HAIR + 2 } else { person.hair_color() };
    let col = if person.age == Age::Old { p::SHADE } else { col };
    let y = eye_y - 2 - (rp >= 10) as i32;
    let w = 1 + rp / 4;
    let thick = 1 + (rp >= 18) as i32;
    for s in if gap == 0 { vec![0] } else { vec![-1, 1] } {
        // Surprise raises both brows, wary the left one; a frown lowers the end of each brow nearest
        // the nose (only where the brow is apart from the eye's rows).
        let up = match mood {
            Mood::Surprise | Mood::Fear => 1,
            Mood::Wary => (s < 0) as i32,
            _ => 0,
        };
        for i in 0..w {
            let inner = (s < 0 && i >= w / 2) || (s > 0 && i < w / 2);
            let drop = match mood {
                _ if !inner => 0,
                Mood::Frown => (rp >= 10) as i32,
                Mood::Pain => 1,
                Mood::Fear | Mood::Sad => -1,
                _ => 0,
            };
            for t in 0..thick {
                c.set(x + s * gap + i - w / 2, y - up + drop - t, col);
            }
        }
    }
}

/// A nose: nothing at the smallest size, a shaded dot, then a line that lengthens, with nostrils.
/// `shape` is 0 for the usual nose, 1 for a longer one, 2 for a broader one with flared nostrils,
/// and 3 for a flat one with none.
fn nose(c: &mut Cell, x: i32, y: i32, rp: i32, sh: u8, shape: u8) {
    if rp < 6 {
        return;
    }
    let len = if rp >= 9 { 1 + rp / 6 + (shape == 1) as i32 } else { 0 };
    for i in 0..=len {
        c.set(x, y + i - len / 2, sh);
    }
    if (rp >= 13 && shape != 3) || (shape == 2 && rp >= 9) {
        let w = 1 + rp / 9 + (shape == 2) as i32;
        c.set(x - w, y + len / 2 + 1, sh);
        c.set(x + w, y + len / 2 + 1, sh);
        c.set(x - w + 1, y + len / 2 + 1, sh);
    }
}

/// A mouth: one dot, a short line, then a lip with a shadow below.
fn mouth(c: &mut Cell, person: &Person, x: i32, y: i32, rp: i32, mood: Mood) {
    if rp < 5 {
        return;
    }
    let col = if person.skin >= 3 { p::INK } else { p::ACCENT };
    let col = if person.beard { p::SHADE } else { col };
    match mood {
        Mood::Neutral => {
            let w = if rp < 9 { 1 } else { 2 + rp * 3 / 10 };
            for i in 0..w {
                c.set(x + i - w / 2, y, col);
            }
            if rp >= 13 {
                for i in 0..w - 2 {
                    c.set(x + i - w / 2 + 1, y + 1, if rp >= 18 { col } else { person.skin_shade() });
                }
            }
            if rp >= 18 {
                for i in 0..w - 4 {
                    c.set(x + i - w / 2 + 2, y + 2, person.skin_shade());
                }
            }
        }
        Mood::Surprise => {
            // The mouth open: two rows, and at a larger size two columns.
            c.set(x, y, col);
            c.set(x, y + 1, col);
            if rp >= 7 {
                c.set(x - 1, y, col);
                c.set(x - 1, y + 1, col);
            }
        }
        // A line of three or more: the ends up for a smile, down for a frown, the right half up for
        // a wary mouth.
        // Teeth set: a broad mouth, light and dark by turns.
        Mood::Pain => {
            for i in 0..4 {
                c.set(x + i - 2, y, if i % 2 == 0 { p::PAPER } else { p::INK });
            }
        }
        Mood::Fear => {
            c.set(x - 1, y, p::INK);
            c.set(x, y, p::INK);
        }
        Mood::Ashamed => {
            c.set(x, y + 1, col);
        }
        Mood::Tired => {
            c.set(x - 1, y, col);
            c.set(x, y, col);
            c.set(x, y + 1, person.skin_shade());
        }
        Mood::Smile | Mood::Frown | Mood::Wary | Mood::Sad => {
            let w = if rp < 9 { 3 } else { 2 + rp * 3 / 10 };
            for i in 0..w {
                let end = i == 0 || i == w - 1;
                let dy = match mood {
                    Mood::Smile => -(end as i32),
                    Mood::Frown | Mood::Sad => end as i32,
                    _ => -((i >= w / 2) as i32),
                };
                c.set(x + i - w / 2, y + dy, col);
            }
        }
    }
}

/// Wrinkles: one line on the brow from the first grade, lines on the cheeks from the second.
fn marks(c: &mut Cell, person: &Person, cx: i32, cy: i32, rp: i32) {
    let sh = person.skin_shade();
    if person.wrinkles >= 1 && rp >= 9 {
        for i in 0..rp / 4 {
            c.set(cx - rp / 3 + i, cy - rp / 2, sh);
            c.set(cx + 1 + i, cy - rp / 2 - 1, sh);
        }
    }
    if person.wrinkles >= 2 && rp >= 12 {
        c.set(cx - rp * 2 / 5 - 2, cy + rp / 8 + 1, sh);
        c.set(cx + rp * 2 / 5 + 2, cy + rp / 8 + 1, sh);
        c.set(cx - rp / 3, cy + rp / 2, sh);
        c.set(cx + rp / 3, cy + rp / 2, sh);
    }
}

/// A beard along the jaw, in the hair colour.
pub fn beard(pen: &mut Pen, person: &Person, g: &Head) {
    let col = person.hair_color();
    let shift = if g.view == View::Side { g.r / 2 } else { 0 };
    // The beard ends at the chin: below it lies the garment, which is drawn over the face layer.
    pen.ellipse_between(g.cx + shift / 2, g.cy + g.r / 8, g.r - shift / 2, g.ry() + 1, col, g.cy + g.r * 3 / 10, g.cy + g.ry() + 1);
    pen.ellipse_between(g.cx + shift, g.cy + g.r * 4 / 5, g.r / 3 + 1, g.r / 2, col, g.cy + g.r / 2, g.cy + g.ry() + 1);
}

/// The parts of the hair that lie behind the head: long hair down the back, a tail, a bun.
pub fn hair_behind(pen: &mut Pen, person: &Person, g: &Head) {
    let col = person.hair_color();
    let side = g.view == View::Side;
    match person.hair_style {
        HairStyle::Long => {
            let (x0, x1) = if side { (g.cx - g.r - 2, g.cx + 1) } else { (g.cx - g.r - 2, g.cx + g.r + 3) };
            pen.rect(x0, g.cy - g.r / 2, x1, g.cy + g.r * 2, col);
        }
        HairStyle::Tied => {
            if side {
                pen.ellipse(g.cx - g.r - 1, g.cy + g.r / 2, (g.r / 3).max(1), g.r * 3 / 4, col);
            } else if g.view == View::Back {
                pen.ellipse(g.cx, g.cy + g.r, (g.r / 3).max(1), g.r * 3 / 4, col);
            }
        }
        HairStyle::Braid => hair::behind(pen, person, g),
        _ => {}
    }
}

/// The hair that lies on the head: a cap down to the brow, locks at the sides, a mass at the back.
pub fn hair_front(pen: &mut Pen, person: &Person, g: &Head, rp: i32, d: &mut Dice) {
    let col = person.hair_color();
    let (ry, style) = (g.ry(), person.hair_style);
    if style == HairStyle::Bald {
        if person.age == Age::Old && g.view != View::Front {
            pen.ellipse(g.cx - g.r / 2, g.cy + g.r / 5, (g.r / 3).max(1), g.r / 2, col);
        } else if person.age == Age::Old {
            for s in [-1, 1] {
                pen.ellipse(g.cx + s * (g.r - 1), g.cy, (g.r / 4).max(1), g.r / 2, col);
            }
        }
        return;
    }
    let brow = g.cy - g.r * 3 / 10;
    if g.view == View::Back {
        pen.ellipse(g.cx, g.cy - 1, g.r + 1, ry + 1, col);
        sheen(pen, person, g, rp);
        return;
    }
    // A receding hairline is a narrower cap; shaved sides have no locks at the side of the head.
    let cap = if style == HairStyle::Receding { g.r * 6 / 10 } else { g.r };
    pen.ellipse_between(g.cx, g.cy - g.r / 8, cap + 1, ry + 1, col, g.cy - ry - 3, brow);
    if style == HairStyle::ShavedSides || style == HairStyle::Receding {
        // The top alone.
    } else if g.view == View::Side {
        pen.ellipse(g.cx - g.r / 2, g.cy + g.r / 8, g.r / 2 + 1, ry * 9 / 10, col);
        pen.rect(g.cx, brow - 1, g.cx + g.r + 1, brow + 2, col);
    } else {
        for s in [-1, 1] {
            pen.rect(g.cx + s * g.r - (s > 0) as i32 * 2, brow - 1, g.cx + s * g.r + (s < 0) as i32 * 2, g.cy + g.r / 4, col);
        }
    }
    if rp >= 7 && g.view == View::Front {
        fringe(pen, g, col, rp, d);
    }
    extras(pen, person, g, rp);
    sheen(pen, person, g, rp);
}

/// A ragged edge of hair on the forehead.
fn fringe(pen: &mut Pen, g: &Head, col: u8, rp: i32, d: &mut Dice) {
    let (cxp, by) = (pen.x(g.cx), pen.y(g.cy - g.r * 3 / 10));
    for i in -(rp - 2)..=(rp - 2) {
        if d.chance(1, 2) {
            pen.cell.set(cxp + i, by + 1, col);
        }
    }
}

/// What makes a hair style its own: a bun, curls.
fn extras(pen: &mut Pen, person: &Person, g: &Head, rp: i32) {
    hair::extras(pen, person, g);
    let col = person.hair_color();
    match person.hair_style {
        HairStyle::Tied if g.view != View::Side => {
            pen.ellipse(g.cx, g.cy - g.ry() - g.r / 5, (g.r / 3).max(1), (g.r / 3).max(1), col);
        }
        HairStyle::Tied => {
            pen.ellipse(g.cx - g.r, g.cy - g.r / 3, (g.r / 4).max(1), (g.r / 4).max(1), col);
        }
        HairStyle::Curly => {
            let n = if rp >= 9 { 7 } else { 5 };
            for i in 0..n {
                let ang = i * 180 / (n - 1);
                let (x, y) = (g.r * (100 - ang * 100 / 90) / 100, -g.ry() * triangle(ang) / 100);
                pen.ellipse(g.cx + x, g.cy + y - 1, (g.r / 4 + 1).max(1), (g.r / 4 + 1).max(1), col);
            }
            for s in [-1, 1] {
                pen.ellipse(g.cx + s * g.r, g.cy + g.r / 6, (g.r / 4 + 1).max(1), (g.r / 3).max(1), col);
            }
        }
        _ => {}
    }
}

/// A rough half-circle height, 0 to 100, for an angle of 0 to 180 degrees.
fn triangle(ang: i32) -> i32 {
    let a = if ang <= 90 { ang } else { 180 - ang };
    (a * 100 / 90) * 9 / 10 + 10
}

/// A lighter streak on the hair on the lit side, at sizes where it is more than a pixel.
fn sheen(pen: &mut Pen, person: &Person, g: &Head, rp: i32) {
    if rp < 8 {
        return;
    }
    let col = [p::ROCK_DARK, p::HAIR + 2, p::HAIR + 3, p::HAIR + 4, p::PAPER, p::ACCENT, p::PAPER, p::PAPER][person.hair.min(7) as usize];
    let (x, y) = (pen.x(g.cx) - rp / 2, pen.y(g.cy) - rp * 9 / 10);
    for i in 0..(rp / 3).max(2) {
        pen.cell.set(x + i, y + (i == 0) as i32, col);
    }
}

/// A wide-brimmed hat with a band.
pub fn hat(pen: &mut Pen, person: &Person, g: &Head, rp: i32) {
    let (main, dark) = (p::CLOTH + person.head_color.min(7), p::CLOTH_DARK + person.head_color.min(7));
    let top = g.cy - g.ry() * 6 / 10;
    pen.ellipse(g.cx, top - g.r / 3, g.r * 7 / 10, g.r * 7 / 10, dark);
    pen.ellipse(g.cx, top - g.r / 3 - 1, g.r * 7 / 10, g.r * 6 / 10, main);
    pen.rect(g.cx - g.r * 7 / 10, top - g.r / 3, g.cx + g.r * 7 / 10 + 1, top + 1, main);
    pen.ellipse(g.cx, top + 1, g.r * 16 / 10, g.r * 4 / 10 + 1, dark);
    pen.ellipse(g.cx, top, g.r * 16 / 10 - 1, g.r * 3 / 10 + 1, main);
    if rp >= 5 {
        pen.rect(g.cx - g.r * 7 / 10, top - 2, g.cx + g.r * 7 / 10 + 1, top, dark);
    }
    if rp >= 9 {
        pen.rect(g.cx - g.r * 7 / 10 + 1, top - 3, g.cx - g.r / 3, top - 2, p::PAPER);
    }
}

/// A steel helmet: dome, rim, nasal bar, cheek guards and rivets as the size allows.
pub fn helmet(pen: &mut Pen, g: &Head, rp: i32) {
    let rim = g.cy - g.r / 6;
    let ry = g.ry();
    pen.ellipse_between(g.cx, g.cy - 1, g.r + 2, ry + 2, p::ROCK_DARK, g.cy - ry - 4, rim + 1);
    pen.ellipse_between(g.cx - 1, g.cy - 2, g.r + 1, ry + 1, p::ROCK, g.cy - ry - 4, rim - 1);
    if rp >= 4 {
        pen.ellipse_between(g.cx - g.r / 3, g.cy - g.r / 2, g.r / 2, ry / 2, p::ROCK_LIGHT, g.cy - ry, rim - 2);
    }
    if g.view == View::Back {
        return;
    }
    if rp >= 6 {
        let nx = if g.view == View::Side { g.cx + g.r * 6 / 10 } else { g.cx };
        pen.rect(nx - 1, rim, nx + 1, g.cy + g.r * 4 / 10, p::ROCK);
    }
    if rp >= 9 && g.view == View::Front {
        pen.rect(g.cx - g.r - 1, rim, g.cx - g.r * 8 / 10, g.cy + g.r * 6 / 10, p::ROCK);
        pen.rect(g.cx + g.r * 8 / 10, rim, g.cx + g.r + 2, g.cy + g.r * 6 / 10, p::ROCK_DARK);
    }
    if rp >= 12 {
        for s in [-1, 0, 1] {
            pen.dot(g.cx + s * g.r * 6 / 10, rim - 1, p::PAPER);
        }
    }
}

/// A hood: cloth round the face; drawn once behind the head and once as the frame of the face.
pub fn hood(pen: &mut Pen, person: &Person, g: &Head, behind: bool) {
    let (main, dark) = (p::CLOTH + person.head_color.min(7), p::CLOTH_DARK + person.head_color.min(7));
    let ry = g.ry();
    if behind {
        pen.ellipse(g.cx, g.cy - 1, g.r + 3, ry + 3, dark);
        pen.ellipse(g.cx - 1, g.cy - 1, g.r + 2, ry + 2, main);
        pen.rect(g.cx - g.r - 3, g.cy, g.cx + g.r + 4, g.cy + g.r * 14 / 10, main);
        return;
    }
    if g.view == View::Back {
        pen.ellipse(g.cx, g.cy, g.r + 2, ry + 2, main);
        return;
    }
    pen.ellipse_between(g.cx, g.cy, g.r + 2, ry + 2, main, g.cy - ry - 4, g.cy - g.r * 4 / 10);
    for s in [-1, 1] {
        pen.rect(g.cx + s * g.r - (s > 0) as i32 * 3, g.cy - g.r * 4 / 10, g.cx + s * g.r + (s < 0) as i32 * 3, g.cy + g.r / 2, main);
    }
}
