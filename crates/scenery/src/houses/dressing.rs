//! A climbing plant and what hangs or stands by a wall.
use super::parts::{heap, slab, Face};
use solid::math::TAU;
use solid::tex::{self as t, Rough};
use solid::{BeamOpt, Draw, Kit, LatheOpt, Stuff, TubeOpt};

/// A climbing plant: stems up the wall, leaves by the season.
pub(super) fn climber(k: &mut Kit, c: &Face, rnd: &mut Draw, x: f64, top: f64) {
    let z = c.proud + 0.055;
    let open = |u: f64, v: f64| c.holes.iter().any(|h| u > h.x0 - 0.12 && u < h.x1 + 0.12 && v > h.y0 - 0.15 && v < h.y1 + 0.15);
    let green = match c.season {
        "autumn" => ["#a4502f", "#b98a3c", "#7d6a35"],
        "spring" => ["#7f9450", "#6d8446", "#c59aa0"],
        _ => ["#56703c", "#687f42", "#4a6038"],
    };
    let mats = green.map(|g| k.mat(g, Stuff::Leaf, None));
    let stem = k.mat("#5b4a38", Stuff::Wood, None);
    for s in 0..4 {
        let sf = f64::from(s);
        let mut pts = vec![[x + (sf - 1.5) * 0.09, 0.0, z]];
        let mut u = pts[0][0];
        let lean = (sf - 1.5) * 0.17;
        let mut v = 0.3;
        while v < top * (1.0 - 0.16 * (sf - 1.0).abs()) {
            let to = u + lean * 0.5 + rnd.within(-0.13, 0.13);
            if open(to, v) {
                break;
            }
            u = to;
            pts.push([u, v, z - 0.02 + rnd.next() * 0.02]);
            v += 0.28;
        }
        if pts.len() < 3 {
            continue;
        }
        let radii: Vec<f64> = (0..pts.len()).map(|i| 0.024 * (1.0 - i as f64 / pts.len() as f64 * 0.75)).collect();
        k.tube("stem", stem, &pts, &radii, TubeOpt { sides: 4, cap: false });
        for &[u0, v0, _] in &pts[1..] {
            let count = if c.season == "winter" {
                0
            } else if c.walls == "log" {
                8
            } else {
                12
            };
            for _ in 0..count {
                let a = u0 + rnd.within(-0.24, 0.24);
                let b = v0 + rnd.within(-0.2, 0.2);
                let r = 0.045 + rnd.next() * 0.035;
                let g = rnd.next() * TAU;
                let (q, w) = (g.cos() * r, g.sin() * r);
                let d = z + rnd.next() * 0.07;
                if open(a, b) || b < 0.06 {
                    continue;
                }
                let pts = [[a + q, b + w, d], [a - w * 0.7, b + q * 0.7, d + 0.02], [a - q, b - w, d + 0.005], [a + w * 0.7, b - q * 0.7, d - 0.012]];
                k.face("ivy leaf", *rnd.of(&mats), &pts, None);
            }
        }
    }
}

/// What hangs or stands by a wall: a rain butt, herbs drying, a coil of rope, a bucket on a hook.
pub(super) fn by_wall(k: &mut Kit, c: &Face, rnd: &mut Draw, x: f64, what: &str) {
    let (proud, y0, m) = (c.proud, c.y0, c.m);
    let z = proud;
    if what == "butt" {
        let cz = z + 0.33;
        let wood = m.plank[1];
        slab(k, "butt stone", m.foot, x - 0.24, x + 0.24, 0.0, 0.09, cz - 0.24, cz + 0.24);
        let profile = [[0.0, 0.0], [0.22, 0.0], [0.27, 0.3], [0.25, 0.68], [0.225, 0.68], [0.22, 0.62], [0.0, 0.62]];
        k.lathe("butt", wood, [x, 0.085, cz], &profile, LatheOpt { sides: 11, ..LatheOpt::default() });
        for y in [0.14, 0.56] {
            let low = y < 0.3;
            let ring = [[0.256 + if low { 0.0 } else { 0.003 }, 0.0], [0.268 + if low { 0.0 } else { -0.002 }, 0.035]];
            k.lathe("hoop", m.iron, [x, 0.085 + y, cz], &ring, LatheOpt { sides: 11, ..LatheOpt::default() });
        }
        if c.season == "winter" {
            heap(k, m.snow, x, 0.71, cz, 0.19, 0.06, 0.19);
        }
        return;
    }
    let y = (y0 + 1.6).max(1.75);
    k.beam("hook", m.iron, [x, y, z - 0.02], [x, y, z + 0.12], 0.025, 0.025, BeamOpt::default());
    if what == "herbs" {
        let col = *rnd.of(&["#7c7f4e", "#8b7a4c", "#6f7a58"]);
        let herb = k.mat(col, Stuff::Leaf, t::rough(Rough { size: 0.03, much: 0.3, ..Rough::default() }));
        for d in [-0.09f64, 0.0, 0.09] {
            k.tube("twine", m.dark, &[[x, y, z + 0.09], [x + d, y - 0.16, z + 0.09]], &[0.007], TubeOpt { sides: 3, cap: false });
            let profile = [[0.0, 0.0], [0.06, 0.04], [0.045, 0.18], [0.012, 0.27], [0.0, 0.27]];
            k.lathe("bunch", herb, [x + d, y - 0.42 - d.abs(), z + 0.09], &profile, LatheOpt { sides: 7, ..LatheOpt::default() });
        }
    } else if what == "rope" {
        let rope = k.mat("#a08a62", Stuff::Cloth, None);
        for r in 0..3 {
            let rf = f64::from(r);
            let ring: Vec<[f64; 3]> = (0..=12)
                .map(|i| {
                    let g = f64::from(i) / 12.0 * TAU;
                    [x + g.sin() * (0.14 + rf * 0.012), y - 0.17 + g.cos() * 0.18, z + 0.035 + rf * 0.024]
                })
                .collect();
            k.tube("rope", rope, &ring, &[0.016], TubeOpt { sides: 4, cap: false });
        }
    } else {
        let bail = [[x - 0.12, y - 0.24, z + 0.1], [x, y, z + 0.1], [x + 0.12, y - 0.24, z + 0.1]];
        k.tube("bail", m.iron, &bail, &[0.009], TubeOpt { sides: 4, cap: false });
        let profile = [[0.0, 0.0], [0.1, 0.0], [0.13, 0.25], [0.11, 0.25], [0.0, 0.22]];
        k.lathe("bucket", m.plank[2], [x, y - 0.48, z + 0.13], &profile, LatheOpt { sides: 10, ..LatheOpt::default() });
    }
}
