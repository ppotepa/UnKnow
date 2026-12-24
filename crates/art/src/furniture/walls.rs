//! The walls of a room: the back wall as one strip (plaster and timber with windows, or stone), the low side and
//! bottom walls seen from above, and the door from inside.

use super::brush::{dot, hash};
use super::floor::Plan;
use crate::cell::Cell;
use present::palette as p;

/// Courses of dressed stone at the room pixel `(x, y)`, blocks `high` units tall.
fn stone(seed: u64, x: i32, y: i32, t: i32) -> u8 {
    let high = (t * 15 / 64).max(4);
    let row = y.div_euclid(high);
    let wide = t * 3 / 8 + (hash(seed, row, 130) % (t as u32 / 4 + 1)) as i32;
    let shift = x + (hash(seed, row, 131) % t as u32) as i32;
    let (k, at) = (shift.div_euclid(wide.max(4)), shift.rem_euclid(wide.max(4)));
    let low = y.rem_euclid(high);
    if low == high - 1 || at == 0 {
        return p::WOOD + 3;
    }
    if low == 0 || (at == 1 && dot(x, y, 2)) {
        return p::PLASTER;
    }
    if hash(seed, x, y) % 17 == 0 || (low >= high - 4 && dot(x, y, 2)) {
        return p::ROCK_DARK;
    }
    match hash(seed, k, row) % 6 {
        0 => if dot(x, y, 2) { p::ROCK_DARK } else { p::SHADE },
        1 => if dot(x, y, 2) { p::PLASTER } else { p::SHADE },
        2 => p::ROCK,
        _ => p::SHADE,
    }
}

/// Timber at a place: `along` runs with the grain, `across` over it, of `wide` pixels.
fn timber(seed: u64, along: i32, across: i32, wide: i32) -> u8 {
    if across == 0 {
        p::WOOD + 2
    } else if across >= wide - 1 {
        p::WOOD
    } else if hash(seed, (along + across * 7).div_euclid(8), across) % 5 == 0 {
        p::WOOD
    } else if across * 2 > wide && dot(along, across, 2) {
        p::TRUNK
    } else {
        p::WOOD + 1
    }
}

/// Whether column `tx` of the back wall has a window.
pub fn has_window(plan: &Plan, tx: i32) -> bool {
    tx % 3 == 0 && tx > 0 && tx < plan.w - 1
}

