//! Tones in steps, and the marks a hand leaves: strokes of a brush, lines of a pen (`banded`, `marked`, `hatched` of the
//! character mock-up's `mesh.js`, `strokes` of `paint.js`).
use super::TALL;
use crate::math::{clamp, noise, round, step};
use crate::mesh::Stuff;
use crate::style::Style;
use crate::whole::floor;

/// The order in which the sixteen points of a square of four by four change their tone.
const BAYER: [f64; 16] = [0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0];
/// The place of a point in that order, 0 to 15.
pub fn bayer(x: usize, y: usize) -> f64 {
    BAYER[(y & 3) * 4 + (x & 3)]
}

/// A light in steps; the style's `soft` says how wide the way from one step to the next is. Skin takes the wider of
/// `soft` and `skinSoft` and no chequer, so that a face is shaded without hard edges where cloth keeps its steps.
pub fn banded(style: &Style, kind: Stuff, l: f64, x: usize, y: usize) -> f64 {
    if style.tones == 0.0 && style.dither == 0.0 {
        return l;
    }
    let n = if style.tones == 0.0 { 8.0 } else { style.tones };
    let skin = kind == Stuff::Skin;
    let v = l * n + if skin || style.dither == 0.0 { 0.0 } else { ((bayer(x, y) + 0.5) / 16.0 - 0.5) * style.dither };
    let f = floor(v) as f64;
    let (r, s) = (v - f, if skin { style.soft.max(style.skin_soft) } else { style.soft } / 2.0);
    let more = if s != 0.0 {
        step(0.5 - s, 0.5 + s, r)
    } else if r >= 0.5 {
        1.0
    } else {
        0.0
    };
    (f + more) / n
}

/// A light with the marks of a brush at a place of the picture; `px`: a point in parts of a person's height.
pub fn marked(style: &Style, l: f64, x: f64, y: f64, px: f64) -> f64 {
    if style.brush == 0.0 {
        return l;
    }
    let (a, b) = ((x * 0.8 + y * 0.6) * px, (x * 0.6 - y * 0.8) * px);
    l + style.brush * ((noise(a * 26.0 + 7.0, b * 150.0) - 0.5) * 0.3 + (noise(a * 14.0, b * 60.0 + 9.0) - 0.5) * 0.22)
}

/// Pen lines that lie on the surface: on a person they wind round the limb, on a thing they run slantwise over it.
/// `u`, `v`: the place on the surface; `dark`: 0 to 1; `mpp`: metres to a point. Gives how much of the point is ink.
pub fn strokes(style: &Style, [u, v]: [f64; 2], person: bool, kind: Stuff, dark: f64, mpp: f64) -> f64 {
    if dark <= 0.05 {
        return 0.0;
    }
    let (a, b) = if person {
        (if kind == Stuff::Hair { u * 0.25 } else { v * TALL * 0.8 + u / 360.0 * 0.4 }, v * TALL * 0.8 - u / 360.0 * 0.4)
    } else {
        ((u + v) * 0.62, (u - v) * 0.62)
    };
    let gap = (5.0 * mpp).max(0.022 * style.hatch_gap);
    let mut ink = 0.0_f64;
    for set in 0..2 {
        let much = if set == 1 { dark - 0.6 } else { dark };
        if much <= 0.04 {
            continue;
        }
        let base = 0.0055 * style.hatch_gap;
        let n = base * (gap / base).log2().ceil().exp2();
        let (along, across) = if set == 1 { (b, a) } else { (a, b) };
        let x = along / n;
        let d = (x - round(x)).abs() * n / mpp;
        let width = n / mpp * clamp(much * 0.5, 0.0, 0.38) * (0.6 + 0.8 * noise(x * 3.1 + f64::from(set) * 40.0, across * 9.0));
        ink = ink.max(clamp(width - d + 0.5, 0.0, 1.0) * (width * 2.0).min(1.0));
    }
    ink
}

/// The buffers of a figure that `hatched` reads, `w` points across.
#[derive(Clone, Copy, Debug)]
pub struct Drawn<'a> {
    pub w: usize,
    /// The part each point shows (`pb`).
    pub part: &'a [u8],
    /// How near each point is, -9 for nothing (`zb`).
    pub z: &'a [f32],
    /// The place on the surface, degrees round and parts along (`ub`).
    pub uv: &'a [[f32; 2]],
}

