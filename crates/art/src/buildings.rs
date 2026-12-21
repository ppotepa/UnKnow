//! Buildings, piece by piece: wall, roof, door, window and fence. Each piece is one cell.
//! Whole facades (a building in one cell, with a sign and a chimney) are in `facade`.

use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

mod facade;
mod sign;
pub use facade::*;

#[cfg(test)]
mod tests;

/// The pieces of a building. A fence joins the neighbours that are marked (the rule of
/// `world::joint`); a seed decides whether a fence is broken. A gate stands in a fence line, closed
/// or open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Wall,
    Roof,
    Door,
    Window { lit: bool },
    Fence { north: bool, east: bool, south: bool, west: bool },
    /// A gate across a fence line from east to west, closed: its planks fill the opening.
    Gate,
    /// The same gate open: its leaf stands along the posts and the opening is clear.
    GateOpen,
}

/// A sample of every kind of part.
pub const ALL: [Part; 7] = [
    Part::Wall,
    Part::Roof,
    Part::Door,
    Part::Window { lit: false },
    Part::Fence { north: false, east: true, south: false, west: true },
    Part::Gate,
    Part::GateOpen,
];

/// Draws a part, `size` pixels square.
pub fn draw(part: Part, seed: u64, size: i32) -> Cell {
    match part {
        Part::Wall => wall(seed, size),
        Part::Roof => roof(seed, size),
        Part::Door => door(seed, size),
        Part::Window { lit } => window(seed, size, lit),
        Part::Fence { north, east, south, west } => fence(seed, size, [north, east, south, west]),
        Part::Gate => gate(seed, size, false),
        Part::GateOpen => gate(seed, size, true),
    }
}

/// Whether a fence of this seed is broken: about one in three. A broken fence has a gap in its
/// upper rail and a snapped post cap; its joins stay whole, the gap lies away from the cell edges.
pub fn fence_is_broken(seed: u64) -> bool {
    Dice::new(seed, 23).chance(1, 3)
}

/// A gate across an east-west fence line. Closed, planks fill the opening between the posts; open,
/// the leaf stands along the west post and the opening is clear.
fn gate(seed: u64, s: i32, open: bool) -> Cell {
    let (mut c, t) = (Cell::new(s, s), tier(s));
    // The seed sets where the planks start and how tall the leaf stands; no two gates are laid alike.
    let mut d = Dice::new(seed, 24);
    let (ph, latch) = (d.below(4), d.below(2));
    let mut pen = Pen::new(&mut c, 64, 64);
    let rail = if t >= 1 { 3 } else { 4 };
    // Closed, the two rails of the line run through the opening, as on the fence pieces; open, the
    // opening is clear and the posts alone carry the line.
    if !open {
        for y in [30, 44] {
            pen.rect(0, y + 2, 64, y + 2 + rail, p::TRUNK);
            pen.rect(0, y, 64, y + rail, p::FENCE);
        }
    }
    if open {
        // The leaf: a plank column along the west post, swung back out of the opening.
        let top = 14 + 2 * ph;
        pen.rect(4, top, 10, 58, p::FENCE);
        pen.rect(9, top, 10, 58, p::TRUNK);
        pen.rect(6, top, 8, top + 1, p::PATH);
    } else {
        // Planks across the opening, a dark edge between them, and a latch on one side.
        for x in ((6 + ph)..58).step_by(6) {
            pen.rect(x, 22, x + 4, 52, p::FENCE);
            pen.rect(x + 4, 22, x + 5, 52, p::TRUNK);
        }
        pen.rect(0, 22, 64, 23, p::TRUNK);
        pen.rect(0, 51, 64, 52, p::TRUNK);
        let lx = 46 - 32 * latch;
        pen.dot(lx, 36, p::INK);
        pen.dot(lx + 1, 36, p::INK);
    }
    // The posts at both ends of the opening.
    for x0 in [0, 58] {
        pen.rect(x0, 12, x0 + 6, 58, p::FENCE);
        pen.rect(x0 + 5, 12, x0 + 6, 58, p::TRUNK);
        pen.rect(x0, 10, x0 + 6, 13, p::WALL_ALT);
    }
    c
}