/// The back wall, `w * t` by `t`.
pub fn back(plan: &Plan, t: i32) -> Cell {
    let w = plan.w * t;
    let mut c = Cell::new(w, t);
    let seed = plan.seed ^ 0x57A1;
    for y in 0..t {
        for x in 0..w {
            let v = y * 64 / t;
            let colour = if v < 9 {
                timber(seed, x, y, (9 * t / 64).max(2))
            } else if plan.stone {
                if v >= 57 {
                    stone(seed ^ 1, x, y - 57 * t / 64, t)
                } else if hash(seed, x / 3, y / 3) % 23 == 0 && v > 44 {
                    p::LEAF_ALT
                } else {
                    stone(seed, x, y, t)
                }
            } else if v >= 46 {
                // A wainscot of upright boards on a dark foot.
                let board = (t * 11 / 64).max(3);
                let at = x.rem_euclid(board);
                if v < 50 {
                    timber(seed, x, y - 46 * t / 64, (4 * t / 64).max(2))
                } else if v >= 60 || at == board - 1 {
                    p::WOOD
                } else if at == 0 {
                    p::WOOD + 2
                } else if hash(seed, x, y / 6) % 6 == 0 {
                    p::TRUNK
                } else {
                    p::WOOD + 1
                }
            } else {
                // Plaster: shade under the beam, stains and grit, never a flat colour.
                let stain = hash(seed, x.div_euclid(13), y.div_euclid(7)) % 9;
                if v < 13 || (v < 17 && dot(x, y, 2)) {
                    p::PLASTER
                } else if hash(seed, x, y) % 37 == 0 {
                    p::PLASTER + 2
                } else if (stain == 0 && dot(x, y, 2)) || (v > 36 && dot(x, y, (v - 36) / 4)) {
                    p::PLASTER
                } else {
                    p::PLASTER + 1
                }
            };
            c.set(x, y, colour);
        }
    }
    if !plan.stone {
        // Posts of the frame between the windows, with a brace and a shadow to the right.
        for tx in 1..plan.w {
            if tx % 3 != 2 {
                continue;
            }
            let (x0, wide) = (tx * t - 4 * t / 64, (8 * t / 64).max(2));
            for y in 9 * t / 64..46 * t / 64 {
                for i in 0..wide {
                    c.set(x0 + i, y, timber(seed, y, i, wide));
                }
                for i in wide..wide + 2 {
                    if dot(x0 + i, y, 2) {
                        c.set(x0 + i, y, p::PLASTER);
                    }
                }
                // Pegs.
                if y == 14 * t / 64 || y == 40 * t / 64 {
                    c.set(x0 + wide / 2, y, p::WOOD);
                }
            }
            for k in 0..26 * t / 64 {
                let (x, y) = (x0 - k, 46 * t / 64 - 30 * t / 64 + k * 30 / 26);
                for j in 0..(4 * t / 64).max(1) {
                    c.set(x, y + j, if j == 0 { p::WOOD + 2 } else if j >= 3 * t / 64 { p::WOOD } else { p::WOOD + 1 });
                }
            }
        }
    }
    // Cracks.
    for k in 0..plan.w / 2 {
        let mut x = (hash(seed, k, 133) % w as u32) as i32;
        for y in 12 * t / 64..(20 + (hash(seed, k, 134) % 16) as i32) * t / 64 {
            x += (hash(seed, k, y) % 3) as i32 - 1;
            c.set(x, y, if plan.stone { p::WOOD + 3 } else { p::SHADE });
        }
    }
    for tx in 0..plan.w {
        if has_window(plan, tx) {
            window(&mut c, tx * t, t);
        }
    }
    // The corners of the side walls close the strip.
    for y in 0..t {
        for x in 0..t {
            let v = cap(plan, x, y, t);
            c.set(x, y, v);
            c.set(w - t + x, y, v);
        }
    }
    c
}

/// A window of four panes in a timber frame on a stone sill.
fn window(c: &mut Cell, left: i32, t: i32) {
    let px = |u: i32| u * t / 64;
    let fill = |c: &mut Cell, x0: i32, y0: i32, x1: i32, y1: i32, v: u8| c.rect(left + px(x0), px(y0), (px(x1) - px(x0)).max(1), (px(y1) - px(y0)).max(1), v);
    fill(c, 8, 7, 56, 43, p::WOOD);
    fill(c, 8, 7, 55, 42, p::WOOD + 1);
    fill(c, 8, 7, 55, 9, p::WOOD + 2);
    fill(c, 8, 7, 10, 42, p::WOOD + 2);
    fill(c, 12, 11, 52, 39, p::WINDOW);
    // Sky in the glass, lighter low down, and two glints across.
    for y in px(11)..px(39) {
        for x in left + px(12)..left + px(52) {
            let (i, j) = ((x - left) * 64 / t, y * 64 / t);
            if (i + j) % 38 < 5 && i < 50 {
                c.set(x, y, p::PAPER);
            } else if j < 18 && dot(x, y, 2) || j < 14 {
                c.set(x, y, p::ROCK_LIGHT);
            }
        }
    }
    fill(c, 30, 11, 34, 39, p::WOOD + 1);
    fill(c, 30, 11, 31, 39, p::WOOD + 2);
    fill(c, 12, 24, 52, 27, p::WOOD + 1);
    fill(c, 12, 26, 52, 27, p::WOOD);
    fill(c, 12, 11, 52, 12, p::WOOD);
    fill(c, 12, 11, 13, 39, p::WOOD);
    fill(c, 6, 42, 58, 45, p::ROCK_LIGHT);
    fill(c, 6, 45, 58, 48, p::ROCK);
    fill(c, 8, 48, 58, 49, p::WOOD);
}

/// The top of a wall, seen from above.
fn cap(plan: &Plan, x: i32, y: i32, t: i32) -> u8 {
    let v = stone(plan.seed ^ 0xCA9, x, y, t);
    // The top of a wall is out of the room's light: a step darker than its face.
    match v {
        p::PLASTER => p::SHADE,
        p::SHADE | p::ROCK => if dot(x, y, 2) { p::ROCK_DARK } else { p::WOOD + 3 },
        _ => p::WOOD,
    }
}

