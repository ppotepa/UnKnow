//! Boxes and outlines of what has changed on a layer (`cover` and `joined` of `spikes/world-2d5/draw.js`).
use crate::layer::Area;
use crate::math::clamp;

/// Where a shadow may fall on a layer: the outline round some places of the picture.
pub(super) struct Cast {
    /// The box round it, inside the picture.
    pub area: Area,
    /// The places, in points of the layer.
    pub places: Vec<[f64; 2]>,
    /// One of the places lies behind the eye: the whole box counts.
    pub wide: bool,
    /// The bit of the mask it sets.
    pub bit: u8,
}

/// Marks the points inside the outline, a little wider than it is, in a mask `w` points across.
pub(super) fn cover(mask: &mut [u8], w: usize, cast: &Cast) {
    let [x0, y0, x1, y1] = cast.area;
    let mut put = |y: usize, a: usize, b: usize| {
        if a <= b {
            mask[y * w + a..=y * w + b].iter_mut().for_each(|m| *m |= cast.bit);
        }
    };
    if cast.wide {
        for y in y0..=y1 {
            put(y, x0, x1);
        }
        return;
    }
    for (k, (lo, hi)) in spans(cast).into_iter().enumerate() {
        if hi >= lo {
            put(y0 + k, clamp(lo.floor() - 5.0, x0 as f64, x1 as f64) as usize, clamp(hi.ceil() + 5.0, x0 as f64, x1 as f64) as usize);
        }
    }
}

/// For each row of the box how far left and right the lines between two of the places reach on it. A line ends straight
/// up and down for four rows beyond its ends. Only the lines round the outside are followed row by row; a line that has
/// places on both its sides lies within them, and counts with its ends alone.
fn spans(cast: &Cast) -> Vec<(f64, f64)> {
    let [_, y0, _, y1] = cast.area;
    let places = &cast.places;
    let mut spans = vec![(1e9_f64, -1e9_f64); y1 - y0 + 1];
    let mut reach = |from: f64, to: f64, at: &dyn Fn(f64) -> (f64, f64)| {
        let (from, to) = ((y0 as f64).max(from), (y1 as f64).min(to));
        if from <= to {
            for y in from as usize..=to as usize {
                let ((l, r), s) = (at(y as f64), &mut spans[y - y0]);
                *s = (s.0.min(l), s.1.max(r));
            }
        }
    };
    // for each place whether a line starts there, and where the lines that end there arrive
    let mut ends = vec![(false, (1e9_f64, -1e9_f64)); places.len()];
    for n in 0..places.len() {
        for m in n + 1..places.len() {
            let (top, foot) = if places[n][1] > places[m][1] { (m, n) } else { (n, m) };
            let ([ax, ay], [bx, by]) = (places[top], places[foot]);
            let flat = by - ay < 0.01;
            if !flat {
                let x = ax + (bx - ax);
                ends[top].0 = true;
                let e = &mut ends[foot].1;
                *e = (e.0.min(x), e.1.max(x));
                if within(places, [ax, ay], [bx, by]) {
                    continue;
                }
            }
            reach(ay.floor() - 4.0, by.ceil() + 4.0, &|y| {
                if flat {
                    (ax.min(bx), ax.max(bx))
                } else {
                    let x = ax + (clamp(y, ay, by) - ay) / (by - ay) * (bx - ax);
                    (x, x)
                }
            });
        }
    }
    for (&[x, y], (starts, (l, r))) in places.iter().zip(ends) {
        if starts {
            reach(y.floor() - 4.0, y.floor(), &|_| (x, x));
        }
        if l <= r {
            reach(y.ceil(), y.ceil() + 4.0, &|_| (l, r));
        }
    }
    spans
}

/// Whether there are places on both sides of the line through two of them, clearly off it.
fn within(places: &[[f64; 2]], [ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> bool {
    let (dx, dy) = (bx - ax, by - ay);
    let off = 1e-6 * (dx.abs() + dy.abs());
    let (mut one, mut other) = (false, false);
    for &[x, y] in places {
        let side = dx * (y - ay) - dy * (x - ax);
        one |= side > off;
        other |= side < -off;
    }
    one && other
}

/// Boxes that meet become one, so that nothing is worked out twice.
pub(super) fn joined(mut out: Vec<Area>) -> Vec<Area> {
    let mut i = 0;
    while i < out.len() {
        let a = out[i];
        match (i + 1..out.len()).find(|&j| a[0] <= out[j][2] && out[j][0] <= a[2] && a[1] <= out[j][3] && out[j][1] <= a[3]) {
            Some(j) => {
                let b = out.remove(j);
                out[i] = [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
                i = 0;
            }
            None => i += 1,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_that_meet_become_one() {
        assert_eq!(joined(vec![[0, 0, 2, 2], [8, 8, 9, 9], [5, 5, 8, 8], [2, 2, 3, 3]]), [[0, 0, 3, 3], [5, 5, 9, 9]]);
    }

    #[test]
    fn a_cast_marks_its_outline_only() {
        let mut mask = vec![0_u8; 40 * 40];
        let cast = Cast { area: [2, 2, 37, 37], places: vec![[20.0, 12.0], [15.0, 25.0], [25.0, 25.0]], wide: false, bit: 4 };
        cover(&mut mask, 40, &cast);
        assert_eq!((mask[20 * 40 + 20], mask[2 * 40 + 2], mask[36 * 40 + 20]), (4, 0, 0));
    }

    /// `spans` the long way: every line between two places, on every row.
    fn all_pairs(cast: &Cast) -> Vec<(f64, f64)> {
        let [_, y0, _, y1] = cast.area;
        let mut spans = vec![(1e9_f64, -1e9_f64); y1 - y0 + 1];
        for (n, &a) in cast.places.iter().enumerate() {
            for &b in &cast.places[n + 1..] {
                let ([ax, ay], [bx, by]) = if a[1] > b[1] { (b, a) } else { (a, b) };
                let (from, to) = ((y0 as f64).max(ay.floor() - 4.0), (y1 as f64).min(by.ceil() + 4.0));
                if from > to {
                    continue;
                }
                for y in from as usize..=to as usize {
                    let x = ax + (clamp(y as f64, ay, by) - ay) / (by - ay) * (bx - ax);
                    let (l, r) = if by - ay < 0.01 { (ax.min(bx), ax.max(bx)) } else { (x, x) };
                    let s = &mut spans[y - y0];
                    *s = (s.0.min(l), s.1.max(r));
                }
            }
        }
        spans
    }

    #[test]
    fn the_lines_round_the_outside_reach_as_far_as_all_lines() {
        let mut draw = crate::math::Draw::new(7.0);
        for n in 0..3000 {
            let many = 2 + n % 15;
            // every other time on whole and half points, where rows meet places and places lie on one line
            let step = if n % 2 == 0 { 0.0 } else { 2.0 };
            let at = |v: f64| if step == 0.0 { v } else { (v * step).round() / step };
            let places = (0..many).map(|_| [at(draw.within(-20.0, 60.0)), at(draw.within(-20.0, 60.0))]).collect();
            let cast = Cast { area: [0, 3, 39, 36], places, wide: false, bit: 1 };
            assert_eq!(spans(&cast), all_pairs(&cast), "{n}: {:?}", cast.places);
        }
    }
}
