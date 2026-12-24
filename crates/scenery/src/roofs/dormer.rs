//! A dormer: a small gabled window standing out of a slope.
use super::build::Roof;
use solid::math::{mix, V3};
use solid::{BeamOpt, Draw, Kit, TubeOpt};

/// The materials of the house a dormer is built of.
#[derive(Clone, Copy, Debug)]
pub struct DormerMats {
    /// Walls.
    pub wall: usize,
    /// Frame.
    pub wood: usize,
    /// Panes.
    pub glass: usize,
}

/// A dormer at u along the ridge on the slope toward v's sign `s`.
pub fn roof_dormer(k: &mut Kit, r: &Roof, u: f64, s: f64, m: DormerMats, rnd: &mut Draw) {
    let (h, tan, foot) = (r.shape.h, r.shape.tan, r.shape.foot);
    let mats = &r.mats;
    let (w, vf) = (0.5, h * 0.66);
    let base = r.surf(u, vf) - 0.04;
    let high = 0.82;
    let top = base + high;
    let apex = top + 0.38;
    let back = |y: f64| (h - (y - foot) / tan - 0.04).max(0.05);
    let p = |x: f64, y: f64, v: f64| -> V3 { [u + x, y, s * v] };
    let plain = BeamOpt::default();
    for x in [-w, w] {
        k.face("dormer wall", m.wall, &[p(x, base - 0.06, vf), p(x, top, vf), p(x, top, back(top))], None);
        k.face("dormer wall", m.wall, &[p(x * 0.82, base - 0.06, vf - 0.1), p(x * 0.82, top, vf - 0.1), p(x * 0.82, top, back(top) + 0.05)], None);
        k.beam("dormer post", m.wood, p(x, base - 0.08, vf + 0.01), p(x, top, vf + 0.01), 0.11, 0.11, plain);
        k.beam("dormer rail", m.wood, p(x, top, vf - 0.02), p(x, top, back(top) - 0.1), 0.08, 0.09, plain);
    }
    k.face("dormer wall", m.wall, &[p(-w, base - 0.06, vf), p(w, base - 0.06, vf), p(w, top, vf), p(0.0, apex, vf), p(-w, top, vf)], None);
    let z = vf + 0.015;
    let (y0, y1) = (base + 0.14, top - 0.08);
    k.face("glass", m.glass, &[p(-0.3, y0, z), p(0.3, y0, z), p(0.3, y1, z), p(-0.3, y1, z)], Some(&[[0.0, 0.0], [0.6, 0.0], [0.6, y1 - y0], [0.0, y1 - y0]]));
    for x in [-0.32, 0.0, 0.32] {
        k.beam("dormer frame", m.wood, p(x, y0 - 0.02, vf + 0.03), p(x, y1 + 0.02, vf + 0.03), if x != 0.0 { 0.07 } else { 0.035 }, 0.04, plain);
    }
    k.beam("dormer sill", m.wood, p(-0.4, y0 - 0.04, vf + 0.07), p(0.4, y0 - 0.04, vf + 0.07), 0.14, 0.06, BeamOpt { up: [0.0, 1.0, 0.0], ..plain });
    k.beam("dormer frame", m.wood, p(-w - 0.012, top, vf + 0.04), p(w + 0.012, top, vf + 0.04), 0.08, 0.09, plain);
    // its own little roof runs back into the big one
    let over = 0.14;
    let run = |y: f64| back(y) - 0.12;
    let eave_y = top - 0.02;
    let out = vf + 0.2;
    for x in [-1.0, 1.0] {
        let e = x * (w + over);
        let ey = eave_y - over * 0.55;
        let a = p(e, ey, out);
        let b = p(0.0, apex + 0.05, out);
        let c = p(0.0, apex + 0.05, run(apex));
        let d = p(e, ey, run(ey));
        let lift = |q: V3| [q[0], q[1] + 0.08, q[2]];
        k.face("dormer under", mats.under, &[a, b, c, d], None);
        k.face("dormer edge", mats.board, &[a, b, lift(b), lift(a)], None);
        k.face("dormer edge", mats.board, &[a, d, lift(d), lift(a)], None);
        let n = 5;
        let at = |i: f64, j: f64| -> V3 {
            let q = i / f64::from(n);
            let from = [mix(c[0], d[0], q), mix(c[1], d[1], q), mix(c[2], d[2], q)];
            let to = [mix(b[0], a[0], q), mix(b[1], a[1], q), mix(b[2], a[2], q)];
            [mix(from[0], to[0], j), mix(from[1], to[1], j), mix(from[2], to[2], j)]
        };
        for i in 0..n {
            let up = |q: V3| [q[0], q[1] + 0.085, q[2]];
            let low = |q: V3| [q[0], q[1] + 0.11, q[2]];
            let mat = *rnd.of(&mats.shade);
            let i_f = f64::from(i);
            let name = if i & 1 != 0 { "course b" } else { "course a" };
            k.face(name, mat, &[up(at(i_f, 0.0)), up(at(i_f, 1.01)), low(at(i_f + 1.12, 1.01)), low(at(i_f + 1.12, 0.0))], None);
        }
    }
    if mats.season == "winter" {
        for x in [-1.0, 1.0] {
            let e = x * (w + over * 0.7);
            let y = eave_y - over * 0.3;
            let a = p(e, y + 0.19, out - 0.03);
            let b = p(0.0, apex + 0.21, out - 0.03);
            let c = p(0.0, apex + 0.21, run(apex));
            let d = p(e, y + 0.19, run(y) + 0.05);
            k.face("dormer snow", mats.snow, &[a, b, c, d], None);
            k.face("dormer snow edge", mats.snow, &[a, b, p(0.0, apex + 0.12, out - 0.01), p(e, y + 0.1, out - 0.01)], None);
        }
    }
    k.tube("ridge", mats.ridge, &[p(0.0, apex + 0.14, out + 0.03), p(0.0, apex + 0.14, run(apex + 0.08))], &[0.07], TubeOpt { sides: 7, ..TubeOpt::default() });
}
