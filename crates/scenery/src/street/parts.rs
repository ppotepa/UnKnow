//! Materials used all over the street, and the round pieces made of them.
use crate::goods::{blendc, goods, grain, m};
use solid::math::{add, cross, fixed, mul, noise, sub, unit, TAU, V3};
use solid::mesh::{self, Tex};
use solid::tex::{self, seen_at, Rough, Thatch, Wood};
use solid::{Draw, Kit, LatheOpt, More, Stuff, TubeOpt, Val};

/// The colours of the woods, by name.
pub(crate) const WOODS: [(&str, &str); 4] = [("oak", "#8a6340"), ("pine", "#a98258"), ("weathered", "#8b7a66"), ("dark", "#66482f")];

/// What a description asks for, drawn from `list` when it says `any`.
pub(crate) fn pick<'a>(r: &mut Draw, v: &'a str, list: &[&'a str]) -> &'a str {
    if v == "any" {
        r.of(list)
    } else {
        v
    }
}
/// The colour of a wood by its name; anything else is a colour already.
pub(crate) fn wood_colour(tone: &str) -> &str {
    WOODS.iter().find(|w| w.0 == tone).map_or(tone, |w| w.1)
}
/// The colour of a wood that has greyed with `age`.
fn aged(tone: &str, age: f64) -> String {
    blendc(wood_colour(tone), "#857c6c", age * 0.7)
}
/// A material without a texture of its own choosing beyond `tex`, shared by colour, surface and key.
pub(crate) fn kept(k: &mut Kit, color: &str, kind: Stuff, tex: impl Into<Option<Tex>>, key: &str) -> usize {
    m(k, color, kind, tex, key, More::default())
}
/// Wood of a tone (a name of [`WOODS`] or a colour), greyed with `age`.
pub(crate) fn wood(k: &mut Kit, tone: &str, age: f64) -> usize {
    let col = aged(tone, age);
    let seed = f64::from(col.as_bytes()[2]);
    kept(k, &col, Stuff::Wood, grain(seed), "w")
}
/// The paler wood of a worn edge.
pub(crate) fn worn(k: &mut Kit, tone: &str, age: f64) -> usize {
    let col = blendc(&aged(tone, age), "#dcc59c", 0.34);
    wood(k, &col, 0.0)
}
/// Boards standing upright: the grain goes up.
pub(crate) fn staves(k: &mut Kit, col: &str, wide: f64, seed: f64) -> usize {
    let o = Wood { board: wide, grain: 1.5, uneven: 0.16, seed, ..Wood::default() };
    kept(k, col, Stuff::Wood, mesh::tex(move |u, w, q| tex::wood_at(&o, w, u, q)), &format!("st{wide}{seed}"))
}
/// The iron of hoops and fittings.
pub(crate) fn iron(k: &mut Kit) -> usize {
    kept(k, "#59585a", Stuff::Metal, None, "iron")
}
/// Rough stone, one of four shades.
pub(crate) fn stone(k: &mut Kit, i: usize) -> usize {
    let col = ["#958e80", "#857e72", "#a39a88", "#7d7a70"][i];
    kept(k, col, Stuff::Stone, tex::rough(Rough { size: 0.11, much: 0.3, seed: (i * 7) as f64 }), "s")
}
/// Twisted rope.
pub(crate) fn rope(k: &mut Kit) -> usize {
    let twist = mesh::tex(|u, w, q| {
        if ((u * 45.0 + w * 40.0) % 1.0 + 1.0) % 1.0 < 0.3 && q.px < 0.01 {
            q.l -= 0.2;
        }
    });
    kept(k, "#a08a5e", Stuff::Cloth, twist, "rope")
}
/// Straw.
pub(crate) fn straw(k: &mut Kit) -> usize {
    kept(k, "#bd9d54", Stuff::Cloth, tex::thatch(Thatch { rows: 0.22, seed: 3.0 }), "straw")
}
/// Standing water.
pub(crate) fn water(k: &mut Kit) -> usize {
    let ripple = mesh::tex(|u, w, q| q.l += (noise(u * 9.0, w * 14.0) - 0.5) * 0.2);
    kept(k, "#435a5e", Stuff::Water, ripple, "water")
}
/// A flat disc of `n` corners, its middle at (x, y, z).
#[allow(clippy::too_many_arguments)]
pub(crate) fn disc(k: &mut Kit, name: &str, mat: usize, y: f64, big: f64, n: usize, x: f64, z: f64) {
    let angle = |i: usize| i as f64 / n as f64 * TAU;
    let pts: Vec<V3> = (0..n).map(|i| [x + angle(i).sin() * big, y, z + angle(i).cos() * big]).collect();
    let uv: Vec<[f64; 2]> = (0..n).map(|i| [angle(i).sin() * big, angle(i).cos() * big]).collect();
    k.face(name, mat, &pts, Some(&uv));
}
/// An iron hoop round a cask at height `y`.
pub(crate) fn hoop(k: &mut Kit, y: f64, big: f64, h: f64, sides: usize) {
    let mat = iron(k);
    let profile = [[big - 0.004, 0.0], [big + 0.008, 0.0], [big + 0.008, h], [big - 0.004, h]];
    k.lathe("hoop", mat, [0.0, y, 0.0], &profile, LatheOpt { sides, ..LatheOpt::default() });
}
/// A round log from `a` to `b`: bark around, rings on both ends.
pub(crate) fn log(k: &mut Kit, a: V3, b: V3, big: f64, sides: usize, bark_col: &str) {
    let rough = mesh::tex(|u, w, q| q.l += (noise(u * 9.0, w * 70.0) - 0.5) * 0.4 * seen_at(0.03, q.px) + (noise(u * 3.0, w * 14.0) - 0.5) * 0.2);
    let bark = kept(k, bark_col, Stuff::Bark, rough, "bark");
    let rings = mesh::tex(move |u, w, q| {
        let d = u.hypot(w);
        if (d / 0.02 % 1.0) < 0.3 && q.px < 0.007 {
            q.l -= 0.18;
        }
        if d > big * 0.86 {
            q.l -= 0.3;
        } else {
            q.l += (noise(u * 60.0, w * 60.0) - 0.5) * 0.2;
        }
    });
    let cut = kept(k, "#c19a68", Stuff::Wood, rings, &format!("cut{:.2}", fixed(big, 2)));
    let t = unit(sub(b, a));
    let s = unit(cross(t, if t[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
    let n = cross(t, s);
    k.tube("log", bark, &[a, b], &[big], TubeOpt { sides, cap: false });
    for (p, e) in [(a, -1.0), (b, 1.0)] {
        let (mut pts, mut uv) = (Vec::new(), Vec::new());
        for i in 0..sides {
            let g = e * i as f64 / sides as f64 * TAU;
            let (x, y) = (g.cos() * big, g.sin() * big);
            pts.push(add(p, add(mul(s, x), mul(n, y))));
            uv.push([x, y]);
        }
        k.face("end", cut, &pts, Some(&uv));
    }
}
/// A spoked wheel standing in the x-y plane, its axle along z, centre at the origin.
pub(crate) fn wheel(k: &mut Kit, big: f64, spokes: usize, tone: &str) {
    let w = wood(k, tone, 0.3);
    let t = big * 0.13;
    k.at([0.0; 3], [90.0, 0.0, 0.0], |k| {
        let rim = [[big - t, -0.032], [big, -0.032], [big, 0.032], [big - t, 0.032], [big - t, -0.032]];
        k.lathe("rim", w, [0.0; 3], &rim, LatheOpt { sides: 20, ..LatheOpt::default() });
        let mat = iron(k);
        let tyre = [[big - 0.003, -0.024], [big + 0.014, -0.024], [big + 0.014, 0.024], [big - 0.003, 0.024]];
        k.lathe("tyre", mat, [0.0; 3], &tyre, LatheOpt { sides: 20, ..LatheOpt::default() });
        let hub = [[0.0, -0.085], [big * 0.11, -0.085], [big * 0.17, -0.04], [big * 0.17, 0.04], [big * 0.11, 0.085], [0.0, 0.085]];
        k.lathe("hub", w, [0.0; 3], &hub, LatheOpt { sides: 10, ..LatheOpt::default() });
        let mat = iron(k);
        let pin = [[0.0, -0.105], [big * 0.05, -0.1], [big * 0.05, 0.1], [0.0, 0.105]];
        k.lathe("pin", mat, [0.0; 3], &pin, LatheOpt { sides: 8, ..LatheOpt::default() });
    });
    for i in 0..spokes {
        let a = (i as f64 + 0.5) / spokes as f64 * TAU;
        let ends = [[a.cos() * big * 0.14, a.sin() * big * 0.14, 0.0], [a.cos() * (big - t * 0.8), a.sin() * (big - t * 0.8), 0.0]];
        k.tube("spoke", w, &ends, &[big * 0.045, big * 0.034], TubeOpt { sides: 5, cap: false });
    }
}
/// A loaf of the small goods, turned and baked as it comes.
#[allow(dead_code)] // for the kinds of the second half
pub(crate) fn loaves(k: &mut Kit, r: &mut Draw, p: V3) {
    let turn = r.within(-35.0, 35.0) + if r.is(0.5) { 90.0 } else { 0.0 };
    let size = r.within(0.8, 1.0);
    let cuts = if r.is(0.5) { 3.0 } else { 2.0 };
    let bake = r.within(30.0, 80.0);
    let mut o = Val::map();
    o.set("size", size).set("cuts", cuts).set("shape", "any").set("bake", bake);
    goods(k, "loaf", p, turn, Some(r), &o);
}
