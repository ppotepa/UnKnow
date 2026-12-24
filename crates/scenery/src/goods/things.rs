//! Books and bolts of cloth.
use super::{blendc, m as kept, skin};
use solid::math::{clamp, ease, noise, whole, TAU, V3};
use solid::mesh;
use solid::tex::seen_at;
use solid::{BoxOpt, Draw, Kit, More, SheetOpt, Stuff, TubeOpt, Val};
use std::f64::consts::PI;

/// The dyes of cloth, each with its colour.
pub const DYES: [(&str, &str); 6] = [("red", "#9a463c"), ("blue", "#46648a"), ("ochre", "#b4863c"), ("green", "#5d7652"), ("plum", "#6e4a68"), ("undyed", "#c6b596")];

/// Books lying one on another: covers round a block of pages, a round spine with raised bands.
pub(super) fn book(k: &mut Kit, d: &Val, r: &mut Draw) {
    let count = d.n("count");
    let mut y = 0.0;
    let mut i = 0.0;
    while i < count {
        let w = 0.21 * d.n("size") * r.within(0.82, 1.05);
        let dp = 0.15 * d.n("size") * r.within(0.85, 1.05);
        let t = d.n("thick") * if count > 1.0 { r.within(0.6, 1.25) } else { 1.0 };
        let c = 0.007_f64.min(t * 0.18);
        let sort = if d.is("colour", "any") || (i != 0.0 && r.is(0.6)) { *r.of(&["brown", "brown", "red", "green", "blue"]) } else { d.s("colour") };
        let col = match sort {
            "brown" => "#6e4a32",
            "red" => "#853f34",
            "green" => "#4f6248",
            _ => "#415672",
        };
        let cover = kept(k, col, Stuff::Leather, skin(6.0, 0.18, 0.02), "cover", More::default());
        let lines = mesh::tex(|_, v, q| {
            if q.px < 0.004 && (v / 0.004 % 1.0) < 0.35 {
                q.l -= 0.12;
            }
        });
        let page = kept(k, "#d6c8a4", Stuff::Paper, lines, "pages", More::default());
        let gilt = kept(k, "#b99a55", Stuff::Metal, None, "gilt", More::default());
        let x = r.within(-0.012, 0.012);
        let z = r.within(-0.012, 0.012);
        let turn = r.within(-16.0, 16.0);
        let last = i == count - 1.0;
        k.at([x, y, z], turn, |k| {
            for up in [0.0, t - c] {
                k.block("cover", cover, [0.0, up, 0.0], [w, c, dp], BoxOpt::default());
            }
            k.block("pages", page, [-0.001, c, 0.0], [w - 0.008, t - 2.0 * c, dp - 0.012], BoxOpt::default());
            let sp = |s: f64| {
                let a = (s - 0.5) * PI;
                [-w / 2.0 - a.cos() * t * 0.22, t / 2.0 + a.sin() * t / 2.0]
            };
            let round_back = |s: f64, q: f64| {
                let [x, h] = sp(s);
                [x, h, (q - 0.5) * dp]
            };
            k.sheet("spine", cover, 6, 1, round_back, SheetOpt::default());
            for q in [-1.0, 1.0] {
                let end: Vec<V3> = (0..7)
                    .map(|j| {
                        let [x, h] = sp(f64::from(j) / 6.0);
                        [x, h, q * dp / 2.0]
                    })
                    .collect();
                k.face("spine end", cover, &end, None);
            }
            for z in [-0.3, 0.3] {
                let mat = if r.is(0.5) { gilt } else { cover };
                let band: Vec<V3> = (0..5)
                    .map(|j| {
                        let [x, h] = sp(0.04 + f64::from(j) * 0.23);
                        [x - 0.0015, h, z * dp]
                    })
                    .collect();
                k.tube("band", mat, &band, &[0.0028], TubeOpt { sides: 5, ..TubeOpt::default() });
            }
            if last && r.is(0.7) {
                for sx in [-1.0, 1.0] {
                    for sz in [-1.0, 1.0] {
                        k.block("corner", gilt, [sx * (w / 2.0 - 0.014), t - 0.002, sz * (dp / 2.0 - 0.014)], [0.022, 0.004, 0.022], BoxOpt::default());
                    }
                }
            }
            if r.is(0.5) {
                let ribbon = kept(k, "#9a463c", Stuff::Cloth, None, "ribbon", More::default());
                let pts = [[w / 2.0 - 0.012, t / 2.0, 0.012], [w / 2.0 - 0.012, t / 2.0, 0.03], [w / 2.0 + 0.012, 0.002 - y, 0.04], [w / 2.0 + 0.012, 0.002 - y, 0.02]];
                k.face("ribbon", ribbon, &pts, None);
            }
        });
        y += t + 0.0005;
        i += 1.0;
    }
}

