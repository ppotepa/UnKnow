//! Small helpers of one side of a house.
use super::materials::Materials;
use crate::plan::{beam_runs, round_wells, PlanHole, Side, Well};
use solid::math::{app, clamp, noise, ry, RAD};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, Turn};

/// A colour lightened or darkened, held to 0..255.
pub(crate) fn tone(c: [f64; 3], k: f64) -> [f64; 3] {
    c.map(|x| clamp(x * k, 0.0, 255.0))
}

/// What the faces of one side are built from.
#[derive(Clone, Copy)]
pub(crate) struct Face<'a> {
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
pub(crate) fn slab(k: &mut Kit, name: &str, mat: usize, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) {
    k.block(name, mat, [(x0 + x1) / 2.0, y0, (z0 + z1) / 2.0], [x1 - x0, y1 - y0, z1 - z0], BoxOpt::default());
}
/// A timber laid on the face: from (x0, y0) to (x1, y1), its outer side at z.
#[allow(clippy::too_many_arguments)]
pub(super) fn timber(k: &mut Kit, name: &str, mat: usize, x0: f64, y0: f64, x1: f64, y1: f64, wide: f64, z: f64) {
    timber_deep(k, name, mat, x0, y0, x1, y1, wide, z, 0.09);
}
/// A timber of a given depth.
#[allow(clippy::too_many_arguments)]
pub(crate) fn timber_deep(k: &mut Kit, name: &str, mat: usize, x0: f64, y0: f64, x1: f64, y1: f64, wide: f64, z: f64, deep: f64) {
    k.beam(name, mat, [x0, y0, z - deep / 2.0], [x1, y1, z - deep / 2.0], wide, deep, BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() });
}
/// Builds in the frame of a side whose face is `dist` from the middle.
pub(super) fn in_frame(k: &mut Kit, side: Side, dist: f64, f: impl FnOnce(&mut Kit)) {
    let turn = side.turn();
    k.at(app(&ry(turn * RAD), [0.0, 0.0, dist]), Turn::Y(turn), f);
}
/// The parts of [a, b] that no hole takes at the height band y0..y1.
pub(crate) fn clear(a: f64, b: f64, y0: f64, y1: f64, holes: &[PlanHole], pad: f64) -> Vec<[f64; 2]> {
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
/// Boards of unlike width and tone, or flags, laid piece by piece over a dark bed and cut round the wells.
#[allow(clippy::too_many_arguments)]
pub(super) fn floor_boards(k: &mut Kit, m: &Materials, rnd: &mut Draw, x: f64, z: f64, y: f64, flags: bool, wells: &[Well]) {
    for [x0, x1, z0, z1] in round_wells([-x - 0.02, x + 0.02, -z - 0.02, z + 0.02], wells) {
        slab(k, "floor bed", m.under, x0, x1, y - 0.06, y - 0.018, z0, z1);
    }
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
            for [p, q, c, d] in round_wells([x0, x1, a + g, a + w], wells) {
                let pts = [[p, h, d], [q, h, d], [q, h, c], [p, h, c]];
                let uv = [[o + p - x0, d], [o + q - x0, d], [o + q - x0, c], [o + p - x0, c]];
                k.face(if flags { "flag" } else { "floor board" }, mat, &pts, Some(&uv));
            }
            from += l;
        }
        a += w;
    }
}

/// How wide the beams round a well are.
pub(crate) const TRIMMER: f64 = 0.11;
/// The beams that carry a floor round its wells: two that run the way of the joists (along z) from wall to wall, and
/// two between them that take the ends of the joists that were cut. `y`: the middle of the joists; `high`: how high
/// the beams are; `room`: the box between the walls, `[x0, x1, z0, z1]`.
pub(crate) fn trimmers(k: &mut Kit, mat: usize, y: f64, high: f64, [x0, x1, z0, z1]: [f64; 4], wells: &[Well]) {
    let half = TRIMMER / 2.0;
    for w in wells {
        for x in [w.x0 - half, w.x1 + half] {
            if x < x0 + half || x > x1 - half {
                continue;
            }
            for [a, b] in beam_runs('z', [z0 - 0.03, z1 + 0.03], [x - half, x + half], wells) {
                k.beam("trimmer", mat, [x, y, a], [x, y, b], TRIMMER, high, BeamOpt::default());
            }
        }
        for z in [w.z0 - half, w.z1 + half] {
            if z < z0 + half || z > z1 - half {
                continue;
            }
            for [a, b] in beam_runs('x', [w.x0.max(x0) - 0.01, w.x1.min(x1) + 0.01], [z - half, z + half], wells) {
                k.beam("trimmer", mat, [a, y, z], [b, y, z], TRIMMER, high - 0.006, BeamOpt::default());
            }
        }
    }
}
/// Whether a joist at `x` would lie in the beams round a well.
pub(crate) fn in_trimmer(x: f64, wells: &[Well]) -> bool {
    wells.iter().any(|w| (x - w.x0 + TRIMMER / 2.0).abs() < TRIMMER || (x - w.x1 - TRIMMER / 2.0).abs() < TRIMMER)
}
/// Boards round the inside of a well from `y0` up to `y1`, all of them outside its box.
pub(super) fn well_lining(k: &mut Kit, mat: usize, w: &Well, y0: f64, y1: f64) {
    let t = LINING;
    for [a, b] in [[w.x0 - t, w.x0], [w.x1, w.x1 + t]] {
        slab(k, "well board", mat, a, b, y0, y1, w.z0 - t, w.z1 + t);
    }
    for [a, b] in [[w.z0 - t, w.z0], [w.z1, w.z1 + t]] {
        slab(k, "well board", mat, w.x0, w.x1, y0, y1, a, b);
    }
}
/// How thick the boards round a well are.
pub(super) const LINING: f64 = 0.03;
