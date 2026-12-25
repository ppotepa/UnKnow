//! The painter: from depth to colours, the drawing style of people, for everything (`spikes/world-2d5/paint.js`).
//!
//! The style at work is `layer.style`; what the mock-up reads from its `view` is in the `Sight`. A layer is only read
//! while it is painted, and `paint` writes rows of its own, so that rows are handed to threads (`Layer::threads`). In here:
//! `tones` (the colours of a material by its light), `surface` (a place on a triangle and its shape in tones), `lit`
//! (the light of a place), `lines` (corners and lines), `painter` (all of it for one point), `marks` (steps between
//! tones, brush and pen), `sky` (the sky, rain and snow).
use crate::crew;
use crate::layer::{byte, Area, Layer, BODY, SKIN};
use crate::math::{clamp, round, V3};
use std::f64::consts::TAU;
use crate::mesh::Stuff;
use crate::view::Sight;
use lines::Desk;
use lit::Fresh;
use painter::Painter;

pub(crate) mod crowd;
mod lines;
mod lit;
mod marks;
mod painter;
pub(crate) mod plain;
mod sky;
mod surface;
#[cfg(test)]
mod tests;
mod tones;

pub use lit::{Known, KnownLights};
pub(crate) use painter::LINE;
pub use marks::{banded, bayer, hatched, marked, strokes, Drawn};
pub use sky::{falling, sky_into, Falling, Streak};
pub use tones::{ramp, Toned, Tones};

/// Metres of a grown person: the lengths of a style are parts of a person's height.
const TALL: f64 = 1.75;

/// Works out what the painter keeps between calls (`tonesOf`, for every material it may meet). The view calls it once
/// for a layer before `paint`, and once before the `shade` and `body_paint` of a moment.
pub fn prepare(layer: &mut Layer, sight: &Sight) {
    let shade = layer.style.shade;
    tones::keep(layer.threads, &mut layer.tones.still, &sight.world.mats, shade);
    if let Some(movers) = &sight.movers {
        tones::keep(layer.threads, &mut layer.tones.movers, &movers.mats, shade);
    }
}

/// What a band of rows knew of its points: how many came before the first that covers anything, and the last colour.
#[derive(Clone, Default)]
struct End {
    before: usize,
    last: Option<V3>,
}

/// The points of `area` of the picture before it is made small (`Layer.paint`). `rows` holds the whole rows
/// `area[1]..=area[3]`, `gw * 4` numbers each: colour 0 to 255 and how much the point covers.
///
/// One thing goes from point to point: a point that covers nothing keeps the colour of the one before it. The threads
/// paint bands of rows, each from black on, and the points before the first colour of a band are put right afterwards.
pub fn paint(layer: &Layer, sight: &Sight, [x0, y0, x1, y1]: Area, rows: &mut [f32]) {
    let (gw, wide, high) = (layer.gw, x1 + 1 - x0, y1 + 1 - y0);
    let threads = crew::worth(layer.threads, wide * high, 1000);
    let some = crew::rows_of(threads, high);
    let (painter, rows) = (Painter::new(layer, sight, false), &mut rows.as_chunks_mut::<4>().0[..high * gw]);
    let mut ends = vec![End::default(); high.div_ceil(some)];
    let jobs = rows.chunks_mut(some * gw).zip(&mut ends).enumerate().collect();
    crew::each(threads, jobs, Desk::default, |desk, (n, (rows, end)): (usize, (&mut [[f32; 4]], &mut End))| {
        let mut c = [0.0; 3];
        for (row, points) in rows.chunks_mut(gw).enumerate() {
            for (x, to) in points.iter_mut().enumerate().take(x1 + 1).skip(x0) {
                let a = painter.point(desk, x, y0 + n * some + row, &mut c);
                *to = [c[0] as f32, c[1] as f32, c[2] as f32, a as f32];
                if a != 0.0 {
                    end.last = Some(c);
                } else if end.last.is_none() {
                    end.before += 1;
                }
            }
        }
    });
    let mut c = [0.0; 3];
    for (n, end) in ends.iter().enumerate() {
        for i in 0..end.before {
            let to = &mut rows[(n * some + i / wide) * gw + x0 + i % wide];
            (to[0], to[1], to[2]) = (c[0] as f32, c[1] as f32, c[2] as f32);
        }
        c = end.last.unwrap_or(c);
    }
}

