//! The hearth: flags, jambs, a lintel, a hood or the breast of the chimney, and the crane with the kettle.
use super::fire::fire_part;
use super::parts::{bare, beam, bx, frust, goods_on, iron, lump, oak, planks, round_rod, rough, sides, stick, wd};
use super::G;
use crate::shapes::seed_or_one;
use crate::goods::blendc;
use crate::kinds::{range, Choice, Kind};
use solid::math::{fixed, hash, mix, V3};
use solid::tex::{self, Plaster, Stone, Wood};
use solid::{BoxOpt, Draw, Kit, Stuff, Turn, Val};

/// The depth of a hearth.
const DEEP: f64 = 0.68;

/// The materials of one hearth.
struct Mats {
    stones: [usize; 3],
    soot: usize,
    oak: usize,
    dark: usize,
    fe: usize,
    plaster: usize,
    pier: usize,
}

/// Which side of the hearth the crane stands on.
fn crane_side(seed: f64) -> f64 {
    let seed = seed_or_one(seed);
    if hash(seed * 5.7 + 1.3) < 0.5 {
        1.0
    } else {
        -1.0
    }
}

/// The materials, drawn in the order of the mock-up.
fn mats(k: &mut Kit, d: &Val, r: &mut Draw) -> Mats {
    let tint = *r.of(&["#8d8478", "#948779", "#857f76", "#968474"]);
    let stones = [("#6e6a66", 0.0), ("#a89880", 3.0), ("#8a7a70", 6.0)].map(|(to, seed)| rough(k, &blendc(tint, to, 0.4), Stuff::Stone, 0.09, 0.16, seed));
    let soot = rough(k, "#2b2320", Stuff::Stone, 0.07, 0.2, 7.0);
    let m = oak(k, r);
    let dark = wd(k, "#4c3629", Wood::default());
    let fe = iron(k);
    let plaster = if d.is("hood", "stone") {
        k.mat("#8b8378", Stuff::Plaster, tex::stone(Stone { long: 0.34, high: 0.2, uneven: 0.12, ..Stone::default() }))
    } else {
        let c = *r.of(&["#c2b294", "#b79a78", "#a9a08e", "#bd9a7c"]);
        k.mat(c, Stuff::Plaster, tex::plaster(Plaster { stains: 1.6, ..Plaster::default() }))
    };
    let seed = r.next() * 9.0;
    let pier = k.mat(tint, Stuff::Stone, tex::stone(Stone { long: 0.3, high: 0.2, gap: 0.016, ragged: 0.3, uneven: 0.13, seed, ..Stone::default() }));
    Mats { stones, soot, oak: m, dark, fe, plaster, pier }
}

/// The hearthstone, the back, the cheeks and the jambs.
fn walls(k: &mut Kit, r: &mut Draw, c: &Mats, w: f64) {
    let open = w - 0.44;
    let back = -DEEP / 2.0;
    // the hearthstone: flags side by side, proud of the jambs
    let mut x = -w / 2.0 - 0.04;
    while x < w / 2.0 + 0.03 {
        let wide = r.within(0.26, 0.46).min(w / 2.0 + 0.04 - x);
        let st = *r.of(&c.stones);
        let size = [wide - 0.012, 0.13 + r.within(-0.008, 0.008), DEEP + 0.1];
        k.block("flag", st, [x + wide / 2.0, 0.0, 0.05], size, BoxOpt { taper: [0.985, 0.985], ..BoxOpt::default() });
        x += wide;
    }
    bx(k, "back", c.soot, [0.0, 0.12, back + 0.06], [open + 0.06, 1.05, 0.09]);
    // the cheeks inside are black with soot
    for s in [-1.0, 1.0] {
        bx(k, "cheek", c.soot, [s * (open / 2.0 - 0.008), 0.125, back + 0.1 + (DEEP - 0.2) / 2.0], [0.02, 1.012, DEEP - 0.2]);
    }
    for s in [-1.0, 1.0] {
        let shift = BoxOpt { shift: s * 3.0, ..BoxOpt::default() };
        k.block("jamb", c.pier, [s * (w / 2.0 - 0.11), 0.125, back + 0.02 + (DEEP - 0.1) / 2.0], [0.235, 1.015, DEEP - 0.1], shift);
    }
}

