//! The finish of a picture (`finish.js`): what is done to a layer after its solids are lit, and the way of a whole
//! layer through finish and palette (`Layer.show` and `Layer.develop` of `draw.js`).
//!
//! Light that spills over, light sharpened in a picture made fine, strength of colours, a curve with deep but readable
//! darks, warm lights and cold darks, a border that falls into shade, grain. With all numbers plain nothing changes.
//! The finish reads no depth and no mask, only the colours of the layer and their opacity.
use crate::crew;
use crate::layer::{byte, SKIN};
use crate::math::{clamp, round, step};
use crate::palette::{Palette, Point};
use crate::style::{Drawing, Style};

mod spill;

/// Light spilt by another layer (`opts.glow`): three numbers a point, its own width and height.
#[derive(Clone, Debug, PartialEq)]
pub struct Glow {
    /// `glow.map`: red, green, blue for each point.
    pub map: Vec<f32>,
    /// `glow.W`.
    pub w: usize,
    /// `glow.H`.
    pub h: usize,
}

/// Where a layer lies in the whole picture and what falls on it: the options of the mock-up's `finishOf`.
#[derive(Clone, Debug)]
pub struct Frame {
    /// `glow`: light given by another layer; with it the layer spills none of its own.
    pub glow: Option<Glow>,
    /// `weight`: how much of the darks, the warmth and the border the layer gets, 0 to 1.
    pub weight: f64,
    /// `offX`, `offY`: the place of the layer's first point in the whole picture.
    pub off: [i32; 2],
    /// `fullW`, `fullH`: the size of the whole picture; `None`: the layer is the whole picture.
    pub full: Option<[usize; 2]>,
}
impl Default for Frame {
    fn default() -> Frame {
        Frame { glow: None, weight: 1.0, off: [0, 0], full: None }
    }
}

/// A finish made ready for one layer: what `finishOf(style, raw, W, H, opts)` gives.
#[derive(Clone, Debug)]
pub struct Finish {
    w: usize,
    h: usize,
    full: [f64; 2],
    off: [i32; 2],
    deep: f64,
    warm: f64,
    vignette: f64,
    noise: f64,
    saturation: f64,
    crisp: f64,
    cell: i32,
    made: Option<Vec<f32>>,
    glow: Option<Glow>,
    plain: bool,
    across: Vec<f32>,
    down: Vec<f32>,
}

/// Light screened on: what is bright already takes less, so it does not burn out.
fn screen(v: f64, l: f64) -> f64 {
    if v < 255.0 {
        v + (255.0 - v) * (1.0 - 0.55 * v / 255.0) * l / (255.0 + l * 0.8)
    } else {
        v
    }
}
/// Two numbers 0 to 1 that belong to a place, their sum less one: whole-number mixing, so that no lines or rows show.
fn grain(x: i32, y: i32, s: i32) -> f64 {
    let sum = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263)).wrapping_add(s.wrapping_mul(1_442_695_041));
    let mut h = sum as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    h = h.wrapping_mul(1_911_520_717);
    h ^= h >> 15;
    f64::from((h & 65535) + (h >> 16)) / 65536.0 - 1.0
}
/// How light a colour is, in the mock-up's three shares.
fn light(c: &[f64; 3]) -> f64 {
    0.35 * c[0] + 0.5 * c[1] + 0.15 * c[2]
}
fn light1(c: &[f64; 3]) -> f64 {
    clamp(light(c) / 255.0, 0.0, 1.0)
}

