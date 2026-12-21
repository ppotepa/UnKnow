//! Beasts that walk on four legs, drawn side on, facing right. Mirror the cell for left.

use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

/// The kinds of beast.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Beast {
    Boar,
    Wolf,
    Deer,
}

/// Every kind of beast.
pub const ALL: [Beast; 3] = [Beast::Boar, Beast::Wolf, Beast::Deer];

/// The colours and proportions that tell one beast from another.
struct Look {
    body: u8,
    dark: u8,
    light: u8,
    snout: u8,
    /// Snout length in units.
    nose: i32,
    /// Height of the body above the ground, in units; long legs for deer.
    leg: i32,
}

fn look(b: Beast) -> Look {
    match b {
        Beast::Boar => Look { body: p::TRUNK, dark: p::ROCK_DARK, light: p::DOOR, snout: p::SKIN + 2, nose: 10, leg: 19 },
        Beast::Wolf => Look { body: p::ROCK, dark: p::ROCK_DARK, light: p::ROCK_LIGHT, snout: p::ROCK_DARK, nose: 12, leg: 23 },
        Beast::Deer => Look { body: p::FENCE, dark: p::TRUNK, light: p::WALL_ALT, snout: p::TRUNK, nose: 8, leg: 27 },
    }
}

/// The pixel size of a beast's cell for a native tile size.
pub fn cell_size(size: i32) -> (i32, i32) {
    (size * 3 / 2, size)
}

/// What a seed makes of one animal: its age and its coat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Traits {
    /// 0 young (drawn at three quarters of the size), 1 grown, 2 old (full antlers, a boar's scar).
    pub age: u8,
    /// 0 the species' coat, 1 its other shade (the body and the dark swap).
    pub coat: u8,
}

/// The traits of the animal of `seed`: a quarter young, half grown, a quarter old; two coats.
pub fn traits(seed: u64) -> Traits {
    let mut d = Dice::new(seed, 31);
    let age = match d.below(4) {
        0 => 0,
        3 => 2,
        _ => 1,
    };
    Traits { age, coat: d.below(2) as u8 }
}

/// Draws one frame of a beast: `step` 0 to 3 moves the legs. A young one stands on the same
/// ground at three quarters of the size.
pub fn draw(beast: Beast, seed: u64, step: u8, size: i32) -> Cell {
    let t = traits(seed);
    if t.age != 0 {
        return drawn(beast, seed, t, step, size);
    }
    let (w, h) = cell_size(size);
    let young = drawn(beast, seed, t, step, size * 3 / 4);
    let mut cell = Cell::new(w, h);
    cell.blit(&young, (w - young.w) / 2, h - young.h);
    cell
}

/// One animal of the given traits, drawn at `size` with its outline.
fn drawn(beast: Beast, seed: u64, t: Traits, step: u8, size: i32) -> Cell {
    let (w, h) = cell_size(size);
    let mut cell = Cell::new(w, h);
    let (tr, l, mut d) = (tier(size), coat(look(beast), t.coat), Dice::new(seed, 30));
    let mut pen = Pen::new(&mut cell, 96, 64);
    pen.ellipse(46, 60, 32, 4, p::LEAF_ALT);
    legs(&mut pen, &l, tr, step);
    body(&mut pen, &l, beast, tr, &mut d);
    if beast == Beast::Boar && t.age == 2 {
        let cy = 52 - l.leg;
        pen.line(54, cy - 6, 60, cy + 2, 2, p::SKIN + 2);
    }
    head(&mut pen, &l, beast, tr, t.age);
    cell.outline(p::INK);
    cell
}

/// The coat of a species: its other shade swaps the body colour and the dark.
fn coat(l: Look, c: u8) -> Look {
    if c == 0 {
        l
    } else {
        Look { body: l.dark, dark: l.body, ..l }
    }
}

/// Four legs; in the walk the diagonal pairs swing together.
fn legs(pen: &mut Pen, l: &Look, t: u8, step: u8) {
    let swing = [0, 4, 0, -4][(step % 4) as usize];
    let top = 56 - l.leg + 2;
    for (x, dir, shade) in [(26, 1, true), (36, -1, false), (60, -1, true), (70, 1, false)] {
        let sx = x + swing * dir;
        let c = if shade { l.dark } else { l.body };
        pen.rect(sx, top, sx + 5, 58, c);
        if t >= 2 {
            pen.rect(sx, 55, sx + 5, 58, p::INK);
        }
    }
}

