//! Looking a colour up: a table of 32x32x32 cells, each filled when first asked: the nearest colour, and a second to
//! mix it with point by point.
use super::lab::{chroma, far, hue, lab_of, lab_of_linear, linear, Lab};
use crate::math::{clamp, mix, round};
use std::collections::BTreeMap;

const NET: [u32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
/// A cell that was filled, and one that holds colours of the palette itself.
const FILLED: u32 = 1 << 30;
const PINNED: u32 = 1 << 31;

/// One of the two choices of colours, all or those for skin, and what was looked up in it.
#[derive(Clone, Debug)]
struct Table {
    from: Vec<usize>,
    /// The colours of the palette that lie in a cell: each can be reached.
    pins: BTreeMap<usize, Vec<usize>>,
    cells: Vec<u32>,
}

/// Finds for every colour one of a palette's (`mapper` of the mock-up).
#[derive(Clone, Debug)]
pub struct Mapper {
    rgb: Vec<[u8; 3]>,
    labs: Vec<Lab>,
    mixing: f64,
    rich: f64,
    dead: f64,
    /// A palette of one hue: the range of its lightness and its middle colour.
    mono: Option<(f64, f64, Lab)>,
    tables: [Table; 2],
    blends: BTreeMap<(usize, usize), [Lab; 15]>,
}

fn cell(c: [usize; 3]) -> usize {
    c[0] << 10 | c[1] << 5 | c[2]
}

impl Mapper {
    /// `skin`: which of the colours are kept for skin; fewer than two mean none. `mixing`: 0 to 1.
    pub(super) fn new(colours: &[[u8; 3]], skin: &[usize], mixing: f64) -> Mapper {
        let labs: Vec<Lab> = colours.iter().map(|&c| lab_of(c)).collect();
        let n = labs.len();
        let middle = labs[n >> 1];
        let one_hue = n <= 8 && labs.iter().all(|&l| (hue(l) - hue(middle)).abs() < 75.0 && chroma(l) > 0.03);
        let lo = labs.iter().fold(f64::INFINITY, |m, l| m.min(l[0]));
        let hi = labs.iter().fold(f64::NEG_INFINITY, |m, l| m.max(l[0]));
        let table = |from: Vec<usize>| {
            let mut pins: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for &k in &from {
                pins.entry(cell(colours[k].map(|v| usize::from(v >> 3)))).or_default().push(k);
            }
            Table { from, pins, cells: vec![0; 32768] }
        };
        let all: Vec<usize> = (0..n).collect();
        let skins = if skin.len() > 1 { skin.to_vec() } else { all.clone() };
        Mapper {
            rgb: colours.to_vec(),
            labs,
            mixing,
            rich: (40.0 / n as f64).sqrt().max(1.0),
            dead: 0.34 * (1.0 - mixing) + 0.06,
            mono: one_hue.then_some((lo, hi, middle)),
            tables: [table(all), table(skins)],
            blends: BTreeMap::new(),
        }
    }

    /// Pairs that may be mixed are close ones only, of one family of hue, closer still in the dark: else they make
    /// speckles.
    fn near(&self, a: usize, b: usize) -> bool {
        let (p, q) = (self.labs[a], self.labs[b]);
        let apart = (p[0] - q[0]).abs();
        if self.mono.is_some() {
            return apart < 0.25;
        }
        let l = ((p[0] + q[0]) / 1.3).min(1.0);
        apart <= (0.035 + 0.07 * self.mixing) * (0.35 + 0.65 * l) * self.rich && (p[1] - q[1]).hypot(p[2] - q[2]) <= (0.012 + 0.016 * self.mixing) * (0.5 + 0.5 * l) * self.rich
    }

    /// A palette of one hue (grey, green): the lightness of the picture is spread over its range, darks opened up.
    fn spread(&self, want: Lab) -> Lab {
        match self.mono {
            Some((lo, hi, middle)) => [lo + (hi - lo) * clamp((want[0] - 0.13) / 0.75, 0.0, 1.0).powf(0.85), middle[1], middle[2]],
            None => want,
        }
    }

    /// The nearest colour, a second one and how many of 16 points get the second.
    fn find(&mut self, want: Lab, table: usize) -> u32 {
        let from = &self.tables[table].from;
        let (mut a, mut da) = (from[0], 1e9);
        for &k in from {
            let d = far(want, self.labs[k]);
            if d < da {
                (a, da) = (k, d);
            }
        }
        let (mut b, mut share) = (a, 0.0);
        let mixing = self.mixing;
        // mixing only where one colour alone is clearly off
        if mixing > 0.0 && da > (0.012 + 0.03 * (1.0 - mixing)).powi(2) {
            let mut best = da * (1.0 - 0.25 * (1.0 - mixing));
            for &k in from {
                if k == a || !self.near(a, k) {
                    continue;
                }
                let d = far(self.labs[a], self.labs[k]);
                let rgb = &self.rgb;
                let blend = self.blends.entry((a, k)).or_insert_with(|| {
                    let (p, q) = (rgb[a].map(linear), rgb[k].map(linear));
                    std::array::from_fn(|t| lab_of_linear(std::array::from_fn(|i| mix(p[i], q[i], (t + 1) as f64 / 16.0))))
                });
                for t in 1..=8_usize {
                    let q = far(want, blend[t - 1]) + d * t as f64 * (16 - t) as f64 / 256.0 * 0.12;
                    if q < best {
                        (best, b, share) = (q, k, t as f64);
                    }
                }
            }
            // small shares are left out, the more so the less mixing is asked for; at .5 a flat wall gets a quarter
            // at most
            if share > 0.0 {
                let (u, dead) = (share / 16.0, self.dead);
                let v = (u - dead * 0.5).max(0.0) / (0.5 - dead * 0.5) * 0.5 * (0.5 + mixing * 0.5).min(1.0);
                share = round(v * 16.0 / 2.0) * 2.0;
                if share == 0.0 {
                    b = a;
                }
            }
        }
        FILLED | (share as u32) << 16 | (b as u32) << 8 | a as u32
    }

    /// Changes a colour into one of the palette's.
    pub(super) fn map(&mut self, c: &mut [f64; 3], x: usize, y: usize, skin: bool) {
        let table = usize::from(skin);
        let parts = c.map(|v| (clamp(v, 0.0, 255.0) as usize) >> 3);
        let i = cell(parts);
        let mut e = self.tables[table].cells[i];
        if e == 0 {
            let want = self.spread(lab_of(parts.map(|v| (v << 3 | 4) as u8)));
            e = self.find(want, table);
            if self.tables[table].pins.contains_key(&i) {
                e |= PINNED;
            }
            self.tables[table].cells[i] = e;
        }
        let mut found = None;
        if e & PINNED != 0 {
            // what is (nearly) a colour of the palette gets that colour
            let mut best = 8.0;
            for &k in &self.tables[table].pins[&i] {
                let o = self.rgb[k].map(f64::from);
                let d = (c[0] - o[0]).abs() + (c[1] - o[1]).abs() + (c[2] - o[2]).abs();
                if d < best {
                    (best, found) = (d, Some(k));
                }
            }
        }
        let k = found.unwrap_or_else(|| {
            let second = NET[(y & 3) * 4 + (x & 3)] < (e >> 16 & 31);
            (if second { e >> 8 & 255 } else { e & 255 }) as usize
        });
        *c = self.rgb[k].map(f64::from);
    }
}
