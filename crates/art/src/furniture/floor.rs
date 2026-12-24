//! The floor and the low walls of a room, one cell to a tile, coloured by the pixel's place in the whole room, so
//! boards and stones run across tiles and no grid shows. Wear lies before the door and the counter.

use super::brush::{dot, hash};
use super::walls;
use crate::cell::Cell;
use present::palette as p;

/// What the floor and walls of one room are made of.
#[derive(Clone, Debug)]
pub struct Plan {
    pub w: i32,
    pub h: i32,
    pub door: i32,
    pub seed: u64,
    /// Flagstones and walls of stone; else boards, plaster and timber.
    pub stone: bool,
    /// The tiles of the counters, before which the floor is worn.
    pub counters: Vec<(i32, i32)>,
}

/// How worn the floor is at a room place in units, 0 to 4 quarters.
fn wear(plan: &Plan, x: i32, y: i32) -> i32 {
    let patch = (hash(plan.seed, x.div_euclid(11), y.div_euclid(9)) % 13) as i32 - 6;
    let spot = |cx: i32, cy: i32, rx: i32, ry: i32| {
        let (dx, dy) = ((x - cx) * 64 / rx, (y - cy + patch) * 64 / ry);
        ((64 * 64 - dx * dx - dy * dy) * 4 / (64 * 64)).clamp(0, 3)
    };
    // The path in from the door, and the scuffs where people stand at the counter.
    let mut out = spot(plan.door * 64 + 32 + patch, (plan.h - 1) * 64 - 8, 46, 130);
    for &(tx, ty) in &plan.counters {
        out = out.max(spot(tx * 64 + 32, (ty + 1) * 64 + 16, 56, 26));
    }
    out
}

/// One pixel of boards at the room pixel `(x, y)`, `t` to the tile.
fn boards(plan: &Plan, x: i32, y: i32, t: i32) -> u8 {
    let wide = (t / 4).max(3);
    let row = y.div_euclid(wide);
    let len = t + (hash(plan.seed, row, 110) % (t as u32)) as i32;
    let shift = x + (hash(plan.seed, row, 111) % (2 * t as u32)) as i32;
    let (k, at) = (shift.div_euclid(len), shift.rem_euclid(len));
    let low = y.rem_euclid(wide);
    let tone = hash(plan.seed, row, k) % 8;
    let w = wear(plan, x * 64 / t, y * 64 / t);
    if low == wide - 1 || at == 0 {
        return if dot(x, y, 2) { p::WOOD } else { p::TRUNK };
    }
    // Nails at the board ends.
    if (at == 2 || at == len - 3) && (low == 3 || low == wide - 5) {
        return p::WOOD;
    }
    let grain = hash(plan.seed, (x + (hash(plan.seed, y, 112) % 29) as i32).div_euclid(7), y);
    if grain % 11 == 0 {
        return if w >= 2 { p::DOOR } else { p::WOOD };
    }
    if dot(x, y, w) && hash(plan.seed, x, y) % 5 != 0 {
        return p::WOOD + 1;
    }
    if low == 0 && tone < 3 && dot(x, y, 1) {
        return p::WOOD + 1;
    }
    // A knot here and there.
    let knot = hash(plan.seed, row, k + 1000);
    if knot % 3 == 0 {
        let (dx, dy) = (at - 6 - (knot >> 8) as i32 % (len - 12).max(1), low - wide / 2);
        if dx * dx + 3 * dy * dy < t / 6 {
            return p::WOOD;
        }
    }
    match tone {
        0 | 1 => p::DOOR,
        2 => if dot(x, y, 2) { p::DOOR } else { p::TRUNK },
        3 => if dot(x, y, 1) { p::WOOD } else { p::TRUNK },
        _ => p::TRUNK,
    }
}

