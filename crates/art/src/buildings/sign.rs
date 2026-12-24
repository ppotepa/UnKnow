//! The shop sign: a wooden bracket rising from the wall corner nearest the door, and a board hanging
//! from its inner end with an 8x8 icon in ink. It sits in the top tile row of a building's cell.

use crate::cell::Cell;
use present::palette as p;

/// Draws the sign into the top tile row of `c`, where a tile is `s` pixels. The bracket rises from
/// the left corner when `left` is set, else from the right one.
pub(super) fn draw_sign(c: &mut Cell, icon: [u8; 8], left: bool, s: i32) {
    let ws = c.w;
    // A span given by its distance from the chosen corner, so one set of numbers serves both sides.
    let at = |from: i32, w: i32| if left { from } else { ws - from - w };
    let t = (s / 12).max(1);
    let arm_y = s / 5;
    let arm = s * 5 / 8;
    let b = (s * 3 / 8).max(4);
    let top = arm_y + t + s / 12;
    c.rect(at(0, t + 1), arm_y, t + 1, s - arm_y, p::WOOD);
    c.rect(at(0, 1), arm_y, 1, s - arm_y, p::WOOD + 2);
    c.rect(at(0, arm), arm_y, arm, t, p::WOOD + 1);
    c.rect(at(0, arm), arm_y, arm, 1, p::WOOD + 2);
    c.rect(at(0, arm), arm_y + t - 1, arm, 1, p::WOOD);
    // Two chains from the arm to the board.
    for from in [arm - b + 2, arm - 3] {
        for y in arm_y + t..top {
            c.set(at(from, 1), y, if y % 2 == 0 { p::ROCK_DARK } else { p::ROCK });
        }
    }
    c.rect(at(arm - b, b), top, b, b, p::WOOD);
    let (ix, iy, n) = (at(arm - b + 1, b - 2), top + 1, b - 2);
    c.rect(ix, iy, n, n, p::PLASTER + 2);
    c.rect(ix, iy, n, 1, p::PLASTER + 3);
    c.rect(ix, iy + n - 1, n, 1, p::PLASTER + 1);
    for py in 0..n {
        for px in 0..n {
            let (col, row) = (px * 8 / n, py * 8 / n);
            if (icon[row as usize] >> (7 - col)) & 1 == 1 {
                c.set(ix + px, iy + py, p::INK);
            }
        }
    }
}