/// A side or bottom wall tile: the wall's top, and on the sides the face that looks into the room. The door is a
/// gap in the bottom wall with its planks, jambs and sill.
pub(super) fn low(c: &mut Cell, plan: &Plan, tx: i32, ty: i32, t: i32) {
    let bottom = ty == plan.h - 1;
    let face = (14 * t / 64).max(2);
    for j in 0..t {
        for i in 0..t {
            let (x, y) = (tx * t + i, ty * t + j);
            let mut v = cap(plan, x, y, t);
            // How far into the face that looks into the room this pixel is, 0 at the wall's top.
            let into = if bottom {
                None
            } else if tx == 0 {
                Some(i - (t - face))
            } else {
                Some(face - 1 - i)
            };
            if let Some(d) = into.filter(|&d| d >= 0) {
                v = if d == 0 {
                    p::WOOD + 3
                } else if d >= face - 1 {
                    p::WOOD
                } else if plan.stone {
                    stone(plan.seed ^ 2, y, x, t)
                } else if tx == 0 {
                    // Away from the light.
                    if dot(x, y, 2) { p::SHADE } else { p::PLASTER }
                } else if hash(plan.seed, x, y) % 23 == 0 || dot(x, y, 1) {
                    p::PLASTER
                } else {
                    p::PLASTER + 1
                };
                if !plan.stone && y.rem_euclid(2 * t) < 5 * t / 64 && d > 0 {
                    v = p::WOOD + 1;
                }
            }
            // The lip of the bottom wall that the room's light catches.
            if bottom && tx > 0 && tx < plan.w - 1 && j < 6 * t / 64 {
                v = if j < 2 { p::PLASTER } else { p::SHADE };
            }
            c.set(i, j, v);
        }
    }
    if bottom && tx == plan.door {
        door(c, plan, t);
    }
}

fn door(c: &mut Cell, plan: &Plan, t: i32) {
    let px = |u: i32| u * t / 64;
    for j in 0..t {
        for i in 0..t {
            let (u, v) = (i * 64 / t, j * 64 / t);
            let jamb = (u < 9) || (u >= 55);
            let colour = if jamb {
                if v < 4 {
                    p::WOOD + 2
                } else {
                    timber(plan.seed, j, if u < 9 { i } else { i - px(55) }, px(9).max(2))
                }
            } else if v < 10 {
                // The sill stone.
                if v < 2 { p::ROCK_LIGHT } else if v >= 8 { p::ROCK_DARK } else if hash(plan.seed, i, j) % 7 == 0 { p::ROCK } else { p::SHADE }
            } else if v < 15 {
                p::WOOD
            } else {
                let board = px(12).max(3);
                let at = (i - px(9)).rem_euclid(board);
                if at == board - 1 {
                    p::WOOD
                } else if at == 0 {
                    p::FENCE
                } else if hash(plan.seed, i, j / 7) % 6 == 0 {
                    p::DOOR
                } else {
                    p::WOOD + 2
                }
            };
            c.set(i, j, colour);
        }
    }
    // Iron bands with their nails and a ring to pull.
    for y in [px(23), px(48)] {
        for x in px(9)..px(55) {
            c.set(x, y, p::ROCK);
            c.set(x, y + 1, p::ROCK_DARK);
            c.set(x, y + 2, p::ROCK_DARK);
            if (x - px(12)) % px(11).max(2) == 0 {
                c.set(x, y + 1, p::ROCK_LIGHT);
            }
        }
    }
    for y in px(30)..px(41) {
        for x in px(42)..px(51) {
            let (dx, dy) = (2 * x - (px(42) + px(51)), 2 * y - (px(30) + px(41)));
            let (r, d) = (px(9).max(2), dx * dx + dy * dy);
            if d <= r * r && d >= (r - 3) * (r - 3) {
                c.set(x, y, if dx + dy < 0 { p::ROCK_LIGHT } else { p::INK });
            }
        }
    }
}