impl Finish {
    /// Makes a finish ready. `raw` is the layer's `col`: colour and opacity (0 to 255) of `w` by `h` points as the
    /// light gives them, four numbers a point.
    pub fn new(style: &Style, raw: &[f32], w: usize, h: usize, frame: Frame) -> Finish {
        let Frame { glow, weight, off, full } = frame;
        let [full_w, full_h] = full.unwrap_or([w, h]).map(|n| n as f64);
        let (deep, warm, vignette) = (style.deep * weight, style.warmth * weight, style.vignette * weight);
        let made = if glow.is_none() && style.bloom > 0.0 { spill::spill(raw, w, h, full_h, style.bloom) } else { None };
        // a picture made fine and then small is soft: what differs from its neighbours is drawn a little harder
        let crisp = if style.draw == Drawing::Fine { 0.5 } else { 0.0 };
        let plain = made.is_none() && glow.is_none() && deep == 0.0 && warm == 0.0 && vignette == 0.0 && style.noise == 0.0 && crisp == 0.0 && style.saturation == 1.0;
        // the bends of the border: across it depends on the row alone, down it on the column alone
        let bent = vignette != 0.0;
        let across = (0..if bent { h } else { 0 }).map(|y| {
            let v = (y as f64 + f64::from(off[1])) / full_h * 2.0 - 1.0;
            (0.09 * (2.7 * v + 1.3).sin() + 0.05 * (6.1 * v).sin()) as f32
        });
        let down = (0..if bent { w } else { 0 }).map(|x| {
            let u = (x as f64 + f64::from(off[0])) / full_w * 2.0 - 1.0;
            (0.08 * (3.1 * u + 0.4).sin() + 0.04 * (7.3 * u + 2.0).sin() - 0.03) as f32
        });
        Finish {
            across: across.collect(),
            down: down.collect(),
            w,
            h,
            full: [full_w, full_h],
            off,
            deep,
            warm,
            vignette,
            noise: style.noise,
            saturation: style.saturation,
            crisp,
            cell: round(full_h / 400.0).max(1.0) as i32,
            made,
            glow,
            plain,
        }
    }

    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        let spilt = self.made.as_ref().map_or(0, Vec::len) + self.glow.as_ref().map_or(0, |g| g.map.len());
        (spilt + self.across.len() + self.down.len()) * 4
    }
    /// The light this layer spills, as the live layer above it takes it (`View.colours`): weaker the more the live
    /// layer stands out (0 to 1), none when it stands out nearly wholly or nothing is spilt.
    pub fn for_live(&self, stand_out: f64) -> Option<Glow> {
        let map = self.made.as_ref().filter(|_| stand_out < 0.95)?;
        Some(Glow { map: map.iter().map(|&v| (f64::from(v) * 0.45 * (1.0 - stand_out)) as f32).collect(), w: self.w, h: self.h })
    }

    /// Changes the colour `c` of the point (`x`, `y`) of the layer in place. `raw` is the same buffer (`col`) the
    /// finish was made from; only a picture made fine reads it here.
    pub fn at(&self, raw: &[f32], c: &mut [f64; 3], x: usize, y: usize) {
        if self.plain {
            return;
        }
        let (gx, gy) = (x as i32 + self.off[0], y as i32 + self.off[1]);
        if self.crisp != 0.0 {
            self.sharpen(raw, c, x, y);
        }
        if let Some(made) = &self.made {
            let i = (y * self.w + x) * 3;
            for k in 0..3 {
                c[k] = screen(c[k], f64::from(made[i + k]) * 1.25);
            }
        } else if let Some(glow) = &self.glow {
            self.take(glow, c, f64::from(gx), f64::from(gy));
        }
        if self.saturation != 1.0 {
            let l = light(c);
            for v in c.iter_mut() {
                *v = l + (*v - l) * self.saturation;
            }
        }
        if self.deep != 0.0 {
            let l = light(c) / 255.0;
            if l > 0.0 && l < 1.0 {
                // darker below the middle, brighter above it; near black the slope stays near a half and a faint
                // floor keeps shapes apart
                let to = l + self.deep * 0.38 * 4.0 * (l - 0.38) * l * (1.0 - l);
                let (k, d) = (to / l, (1.0 - l) * (1.0 - l));
                let lift = self.deep * 9.0 * d * d * d;
                for v in c.iter_mut() {
                    *v = *v * k + lift;
                }
            }
        }
        if self.warm != 0.0 {
            let (warm, t) = (self.warm, step(0.1, 0.62, light1(c)));
            let cold = 1.0 - t;
            c[0] *= 1.0 + warm * (0.09 * t - 0.17 * cold);
            c[1] *= 1.0 + warm * (0.005 * t + 0.01 * cold);
            c[2] *= 1.0 + warm * (-0.15 * t + 0.13 * cold);
            let floor = warm * cold * cold;
            c[1] += 2.5 * floor;
            c[2] += 5.0 * floor;
        }
        if self.vignette != 0.0 {
            // a border between round and square, bent a little, so that no oval is seen
            let u = f64::from(gx) / self.full[0] * 2.0 - 1.0 + f64::from(self.across[y]);
            let v = f64::from(gy) / self.full[1] * 2.0 - 1.0 + f64::from(self.down[x]);
            let (u2, v2) = (u * u, v * v);
            let d = 0.55 * (u2 + v2) + 0.65 * (u2 * u2 + v2 * v2).sqrt();
            if d > 0.18 {
                let l = light1(c);
                let k = 1.0 - self.vignette * 0.68 * step(0.42, 1.38, d.sqrt()) * (1.0 - 0.55 * l * l);
                for v in c.iter_mut() {
                    *v *= k;
                }
            }
        }
        if self.noise != 0.0 {
            let l = light1(c);
            let n = if self.cell > 1 { grain(gx / self.cell, gy / self.cell, 1) * 0.75 + grain(gx, gy, 3) * 0.3 } else { grain(gx, gy, 1) };
            let a = self.noise * 22.0 * n * (0.25 + 3.0 * l * (1.0 - l));
            for v in c.iter_mut() {
                *v += a;
            }
        }
        for v in c.iter_mut() {
            *v = clamp(*v, 0.0, 255.0);
        }
    }

    /// Only the light is sharpened, not the hue, and never by much: no bright seams.
    fn sharpen(&self, raw: &[f32], c: &mut [f64; 3], x: usize, y: usize) {
        if x == 0 || y == 0 || x + 1 >= self.w || y + 1 >= self.h {
            return;
        }
        let i = (y * self.w + x) * 4;
        let (n, s) = (i - self.w * 4, i + self.w * 4);
        if raw[n + 3] == 0.0 || raw[s + 3] == 0.0 || raw[i - 1] == 0.0 || raw[i + 7] == 0.0 {
            return;
        }
        let apart = |k: usize| {
            let v = |at: usize| f64::from(raw[at + k]);
            4.0 * v(i) - v(i - 4) - v(i + 4) - v(n) - v(s)
        };
        let d = 0.35 * apart(0) + 0.5 * apart(1) + 0.15 * apart(2);
        let k = clamp(d * self.crisp * 0.25, -16.0, 16.0);
        for v in c.iter_mut() {
            *v += k;
        }
    }

    /// Takes given light, its map stretched over the whole picture.
    fn take(&self, glow: &Glow, c: &mut [f64; 3], gx: f64, gy: f64) {
        let (sx, sy) = (glow.w as f64 / self.full[0], glow.h as f64 / self.full[1]);
        let u = clamp((gx + 0.5) * sx - 0.5, 0.0, (glow.w - 1) as f64);
        let v = clamp((gy + 0.5) * sy - 0.5, 0.0, (glow.h - 1) as f64);
        let (x0, y0) = (u as usize, v as usize);
        let (tx, ty) = (u - x0 as f64, v - y0 as f64);
        let a = (y0 * glow.w + x0) * 3;
        let right = if x0 + 1 < glow.w { 3 } else { 0 };
        let below = if y0 + 1 < glow.h { glow.w * 3 } else { 0 };
        let (p, q, s, t) = ((1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty);
        let m = |at: usize| f64::from(glow.map[at]);
        for (k, v) in c.iter_mut().enumerate() {
            *v = screen(*v, (m(a + k) * p + m(a + right + k) * q + m(a + below + k) * s + m(a + below + right + k) * t) * 1.25);
        }
    }
}

