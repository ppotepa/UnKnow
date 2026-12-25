//! Small shapes and facts that kinds of several groups need: a disc, a triangle, the seed of a description and the
//! seasons.
use solid::math::{TAU, V3};
use solid::{Kit, Val};

/// The seasons in the order of the year.
pub(crate) const YEAR: [&str; 4] = ["spring", "summer", "autumn", "winter"];
/// The seasons with the usual one, summer, first: the order of a choice whose plain value it is.
pub const SEASON: [&str; 4] = [YEAR[1], YEAR[2], YEAR[3], YEAR[0]];

/// A seed as a thing is built with it: 1 when none is said (0).
pub(crate) fn seed_or_one(seed: f64) -> f64 {
    if seed != 0.0 {
        seed
    } else {
        1.0
    }
}
/// The seed a description is built with: 1 when it says none.
pub(crate) fn seed_of(d: &Val) -> f64 {
    seed_or_one(d.n("seed"))
}

/// A flat disc of `n` corners looking up, its middle at `at`; with `laid`, its surface is measured from the middle.
#[allow(clippy::too_many_arguments)]
pub(crate) fn disc(k: &mut Kit, name: &str, mat: usize, at: V3, rad: f64, n: usize, laid: bool) {
    let angle = |i: usize| i as f64 / n as f64 * TAU;
    let pts: Vec<V3> = (0..n).map(|i| [at[0] + angle(i).sin() * rad, at[1], at[2] + angle(i).cos() * rad]).collect();
    let uv: Vec<[f64; 2]> = (0..n).map(|i| [angle(i).sin() * rad, angle(i).cos() * rad]).collect();
    k.face(name, mat, &pts, laid.then_some(uv.as_slice()));
}
/// One triangle of the part `part` with the normal `n` at each corner.
pub(crate) fn tri(k: &mut Kit, part: usize, mat: usize, [a, b, c]: [V3; 3], n: V3, uv: [[f64; 2]; 3]) {
    let i = k.vert(a, n, uv[0][0], uv[0][1]);
    k.vert(b, n, uv[1][0], uv[1][1]);
    k.vert(c, n, uv[2][0], uv[2][1]);
    k.tri(i, i + 1, i + 2, mat, part);
}