/// Body with a darker back, a lighter belly, a tail and fur or bristles.
fn body(pen: &mut Pen, l: &Look, b: Beast, t: u8, d: &mut Dice) {
    let cy = 52 - l.leg;
    pen.ellipse(44, cy, 30, 15, l.body);
    if t >= 1 {
        pen.ellipse(44, cy - 6, 28, 8, l.dark);
        pen.ellipse(44, cy + 7, 24, 6, l.light);
        pen.ellipse(44, cy - 1, 27, 9, l.body);
    }
    let tail_up = if b == Beast::Wolf { -10 } else { -4 };
    pen.line(15, cy - 4, 8, cy + tail_up, 3, if b == Beast::Boar { p::SKIN + 2 } else { l.dark });
    let bristles = [0, 3, 6, 9][t as usize];
    for i in 0..bristles {
        let x = 22 + i * 40 / bristles.max(1) + d.below(3);
        pen.line(x, cy - 15, x + 2, cy - 19, 2, l.dark);
    }
    if t >= 3 {
        for _ in 0..8 {
            let (x, y) = (22 + d.below(44), cy - 6 + d.below(12));
            pen.rect(x, y, x + 4, y + 1, l.dark);
        }
    }
}

/// Head with snout, ear, eye and the mark of its kind: tusks, a long muzzle or antlers.
fn head(pen: &mut Pen, l: &Look, b: Beast, t: u8, age: u8) {
    let cy = 52 - l.leg - 2 - if b == Beast::Deer { 8 } else { 0 };
    let hx = 74;
    if b == Beast::Deer {
        pen.line(66, cy + 14, 72, cy + 2, 6, l.body);
    }
    pen.ellipse(hx, cy + 3, 13, 11, l.body);
    pen.rect(hx + 4, cy + 1, hx + 4 + l.nose, cy + 9, l.snout);
    pen.rect(hx + 3 + l.nose, cy + 2, hx + 5 + l.nose, cy + 5, p::INK);
    pen.dot(hx + 4, cy - 1, p::INK);
    if t >= 1 {
        let up = if b == Beast::Boar { 5 } else { 10 };
        pen.line(hx - 4, cy - 4, hx - 6, cy - 4 - up, 4, l.dark);
        pen.dot(hx + 2, cy, p::INK);
    }
    if t >= 2 {
        match b {
            Beast::Boar => pen.line(hx + 6, cy + 9, hx + 9, cy + 3, 2, p::PAPER),
            Beast::Wolf => pen.rect(hx + 5, cy + 8, hx + 4 + l.nose, cy + 10, p::PAPER),
            Beast::Deer => antlers(pen, hx, cy, t, age),
        }
        pen.dot(hx + 3, cy - 1, p::PAPER);
    }
    if t >= 3 {
        pen.dot(hx + 2, cy - 1, p::ACCENT);
    }
}

/// Antlers above the head by age: none while young, two short spikes, then the full pair (with
/// the extra points at the largest detail).
fn antlers(pen: &mut Pen, hx: i32, cy: i32, t: u8, age: u8) {
    if age == 0 {
        return;
    }
    if age == 1 {
        pen.line(hx - 2, cy - 4, hx - 4, cy - 11, 2, p::TRUNK);
        pen.line(hx + 2, cy - 5, hx + 4, cy - 12, 2, p::TRUNK);
        return;
    }
    pen.line(hx - 2, cy - 4, hx - 4, cy - 18, 2, p::TRUNK);
    pen.line(hx - 4, cy - 12, hx + 3, cy - 16, 2, p::TRUNK);
    if t >= 3 {
        pen.line(hx - 3, cy - 18, hx + 2, cy - 22, 2, p::TRUNK);
        pen.line(hx - 4, cy - 8, hx - 10, cy - 12, 2, p::TRUNK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten boars from ten seeds give at least five different drawings.
    #[test]
    fn ten_boars_give_at_least_five_looks() {
        let mut looks: Vec<Cell> = Vec::new();
        for seed in 0..10 {
            let c = draw(Beast::Boar, seed, 1, 32);
            if !looks.contains(&c) {
                looks.push(c);
            }
        }
        assert!(looks.len() >= 5, "ten boars gave {} looks", looks.len());
    }
}
