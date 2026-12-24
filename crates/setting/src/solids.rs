//! Solids put where the plan has them: a mesh made to fit the floor its thing takes, and the heights of what others
//! lie on.

use solid::math::{sub, unit, RAD, V3};
use solid::{Lamp, Mesh};

/// How a solid is brought onto its floor: turned by a quarter or not, made narrower, moved. Heights stay.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Fit {
    pub quarter: bool,
    /// Along the front and from front to back.
    pub scale: [f64; 2],
    pub off: [f64; 2],
}
impl Default for Fit {
    fn default() -> Fit {
        Fit { quarter: false, scale: [1.0; 2], off: [0.0; 2] }
    }
}
/// Which way a solid may be brought onto a floor.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Freedom {
    /// It may be turned by a quarter when it lies better so.
    pub quarter: bool,
    /// It stands with its back at the back of its floor, else in the middle.
    pub back: bool,
    /// How much larger it may be made.
    pub grow: f64,
}

/// The box round a solid; `None` for one without triangles.
pub(crate) fn extent(m: &Mesh) -> Option<(V3, V3)> {
    if m.nv() == 0 {
        return None;
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for n in 0..m.nv() {
        let p = m.place(n);
        lo = std::array::from_fn(|a| lo[a].min(p[a]));
        hi = std::array::from_fn(|a| hi[a].max(p[a]));
    }
    Some((lo, hi))
}

impl Fit {
    /// Brings a solid of an extent onto a floor `wide` along its front and `deep` from front to back, the middle of
    /// the floor at the origin: never over its edges.
    pub fn onto(mut lo: V3, mut hi: V3, [wide, deep]: [f64; 2], free: Freedom) -> Fit {
        let (a, b) = (hi[0] - lo[0], hi[2] - lo[2]);
        let quarter = free.quarter && (wide - deep) * (a - b) < 0.0 && (a - b).abs() > 0.1 * a.max(b);
        if quarter {
            // what was z is x, what was x is -z
            (lo, hi) = ([lo[2], lo[1], -hi[0]], [hi[2], hi[1], -lo[0]]);
        }
        let size = [(hi[0] - lo[0]).max(1e-6), (hi[2] - lo[2]).max(1e-6)];
        let room = [wide - 0.01, deep - 0.01];
        let scale: [f64; 2] = std::array::from_fn(|n| (room[n] / size[n]).min(free.grow.max(1.0)));
        let z = if free.back { -room[1] / 2.0 - lo[2] * scale[1] } else { -(lo[2] + hi[2]) / 2.0 * scale[1] };
        Fit { quarter, scale, off: [-(lo[0] + hi[0]) / 2.0 * scale[0], z] }
    }
    fn place(&self, p: V3) -> V3 {
        let [x, z] = if self.quarter { [p[2], -p[0]] } else { [p[0], p[2]] };
        [x * self.scale[0] + self.off[0], p[1], z * self.scale[1] + self.off[1]]
    }
    fn slope(&self, n: V3) -> V3 {
        let [x, z] = if self.quarter { [n[2], -n[0]] } else { [n[0], n[2]] };
        unit([x / self.scale[0], n[1], z / self.scale[1]])
    }
    /// The solid of a part that stands at `at`, turned by `turn` degrees, in the metres of its thing, brought where
    /// the thing is.
    pub fn of(&self, m: &Mesh, at: V3, turn: f64) -> Mesh {
        if *self == Fit::default() && at == [0.0; 3] && turn == 0.0 {
            return m.clone();
        }
        let (s, c) = (turn * RAD).sin_cos();
        let put = |p: V3, at: V3| [p[0] * c + p[2] * s + at[0], p[1] + at[1], p[2] * c - p[0] * s + at[2]];
        let mut out = m.clone();
        for q in out.v.as_chunks_mut::<8>().0 {
            let p = self.place(put([f64::from(q[0]), f64::from(q[1]), f64::from(q[2])], at));
            let n = self.slope(put([f64::from(q[3]), f64::from(q[4]), f64::from(q[5])], [0.0; 3]));
            for a in 0..3 {
                q[a] = p[a] as f32;
                q[a + 3] = n[a] as f32;
            }
        }
        out.lamps = m.lamps.iter().map(|l| Lamp { p: self.place(put(l.p, at)), ..*l }).collect();
        out
    }
}

/// The highest place of a solid under `most` that a line straight down at (x, z) meets, in the solid's own metres.
pub(crate) fn top_at(m: &Mesh, x: f64, z: f64, most: f64) -> Option<f64> {
    let mut best: Option<f64> = None;
    for t in 0..m.nt() {
        let [a, b, c] = [0, 1, 2].map(|n| m.place(m.i[t * 3 + n] as usize));
        let (u, v) = (sub(b, a), sub(c, a));
        let area = u[0] * v[2] - u[2] * v[0];
        if area.abs() < 1e-9 {
            continue;
        }
        let (px, pz) = (x - a[0], z - a[2]);
        let (s, t) = ((px * v[2] - pz * v[0]) / area, (u[0] * pz - u[2] * px) / area);
        if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
            let y = a[1] + u[1] * s + v[1] * t;
            if y <= most && best.is_none_or(|b| y > b) {
                best = Some(y);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use scenery::{build, plain_of};

    #[test]
    fn a_solid_is_brought_onto_its_floor_and_not_over_it() {
        for (kind, wide, deep) in [("cradle", 0.45, 0.8), ("hearth", 1.1, 0.5), ("chair", 0.4, 0.4), ("table", 1.4, 0.8)] {
            let m = build(&plain_of(kind)).unwrap().mesh;
            let (lo, hi) = extent(&m).unwrap();
            let fit = Fit::onto(lo, hi, [wide, deep], Freedom { quarter: true, back: true, grow: 1.1 });
            let (a, b) = extent(&fit.of(&m, [0.0; 3], 0.0)).unwrap();
            assert!(a[0] >= -wide / 2.0 && b[0] <= wide / 2.0 && a[2] >= -deep / 2.0 && b[2] <= deep / 2.0, "{kind} {a:?} {b:?}");
            assert_eq!((a[1], b[1]), (lo[1], hi[1]));
        }
        let table = build(&plain_of("table").with(&solid::Val::parse(r#"{"laid":"bare"}"#).unwrap())).unwrap().mesh;
        let top = top_at(&table, 0.0, 0.1, 2.0).unwrap();
        assert!((0.6..0.9).contains(&top), "{top}");
        assert_eq!(top_at(&table, 5.0, 0.0, 2.0), None);
    }
}
