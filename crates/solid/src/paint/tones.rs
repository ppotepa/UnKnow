//! The colours of a material from dark to bright, worked out once for a style (`ramp` of the character mock-up's
//! `mesh.js`, `tonesOf` and `toneAt` of `paint.js`).
use crate::crew;
use crate::math::{clamp, mix, V3};
use crate::mesh::{Material, Stuff};
use crate::whole::round;
use std::collections::HashMap;
use std::mem::discriminant;
use std::sync::Arc;

/// Steps from dark to bright.
const TONES: usize = 160;
/// The brightest light a tone is kept for.
const BRIGHT: f64 = 1.3;

/// A colour of a material by its light, 0 to 1.3: shadows go cool, skin goes red, lights go warm. `shade` is the
/// style's `shade`.
pub fn ramp(m: &Material, l: f64, shade: f64) -> V3 {
    coloured(m.c, m.kind, l, shade)
}
fn coloured(c: V3, kind: Stuff, l: f64, shade: f64) -> V3 {
    let d: V3 = match kind {
        Stuff::Skin => [74.0, 22.0, 34.0],
        Stuff::Metal => [22.0, 24.0, 40.0],
        _ => [30.0, 20.0, 46.0],
    };
    let (plain, l) = ([26.0, 24.0, 28.0], clamp(l, 0.0, BRIGHT));
    if l < 0.62 {
        let t = l / 0.62;
        let (e, much) = (0.2 + 0.8 * t, t.powf(0.85));
        return std::array::from_fn(|i| mix(mix(plain[i], d[i], shade) * 0.55 + c[i] * 0.16, c[i], much) * (0.92 + 0.08 * e));
    }
    let t = (l - 0.62) / 0.68;
    let (w, k) = match kind {
        Stuff::Metal => ([255.0; 3], 0.95),
        Stuff::Hair => ([255.0, 240.0, 208.0], 0.5),
        _ => ([255.0, 240.0, 208.0], 0.42),
    };
    std::array::from_fn(|i| mix(c[i], w[i], t * k))
}

/// The tones of one material, kept in 32 bits as the mock-up keeps them.
#[derive(Clone, Debug)]
pub struct Toned {
    c: V3,
    kind: Stuff,
    shade: f64,
    /// One list for all materials of one colour and kind.
    colours: Arc<[[f32; 3]]>,
}
impl Toned {
    /// Works out the tones of a material (`tonesOf`).
    pub fn of(m: &Material, shade: f64) -> Toned {
        let colours = (0..=TONES).map(|n| ramp(m, n as f64 / TONES as f64 * BRIGHT, shade).map(|v| v as f32));
        Toned { c: m.c, kind: m.kind, shade, colours: colours.collect() }
    }
    fn fits(&self, m: &Material, shade: f64) -> bool {
        self.c == m.c && self.kind == m.kind && self.shade == shade
    }
    /// The colour nearest to a light, 0 to 1.3 (`toneAt`).
    pub fn at(&self, l: f64) -> V3 {
        self.colours[round(clamp(l, 0.0, BRIGHT) / BRIGHT * TONES as f64) as usize].map(f64::from)
    }
}

/// What the painter keeps in a layer between calls: the tones of each material of the still world and of what moves.
/// What fits a material still is not worked out again.
#[derive(Clone, Debug, Default)]
pub struct Tones {
    pub(super) still: Vec<Toned>,
    pub(super) movers: Vec<Toned>,
}
/// Makes `kept` hold the tones of `mats`, on at most `threads` threads; what fits already stays.
pub(super) fn keep(threads: usize, kept: &mut Vec<Toned>, mats: &[Material], shade: f64) {
    if kept.len() == mats.len() && kept.iter().zip(mats).all(|(t, m)| t.fits(m, shade)) {
        return;
    }
    // a world has thousands of materials and a few hundred colours
    let key = |c: V3, kind: Stuff| (c.map(f64::to_bits), discriminant(&kind));
    let mut known: HashMap<_, Option<Toned>> = kept.drain(..).filter(|t| t.shade == shade).map(|t| (key(t.c, t.kind), Some(t))).collect();
    let mut some = Vec::new();
    for m in mats {
        known.entry(key(m.c, m.kind)).or_insert_with(|| {
            some.push((m, None));
            None
        });
    }
    crew::each(crew::worth(threads, some.len(), 10), some.iter_mut().collect(), || (), |_, (m, to)| *to = Some(Toned::of(m, shade)));
    known.extend(some.into_iter().map(|(m, t)| (key(m.c, m.kind), t)));
    kept.extend(mats.iter().filter_map(|m| known.get(&key(m.c, m.kind))?.clone()));
}