/// One pixel of flagstones at the room pixel `(x, y)`.
fn flags(plan: &Plan, x: i32, y: i32, t: i32) -> u8 {
    let high = (t * 7 / 16).max(4);
    let wave = |a: i32, salt: i32| (hash(plan.seed, a.div_euclid(9), salt) % 3) as i32 - 1;
    let yy = y + wave(x, 120);
    let row = yy.div_euclid(high);
    let wide = t / 2 + (hash(plan.seed, row, 121) % (t as u32 / 2 + 1)) as i32;
    let shift = x + wave(y, 122) + (hash(plan.seed, row, 123) % t as u32) as i32;
    let (k, at) = (shift.div_euclid(wide.max(4)), shift.rem_euclid(wide.max(4)));
    let low = yy.rem_euclid(high);
    let w = wear(plan, x * 64 / t, y * 64 / t);
    if low == 0 || at == 0 {
        return if hash(plan.seed, x, y) % 29 == 0 { p::LEAF_ALT } else { p::WOOD + 3 };
    }
    // Chipped corners.
    if (low < 4 || low > high - 3) && (at < 4 || at > wide - 4) && hash(plan.seed, x, y) % 3 == 0 {
        return p::WOOD + 3;
    }
    if low == 1 && dot(x, y, 2) {
        return p::PLASTER;
    }
    let grit = hash(plan.seed, x, y) % 31;
    if grit == 0 {
        return p::WOOD + 3;
    }
    if grit == 1 || (dot(x, y, w) && hash(plan.seed, x / 2, y / 2) % 4 != 0) {
        return p::PLASTER;
    }
    match hash(plan.seed, k, row) % 7 {
        0 => if dot(x, y, 2) { p::WOOD + 3 } else { p::SHADE },
        1 => if dot(x, y, 1) { p::PLASTER } else { p::SHADE },
        2 => if dot(x, y, 1) { p::WOOD + 3 } else { p::SHADE },
        _ => p::SHADE,
    }
}

/// The floor or wall of tile `(tx, ty)`, rows 1 to the bottom wall, at a tile of `t` pixels.
pub fn tile(plan: &Plan, tx: i32, ty: i32, t: i32) -> Cell {
    let mut c = Cell::new(t, t);
    let side = tx == 0 || tx == plan.w - 1;
    if side || ty == plan.h - 1 {
        walls::low(&mut c, plan, tx, ty, t);
        return c;
    }
    for j in 0..t {
        for i in 0..t {
            let (x, y) = (tx * t + i, ty * t + j);
            let mut v = if plan.stone { flags(plan, x, y, t) } else { boards(plan, x, y, t) };
            // The shade under the back wall and along the left wall.
            let near = if ty == 1 { j * 64 / t } else { 64 };
            let beside = if tx == 1 { i * 64 / t } else { 64 };
            if (near < 5 || beside < 4) || ((near < 12 || beside < 9) && dot(x, y, 2)) {
                v = if plan.stone { p::WOOD + 3 } else { p::WOOD };
            }
            c.set(i, j, v);
        }
    }
    if tx == plan.door && ty == plan.h - 2 {
        mat(&mut c, plan.seed, t);
    }
    c
}

/// The mat of straw before the door.
fn mat(c: &mut Cell, seed: u64, t: i32) {
    let (a, b, l, r) = (t * 36 / 64, t * 60 / 64, t * 8 / 64, t * 56 / 64);
    for y in a..b {
        for x in l..r {
            let weave = (x / 3 + (y / 3) % 2) % 2 == 0;
            let edge = y < a + 2 || y >= b - 2 || x < l + 2 || x >= r - 2;
            let v = if edge {
                p::THATCH
            } else if hash(seed, x, y) % 9 == 0 {
                p::THATCH + 2
            } else if weave {
                p::THATCH + 1
            } else if dot(x, y, 2) {
                p::THATCH
            } else {
                p::THATCH + 1
            };
            c.set(x, y, v);
        }
    }
    for x in (l..r).step_by(3) {
        c.set(x, a - 1, p::THATCH + 1);
        c.set(x + 1, b, p::THATCH);
    }
}