/// The colour of one point as light gives it -> as the finish and the palette show it (`Layer.show`). `raw` is the
/// layer's `col`; `skin`: this point is skin.
pub fn show(finish: Option<&Finish>, palette: Option<&Palette>, raw: &[f32], c: &mut [f64; 3], x: usize, y: usize, skin: bool) {
    show_of(finish, palette, raw, c, x, y, if skin { Point::Skin } else { Point::Still });
}
/// The same for a point of whom it may be: of what stands still, of skin, or of one who moves.
pub fn show_of(finish: Option<&Finish>, palette: Option<&Palette>, raw: &[f32], c: &mut [f64; 3], x: usize, y: usize, point: Point) {
    if let Some(f) = finish {
        f.at(raw, c, x, y);
    }
    if let Some(p) = palette {
        p.put(c, x, y, point);
    }
}

/// A whole layer, `w` points wide, from `raw` (its `col`) to `out` (its `base`, RGBA), as `Layer.develop`. A point
/// without opacity only gets opacity 0; a point of skin comes out opaque.
pub fn develop(finish: Option<&Finish>, palette: Option<&mut Palette>, raw: &[f32], w: usize, out: &mut [u8]) {
    develop_on(1, finish, palette.as_deref(), raw, w, out);
}
/// The same on at most `threads` threads.
pub(crate) fn develop_on(threads: usize, finish: Option<&Finish>, palette: Option<&Palette>, raw: &[f32], w: usize, out: &mut [u8]) {
    let (points, w) = (raw.as_chunks::<4>().0, w.max(1));
    let rows = crew::rows_of(crew::worth(threads, points.len(), 4000), points.len().div_ceil(w));
    let out = out.as_chunks_mut::<4>().0;
    crew::each(threads, points.chunks(rows * w).zip(out.chunks_mut(rows * w)).enumerate().collect(), || (), |_, (part, (from, to))| {
        for (row, (from, to)) in from.chunks(w).zip(to.chunks_mut(w)).enumerate() {
            for (x, (from, to)) in from.iter().zip(to).enumerate() {
                let a = from[3];
                if a == 0.0 {
                    to[3] = 0;
                    continue;
                }
                let mut c = [from[0], from[1], from[2]].map(f64::from);
                show(finish, palette, raw, &mut c, x, part * rows + row, a == SKIN);
                *to = [byte(c[0]), byte(c[1]), byte(c[2]), if a == SKIN { 255 } else { byte(f64::from(a)) }];
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: usize, h: usize) -> Vec<f32> {
        (0..w * h).flat_map(|i| [(i * 7 % 256) as f32, (i * 3 % 256) as f32, (i % 256) as f32, 255.0]).collect()
    }

    #[test]
    fn a_plain_style_changes_nothing() {
        let raw = picture(20, 10);
        let f = Finish::new(&Style::plain(), &raw, 20, 10, Frame::default());
        let mut out = vec![0; raw.len()];
        develop(Some(&f), None, &raw, 20, &mut out);
        assert!(out.iter().zip(&raw).all(|(a, b)| f32::from(*a) == *b));
        assert!(f.for_live(0.0).is_none());
    }

    #[test]
    fn bytes_round_half_to_even() {
        assert_eq!([0.5, 1.5, 2.5, -3.0, 300.0, f64::NAN].map(byte), [0, 2, 2, 0, 255, 0]);
    }

    #[test]
    fn an_empty_point_stays_empty() {
        let mut raw = picture(4, 4);
        raw[3] = 0.0;
        raw[7] = SKIN;
        let mut out = vec![9; raw.len()];
        develop(None, None, &raw, 4, &mut out);
        assert_eq!(out[..4], [9, 9, 9, 0]);
        assert_eq!(out[7], 255);
    }
}