/// The breast of the chimney of the house, with the things hung before it.
fn breast(k: &mut Kit, d: &Val, c: &Mats, w: f64) {
    let ch = d.at("ch").num_or(w - 0.5);
    let back = -DEEP / 2.0;
    let deep = 0.46 + ch / 2.0;
    let (z0, z1) = (back - 0.03, back - 0.025 + deep + 0.085);
    // one solid from the mantel to the underside of the chimney's lip, leaning out over the fire
    frust(k, "breast", c.plaster, 1.36, 1.534, [w + 0.02, 0.5, z0 + 0.25], [ch + 0.485, z1 - z0, (z0 + z1) / 2.0], 0.0);
    for [x, len] in [[-w / 2.0 + 0.1, 0.34], [w / 2.0 - 0.1, 0.28]] {
        stick(k, "hook", c.fe, [x, 1.2, DEEP / 2.0 - 0.05], [x, 1.2, DEEP / 2.0 + 0.01], 0.008, 0.008, 7);
        stick(k, "ladle", c.fe, [x, 1.2, DEEP / 2.0], [x, 1.2 - len, DEEP / 2.0], 0.008, 0.008, 7);
        k.ball("bowl", c.fe, [x, 1.19 - len, DEEP / 2.0], [0.05, 0.035, 0.035], lump(4, 8));
    }
}

/// A hood of its own with a band round it and things on its shelf.
fn hood(k: &mut Kit, r: &mut Draw, c: &Mats, w: f64, h: f64, tw: f64, rich: bool) {
    let back = -DEEP / 2.0;
    frust(k, "hood", c.plaster, 1.36, h - 0.004, [w + 0.02, DEEP - 0.16, back + (DEEP - 0.16) / 2.0 + 0.015], [w * tw, 0.34, back + 0.17 + 0.015], 0.0);
    if h - 1.36 > 0.7 {
        let y = 1.36 + (h - 1.36) * 0.55;
        let t = 0.55;
        let p: V3 = [0.0, y, back + (DEEP - 0.16) * (1.0 - t) / 2.0 + 0.17 * t + 0.015];
        bx(k, "band", c.dark, p, [mix(w + 0.02, w * tw, t) + 0.05, 0.07, mix(DEEP - 0.16, 0.34, t) + 0.05]);
    }
    let hz = back + (DEEP - 0.16) + 0.05;
    goods_on(k, "jug", [-w * 0.4, 1.36, hz], 40.0, r);
    let crock = bare(k, "#8a6a4c", Stuff::Stone);
    k.lathe("crock", crock, [w * 0.38, 1.36, hz], &[[0.0, 0.0], [0.055, 0.0], [0.075, 0.07], [0.045, 0.13], [0.058, 0.15], [0.0, 0.15]], sides(9));
    if rich {
        let turn = r.next() * 360.0;
        goods_on(k, "mug", [w * 0.16, 1.36, hz + 0.02], turn, r);
    }
}

