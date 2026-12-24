//! Plants: trees, bushes and flowers, drawn on see-through cells to lie over ground.

use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

mod species;
#[cfg(test)]
mod tests;

pub use species::*;

/// The kinds of plant. `Flower` carries a colour choice from 0 to 5.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plant {
    Tree,
    Bush,
    Flower(u8),
}

/// One of each plant.
pub const ALL: [Plant; 3] = [Plant::Tree, Plant::Bush, Plant::Flower(0)];

/// Petal colours, by choice number.
const PETALS: [u8; 6] = [p::ACCENT, p::CROP, p::PAPER, p::CLOTH + 5, p::CLOTH + 6, p::CLOTH + 7];

/// The pixel size of a plant's cell for a native tile size.
pub fn cell_size(plant: Plant, size: i32) -> (i32, i32) {
    match plant {
        Plant::Tree => (size * 3 / 2, size * 2),
        Plant::Bush => (size, size * 3 / 4),
        Plant::Flower(_) => (size, size),
    }
}

/// Draws a plant.
pub fn draw(plant: Plant, seed: u64, size: i32) -> Cell {
    let (w, h) = cell_size(plant, size);
    let mut cell = Cell::new(w, h);
    match plant {
        Plant::Tree => tree(&mut cell, seed, size),
        Plant::Bush => bush(&mut cell, seed, size),
        Plant::Flower(k) => flowers(&mut cell, seed, size, PETALS[k as usize % 6]),
    }
    cell
}

/// Three layers of leafy lumps: a dark mass, a mid layer shifted up, bright tops.
fn lumps(pen: &mut Pen, centres: &[(i32, i32, i32)], t: u8) {
    for &(x, y, r) in centres {
        pen.ellipse(x, y, r + 2, r + 2, p::LEAF);
    }
    for &(x, y, r) in centres {
        pen.ellipse(x - 1, y - 2, r, r, p::LEAF_ALT);
    }
    if t >= 1 {
        for &(x, y, r) in centres {
            pen.ellipse(x - r / 3, y - r / 2, r / 2 + 1, r / 2, p::GRASS_ALT);
        }
    }
    if t >= 2 {
        for &(x, y, r) in centres {
            pen.ellipse(x - r / 3 - 1, y - r / 2 - 1, r / 4 + 1, r / 4, p::GRASS);
        }
    }
}

/// A tree: ground shadow, trunk with a lit side and roots, a crown of lumps, fruit at large sizes.
fn tree(cell: &mut Cell, seed: u64, size: i32) {
    let (t, mut d) = (tier(size), Dice::new(seed, 10));
    let mut pen = Pen::new(cell, 96, 128);
    pen.ellipse(48, 120, 30, 6, p::LEAF_ALT);
    pen.rect(40, 78, 56, 122, p::TRUNK);
    pen.rect(40, 78, 45, 122, p::FENCE);
    if t >= 2 {
        pen.trapezoid(48, 108, 8, 124, 15, p::TRUNK);
        pen.line(50, 86, 50, 108, 1, p::INK);
    }
    let n = [3, 5, 8, 11, 16][t as usize];
    let mut lumps_at = vec![(48, 48, 30)];
    for _ in 0..n {
        let (a, b) = (d.below(56) - 28, d.below(44) - 30);
        lumps_at.push((48 + a, 50 + b, 14 + d.below(8)));
    }
    lumps(&mut pen, &lumps_at, t);
    if t >= 2 {
        for _ in 0..8 + 4 * t as u32 {
            let (a, b) = (d.below(70) + 13, d.below(60) + 12);
            if pen.cell.get(pen.x(a), pen.y(b)) == p::LEAF_ALT {
                pen.dot(a, b, p::LEAF);
            }
        }
    }
    if t >= 3 && d.chance(1, 2) {
        for _ in 0..6 {
            let (a, b) = (d.below(60) + 18, d.below(50) + 22);
            pen.ellipse(a, b, 2, 2, p::ACCENT);
        }
    }
}

/// A bush: a few lumps on a shadow, with berries at large sizes.
fn bush(cell: &mut Cell, seed: u64, size: i32) {
    let (t, mut d) = (tier(size), Dice::new(seed, 11));
    let mut pen = Pen::new(cell, 64, 48);
    pen.ellipse(32, 42, 26, 5, p::LEAF_ALT);
    let n = [1, 2, 3, 4, 6][t as usize];
    let mut lumps_at = vec![(32, 28, 14)];
    for i in 0..n {
        lumps_at.push((14 + i * 12 + d.below(6), 30 + d.below(6) - 3, 9 + d.below(4)));
    }
    lumps(&mut pen, &lumps_at, t);
    if t >= 3 {
        for _ in 0..5 {
            pen.ellipse(14 + d.below(36), 20 + d.below(14), 1, 1, p::ACCENT);
        }
    }
}

/// A few flowers: one pixel of colour on a stem at the smallest size, then petals, centres and leaves.
fn flowers(cell: &mut Cell, seed: u64, size: i32, petal: u8) {
    let (t, mut d) = (tier(size), Dice::new(seed, 12));
    let count = 1 + t as i32;
    let stem = 2 + size / 8;
    for _ in 0..count {
        let (x, y) = (2 + d.below(size as u32 - 4), stem + 1 + d.below((size - stem - 2) as u32));
        flower(cell, x, y, stem, t, petal);
    }
}

/// One flower with its foot at (x, y).
fn flower(cell: &mut Cell, x: i32, y: i32, stem: i32, t: u8, petal: u8) {
    for i in 0..stem {
        cell.set(x, y - i, p::LEAF_ALT);
    }
    if t >= 2 {
        cell.set(x - 1, y - stem / 2, p::GRASS);
        cell.set(x + 1, y - stem / 3, p::GRASS);
    }
    let top = y - stem;
    match t {
        0 => cell.set(x, top, petal),
        1 => {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                cell.set(x + dx, top + dy, petal);
            }
            cell.set(x, top, if petal == p::CROP { p::ACCENT } else { p::CROP });
        }
        _ => {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                cell.set(x + dx, top + dy, petal);
            }
            cell.set(x, top, if petal == p::CROP { p::ACCENT } else { p::CROP });
            if t >= 3 {
                cell.set(x, top - 2, petal);
                cell.set(x + 2, top, petal);
                cell.set(x - 2, top, petal);
                cell.set(x, top + 2, petal);
            }
        }
    }
}