/// Pen lines on a figure drawn by itself, at the point `i`: they wind round each limb and fold with it. Twice as many
/// lines always contain the ones before, so more can grow in between as a limb comes nearer or turns, and none jumps.
/// `dark` says how wide the lines are and when the second set crosses the first; `px` is a point in parts of the
/// figure's height. Gives how much of the point is ink. (The painter of the world uses `strokes`.)
pub fn hatched(style: &Style, on: &Drawn, i: usize, dark: f64, px: f64, kind: Stuff) -> f64 {
    let (hair, skin) = (kind == Stuff::Hair, kind == Stuff::Skin);
    let dark = if skin {
        (dark - 0.22) * 0.8
    } else if hair {
        (dark - 0.3) * 0.7
    } else {
        dark
    };
    if dark <= 0.04 {
        return 0.0;
    }
    let w = on.w;
    let same = |j: usize| on.part.get(j) == Some(&on.part[i]);
    // the neighbour across and the one below: before or after this point, whichever shows the same part
    let near = if i % w < w - 1 && same(i + 1) && on.z[i + 1] > -8.0 {
        i + 1
    } else if i > 0 && same(i - 1) {
        i - 1
    } else {
        return 0.0;
    };
    let down = if same(i + w) && on.z[i + w] > -8.0 {
        i + w
    } else if i >= w && same(i - w) {
        i - w
    } else {
        return 0.0;
    };
    let place = |j: usize| on.uv[j].map(f64::from);
    let turn = |x: f64| x - round(x);
    let gap = ((if skin || hair { 0.0085 } else { 0.0125 }) * style.hatch_gap / px).max(5.0);
    let [u, v] = place(i);
    let a = u / 360.0;
    let mut ink = 0.0_f64;
    for set in 0..if hair { 1 } else { 2 } {
        let much = if set == 1 { dark - 0.62 } else { dark };
        if much <= 0.04 {
            continue;
        }
        let s = if set == 1 { -1.0 } else { 1.0 };
        let at = if hair { u * 0.25 } else { v * 0.8 + s * a };
        let off = |j: usize| {
            let [u, v] = place(j);
            if hair {
                u * 0.25 - at
            } else {
                turn(v * 0.8 + s * u / 360.0 - at)
            }
        };
        let (ga, gd) = (off(near), off(down));
        let g = (ga * ga + gd * gd).sqrt();
        if !(1e-7..=0.2).contains(&g) {
            continue;
        }
        let fine = (1.0 / (gap * g)).log2();
        let k = fine.floor();
        let (grow, n) = (fine - k, k.exp2());
        let f = at * n;
        let (d1, d2) = (turn(f).abs() / (g * n), turn(f - 0.5).abs() / (g * n));
        if d1.min(d2) > gap * 0.61 + 0.5 {
            continue;
        }
        let free = noise(at * n * 0.37 + f64::from(set) * 40.0, v * 21.0 + a * 13.0);
        let width = gap * clamp(much * 0.62, 0.0, 0.42) * (0.55 + 0.9 * free);
        let between = if grow > 0.12 { width * step(0.1, 0.95, grow) } else { 0.0 };
        let line = |width: f64, d: f64| clamp(width - d + 0.5, 0.0, 1.0) * (width * 2.0).min(1.0);
        ink = ink.max(line(width, d1)).max(line(between, d2));
    }
    ink
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::looks::WORLD_LOOKS;
    use crate::styles::world_look;

    #[test]
    fn skin_passes_from_tone_to_tone_without_a_step() {
        let pixels = world_look(&WORLD_LOOKS[0], 1.0);
        assert_eq!(pixels.skin_soft, 0.75);
        let jump = |kind| {
            let at = |i: i32| banded(&pixels, kind, 0.2 + f64::from(i) * 0.002, 0, 0);
            (0..300).map(|i| (at(i + 1) - at(i)).abs()).fold(0.0, f64::max)
        };
        assert!(jump(Stuff::Skin) < 0.02, "{}", jump(Stuff::Skin));
        assert!(jump(Stuff::Cloth) > 0.01 && jump(Stuff::Cloth) > 2.0 * jump(Stuff::Skin), "{}", jump(Stuff::Cloth));
    }
}