/// A wall of stone courses: lines only at the smallest size, then mortar, bricks of several tones and chips.
fn wall(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::WALL), Dice::new(seed, 20), tier(s));
    let rh = 3 + s / 12;
    let bw = rh * 2;
    for (row, y) in (0..s).step_by(rh as usize).enumerate() {
        let shift = if row % 2 == 0 { 0 } else { bw / 2 };
        if t >= 2 {
            for x in (-shift..s).step_by(bw as usize) {
                if d.chance(1, 3) {
                    c.rect(x + 1, y + 1, bw - 1, rh - 1, p::WALL_ALT);
                }
                if t >= 3 {
                    c.rect(x + 1, y + 1, bw - 2, 1, p::PAPER);
                }
            }
        }
        c.rect(0, y + rh - 1, s, 1, p::WALL_ALT);
        let mut x = shift;
        while x < s + bw {
            c.rect(x, y, 1, rh, p::WALL_ALT);
            x += bw;
        }
    }
    if t >= 3 {
        for _ in 0..s / 3 {
            let (x, y) = (d.below(s as u32), d.below(s as u32));
            c.set(x, y, p::SHADE);
        }
    }
    c
}

/// A roof of shingle rows: shadow under each row, a lit top edge, rounded shingles and moss as size grows.
fn roof(seed: u64, s: i32) -> Cell {
    let (mut c, mut d, t) = (Cell::filled(s, s, p::ROOF), Dice::new(seed, 21), tier(s));
    let rh = 3 + s / 8;
    let sw = rh + 1;
    // The seams of the shingles start at a seeded phase, so every roof is laid a little differently.
    let phase = d.below(sw as u32);
    for (row, y) in (0..s).step_by(rh as usize).enumerate() {
        let shift = phase + if row % 2 == 0 { 0 } else { sw / 2 };
        if t >= 3 {
            for x in (-shift..s).step_by(sw as usize) {
                if d.chance(1, 4) {
                    c.rect(x, y, sw, rh, p::ROOF_ALT);
                }
            }
        }
        c.rect(0, y + rh - 1, s, 1, p::ROOF_ALT);
        if t >= 1 {
            c.rect(0, y, s, 1, p::ROOF_LIGHT);
        }
        for x in (shift..s + sw).step_by(sw as usize) {
            c.rect(x, y + if t >= 1 { 1 } else { 0 }, 1, rh - 1, p::ROOF_ALT);
            if t >= 2 {
                c.set(x, y + rh - 1, p::ROOF);
                c.set(x + 1, y + rh - 1, p::ROOF_ALT);
            }
        }
    }
    if t >= 3 {
        for _ in 0..s / 4 {
            let (x, y) = (d.below(s as u32), d.below(s as u32));
            c.set(x, y, p::LEAF_ALT);
        }
    }
    c
}

/// A door in a wall: a plain dark slab, then frame and planks, an arch and step, then iron work.
fn door(seed: u64, s: i32) -> Cell {
    let mut c = wall(seed, s);
    let t = tier(s);
    let mut pen = Pen::new(&mut c, 64, 64);
    if t >= 3 {
        pen.rect(12, 6, 52, 12, p::ROCK_LIGHT);
    }
    pen.rect(14, 12, 50, 64, p::TRUNK);
    if t >= 2 {
        pen.ellipse(32, 20, 18, 9, p::TRUNK);
        pen.rect(14, 20, 50, 64, p::TRUNK);
    }
    pen.rect(18, 16, 46, 64, p::DOOR);
    if t >= 2 {
        pen.ellipse(32, 22, 14, 8, p::DOOR);
        pen.rect(18, 22, 46, 64, p::DOOR);
    }
    if t >= 1 {
        pen.rect(31, 16, 33, 64, p::TRUNK);
    }
    if t >= 2 {
        pen.rect(10, 60, 54, 64, p::ROCK);
        pen.rect(22, 26, 24, 62, p::TRUNK);
        pen.rect(40, 26, 42, 62, p::TRUNK);
    }
    if t >= 3 {
        for y in [28, 46] {
            pen.rect(18, y, 46, y + 3, p::ROCK_DARK);
            pen.dot(20, y + 1, p::ROCK_LIGHT);
            pen.dot(43, y + 1, p::ROCK_LIGHT);
        }
    }
    pen.rect(38, 40, 41, 44, p::CROP);
    c
}

