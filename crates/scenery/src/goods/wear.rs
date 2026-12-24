//! What the seasons lay on top of things, and wood seen from near.
use super::m as kept;
use solid::math::{clamp, hash, noise, round, TAU, V3};
use solid::mesh::{self, Tex};
use solid::tex::{self, seen_at, Rough};
use solid::{Draw, Kit, LatheOpt, More, SheetOpt, Stuff, Turn};
use std::f64::consts::PI;

/// The seasons, the first one the usual.
pub const SEASON: [&str; 4] = ["summer", "autumn", "winter", "spring"];

/// The material of snow.
pub fn snow_m(k: &mut Kit) -> usize {
    kept(k, "#bcc3cc", Stuff::Stone, tex::rough(Rough { size: 0.09, much: 0.3, seed: 3.0 }), "snow", More::default())
}
/// Snow on a flat piece `w` by `dp` whose top is at `p`: `t` in the middle (drawn when not said, 4 to 9 cm), rounded
/// off to nothing at the edges.
pub fn snow_on(k: &mut Kit, r: &mut Draw, p: V3, w: f64, dp: f64, t: Option<f64>) {
    let t = t.unwrap_or_else(|| r.within(0.045, 0.085));
    let s0 = r.next() * 9.0;
    let nx = clamp(round(w / 0.2) + 3.0, 4.0, 11.0);
    let nz = clamp(round(dp / 0.2) + 2.0, 3.0, 7.0);
    let f = |v: f64| (1.0 - v * v * v * v).max(0.0).powf(0.45);
    let snow = snow_m(k);
    let at = |a: f64, b: f64| {
        let (u, v) = (-(b * PI).cos(), -(a * PI).cos());
        [p[0] + u * (w / 2.0 + 0.008), p[1] + 0.004 + t * f(u) * f(v) * (0.5 + 1.0 * noise(u * w * 3.5 + s0, v * dp * 3.5)), p[2] + v * (dp / 2.0 + 0.008)]
    };
    k.sheet("snow", snow, nz as usize, nx as usize, at, SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
}
/// Fallen leaves in autumn, petals in spring: `n` of them, each where `at` says.
pub fn litter(k: &mut Kit, r: &mut Draw, season: &str, n: f64, mut at: impl FnMut(&mut Draw) -> V3) {
    let autumn = season == "autumn";
    let hues: &[&str] = if autumn { &["#b07e2e", "#9a4f28", "#bd9a3a", "#7d4a24"] } else { &["#e6dfd0", "#dca9b4"] };
    let s = if autumn { 0.04 } else { 0.02 };
    let mut i = 0.0;
    while i < n {
        let p = at(r);
        let a = r.next() * TAU;
        let (c, d) = (a.cos() * s, a.sin() * s);
        let col = *r.of(hues);
        let mat = kept(k, col, Stuff::Cloth, None, "litter", More::default());
        let pts = [[p[0] - c, p[1] + 0.007, p[2] - d], [p[0] + d * 0.5, p[1] + 0.012, p[2] - c * 0.5], [p[0] + c, p[1] + 0.007, p[2] + d], [p[0] - d * 0.5, p[1] + 0.01, p[2] + c * 0.5]];
        k.face("litter", mat, &pts, None);
        i += 1.0;
    }
}
/// What the season lays on a flat top `w` by `dp` at `p`.
pub fn on_top(k: &mut Kit, r: &mut Draw, season: &str, p: V3, w: f64, dp: f64, t: Option<f64>) {
    if season == "winter" {
        snow_on(k, r, p, w, dp, t);
    } else if season != "summer" {
        litter(k, r, season, round(clamp(w * dp * 28.0, 3.0, 18.0)), |r| {
            let x = p[0] + r.within(-0.45, 0.45) * w;
            let y = p[1] + r.next() * 0.004;
            let z = p[2] + r.within(-0.45, 0.45) * dp;
            [x, y, z]
        });
    }
}
/// What the season lays on a round top of the radius `big` at `p`.
pub fn on_round(k: &mut Kit, r: &mut Draw, season: &str, p: V3, big: f64) {
    if season == "winter" {
        let t = r.within(0.045, 0.08) * clamp(big * 5.0, 0.4, 1.0);
        let snow = snow_m(k);
        let profile = [[big + 0.006, 0.003], [big * 0.95, t * 0.7], [big * 0.65, t], [0.0, t * 1.12]];
        k.lathe("snow", snow, p, &profile, LatheOpt { sides: 12, ..LatheOpt::default() });
    } else if season != "summer" {
        litter(k, r, season, round(clamp(big * 30.0, 3.0, 12.0)), |r| {
            let a = r.next() * TAU;
            let q = r.next().sqrt() * big * 0.85;
            [p[0] + a.sin() * q, p[1], p[2] + a.cos() * q]
        });
    }
}

/// Wood seen from near: streaks, dark splits and a knot here and there.
pub fn grain(seed: f64) -> Tex {
    mesh::tex(move |u, w, q| {
        let s = seed % 17.0;
        q.l += (noise(u * 1.6 + s, w * 55.0 + s) - 0.5) * 0.5 * seen_at(0.03, q.px) + (noise(u * 0.9 + s * 2.0, w * 14.0) - 0.5) * 0.24;
        if q.px < 0.012 && noise(u * 4.5 + s, w * 70.0) < 0.26 {
            q.l -= 0.3;
        }
        let (ku, kw) = (u / 0.5 + s, w / 0.09);
        let (i, j) = (ku.floor(), kw.floor());
        if hash(i * 7.1 + j * 13.7 + s) > 0.84 {
            let d = ((ku - i - 0.5) * 0.5).hypot((kw - j - 0.5) * 0.16);
            if d < 0.034 {
                q.l -= if d < 0.014 {
                    0.45
                } else if d > 0.025 {
                    0.22
                } else {
                    -0.08
                };
            }
        }
    })
}
/// A board along x with worn (chamfered, paler) edges, of the material `mat` with `edge` on the worn ones: the foot's
/// middle at `p`.
#[allow(clippy::too_many_arguments)]
pub fn plank(k: &mut Kit, mat: usize, edge: usize, p: V3, [x, y, z]: V3, turn: impl Into<Turn>, shift: f64) {
    k.at(p, turn, |k| {
        let c = 0.013_f64.min(y * 0.3).min(z * 0.2);
        let a = z / 2.0;
        let cut = [[-a + c, 0.0], [a - c, 0.0], [a, c], [a, y - c], [a - c, y], [-a + c, y], [-a, y - c], [-a, c]];
        let h = x / 2.0;
        let mut w = 0.0;
        for i in 0..8 {
            let ([z0, y0], [z1, y1]) = (cut[i], cut[(i + 1) % 8]);
            let l = (z1 - z0).hypot(y1 - y0);
            let pts = [[-h, y0, z0], [h, y0, z0], [h, y1, z1], [-h, y1, z1]];
            let uv = [[shift, w], [shift + x, w], [shift + x, w + l], [shift, w + l]];
            k.face("plank", if i & 1 == 1 { edge } else { mat }, &pts, Some(&uv));
            w += l;
        }
        for s in [-1.0, 1.0] {
            let mut end: Vec<V3> = cut.iter().map(|q| [s * h, q[1], q[0]]).collect();
            if s > 0.0 {
                end.reverse();
            }
            k.face("plank end", mat, &end, None);
        }
    });
}
