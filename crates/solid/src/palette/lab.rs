//! OKLab: how colours are compared. A `Lab` is lightness and the two axes of colour.
use std::f64::consts::PI;
use std::sync::OnceLock;

/// Lightness, green to red, blue to yellow.
pub(super) type Lab = [f64; 3];

/// Linear light 0 to 1 of a part 0 to 255, kept in 32 bits as the mock-up keeps it.
pub(super) fn linear(part: u8) -> f64 {
    static TABLE: OnceLock<[f32; 256]> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        std::array::from_fn(|i| {
            let x = i as f64 / 255.0;
            (if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }) as f32
        })
    });
    f64::from(table[usize::from(part)])
}
/// Linear light 0 to 1 to a part 0 to 255.
fn srgb(x: f64) -> f64 {
    if x <= 0.0031308 {
        3294.6 * x
    } else {
        269.025 * x.powf(1.0 / 2.4) - 14.025
    }
}
/// `Math.cbrt` of a number from 0 up, the same to the last bit. A palette made from a scene keeps adding colours while
/// any gap is left at all, and the last of those gaps are only the rounding of this root.
///
/// After `s_cbrt.c` of fdlibm: Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved. Permission to use,
/// copy, modify, and distribute this software is freely granted, provided that this notice is preserved.
fn cube_root(x: f64) -> f64 {
    // linear light is 0 or far above the smallest numbers, which would need a step more
    if x < f64::MIN_POSITIVE {
        return 0.0;
    }
    let high = (x.to_bits() >> 32) / 3 + 715_094_163;
    let t = f64::from_bits(high << 32);
    let r = (t * t) * (t / x);
    let t = t * ((1.875_951_824_271_77 + r * (-1.884_979_795_433_771_7 + r * 1.621_429_720_105_354_5)) + ((r * r) * r) * (-0.758_397_934_778_766 + r * 0.145_996_192_886_612_45));
    // to 23 bits, so that the square below is exact, then one step of Newton's
    let t = f64::from_bits((t.to_bits() + 0x8000_0000) & 0xffff_ffff_c000_0000);
    let r = x / (t * t);
    let r = (r - t) / ((t + t) + r);
    t + t * r
}
pub(super) fn lab_of_linear([r, g, b]: [f64; 3]) -> Lab {
    let l = cube_root(0.4122 * r + 0.5363 * g + 0.0515 * b);
    let m = cube_root(0.2119 * r + 0.6807 * g + 0.1074 * b);
    let s = cube_root(0.0883 * r + 0.2817 * g + 0.63 * b);
    [0.2105 * l + 0.7936 * m - 0.0041 * s, 1.978 * l - 2.4286 * m + 0.4506 * s, 0.0259 * l + 0.7828 * m - 0.8087 * s]
}
pub(super) fn lab_of(c: [u8; 3]) -> Lab {
    lab_of_linear(c.map(linear))
}
pub(super) fn rgb_of([l0, a, b]: Lab) -> [u8; 3] {
    let l = (l0 + 0.3963 * a + 0.2158 * b).powi(3);
    let m = (l0 - 0.1056 * a - 0.0639 * b).powi(3);
    let s = (l0 - 0.0895 * a - 1.2915 * b).powi(3);
    let parts = [4.0767 * l - 3.3077 * m + 0.231 * s, -1.2684 * l + 2.6098 * m - 0.3413 * s, -0.0042 * l - 0.7034 * m + 1.7076 * s];
    parts.map(|x| crate::math::round(srgb(x.max(0.0)).clamp(0.0, 255.0)) as u8)
}

/// A colour with the strength of its hue worked out, for one that is compared often.
#[derive(Clone, Copy, Debug)]
pub(super) struct Known {
    pub lab: Lab,
    strong: f64,
}
impl Known {
    pub fn of(lab: Lab) -> Known {
        Known { lab, strong: (lab[1] * lab[1] + lab[2] * lab[2]).sqrt() }
    }
    /// How far another colour is when it is nearer than `most`, else `None`. Lightness alone rules most of them out.
    pub fn within(&self, o: &Known, most: f64) -> Option<f64> {
        let (a, b) = (self.lab, o.lab);
        let dl = a[0] - b[0];
        if dl * dl >= most {
            return None;
        }
        let (da, db, dc) = (a[1] - b[1], a[2] - b[2], self.strong - o.strong);
        let h = da * da + db * db - dc * dc;
        let d = dl * dl + (if dc > 0.0 { 4.0 } else { 2.0 }) * dc * dc + 4.5 * (if h > 0.0 { h } else { 0.0 });
        (d < most).then_some(d)
    }
}
/// How far two colours are: lightness once, strength of colour and hue more.
pub(super) fn far(a: Lab, b: Lab) -> f64 {
    Known::of(a).within(&Known::of(b), f64::INFINITY).unwrap_or(f64::INFINITY)
}
/// The hue in degrees, 0 to 360.
pub(super) fn hue(l: Lab) -> f64 {
    (l[2].atan2(l[1]) * 180.0 / PI + 360.0) % 360.0
}
/// The strength of the colour.
pub(super) fn chroma(l: Lab) -> f64 {
    l[1].hypot(l[2])
}
pub(super) fn suits_skin(l: Lab) -> bool {
    (20.0..=82.0).contains(&hue(l)) && (0.028..=0.14).contains(&chroma(l)) && (0.25..=0.93).contains(&l[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cube_root_is_one() {
        for i in 0..2000 {
            let x = f64::from(i) / 1999.0;
            assert!((cube_root(x) - x.cbrt()).abs() <= 3e-16, "{x}");
        }
        assert_eq!(cube_root(0.125), 0.5);
    }

    #[test]
    fn a_colour_comes_back_from_oklab() {
        for c in [[0, 0, 0], [255, 255, 255], [160, 80, 48], [20, 200, 90]] {
            assert!(rgb_of(lab_of(c)).iter().zip(c).all(|(a, b)| a.abs_diff(b) <= 1), "{c:?}");
        }
    }
}