/// A bolt of cloth: rolled on its side, the end of the stuff hanging loose in front.
pub(super) fn cloth(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long");
    let big = d.n("thick") / 2.0;
    let name = if d.is("colour", "any") { r.of(&DYES).0 } else { d.s("colour") };
    let pat = if d.is("pattern", "any") { r.of(&["plain", "plain", "striped", "checked"]).to_string() } else { d.s("pattern").to_string() };
    let col = DYES.iter().find(|(n, _)| *n == name).map_or("", |p| p.1);
    let s0 = whole(r.next() * 9.0) as f64;
    let stripe = blendc(col, if name == "undyed" { "#6e5540" } else { "#e2d4b0" }, 0.6);
    let other = kept(k, &stripe, Stuff::Cloth, None, &format!("stripe{name}"), More::default());
    let key = format!("bolt{pat}{name}");
    let weave = mesh::tex(move |u, w, q| {
        let a = (u / 0.045).floor() as i64 & 1 != 0;
        let b = (w / 0.045).floor() as i64 & 1 != 0;
        if pat == "striped" && a && (u / 0.045 % 1.0) < 0.55 {
            q.m = other;
        }
        if pat == "checked" && a && b {
            q.m = other;
        } else if pat == "checked" && (a || b) {
            q.l -= 0.14;
        }
        q.l += (noise(u * 7.0 + s0, w * 7.0) - 0.5) * 0.14 + (noise(u * 90.0, w * 90.0) - 0.5) * 0.12 * seen_at(0.012, q.px);
    });
    let stuff = kept(k, col, Stuff::Cloth, weave, &key, More::default());
    let rings = mesh::tex(|x, y, q| {
        let ra = x.hypot(y);
        let a = y.atan2(x);
        let v = (ra / 0.014 - a / TAU + 8.0) % 1.0;
        if v < 0.28 && q.px < 0.006 {
            q.l -= 0.25;
        } else {
            q.l += 0.04;
        }
    });
    let end = kept(k, col, Stuff::Cloth, rings, &format!("end{name}"), More::default());
    let core = kept(k, "#9a7a52", Stuff::Wood, None, "core", More::default());
    let n = 14_u32;
    let squash = 0.86;
    let roll = |s: f64, t: f64| {
        let x = (s - 0.5) * long;
        let a = t * TAU;
        let sag = 1.0 + (noise(s * 7.0 + s0, t * 9.0) - 0.5) * 0.07;
        [x, big * squash + a.cos() * big * squash * sag, a.sin() * big * sag]
    };
    let roll_uv = |s: f64, t: f64| [s * long, t * TAU * big];
    k.sheet("roll", stuff, 4, n as usize, roll, SheetOpt { uv: Some(&roll_uv), closed: true, out: None });
    for e in [-1.0, 1.0] {
        let ring: Vec<V3> = (0..n)
            .map(|i| {
                let a = e * f64::from(i) / f64::from(n) * TAU;
                [e * long / 2.0, big * squash + a.cos() * big * squash * 0.99, a.sin() * big * 0.99]
            })
            .collect();
        let uv: Vec<[f64; 2]> = ring.iter().map(|p| [p[2], p[1] - big * squash]).collect();
        k.face("roll end", end, &ring, Some(&uv));
        k.block("core", core, [e * (long / 2.0 + 0.006), big * squash - 0.012, 0.0], [0.012, 0.024, 0.05], BoxOpt::default());
    }
    let loose = d.n("loose");
    if loose > 0.02 {
        let flap = |s: f64, t: f64| {
            let x = (t - 0.5) * (long - 0.012) * (1.0 - 0.18 * ease(s));
            let lay = clamp((s - 0.45) / 0.55, 0.0, 1.0);
            let a = clamp(s / 0.45, 0.0, 1.0) * PI * 0.55;
            let wave = (t * 23.0 + s0 + (t * 7.0).sin() * 2.0).sin() * 0.018 * clamp(s * 1.6 - 0.3, 0.0, 1.0);
            // off the top of the roll, down its front and out on the table
            if s < 0.45 {
                return [x, big * squash * (1.0 + a.cos() * 1.04) + wave.abs() * 0.5, a.sin() * big * 1.05 + wave.abs() * 0.5];
            }
            let y0 = big * squash * (1.0 + (PI * 0.55).cos() * 1.04);
            let z0 = (PI * 0.55).sin() * big * 1.05;
            [x, (y0 * (1.0 - ease(clamp(lay * 1.6, 0.0, 1.0)))).max(0.004) + wave.abs(), z0 + loose * lay + wave]
        };
        let flap_uv = |s: f64, t: f64| [t * long, s * (big * 2.0 + loose)];
        k.sheet("loose", stuff, 8, 9, flap, SheetOpt { uv: Some(&flap_uv), ..SheetOpt::default() });
    }
}