/// A window in a wall; `lit` shows a warm light behind the glass.
fn window(seed: u64, s: i32, lit: bool) -> Cell {
    let mut c = wall(seed, s);
    let t = tier(s);
    let glass = if lit { p::WINDOW_LIT } else { p::WINDOW };
    let mut pen = Pen::new(&mut c, 64, 64);
    if t >= 2 {
        pen.rect(6, 14, 14, 50, p::DOOR);
        pen.rect(50, 14, 58, 50, p::DOOR);
        pen.rect(14, 52, 50, 56, p::ROCK_LIGHT);
        pen.rect(14, 56, 50, 57, p::ROCK_DARK);
    }
    pen.rect(14, 12, 50, 52, p::TRUNK);
    pen.rect(17, 15, 47, 49, glass);
    if t >= 1 {
        pen.rect(31, 15, 33, 49, p::TRUNK);
        pen.rect(17, 31, 47, 33, p::TRUNK);
    }
    if t >= 2 {
        pen.line(19, 28, 26, 18, 2, p::PAPER);
        pen.dot(29, 40, p::PAPER);
    }
    if t >= 3 {
        pen.rect(17, 15, 30, 19, p::WALL);
        pen.rect(34, 15, 47, 19, p::WALL);
        pen.rect(16, 56, 48, 60, p::LEAF_ALT);
        for x in [20, 28, 36, 44] {
            pen.dot(x, 57, p::ACCENT);
        }
    }
    c
}

/// A fence: a post in the middle with two rails towards every marked side.
fn fence(seed: u64, s: i32, sides: [bool; 4]) -> Cell {
    let (mut c, t) = (Cell::new(s, s), tier(s));
    // The post's cap sits at one of three seeded heights.
    let cap = 20 + 2 * Dice::new(seed, 22).below(3);
    let mut pen = Pen::new(&mut c, 64, 64);
    let [n, e, so, w] = sides;
    let rail = if t >= 1 { 3 } else { 4 };
    for (on, x0, x1) in [(e, 32, 64), (w, 0, 32)] {
        if on {
            for y in [30, 44] {
                pen.rect(x0, y + 2, x1, y + 2 + rail, p::TRUNK);
                pen.rect(x0, y, x1, y + rail, p::FENCE);
            }
        }
    }
    for (on, y0, y1) in [(n, 0, 34), (so, 34, 64)] {
        if on {
            pen.rect(29, y0, 35, y1, p::FENCE);
            pen.rect(34, y0, 35, y1, p::TRUNK);
        }
    }
    // A broken fence: a gap in the upper rail, away from the cell edges, and a snapped cap.
    let broken = fence_is_broken(seed);
    if broken {
        for (on, x0) in [(e, 42), (w, 16)] {
            if on {
                pen.rect(x0, 30, x0 + 6, 35, crate::CLEAR);
            }
        }
    }
    pen.rect(28, cap + 2, 36, 56, p::FENCE);
    pen.rect(34, cap + 2, 36, 56, p::TRUNK);
    if t >= 1 && !broken {
        pen.rect(28, cap, 36, cap + 4, p::WALL_ALT);
    }
    if broken {
        pen.rect(28, cap + 2, 33, cap + 4, p::FENCE);
        pen.rect(31, cap + 4, 33, cap + 6, p::TRUNK);
    }
    if t >= 3 {
        pen.dot(31, 36, p::INK);
        pen.dot(31, 48, p::INK);
    }
    c
}
