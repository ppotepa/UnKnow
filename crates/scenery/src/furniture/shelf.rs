//! The open shelf with crockery, books, stores, tools, cloth or bread.
use super::parts::{beam, beam_up, bx, cloth, goods_on, iron, oak, planks, round_rod, sides, soft, stick, turned, wd, bare};
use super::piece;
use crate::kinds::{range, Choice, Kind};
use solid::math::{round, whole, V3};
use solid::tex::Wood;
use solid::{Draw, Kit, Stuff, Val};

/// The profile of an earthen crock of the radius `rad` and height `h`.
fn crock_shape(rad: f64, h: f64) -> [[f64; 2]; 7] {
    [[0.0, 0.0], [rad * 0.75, 0.0], [rad, h * 0.42], [rad * 0.9, h * 0.8], [rad * 0.6, h * 0.9], [rad * 0.72, h], [0.0, h * 1.02]]
}

/// A crock of one of the colours of clay.
fn crock(k: &mut Kit, r: &mut Draw, p: V3) {
    let rad = r.within(0.055, 0.09);
    let h = r.within(0.12, 0.22);
    let colour = *r.of(&["#9a6a46", "#7c6a52", "#5f6a5a", "#b39a74", "#53677a"]);
    let c = bare(k, colour, Stuff::Stone);
    k.lathe("crock", c, p, &crock_shape(rad, h), sides(7));
}

/// One thing of the crockery; gives the width it takes.
fn crockery(k: &mut Kit, r: &mut Draw, [x, yy, z]: V3) -> f64 {
    let what = *r.of(&["jug", "mug", "plate", "mug", "bottle", "crock", "crock"]);
    // no candles here: each would be one more lamp
    if what == "plate" {
        let turn = r.next() * 360.0;
        goods_on(k, "plate", [x, yy, z], turn, r);
        if r.is(0.5) {
            let turn = r.next() * 360.0;
            goods_on(k, "plate", [x, yy + 0.035, z], turn, r);
        }
        0.26
    } else {
        if what == "crock" {
            crock(k, r, [x, yy, z]);
        } else {
            let turn = r.within(-60.0, 60.0);
            goods_on(k, what, [x, yy, z], turn, r);
        }
        0.2
    }
}

/// One book, or a thing standing between the books; gives the width it takes.
fn books(k: &mut Kit, r: &mut Draw, [x, yy, z]: V3) -> f64 {
    if r.is(0.7) {
        let colour = *r.of(&["#6e342c", "#33475c", "#4c5638", "#7a5a30", "#c4b490"]);
        let c = cloth(k, colour);
        let w = r.within(0.035, 0.065);
        let h = r.within(0.2, 0.28);
        let lean = if r.is(0.12) { r.within(8.0, 16.0) } else { 0.0 };
        k.at([x + w / 2.0, yy - 0.003, z], [0.0, 0.0, lean], |k| {
            bx(k, "book", c, [0.0; 3], [w, h, 0.19]);
            let pages = cloth(k, "#d8ccaa");
            bx(k, "pages", pages, [0.0, h, 0.008], [w * 0.6, 0.006, 0.17]);
        });
        w + if lean != 0.0 { 0.06 } else { 0.004 }
    } else {
        let what = *r.of(&["book", "mug", "jug"]);
        let turn = r.within(-30.0, 30.0);
        goods_on(k, what, [x, yy, z], turn, r);
        0.24
    }
}

/// A hammer, tongs or a pot.
fn tools(k: &mut Kit, r: &mut Draw, m: usize, [x, yy, z]: V3) -> f64 {
    let fe = iron(k);
    let t = whole(r.next() * 3.0);
    if t == 0 {
        stick(k, "haft", m, [x - 0.08, yy + 0.02, z - 0.06], [x + 0.08, yy + 0.02, z + 0.08], 0.016, 0.016, 7);
        k.block("head", fe, [x + 0.08, yy, z + 0.08], [0.1, 0.055, 0.05], turned(40.0, 0.0));
    } else if t == 1 {
        for s in [-1.0, 1.0] {
            let pts = [[x - 0.09, yy + 0.008, z + s * 0.06], [x, yy + 0.008 + (s + 1.0) * 0.004, z - s * 0.01], [x + 0.09, yy + 0.008, z - s * 0.025]];
            k.tube("tongs", fe, &pts, &[0.009], round_rod(5));
        }
    } else {
        k.lathe("pot", fe, [x, yy, z], &[[0.0, 0.0], [0.08, 0.0], [0.095, 0.07], [0.07, 0.13], [0.078, 0.145], [0.06, 0.145]], sides(10));
    }
    0.24
}

