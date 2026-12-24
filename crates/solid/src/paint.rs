//! The painter: from depth to colours, the drawing style of people, for everything (`spikes/world-2d5/paint.js`).
//!
//! The style at work is `layer.style`; what the mock-up reads from its `view` is in the `Sight`. A layer is only read
//! while it is painted, and `paint` writes rows of its own, so that rows can be handed to threads later. In here:
//! `tones` (the colours of a material by its light), `surface` (a place on a triangle and its shape in tones), `lit`
//! (the light of a place), `lines` (corners and lines), `painter` (all of it for one point), `marks` (steps between
//! tones, brush and pen), `sky` (the sky, rain and snow).
use crate::layer::{byte, Area, Layer, BODY, SKIN};
use crate::math::{clamp, round, V3};
use crate::mesh::Stuff;
use crate::view::Sight;
use lines::Desk;
use painter::Painter;

mod lines;
mod lit;
mod marks;
mod painter;
mod sky;
mod surface;
#[cfg(test)]
mod tests;
mod tones;

pub use marks::{banded, bayer, hatched, marked, strokes, Drawn};
pub use sky::{falling, sky_into, Falling, Streak};
pub use tones::{ramp, Toned, Tones};

/// Metres of a grown person: the lengths of a style are parts of a person's height.
const TALL: f64 = 1.75;

/// Works out what the painter keeps between calls (`tonesOf`, for every material it may meet). The view calls it once
/// for a layer before `paint`, and once before the `shade` and `body_paint` of a moment.
pub fn prepare(layer: &mut Layer, sight: &Sight) {
    let shade = layer.style.shade;
    tones::keep(&mut layer.tones.still, &sight.world.mats, shade);
    if let Some(movers) = &sight.movers {
        tones::keep(&mut layer.tones.movers, &movers.mats, shade);
    }
}

/// The points of `area` of the picture before it is made small (`Layer.paint`). `rows` holds the whole rows
/// `area[1]..=area[3]`, `gw * 4` numbers each: colour 0 to 255 and how much the point covers.
pub fn paint(layer: &Layer, sight: &Sight, [x0, y0, x1, y1]: Area, rows: &mut [f32]) {
    let (painter, mut desk, mut c) = (Painter::new(layer, sight, false), Desk::default(), [0.0; 3]);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let o = ((y - y0) * layer.gw + x) * 4;
            let a = painter.point(&mut desk, x, y, &mut c);
            rows[o..o + 4].copy_from_slice(&[c[0] as f32, c[1] as f32, c[2] as f32, a as f32]);
        }
    }
}

/// A point worked out: its place, its colour as the light gives it, and how much it covers.
struct Done {
    x: usize,
    y: usize,
    c: V3,
    a: f64,
}
/// Shows a point worked out through the finish and the palette, in `out`.
fn show(layer: &mut Layer, d: &Done) -> usize {
    let (o, mut c) = ((d.y * layer.cols + d.x) * 4, d.c);
    layer.show(&mut c, d.x, d.y, d.a == f64::from(SKIN));
    layer.out[o..o + 3].copy_from_slice(&c.map(byte));
    o + 3
}

/// The shadows of those who move, over what stands still (`Layer.shade`): from `colours()` into `out`, where `mask` has
/// any bit but `BODY`.
pub fn shade(layer: &mut Layer, sight: &Sight, [x0, y0, x1, y1]: Area) {
    let mut done = Vec::new();
    // only how much light is left counts here, so the shadows need no soft edges
    let (painter, col) = (Painter::new(layer, sight, true), layer.colours());
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = y * layer.cols + x;
            let (bits, p) = (layer.mask[i] & !BODY, &col[i * 4..i * 4 + 4]);
            if bits == 0 || p[3] == 0.0 {
                continue;
            }
            let mut c = [p[0], p[1], p[2]].map(f64::from);
            if painter.less(x, y, bits, &mut c) {
                done.push(Done { x, y, c, a: f64::from(p[3]) });
            }
        }
    }
    for d in &done {
        show(layer, d);
    }
}

/// Those who move, their edge, and what they hide or uncover of the things that can be used (`Layer.bodyPaint`): into
/// `out`, where `mask` has the bit `BODY`.
pub fn body_paint(layer: &mut Layer, sight: &Sight, [x0, y0, x1, y1]: Area) {
    let (mut done, mut desk, mut c) = (Vec::new(), Desk::default(), [0.0; 3]);
    let painter = Painter::new(layer, sight, false);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if layer.mask[y * layer.cols + x] & BODY != 0 {
                let a = painter.point(&mut desk, x, y, &mut c);
                done.push(Done { x, y, c, a });
            }
        }
    }
    for d in &done {
        if d.a == 0.0 {
            layer.out[(d.y * layer.cols + d.x) * 4 + 3] = 0;
            continue;
        }
        let o = show(layer, d);
        layer.out[o] = if d.a == f64::from(SKIN) { 255 } else { byte(d.a) };
    }
}

/// Leaves and grass that stand up move a little in the wind (`Layer.sway`): a point of a crown shows its neighbour for
/// a moment, from `base` into `out`. `wind` 0 to 1, `clock` in seconds. Keeps `leaves` and `leafy` of the layer.
pub fn sway(layer: &mut Layer, sight: &Sight, clock: f64, wind: f64) {
    let (w, h, f) = (layer.cols, layer.rows, layer.q * layer.k);
    let leaves = layer.leaves.take().unwrap_or_else(|| {
        // in the live layer the mock-up looks at the ids without those who move
        let ids = if layer.live { &layer.ids0 } else { &layer.ids };
        let leaf = |x: usize, y: usize| {
            let id = ids[(y * f + (f >> 1)) * layer.w + x * f + (f >> 1)];
            id >= 0 && sight.world.mats[usize::from(sight.world.tm[id as usize])].kind == Stuff::Leaf
        };
        let list: Vec<u32> = (2..h.saturating_sub(2)).flat_map(|y| (2..w.saturating_sub(2)).map(move |x| (x, y))).filter(|&(x, y)| leaf(x, y)).map(|(x, y)| (y * w + x) as u32).collect();
        layer.leafy = vec![0; w * h];
        for &i in &list {
            layer.leafy[i as usize] = 1;
        }
        list
    });
    let metre = layer.t.s / f as f64;
    let big = clamp(metre * 0.03 * wind, 0.0, 2.4) + wind * 0.55;
    for &i in &leaves {
        let i = i as usize;
        let (u, v) = ((i % w) as f64 / metre, (i / w) as f64 / metre);
        let g = (u * 0.8 + v * 0.5 - clock * 1.7).sin() * 0.6 + (u * 5.1 - v * 4.3 + clock * 3.9).sin() * 0.5;
        let down = round((u * 4.7 + v * 6.1 + clock * 3.1).sin() * big * 0.45) as isize * w as isize;
        let j = i.checked_add_signed(round(g * big) as isize + down).filter(|&j| layer.leafy.get(j) == Some(&1)).unwrap_or(i);
        layer.out[i * 4..i * 4 + 4].copy_from_slice(&layer.base[j * 4..j * 4 + 4]);
    }
    layer.leaves = Some(leaves);
}
