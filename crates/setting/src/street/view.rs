//! Where the camera of the street looks from: flat, north, 45 degrees down, so many points to a tile, moved by whole
//! points of the picture so that nothing shimmers when it scrolls.

use solid::layer::byte;
use solid::math::mix;
use solid::{Camera, View};

/// Points of the picture to a tile of the map, across.
pub const TILE_POINTS: f64 = 64.0;
/// Points drawn beyond every edge of the screen, so that the camera can follow without drawing anew.
pub const PAD: i64 = 128;
/// The camera has left the kept picture far enough for the next one to be begun.
pub const AHEAD: i64 = 48;

/// The place looked at, in whole points of the picture: across, and down the ground.
pub type Centre = [i64; 2];

/// The measure of a picture: points to a metre of the ground across, and down it.
#[derive(Clone, Copy, Debug)]
pub struct Measure {
    pub across: f64,
    pub down: f64,
}
impl Measure {
    pub fn of(tile_m: f64) -> Measure {
        let across = TILE_POINTS / tile_m;
        Measure { across, down: across * std::f64::consts::FRAC_1_SQRT_2 }
    }
    /// The centre that shows a place of the ground (metres) in the middle.
    pub fn centre(&self, x: f64, z: f64) -> Centre {
        [(x * self.across).round() as i64, (z * self.down).round() as i64]
    }
    /// The place of the ground a centre looks at, in metres.
    pub fn place(&self, c: Centre) -> [f64; 2] {
        [c[0] as f64 / self.across, c[1] as f64 / self.down]
    }
    /// The camera of a picture `bh` points high looking at a centre.
    pub fn camera(&self, c: Centre, bh: usize) -> Camera {
        let [x, z] = self.place(c);
        Camera { at: [x, 0.0, z], pitch: 45.0, span: bh as f64 / self.across, ..Camera::default() }
    }
    /// The ground a picture of `bw` by `bh` points shows round a centre, `[x0, z0, x1, z1]` in metres.
    pub fn shown(&self, c: Centre, bw: usize, bh: usize) -> [f64; 4] {
        let [x, z] = self.place(c);
        let (w, d) = (bw as f64 / 2.0 / self.across, bh as f64 / 2.0 / self.down);
        [x - w, z - d, x + w, z + d]
    }
}

/// How far the camera of a picture stands from another, in points; `most` bounds it on either side.
pub fn off(now: Centre, then: Centre, most: i64) -> [i64; 2] {
    [(now[0] - then[0]).clamp(-most, most), (now[1] - then[1]).clamp(-most, most)]
}
/// How far apart two centres are, the greater of across and down.
pub fn far(a: Centre, b: Centre) -> i64 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

/// The screen's part of a view's two layers, as `View::compose` puts them together, from a point of the view on.
pub fn cut(view: &View, from: [usize; 2], w: usize, h: usize, out: &mut [u8]) {
    for y in 0..h {
        for l in [&view.still, &view.live] {
            let b = (from[1] + y) / l.point;
            if b >= l.rows {
                continue;
            }
            for x in 0..w {
                let a = (from[0] + x) / l.point;
                if a >= l.cols {
                    break;
                }
                let (i, o) = ((b * l.cols + a) * 4, (y * w + x) * 4);
                match l.out[i + 3] {
                    0 => {}
                    255 => out[o..o + 3].copy_from_slice(&l.out[i..i + 3]),
                    alpha => {
                        let alpha = f64::from(alpha) / 255.0;
                        for k in 0..3 {
                            out[o + k] = byte(mix(f64::from(out[o + k]), f64::from(l.out[i + k]), alpha));
                        }
                    }
                }
            }
        }
    }
    out.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p[3] = 255);
}