/// Folded cloth or a bolt of it.
fn linen(k: &mut Kit, r: &mut Draw, [x, yy, _]: V3) -> f64 {
    let colour = *r.of(&["#8e4c42", "#4c6584", "#a4813f", "#5c7050", "#c9bb98", "#6c4f6e"]);
    let c = cloth(k, colour);
    if r.is(0.5) {
        for j in 0..3 {
            let px = x + r.within(-0.008, 0.008);
            let turn = r.within(-3.0, 3.0);
            k.block("fold", c, [px, yy + f64::from(j) * 0.045, 0.0], [0.17, 0.04, 0.22], turned(turn, 0.0));
        }
    } else {
        k.tube("bolt", c, &[[x, yy + 0.06, -0.12], [x, yy + 0.06, 0.12]], &[0.062], round_rod(10));
    }
    0.2
}

/// A bag, a crock or a cheese.
fn stores(k: &mut Kit, r: &mut Draw, [x, yy, z]: V3) -> f64 {
    let t = whole(r.next() * 3.0);
    if t == 0 {
        let bag = cloth(k, "#a8946c");
        let seed = r.next() * 9.0;
        soft(k, "bag", bag, [x, yy + 0.09, z], [0.09, 0.1, 0.09], seed, 6, 9, 0.16);
        let neck = cloth(k, "#8d7a56");
        k.lathe("neck", neck, [x, yy + 0.17, z], &[[0.035, 0.0], [0.025, 0.02], [0.045, 0.06]], sides(7));
    } else if t == 1 {
        let colour = *r.of(&["#9a6a46", "#7c6a52", "#5f6a5a"]);
        let c = bare(k, colour, Stuff::Stone);
        let shape = [[0.0, 0.0], [0.07, 0.0], [0.095, 0.08], [0.085, 0.17], [0.06, 0.19], [0.07, 0.21], [0.0, 0.215]];
        k.lathe("crock", c, [x, yy, z], &shape, sides(11));
    } else {
        let turn = r.next() * 360.0;
        goods_on(k, "cheese", [x, yy, z], turn, r);
    }
    0.22
}

/// A shelf of two posts and boards, loaded.
fn shelf(k: &mut Kit, d: &Val, r: &mut Draw) {
    let m = oak(k, r);
    let dk = wd(k, "#5a4030", Wood::default());
    let long = d.n("long");
    let n = round(d.n("rows"));
    let (deep, top) = (0.3, 0.55 + n * 0.4);
    for s in [-1.0, 1.0] {
        let x = s * (long / 2.0 - 0.04);
        let px = x + r.within(-0.008, 0.008);
        beam(k, "post", dk, [x, 0.0, -0.1], [px, top + 0.04, -0.1], 0.06, 0.06);
        beam(k, "post", dk, [x, 0.0, 0.1], [x, 0.6, 0.1], 0.05, 0.05);
    }
    beam_up(k, "brace", dk, [-long / 2.0 + 0.05, 0.2, -0.135], [long / 2.0 - 0.05, top - 0.25, -0.135], 0.05, 0.02, [0.0, 0.0, 1.0]);
    let load = d.s("load");
    let mut i = 0.0;
    while i < n {
        let y = 0.5 + i * 0.4;
        planks(k, "board", m, [0.0, y, 0.0], [long + 0.04, 0.035, deep], 2, r, 0.015);
        for s in [-1.0, 1.0] {
            beam(k, "bracket", dk, [s * (long / 2.0 - 0.04), y - 0.17, -0.07], [s * (long / 2.0 - 0.04), y - 0.005, 0.1], 0.03, 0.04);
        }
        let yy = y + 0.018;
        let row = k.nt();
        let mut x = -long / 2.0 + 0.16;
        while x < long / 2.0 - 0.12 {
            let z = r.within(-0.05, 0.05);
            let p = [x, yy, z];
            let full = (k.nt() - row) as f64 > 1300.0 / n && load != "books" && load != "cloth";
            let w = if full {
                crock(k, r, p);
                0.27
            } else {
                match load {
                    "crockery" => crockery(k, r, p),
                    "books" => books(k, r, p),
                    "tools" => tools(k, r, m, p),
                    "cloth" => linen(k, r, p),
                    "bread" => {
                        let what = if r.is(0.75) { "loaf" } else { "cheese" };
                        let turn = r.within(-40.0, 40.0);
                        goods_on(k, what, p, turn, r);
                        0.26
                    }
                    _ => stores(k, r, p),
                }
            };
            x += w + r.within(0.005, 0.04);
        }
        i += 1.0;
    }
}

/// Adds the shelf.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(piece(
        "shelf",
        "Shelf",
        vec![range("long", "Length", 1.1, 0.6, 2.0, 0.1), range("rows", "Boards", 3.0, 2.0, 4.0, 1.0)],
        vec![Choice::new("load", "Load", &["crockery", "books", "stores", "tools", "cloth", "bread"])],
        shelf,
    ));
}
