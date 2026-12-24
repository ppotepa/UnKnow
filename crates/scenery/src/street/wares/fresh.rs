//! Vegetables and fish.
use super::{flat, lump, pile, Stall};
use crate::goods::{blendc, fish, FISH};
use crate::street::parts::{kept, rope};
use crate::street::vessels::{bucket_at, Bucket};
use solid::math::{noise, whole, TAU};
use solid::mesh;
use solid::tex::{self, Rough};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, Stuff, TubeOpt};

/// Vegetables and fruit in boards with a lip, squashes on a rack behind.
pub(super) fn vegetables(k: &mut Kit, r: &mut Draw, s: &Stall) {
    let kinds = ["green", "carrot", "apple", "onion", "red", "turnip"];
    let a = whole(r.next() * 6.0) as usize;
    let c = s.cols;
    let wd = s.span / c as f64;
    for i in 0..=c {
        let back = i == c;
        let x = if back { 0.0 } else { -s.span / 2.0 + (i as f64 + 0.5) * wd };
        let what = kinds[(a + i) % 6];
        if back {
            k.block("rack", s.dk, [0.0, 1.04, s.zb + 0.1], [s.span, 0.04, 0.2], BoxOpt::default());
            for side in [-1.0, 1.0] {
                k.block("rack leg", s.dk, [side * (s.span / 2.0 - 0.04), s.y, s.zb + 0.1], [0.04, 0.19, 0.14], BoxOpt::default());
            }
            let n = s.n(8.0);
            for j in 0..n {
                let across = (n - 1).max(1) as f64;
                let bx = (j as f64 / across - 0.5) * (s.span - 0.2);
                let mat = if j & 1 == 1 { flat(k, "#c9a34a", "squash") } else { flat(k, "#b8622c", "pumpkin") };
                let ribs = |v: [f64; 3]| 1.0 + (v[0].atan2(v[2]) * 8.0).sin() * 0.06;
                k.ball("squash", mat, [bx, 1.08 + 0.085, s.zb + 0.1], [0.1, 0.085, 0.095], BallOpt { rows: 5, sides: 9, bump: Some(&ribs), ..BallOpt::default() });
            }
            continue;
        }
        k.at([x, s.y, 0.05], 0.0, |k| {
            let bw = wd - 0.04;
            for side in [-1.0, 1.0] {
                k.block("lip", s.w, [0.0, 0.0, side * 0.33], [bw, 0.07, 0.022], BoxOpt::default());
                k.block("lip", s.w, [side * (bw / 2.0 - 0.01), 0.0, 0.0], [0.018, 0.066, 0.63], BoxOpt::default());
            }
            if what == "carrot" {
                let mat = flat(k, "#c8682a", "carrot");
                let green = kept(k, "#5f7a3a", Stuff::Leaf, None, "ctop");
                pile(s.n(16.0), bw - 0.14, 0.5, 0.085, k, r, |k, r, [px, py, pz], j| {
                    let p = [px, 0.03 + py, pz - 0.08];
                    let far = px + r.within(-0.02, 0.02);
                    k.tube("carrot", mat, &[p, [far, p[1], p[2] + 0.17]], &[0.008, 0.032], TubeOpt { sides: 5, ..TubeOpt::default() });
                    if j % 2 != 0 {
                        k.face("top", green, &[[px, p[1], p[2] + 0.17], [px - 0.05, p[1] + 0.06, p[2] + 0.27], [px + 0.04, p[1] + 0.02, p[2] + 0.3]], None);
                    }
                });
            } else if what == "green" || what == "red" {
                let col = if what == "green" { "#6f9048" } else { "#73486e" };
                let speck = mesh::tex(|u, w, q| q.l += (noise(u * 30.0, w * 30.0) - 0.5) * 0.35);
                let mat = kept(k, col, Stuff::Leather, speck, &format!("cab{what}"));
                let leaf = kept(k, &blendc(col, "#c9d29a", 0.25), Stuff::Leaf, None, &format!("cl{what}"));
                pile(s.n(7.0), bw, 0.58, 0.18, k, r, |k, r, [px, py, pz], _| {
                    lump(k, mat, [px, 0.08 + py, pz], 0.085, 0.08, 5, 8);
                    let g = r.next() * TAU;
                    for e in [0.0, 2.6] {
                        let pts = [
                            [px + (g + e).sin() * 0.04, py + 0.005, pz + (g + e).cos() * 0.04],
                            [px + (g + e - 0.7).sin() * 0.11, py + 0.1, pz + (g + e - 0.7).cos() * 0.11],
                            [px + (g + e).sin() * 0.1, py + 0.15, pz + (g + e).cos() * 0.1],
                            [px + (g + e + 0.7).sin() * 0.11, py + 0.09, pz + (g + e + 0.7).cos() * 0.11],
                        ];
                        k.face("leaf", leaf, &pts, None);
                    }
                });
            } else {
                let (cols, rad) = match what {
                    "apple" => (["#a83a30", "#b4532f", "#c6a040"], 0.052),
                    "onion" => (["#c08a3c", "#a9702f", "#cfa257"], 0.05),
                    _ => (["#d9cdb4", "#8d5a82", "#d9cdb4"], 0.056),
                };
                let mut mats = [0; 3];
                for (j, c) in cols.into_iter().enumerate() {
                    mats[j] = flat(k, c, &format!("{what}{j}"));
                }
                let stalk = kept(k, "#5f7a3a", Stuff::Leaf, None, "ctop");
                pile(s.n(17.0), bw - 0.04, 0.56, rad * 2.05, k, r, |k, r, [px, py, pz], j| {
                    let tall = rad * if what == "turnip" { 1.15 } else { 0.92 };
                    lump(k, mats[(j + j / 3) % 3], [px, 0.03 + rad + py * 0.95, pz], rad, tall, 4, 6);
                    if j % 3 == 0 {
                        let tip = px + r.within(-0.04, 0.04);
                        let deep = pz + r.within(-0.03, 0.03);
                        let pts = [[px - 0.006, 0.03 + rad * 1.9 + py, pz], [px + 0.006, 0.03 + rad * 1.9 + py, pz], [tip, 0.08 + rad * 2.0 + py, deep]];
                        k.face("stalk", stalk, &pts, None);
                    }
                });
            }
        });
    }
}

