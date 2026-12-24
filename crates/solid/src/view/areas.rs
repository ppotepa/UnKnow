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
    let mut spans = vec![(1e9_f64, -1e9_f64); y1 - y0 + 1];
    // every line between two of the places lies inside; the outermost of them are the outline
    for (n, &a) in cast.places.iter().enumerate() {
        for &b in &cast.places[n + 1..] {
            let ([ax, ay], [bx, by]) = if a[1] > b[1] { (b, a) } else { (a, b) };
            let (from, to) = ((y0 as f64).max(ay.floor() - 4.0), (y1 as f64).min(by.ceil() + 4.0));
            if from > to {
                continue;
            }
            for y in from as usize..=to as usize {
                let (l, r) = if by - ay < 0.01 {
                    (ax.min(bx), ax.max(bx))
                } else {
                    let x = ax + (clamp(y as f64, ay, by) - ay) / (by - ay) * (bx - ax);
                    (x, x)
                };
                let s = &mut spans[y - y0];
                *s = (s.0.min(l), s.1.max(r));
            }
        }
    }
    for (k, (lo, hi)) in spans.into_iter().enumerate() {
        if hi >= lo {
            put(y0 + k, clamp(lo.floor() - 5.0, x0 as f64, x1 as f64) as usize, clamp(hi.ceil() + 5.0, x0 as f64, x1 as f64) as usize);
        }
    }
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
}