/// The shadows of those who move, over what stands still (`Layer.shade`): from `colours()` into `out`, where `mask` has
/// any bit but `BODY`.
pub fn shade(layer: &mut Layer, sight: &Sight, area: Area) {
    moved(layer, sight, &[area], &[]);
}
/// Those who move, their edge, and what they hide or uncover of the things that can be used (`Layer.bodyPaint`): into
/// `out`, where `mask` has the bit `BODY`.
pub fn body_paint(layer: &mut Layer, sight: &Sight, area: Area) {
    moved(layer, sight, &[], &[area]);
}
/// `shade` for some boxes, then `body_paint` for others. Neither reads what it writes, and no two points hang together.
pub(crate) fn moved(layer: &mut Layer, sight: &Sight, shaded: &[Area], bodies: &[Area]) {
    let all = || shaded.iter().chain(bodies);
    let (Some(from), Some(to)) = (all().map(|a| a[1]).min(), all().map(|a| a[3]).max()) else { return };
    let points = all().map(|a| (a[2] + 1 - a[0]) * (a[3] + 1 - a[1])).sum();
    let threads = crew::worth(layer.threads, points, 1500);
    let (some, w) = (crew::rows_of(threads, to + 1 - from), layer.cols);
    let mut out = std::mem::take(&mut layer.out);
    let mut known = std::mem::take(&mut layer.known);
    known.ready(w * layer.rows, sight.lamps.len());
    let on: &Layer = layer;
    // where those who move are painted too, a shadow under them would be painted over
    let hidden = if on.live && !bodies.is_empty() { BODY } else { 0 };
    // only how much light is left counts in a shadow, so it needs no soft edges
    let (quick, painter) = (Painter::new(on, sight, true), Painter::new(on, sight, false));
    let rows = from * w..(to + 1) * w;
    let mut fresh = std::mem::take(&mut known.spare);
    fresh.resize_with((to + 1 - from).div_ceil(some), Fresh::default);
    let kept = &known;
    let jobs = out.as_chunks_mut::<4>().0[rows].chunks_mut(some * w).zip(&mut fresh).enumerate().collect();
    crew::each(threads, jobs, Desk::default, |desk, (n, (out, fresh)): (usize, (&mut [[u8; 4]], &mut Fresh))| {
        let y0 = from + n * some;
        let end = y0 + out.len() / w;
        let rows = |a: &Area| a[1].max(y0)..(a[3] + 1).min(end);
        for area in shaded {
            for y in rows(area) {
                quick.near_row(y, &mut desk.feet);
                for x in area[0]..=area[2] {
                    let i = (y - y0) * w + x;
                    if on.mask[y * w + x] & hidden == 0 {
                        shade_point(&quick, x, y, desk, kept, fresh, &mut out[i]);
                    }
                }
            }
        }
        for area in bodies {
            for y in rows(area) {
                for x in area[0]..=area[2] {
                    body_point(&painter, desk, x, y, &mut out[(y - y0) * w + x]);
                }
            }
        }
    });
    for found in &mut fresh {
        known.adopt(found);
    }
    known.spare = fresh;
    (layer.out, layer.known) = (out, known);
}
fn shade_point<'a>(painter: &Painter<'a>, x: usize, y: usize, desk: &mut Desk<'a>, kept: &KnownLights, fresh: &mut Fresh, out: &mut [u8; 4]) {
    let layer = painter.layer;
    let i = y * layer.cols + x;
    let bits = layer.mask[i] & !BODY;
    if bits == 0 {
        return;
    }
    let p = &layer.colours()[i * 4..i * 4 + 4];
    let mut c = [p[0], p[1], p[2]].map(f64::from);
    if p[3] != 0.0 && painter.less(x, y, bits, desk, kept, fresh, &mut c) {
        layer.show(&mut c, x, y, p[3] == SKIN);
        out[..3].copy_from_slice(&c.map(byte));
    }
}
fn body_point<'a>(painter: &Painter<'a>, desk: &mut Desk<'a>, x: usize, y: usize, out: &mut [u8; 4]) {
    let layer = painter.layer;
    if layer.mask[y * layer.cols + x] & BODY == 0 {
        return;
    }
    let mut c = [0.0; 3];
    let a = painter.point(desk, x, y, &mut c);
    if a == 0.0 {
        out[3] = 0;
        return;
    }
    let skin = a == f64::from(SKIN);
    layer.show(&mut c, x, y, skin);
    let [r, g, b] = c.map(byte);
    *out = [r, g, b, if skin { 255 } else { byte(a) }];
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
    let [layer_x, layer_y] = layer.first;
    let metre = layer.t.s / f as f64;
    let big = clamp(metre * 0.03 * wind, 0.0, 2.4) + wind * 0.55;
    let threads = crew::worth(layer.threads, leaves.len(), 3000);
    let some = (crew::rows_of(threads, h) * w).max(1);
    let (base, leafy) = (layer.base.as_chunks::<4>().0, &layer.leafy);
    // the places are in order, so that each band of rows has a run of them
    let jobs = layer.out.as_chunks_mut::<4>().0.chunks_mut(some).enumerate().map(|(n, out)| {
        let [a, b] = [n, n + 1].map(|n| leaves.partition_point(|&i| (i as usize) < n * some));
        (n * some, &leaves[a..b], out)
    });
    // the phase of a wave is a number that goes once round in 2^32, the sum of one for the column, one for the row and
    // one for the time; its first eight bits pick the sine out of a table
    static SINE: std::sync::OnceLock<[f64; 256]> = std::sync::OnceLock::new();
    let sine = SINE.get_or_init(|| std::array::from_fn(|n| (n as f64 / 256.0 * TAU).sin()));
    let turn = |a: f64| ((a / TAU).rem_euclid(1.0) * 4_294_967_296.0) as u64 as u32;
    let along = |n: usize, from: i64, by: [f64; 3]| -> Vec<[u32; 3]> { (0..n).map(|x| (x as i64 + from) as f64 / metre).map(|u| by.map(|by| turn(u * by))).collect() };
    let (cols, lines) = (along(w, layer_x, [0.8, 5.1, 4.7]), along(h, layer_y, [0.5, -4.3, 6.1]));
    let now = [-1.7, 3.9, 3.1].map(|by| turn(clock * by));
    let first: [f64; 256] = std::array::from_fn(|n| sine[n] * 0.6 * big);
    let second: [f64; 256] = std::array::from_fn(|n| sine[n] * 0.5 * big);
    let downs: [isize; 256] = std::array::from_fn(|n| round(sine[n] * big * 0.45) as isize * w as isize);
    crew::each(threads, jobs.filter(|job| !job.1.is_empty()).collect(), || (), |_, (from, leaves, out)| {
        let (mut y, mut start) = (from / w, from / w * w);
        for &i in leaves {
            let i = i as usize;
            while i >= start + w {
                (y, start) = (y + 1, start + w);
            }
            let (a, b) = (cols[i - start], lines[y]);
            let [p, q, r] = std::array::from_fn(|k| (a[k].wrapping_add(b[k]).wrapping_add(now[k]).wrapping_add(1 << 23) >> 24) as usize);
            let by = round(first[p] + second[q]) as isize + downs[r];
            let j = i.checked_add_signed(by).filter(|&j| leafy.get(j) == Some(&1)).unwrap_or(i);
            out[i - from] = base[j];
        }
    });
    layer.leaves = Some(leaves);
}
