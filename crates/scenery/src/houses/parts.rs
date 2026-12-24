//! Small helpers of one side of a house.
use super::materials::Materials;
use crate::plan::{PlanHole, Side};
use solid::math::{app, clamp, noise, ry, RAD};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, Turn};

/// A colour lightened or darkened, held to 0..255.
pub(super) fn tone(c: [f64; 3], k: f64) -> [f64; 3] {
    c.map(|x| clamp(x * k, 0.0, 255.0))
}

/// What the faces of one side are built from.
#[derive(Clone, Copy)]
pub(super) struct Face<'a> {
    pub side: Side,
    /// Length of the side.
    pub l: f64,
    pub y0: f64,
    pub y1: f64,
    pub holes: &'a [PlanHole],
    pub m: &'a Materials,
    pub rich: f64,
    pub wear: f64,
    pub wob: f64,
    pub walls: &'a str,
    pub wall: f64,
    /// How far the walls stand out from the plane of the side.
    pub proud: f64,
    /// Very many windows: fewer pieces each.
    pub many: bool,
    pub season: &'a str,
    pub style: i64,
    pub rail_at: f64,
    pub trade: &'a str,
    pub sign_light: &'a str,
    /// Whether this storey has shutters.
    pub storey_shut: bool,
    pub ground: bool,
    /// A side on the left or right.
    pub odd: bool,
}

/// A block from two ends of each axis.
#[allow(clippy::too_many_arguments)]
pub(super) fn slab(k: &mut Kit, name: &str, mat: usize, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) {
    k.block(name, mat, [(x0 + x1) / 2.0, y0, (z0 + z1) / 2.0], [x1 - x0, y1 - y0, z1 - z0], BoxOpt::default());
}
/// A timber laid on the face: from (x0, y0) to (x1, y1), its outer side at z.
#[allow(clippy::too_many_arguments)]
pub(super) fn timber(k: &mut Kit, name: &str, mat: usize, x0: f64, y0: f64, x1: f64, y1: f64, wide: f64, z: f64) {
    timber_deep(k, name, mat, x0, y0, x1, y1, wide, z, 0.09);
}
/// A timber of a given depth.
#[allow(clippy::too_many_arguments)]
pub(super) fn timber_deep(k: &mut Kit, name: &str, mat: usize, x0: f64, y0: f64, x1: f64, y1: f64, wide: f64, z: f64, deep: f64) {
    k.beam(name, mat, [x0, y0, z - deep / 2.0], [x1, y1, z - deep / 2.0], wide, deep, BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() });
}
/// Builds in the frame of a side whose face is `dist` from the middle.
pub(super) fn in_frame(k: &mut Kit, side: Side, dist: f64, f: impl FnOnce(&mut Kit)) {
    let turn = side.turn();
    k.at(app(&ry(turn * RAD), [0.0, 0.0, dist]), Turn::Y(turn), f);
}
/// The parts of [a, b] that no hole takes at the height band y0..y1.
pub(super) fn clear(a: f64, b: f64, y0: f64, y1: f64, holes: &[PlanHole], pad: f64) -> Vec<[f64; 2]> {
    let mut out = vec![[a, b]];
    for h in holes {
        if y1 < h.y0 - pad || y0 > h.y1 + pad {
            continue;
        }
        out = out.iter().flat_map(|&[p, q]| [[p, q.min(h.x0 - pad)], [p.max(h.x1 + pad), q]].into_iter().filter(|&[m, n]| n - m > 0.05)).collect();
    }
    out
}
/// A soft heap of snow on a ledge.
#[allow(clippy::too_many_arguments)]
pub(super) fn heap(k: &mut Kit, snow: usize, x: f64, y: f64, z: f64, rx: f64, high: f64, rz: f64) {
    let bump = |v: [f64; 3]| 0.82 + 0.36 * noise(v[0] * 2.5 + x * 7.0, v[2] * 2.5 + z * 5.0);
    k.ball("snow heap", snow, [x, y - 0.006, z], [rx, high, rz], BallOpt { rows: 2, sides: 8, to: 0.5, bump: Some(&bump), ..BallOpt::default() });
}
/// Boards of unlike width and tone, or flags, laid piece by piece over a dark bed.
pub(super) fn floor_boards(k: &mut Kit, m: &Materials, rnd: &mut Draw, x: f64, z: f64, y: f64, flags: bool) {
    slab(k, "floor bed", m.under, -x - 0.02, x + 0.02, y - 0.06, y - 0.018, -z - 0.02, z + 0.02);
    let mut a = -z;
    while a < z - 0.02 {
        let w = (z - a).min(if flags { rnd.within(0.42, 0.66) } else { rnd.within(0.16, 0.34) });
        let mut from = -x;
        while from < x - 0.02 {
            let l = (x - from).min(if flags { rnd.within(0.4, 0.85) } else { rnd.within(1.6, 4.2) });
            let mat = if flags { *rnd.of(&m.slabs) } else { *rnd.of(&m.plank) };
            let g = if flags { 0.014 } else { 0.006 };
            let (x0, x1) = (from + g * 0.7, from + l - g * 0.7);
            let h = y - rnd.next() * 0.004;
            let o = rnd.next() * 9.0;
            let pts = [[x0, h, a + w], [x1, h, a + w], [x1, h, a + g], [x0, h, a + g]];
            let uv = [[o, a + w], [o + x1 - x0, a + w], [o + x1 - x0, a + g], [o, a + g]];
            k.face(if flags { "flag" } else { "floor board" }, mat, &pts, Some(&uv));
            from += l;
        }
        a += w;
    }
}
