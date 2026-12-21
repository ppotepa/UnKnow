//! Cast shadows: the shadow a cell throws on the ground when light comes from one direction. A pixel
//! `h` pixels above the foot's row lands `h * dx / 256` px across and `h * dy / 256` px down from the
//! foot. The points of one pixel column are joined to their neighbours, so a long shadow has no holes.
//! Pure and integer only.

use crate::cell::{Cell, CLEAR};

/// The direction of a cast: per 256ths of a pixel of height, and the longest shadow in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cast {
    pub dx: i32,
    pub dy: i32,
    pub cap: i32,
}

/// A shadow relative to the foot: its box and one byte per pixel, 1 where the shadow lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mask {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub bits: Vec<u8>,
}

/// The shadow of `cell` standing with its foot at `foot` (pixel column, pixel row), cast along `cast`.
pub fn project(cell: &Cell, foot: (i32, i32), cast: Cast) -> Mask {
    let mut points = Vec::new();
    for i in 0..cell.w {
        let mut prev = None;
        for j in 0..cell.h {
            if cell.get(i, j) == CLEAR {
                prev = None;
                continue;
            }
            let p = ground(i, j, foot, cast);
            points.push(p);
            if let Some(q) = prev {
                line(q, p, &mut points);
            }
            prev = Some(p);
        }
    }
    mask_of(&points)
}

/// The visible pixels of `cell` as (column, row), in reading order.
pub fn silhouette_of(cell: &Cell) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for j in 0..cell.h {
        for i in 0..cell.w {
            if cell.get(i, j) != CLEAR {
                out.push((i, j));
            }
        }
    }
    out
}

/// Where the ground point of pixel (i, j) lies, relative to the foot, cut back to the cap.
fn ground(i: i32, j: i32, foot: (i32, i32), cast: Cast) -> (i32, i32) {
    let h = i64::from((foot.1 - j).max(0));
    let (mut x, mut y) = (i64::from(i - foot.0) + h * i64::from(cast.dx) / 256, h * i64::from(cast.dy) / 256);
    let cap = i64::from(cast.cap.max(0));
    let d2 = x * x + y * y;
    if d2 > cap * cap {
        let d = ceil_sqrt(d2);
        x = x * cap / d;
        y = y * cap / d;
    }
    (x as i32, y as i32)
}

/// The whole number part of the square root, by Newton's method.
fn isqrt(n: i64) -> i64 {
    if n < 2 {
        return n;
    }
    let (mut x, mut y) = (n, (n + 1) / 2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// The square root rounded up, so that a length scaled by it never grows past its cap.
fn ceil_sqrt(n: i64) -> i64 {
    let r = isqrt(n);
    if r * r < n {
        r + 1
    } else {
        r
    }
}

/// Every point from `a` to `b`, both ends included (Bresenham), appended to `out`.
fn line(a: (i32, i32), b: (i32, i32), out: &mut Vec<(i32, i32)>) {
    let (dx, dy) = ((b.0 - a.0).abs(), -(b.1 - a.1).abs());
    let (sx, sy) = (if a.0 < b.0 { 1 } else { -1 }, if a.1 < b.1 { 1 } else { -1 });
    let (mut x, mut y, mut err) = (a.0, a.1, dx + dy);
    loop {
        out.push((x, y));
        if (x, y) == b {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// The box of the points, and the bits of the points inside it.
fn mask_of(points: &[(i32, i32)]) -> Mask {
    let Some(&first) = points.first() else {
        return Mask { x: 0, y: 0, w: 0, h: 0, bits: Vec::new() };
    };
    let (mut lo, mut hi) = (first, first);
    for &(x, y) in points {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    let (w, h) = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
    let mut bits = vec![0u8; (w * h) as usize];
    for &(x, y) in points {
        bits[((y - lo.1) * w + (x - lo.0)) as usize] = 1;
    }
    Mask { x: lo.0, y: lo.1, w, h, bits }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cell one pixel wide and `h` tall, all of it visible.
    fn post(h: i32) -> Cell {
        Cell::filled(1, h, 1)
    }

    /// The points a shadow marks, relative to the foot, in reading order.
    fn points(m: &Mask) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for j in 0..m.h {
            for i in 0..m.w {
                if m.bits[(j * m.w + i) as usize] == 1 {
                    out.push((m.x + i, m.y + j));
                }
            }
        }
        out
    }

    const EAST: Cast = Cast { dx: 256, dy: 0, cap: 100 };

    #[test]
    fn a_post_casts_a_line() {
        // A post 20 px tall, its foot at its bottom: the top pixel lands 20 px east, the others between.
        let m = project(&post(20), (0, 20), EAST);
        assert_eq!(points(&m), (1..=20).map(|x| (x, 0)).collect::<Vec<_>>());
    }

    #[test]
    fn the_foot_casts_in_place() {
        // Only the pixel on the ground line is visible: it casts on its own spot.
        let mut c = Cell::new(3, 3);
        c.set(1, 2, 1);
        let m = project(&c, (1, 2), EAST);
        assert_eq!(points(&m), vec![(0, 0)]);
    }

    #[test]
    fn a_long_shadow_has_no_holes() {
        // Twice the stride: the heights skip every other pixel, and the lines between them fill the gaps.
        let m = project(&post(20), (0, 20), Cast { dx: 512, dy: 0, cap: 100 });
        assert_eq!(points(&m), (2..=40).map(|x| (x, 0)).collect::<Vec<_>>());
    }

    #[test]
    fn the_cap_cuts_a_shadow() {
        let m = project(&post(20), (0, 20), Cast { dx: 256, dy: 0, cap: 8 });
        assert_eq!(points(&m), (1..=8).map(|x| (x, 0)).collect::<Vec<_>>());
    }

    #[test]
    fn silhouette_lists_the_visible_pixels() {
        assert_eq!(silhouette_of(&post(3)), vec![(0, 0), (0, 1), (0, 2)]);
    }
}
