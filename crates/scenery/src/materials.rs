//! What kinds of several groups are made of: wood, rough skins and shining stuff, and the one flame and light.
//! The numbers that differ between two users of one of these are parameters.
use solid::math::{TAU, V3};
use solid::mesh::{Lamp, When};
use solid::tex::{self, Rough, Wood};
use solid::{Draw, Kit, More, SheetOpt, Stuff};
use std::f64::consts::PI;

/// Wood of a colour with a grain drawn from a seed.
pub(crate) fn wood(k: &mut Kit, color: &str, seed: f64) -> usize {
    k.mat(color, Stuff::Wood, tex::wood(Wood { grain: 1.2, seed, ..Wood::default() }))
}
/// A rough skin of a colour.
pub(crate) fn rough(k: &mut Kit, color: &str, kind: Stuff, size: f64, much: f64, seed: f64) -> usize {
    k.mat(color, kind, tex::rough(Rough { size, much, seed }))
}
/// A material that shines by itself, by day too.
pub(crate) fn shine(k: &mut Kit, color: &str, glow: f64) -> usize {
    k.mat_more(color, Stuff::Glow, None, More { glow, always: true, ..More::default() })
}

/// How a flame is shaped.
pub(crate) struct Flame {
    /// The most it leans to a side, against its height.
    lean: f64,
    /// How much its height changes by a second, faster wave.
    second: f64,
    /// How much its lean changes as it flickers.
    bend: f64,
    /// The ripples along its sides.
    ripple: f64,
    /// How far it sways, against its width.
    sway: f64,
    /// Its depth against its width.
    squash: f64,
    /// The columns of its sheet.
    cols: usize,
}
/// The flame of a fire indoors.
pub(crate) const INDOOR_FLAME: Flame = Flame { lean: 0.25, second: 0.1, bend: 0.16, ripple: 0.22, sway: 0.75, squash: 0.7, cols: 5 };
/// The flame of a fire basket, out of doors.
pub(crate) const BASKET_FLAME: Flame = Flame { lean: 0.2, second: 0.0, bend: 0.0, ripple: 0.0, sway: 0.7, squash: 0.8, cols: 6 };

/// A bent drop of flame, `h` high and `w` wide, standing at `at`; it only shines, never throws a shadow. An unlit flame
/// still takes its two draws, so that nothing else changes with it. `flicker` 0..7: eight shapes that follow one
/// another round.
#[allow(clippy::too_many_arguments)]
pub(crate) fn flame(k: &mut Kit, mat: usize, at: V3, h: f64, w: f64, flicker: f64, r: &mut Draw, lit: bool, shape: &Flame) {
    let lean = r.within(-shape.lean, shape.lean);
    let ph = r.next() * 6.0;
    let p = flicker / 8.0 * TAU;
    let tall = h * (1.0 + 0.2 * (p + ph).sin() + shape.second * (2.0 * p + ph * 2.3).sin());
    let bend = lean + shape.bend * (p + ph * 1.7).sin();
    if !lit {
        return;
    }
    let point = |s: f64, t: f64| {
        let rad = w * (PI * (s * 0.72 + 0.14).min(0.98)).sin() * (1.0 - s * s * 0.8) * (1.0 + shape.ripple * (s * 7.0 - p + ph).sin() * s);
        let a = t * TAU;
        let sway = (s * 5.0 + ph - p).sin() * w * shape.sway * s;
        [at[0] + a.sin() * rad + bend * tall * s * s + sway, at[1] + tall * s, at[2] + a.cos() * rad * shape.squash]
    };
    let uv = |s: f64, t: f64| [t, s];
    k.sheet("flame", mat, 5, shape.cols, point, SheetOpt { closed: true, uv: Some(&uv), out: None });
}
/// A light that burns by day too.
pub(crate) fn light(k: &mut Kit, p: V3, color: [f64; 3], reach: f64, strength: f64) {
    k.lamp(Lamp { p, color, reach, strength, when: When::Always });
}