/// Fish on sloping boards with fronds, more hung from a rod, buckets below.
pub(super) fn fish_stall(k: &mut Kit, r: &mut Draw, s: &Stall) {
    let c = s.cols;
    let wd = s.span / c as f64;
    let first = *r.of(&FISH);
    let second = *r.of(&FISH);
    let cols = [first, second];
    let leaf = kept(k, "#66773f", Stuff::Leaf, tex::rough(Rough { size: 0.03, much: 0.5, seed: 0.0 }), "fern");
    for i in 0..c {
        let x = -s.span / 2.0 + (i as f64 + 0.5) * wd;
        k.at([x, s.y + 0.07, 0.04], [9.0, 0.0, 0.0], |k| {
            let bw = wd - 0.035;
            k.block("board", s.w, [0.0, -0.02, 0.0], [bw, 0.02, 0.72], BoxOpt::default());
            for side in [-1.0, 1.0] {
                k.block("lip", s.w, [side * (bw / 2.0 - 0.01), 0.0, 0.0], [0.02, 0.045, 0.72], BoxOpt::default());
            }
            k.block("lip", s.w, [0.0, 0.0, 0.35], [bw - 0.04, 0.05, 0.02], BoxOpt::default());
            for j in 0..7 {
                let j = f64::from(j);
                let mut pts = [[0.0; 3]; 3];
                for (n, (lo, hi, up, deep)) in [(-0.45, 0.2, 0.001, 0.3), (-0.1, 0.1, 0.002, 0.32), (0.2, 0.45, 0.001, 0.3)].into_iter().enumerate() {
                    let px = r.within(lo, hi) * bw;
                    let pz = r.within(-deep, deep);
                    pts[n] = [px, up + j * 0.0004, pz];
                }
                k.face("frond", leaf, &pts, None);
            }
            for j in 0..s.n(6.0) {
                let odd = j % 2 != 0;
                let p = [if odd { 0.02 } else { -0.02 }, 0.004 + if j > 4 { 0.035 } else { 0.0 }, if j > 4 { -0.18 + (j as f64 - 5.0) * 0.22 } else { -0.27 + j as f64 * 0.13 }];
                let turn = r.within(-7.0, 7.0) + if odd { 180.0 } else { 0.0 };
                k.at(p, turn, |k| fish(k, r, (wd * 0.78).min(0.42), cols[i & 1], 0.5, true));
            }
        });
    }
    k.block("block", s.dk, [0.0, s.y, -0.37], [s.span, 0.04, 0.1], BoxOpt::default());
    let rod = s.hf - 0.2;
    k.beam("rod", s.dk, [-s.px, rod, s.zf], [s.px, rod, s.zf], 0.03, 0.03, BeamOpt::default());
    let n = s.n(6.0);
    for i in 0..n {
        let x = (i as f64 - (n - 1) as f64 / 2.0) * (s.span / n as f64).min(0.3);
        let mat = rope(k);
        k.tube("string", mat, &[[x, rod, s.zf + 0.03], [x, rod - 0.07, s.zf + 0.035]], &[0.005], TubeOpt { sides: 3, cap: false });
        k.at([x, rod - 0.21, s.zf + 0.04], [0.0, 0.0, 90.0], |k| {
            k.at([0.0; 3], [90.0, 0.0, 0.0], |k| fish(k, r, 0.3, cols[i & 1], 0.4, true));
        });
    }
    for side in [-1.0, 1.0] {
        let turn = r.next() * 360.0;
        k.at([side * s.px * 0.5, 0.33, -0.05], turn, |k| bucket_at(k, 0.15, 0.24, Bucket { col: "#74543a", water: true, up: false }));
    }
}
