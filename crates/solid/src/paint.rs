//! The painter: from depth to colours, for everything (`spikes/world-2d5/paint.js`).
//!
//! What stands here is the least that keeps a picture coming: the plain colour of a material without light. The
//! signatures are the ones the view calls. The style at work is `layer.style`; what the mock-up reads from its `view`
//! is in the `Sight`. A layer is only read while it is painted, and `paint` writes rows of its own, so that rows can
//! be handed to threads later.
use crate::layer::{Area, Layer, BODY, P0, SKIN};
use crate::math::{clamp, mix, V3};
use crate::mesh::{Material, Stuff};
use crate::view::Sight;
use crate::world::World;

/// What the painter keeps in a layer between calls, as the tones of each material (`tonesOf`). The view forgets it when
/// the still world or the style changes.
#[derive(Clone, Debug, Default)]
pub struct Tones {}

/// A colour of a material by its light, 0 to 1.3 (`ramp` of the character mock-up's `mesh.js`): shadows go cool, skin
/// goes red, lights go warm. `shade` is the style's `shade`.
pub fn ramp(m: &Material, l: f64, shade: f64) -> V3 {
    let d: V3 = match m.kind {
        Stuff::Skin => [74.0, 22.0, 34.0],
        Stuff::Metal => [22.0, 24.0, 40.0],
        _ => [30.0, 20.0, 46.0],
    };
    let plain = [26.0, 24.0, 28.0];
    let (c, l) = (m.c, clamp(l, 0.0, 1.3));
    if l < 0.62 {
        let t = l / 0.62;
        let e = 0.2 + 0.8 * t;
        return std::array::from_fn(|i| mix(mix(plain[i], d[i], shade) * 0.55 + c[i] * 0.16, c[i], t.powf(0.85)) * (0.92 + 0.08 * e));
    }
    let t = (l - 0.62) / 0.68;
    let (w, k) = match m.kind {
        Stuff::Metal => ([255.0; 3], 0.95),
        Stuff::Hair => ([255.0, 240.0, 208.0], 0.5),
        _ => ([255.0, 240.0, 208.0], 0.42),
    };
    std::array::from_fn(|i| mix(c[i], w[i], t * k))
}

/// Works out what the painter keeps between calls (`tonesOf`, for every material it may meet). The view calls it once
/// for a layer before `paint`, and once before the `shade` and `body_paint` of a moment.
pub fn prepare(_layer: &mut Layer, _sight: &Sight) {}

/// The colour of a point and how much it covers (`point` of the mock-up's `painter`).
fn point(layer: &Layer, sight: &Sight, x: usize, y: usize) -> (V3, f32) {
    let q = layer.q;
    let id = layer.ids[(y * q + q / 2) * layer.w + x * q + q / 2];
    let (world, t): (&World, usize) = match &sight.movers {
        Some(movers) if id >= P0 => (movers, (id - P0) as usize),
        _ if id >= 0 && (!layer.live || id as usize >= sight.world.use_from) => (&sight.world, id as usize),
        _ if layer.live => return ([0.0; 3], 0.0),
        _ => return (sight.light.mist, 255.0),
    };
    let m = &world.mats[usize::from(world.tm[t])];
    (m.c, if m.kind == Stuff::Skin { SKIN } else { 255.0 })
}

/// The points of `area` of the picture before it is made small (`Layer.paint`). `rows` holds the whole rows
/// `area[1]..=area[3]`, `gw * 4` numbers each: colour 0 to 255 and how much the point covers.
pub fn paint(layer: &Layer, sight: &Sight, [x0, y0, x1, y1]: Area, rows: &mut [f32]) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let o = ((y - y0) * layer.gw + x) * 4;
            let (c, a) = point(layer, sight, x, y);
            rows[o..o + 4].copy_from_slice(&[c[0] as f32, c[1] as f32, c[2] as f32, a]);
        }
    }
}

/// The shadows of those who move, over what stands still (`Layer.shade`): from `colours()` into `out`, where `mask` has
/// any bit but `BODY`.
pub fn shade(layer: &mut Layer, _sight: &Sight, [x0, y0, x1, y1]: Area) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = y * layer.cols + x;
            let col = &layer.colours()[i * 4..i * 4 + 4];
            if layer.mask[i] & !BODY == 0 || col[3] == 0.0 {
                continue;
            }
            let (mut c, skin) = ([col[0], col[1], col[2]].map(|v| f64::from(v) * 0.8), col[3] == SKIN);
            layer.show(&mut c, x, y, skin);
            layer.out[i * 4..i * 4 + 3].copy_from_slice(&c.map(crate::layer::byte));
        }
    }
}

/// Those who move, their edge, and what they hide or uncover of the things that can be used (`Layer.bodyPaint`): into
/// `out`, where `mask` has the bit `BODY`.
pub fn body_paint(layer: &mut Layer, sight: &Sight, [x0, y0, x1, y1]: Area) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            let i = y * layer.cols + x;
            if layer.mask[i] & BODY == 0 {
                continue;
            }
            let (mut c, a) = point(layer, sight, x, y);
            if a > 0.0 {
                layer.show(&mut c, x, y, a == SKIN);
                layer.out[i * 4..i * 4 + 3].copy_from_slice(&c.map(crate::layer::byte));
            }
            layer.out[i * 4 + 3] = if a == SKIN { 255 } else { crate::layer::byte(f64::from(a)) };
        }
    }
}

/// Leaves and grass that stand up move a little in the wind (`Layer.sway`): a point of a crown shows its neighbour for
/// a moment, from `base` into `out`. `wind` 0 to 1, `clock` in seconds. Keeps `leaves` and `leafy` of the layer.
pub fn sway(_layer: &mut Layer, _sight: &Sight, _clock: f64, _wind: f64) {}
