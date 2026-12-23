//! The head of a figure measured in pixels: the rows of the face and how wide the skull is in each, so
//! that hair, headgear and beards can be placed to the pixel at every size.

use super::super::head::{Head, View};
use super::super::{Age, Person};
use crate::cell::{Cell, Pen, CLEAR};

/// The head's pixels. `rows` holds the first and last column of the skull in each row from `top` to `chin`.
pub struct HeadBox {
    rows: Vec<(i32, i32)>,
    pub top: i32,
    pub chin: i32,
    /// The widest columns of the skull.
    pub l: i32,
    pub r: i32,
    /// The first column right of the middle.
    pub cx: i32,
    /// The row of the eyes, the last row of hair on the forehead (above the brows) and the row of the mouth.
    pub eye: i32,
    pub fore: i32,
    pub mouth: i32,
    /// The row of the shoulders, where the garment begins.
    pub shoulder: i32,
    pub view: View,
    /// The figure's width.
    pub size: i32,
}

impl HeadBox {
    pub fn new(person: &Person, g: &Head, shoulder: i32, (w, h): (i32, i32)) -> HeadBox {
        let mut mask = Cell::new(w, h);
        Pen::new(&mut mask, 64, 96).ellipse(g.cx, g.cy, g.r, g.ry(), 0);
        let mut rows = Vec::new();
        let mut top = 0;
        for y in 0..h {
            let first = (0..w).find(|&x| mask.get(x, y) != CLEAR);
            if let Some(a) = first {
                let b = (0..w).rev().find(|&x| mask.get(x, y) != CLEAR).unwrap_or(a);
                if rows.is_empty() {
                    top = y;
                }
                rows.push((a, b));
            }
        }
        let l = rows.iter().map(|r| r.0).min().unwrap_or(0);
        let r = rows.iter().map(|r| r.1).max().unwrap_or(0);
        let rp = g.r * w / 64;
        let cyp = g.cy * h / 96;
        let eye = cyp + if person.age == Age::Child { rp / 4 + 1 } else { rp / 8 };
        HeadBox {
            chin: top + rows.len() as i32 - 1,
            rows,
            top,
            l,
            r,
            cx: g.cx * w / 64,
            eye,
            fore: (eye - 3).max(top),
            mouth: cyp + rp * 3 / 5 + (person.age != Age::Child) as i32,
            shoulder: shoulder * h / 96,
            view: g.view,
            size: w,
        }
    }

    /// The skull's first and last column in a row; rows above and below take the nearest one.
    pub fn row(&self, y: i32) -> (i32, i32) {
        let i = (y - self.top).clamp(0, self.rows.len() as i32 - 1);
        self.rows[i as usize]
    }

    /// The thickness of a lock or a band: one pixel on the smallest figures, then two.
    pub fn thick(&self) -> i32 {
        1 + (self.size >= 24) as i32
    }
}

/// Sets a pixel, keeping the top rows of the cell free for the outline and the breath.
pub fn put(c: &mut Cell, x: i32, y: i32, col: u8) {
    if y >= 1 {
        c.set(x, y, col);
    }
}

/// The columns `a` to `b`, both included, of one row.
pub fn span(c: &mut Cell, a: i32, b: i32, y: i32, col: u8) {
    for x in a..=b {
        put(c, x, y, col);
    }
}

/// The columns `a` to `b` of the rows `y0` to `y1`, all included.
pub fn block(c: &mut Cell, a: i32, b: i32, y0: i32, y1: i32, col: u8) {
    for y in y0..=y1 {
        span(c, a, b, y, col);
    }
}

/// The skull widened by `e` pixels on each side, in the rows `y0` to `y1`.
pub fn cap(c: &mut Cell, b: &HeadBox, e: i32, y0: i32, y1: i32, col: u8) {
    for y in y0..=y1 {
        // A row above the skull is narrower than the top row, so that the crown stays round.
        let out = (b.top - y).max(0);
        let (l, r) = b.row(y);
        span(c, l - e + out, r + e - out, y, col);
    }
}