/// The dogs, the crane with the kettle and the irons leaning on a jamb.
fn irons(k: &mut Kit, d: &Val, c: &Mats, w: f64) {
    let fe = c.fe;
    let open = w - 0.44;
    for s in [-1.0, 1.0] {
        let x = s * open * 0.3;
        beam(k, "dog", fe, [x, 0.19, -0.2], [x, 0.19, 0.18], 0.025, 0.025);
        beam(k, "dog", fe, [x, 0.13, 0.17], [x, 0.34, 0.19], 0.028, 0.028);
        k.ball("knob", fe, [x, 0.36, 0.19], [0.028; 3], lump(4, 7));
    }
    // the crane with the kettle, swung to one side of the flames
    let s = crane_side(d.n("seed"));
    let (px, kx) = (s * (open / 2.0 - 0.05), s * open * 0.2);
    beam(k, "crane", fe, [px, 0.14, -0.18], [px, 1.04, -0.18], 0.032, 0.032);
    beam(k, "arm", fe, [px, 0.98, -0.18], [kx, 0.99, 0.04], 0.026, 0.026);
    beam(k, "brace", fe, [px, 0.74, -0.18], [mix(px, kx, 0.6), 0.97, -0.05], 0.018, 0.018);
    k.tube("chain", fe, &[[kx, 0.98, 0.04], [kx, 0.74, 0.04]], &[0.008], round_rod(5));
    // fire irons leaning on the front of a jamb
    let tx = -s * (w / 2.0 - 0.11);
    stick(k, "poker", fe, [tx + s * 0.04, 0.14, 0.42], [tx, 0.98, DEEP / 2.0 - 0.07], 0.011, 0.011, 7);
    stick(k, "peel", fe, [tx - s * 0.06, 0.14, 0.41], [tx - s * 0.03, 0.88, DEEP / 2.0 - 0.07], 0.01, 0.01, 7);
    bx(k, "blade", fe, [tx - s * 0.06, 0.135, 0.42], [0.09, 0.13, 0.012]);
}

/// A hearth with its hood or the breast of the chimney.
fn hearth(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (w, h) = (d.n("wide"), d.n("high"));
    let rich = d.n("wealth") > 65.0;
    let c = mats(k, d, r);
    walls(k, r, &c, w);
    let lin = r.is(0.35);
    let tw = r.within(0.44, 0.7);
    if lin {
        k.block("lintel", c.pier, [0.0, 1.135, 0.0], [w + 0.1, 0.175, DEEP - 0.04], BoxOpt { taper: [1.0, 0.98], ..BoxOpt::default() });
    } else {
        let turn = Turn::Y(r.within(-0.5, 0.5));
        k.block("lintel", c.dark, [0.0, 1.135, 0.0], [w + 0.1, 0.175, DEEP - 0.04], BoxOpt { turn, taper: [0.99, 0.97], ..BoxOpt::default() });
    }
    planks(k, "mantel", c.oak, [0.0, 1.31, 0.01], [w + 0.11, 0.05, DEEP], 3, r, 0.008);
    if d.is("meets", "chimney of the house") {
        breast(k, d, &c, w);
    } else {
        hood(k, r, &c, w, h, tw, rich);
    }
    irons(k, d, &c, w);
}

/// The fire that lives in a hearth.
fn parts(t: &Val) -> Vec<Val> {
    let open = t.at("wide").num_or(1.4) - 0.44;
    let mut more = Val::map();
    more.set("of", "hearth")
        .set("wide", fixed(open * 0.88, 2))
        .set("much", 1.0)
        .set("pot", "yes")
        .set("px", fixed(crane_side(t.n("seed")) * open * 0.2, 3));
    vec![fire_part(t, [0.0, 0.14, -0.05], &more)]
}

/// Adds the hearth.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(Kind {
        name: "hearth",
        label: "Hearth",
        group: G,
        range: vec![
            range("wide", "Width", 1.4, 1.0, 1.8, 0.05),
            range("high", "Up to the ceiling", 2.6, 2.2, 3.2, 0.05),
            range("wealth", "Wealth", 45.0, 0.0, 100.0, 1.0),
        ],
        choose: vec![
            Choice::new("lit", "Lit", &["yes", "no"]),
            Choice::new("hood", "Hood", &["plaster", "stone"]),
            Choice::new("meets", "Above", &["own hood", "chimney of the house"]),
        ],
        make: hearth,
        parts: Some(parts),
    });
}
