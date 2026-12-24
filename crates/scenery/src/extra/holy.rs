//! The altar of a shrine and the little shrine by the wayside. Their signs are their own: stone, light and gifts.
use super::{extra, season, slab, wood};
use crate::goods::{goods, on_top};
use crate::kinds::{range, Choice, Kind};
use solid::math::V3;
use solid::tex::{self, Cloth, Stone, Tiles};
use solid::{BoxOpt, Draw, Kit, LatheOpt, Stuff, TubeOpt, Val};

/// One of the goods with the given words as settings.
fn gift(k: &mut Kit, name: &str, at: V3, r: &mut Draw, words: &[(&str, &str)], numbers: &[(&str, f64)]) {
    let mut d = Val::map();
    for (key, v) in words {
        d.set(key, *v);
    }
    for (key, v) in numbers {
        d.set(key, *v);
    }
    let turn = r.within(-30.0, 30.0);
    goods(k, name, at, turn, Some(r), &d);
}

/// An altar: a step, a block of dressed stone, a slab, a runner that hangs down the front, two candles and gifts.
fn altar(k: &mut Kit, d: &Val, r: &mut Draw) {
    let long = d.n("long");
    let wear = d.n("wear") / 100.0;
    let lit = d.s("lit");
    let dressed = Stone { long: 0.36, high: 0.2, ragged: 0.2 + 0.5 * wear, uneven: 0.1 + 0.1 * wear, seed: r.next() * 9.0, ..Stone::default() };
    let stone = k.mat("#93897a", Stuff::Stone, tex::stone(dressed));
    let slab_stone = k.mat("#a59c8c", Stuff::Stone, tex::rough(tex::Rough { size: 0.12, much: 0.1 + 0.15 * wear, seed: 4.0 }));
    let color = match d.s("cloth") {
        "red" => "#8a3f36",
        "blue" => "#44607e",
        _ => "#cfc4a4",
    };
    let cloth = k.mat(color, Stuff::Cloth, tex::cloth(Cloth::default()));
    let trim = k.mat("#b89a52", Stuff::Cloth, None);
    let high = 0.86;
    k.block("step", stone, [0.0, 0.0, 0.08], [long + 0.4, 0.1, 0.92], BoxOpt::default());
    k.block("body", stone, [0.0, 0.1, 0.0], [long - 0.12, high - 0.1, 0.56], BoxOpt { taper: [0.96, 0.94], ..BoxOpt::default() });
    k.block("mensa", slab_stone, [0.0, high, 0.0], [long, 0.09, 0.68], BoxOpt::default());
    let top = high + 0.09;
    let wide = 0.34 + r.within(-0.02, 0.02);
    let drop = 0.34 + r.within(-0.03, 0.08);
    k.block("runner", cloth, [0.0, top, 0.0], [wide, 0.006, 0.69], BoxOpt::default());
    k.block("runner", cloth, [0.0, top - drop, 0.345], [wide, drop, 0.008], BoxOpt::default());
    for i in 0..9 {
        let x = (f64::from(i) / 8.0 - 0.5) * (wide - 0.02);
        let end = top - drop - r.within(0.03, 0.06);
        k.tube("fringe", trim, &[[x, top - drop, 0.348], [x, end, 0.35]], &[0.006, 0.002], TubeOpt { sides: 4, cap: false });
    }
    k.block("band", trim, [0.0, top - drop + 0.05, 0.351], [wide, 0.025, 0.004], BoxOpt::default());
    // a carved ring on the front of the block
    let carve: Vec<V3> = (0..17).map(|i| super::ring_at(0.1, 0.0, f64::from(i) / 16.0)).map(|p| [p[0] + long * 0.3, 0.45 + p[2], 0.28]).collect();
    k.tube("carving", slab_stone, &carve, &[0.014], TubeOpt { sides: 5, cap: false });
    for s in [-1.0, 1.0] {
        let tall = r.within(0.18, 0.26);
        gift(k, "candle", [s * (long / 2.0 - 0.14), top, -0.08], r, &[("holder", "stick"), ("lit", lit)], &[("tall", tall)]);
    }
    let count = r.within(3.0, 6.0).floor();
    gift(k, "apples", [-long * 0.22, top, 0.1], r, &[("bowl", "earth")], &[("count", count), ("wide", 0.26)]);
    gift(k, "loaf", [long * 0.22, top, 0.12], r, &[("shape", "round")], &[("size", 0.7)]);
}

/// A shrine by the wayside: a pillar with a niche under a little roof, a light in it and gifts at its foot.
fn shrine(k: &mut Kit, d: &Val, r: &mut Draw) {
    let h = d.n("tall");
    let w = d.n("wide");
    let wear = d.n("wear") / 100.0;
    let of_wood = d.is("of", "wood");
    let seed = r.next() * 9.0;
    let body = if of_wood {
        wood(k, "#6f5138", seed)
    } else {
        k.mat("#938b7d", Stuff::Stone, tex::stone(Stone { long: 0.26, high: 0.18, ragged: 0.4 + 0.4 * wear, seed, ..Stone::default() }))
    };
    let dark = k.mat("#3c342e", Stuff::Stone, None);
    let foot = k.mat("#837b6e", Stuff::Stone, tex::rough(tex::Rough { size: 0.14, much: 0.22, seed: 3.0 }));
    let shingle = k.mat("#70503e", Stuff::Wood, tex::tiles(Tiles { wide: 0.1, high: 0.09, seed, ..Tiles::default() }));
    let turn = r.within(-8.0, 8.0);
    k.block("foot", foot, [0.0; 3], [w + 0.22, 0.14, w + 0.18], BoxOpt { turn: solid::Turn::Y(turn * 0.3), taper: [0.9, 0.9], ..BoxOpt::default() });
    let low = h * 0.56;
    let pillar = if of_wood { 0.16 } else { w * 0.62 };
    k.block("pillar", body, [0.0, 0.14, 0.0], [pillar, low - 0.14, pillar * 0.8], BoxOpt { taper: [0.9, 0.9], ..BoxOpt::default() });
    k.block("sill", foot, [0.0, low, 0.02], [w + 0.06, 0.06, w * 0.82], BoxOpt::default());
    let top = h * 0.86;
    let y = low + 0.06;
    k.block("back", body, [0.0, y, -w * 0.28], [w, top - y, w * 0.18], BoxOpt::default());
    k.block("back dark", dark, [0.0, y, -w * 0.18], [w * 0.7, top - y - 0.04, 0.01], BoxOpt::default());
    for s in [-1.0, 1.0] {
        k.block("cheek", body, [s * (w / 2.0 - 0.035), y, 0.02], [0.07, top - y, w * 0.55], BoxOpt::default());
    }
    k.block("lintel", body, [0.0, top, -0.03], [w + 0.04, 0.07, w * 0.72], BoxOpt::default());
    let eave = top + 0.07;
    let ridge = eave + w * 0.45;
    let (half, deep) = (w / 2.0 + 0.1, w * 0.5);
    for s in [-1.0, 1.0] {
        let pts = [[s * half, eave - 0.03, deep], [s * half, eave - 0.03, -deep], [0.0, ridge, -deep], [0.0, ridge, deep]];
        let pts = if s > 0.0 { pts } else { [pts[3], pts[2], pts[1], pts[0]] };
        k.face("roof", shingle, &pts, None);
    }
    for z in [deep - 0.04, -deep + 0.04] {
        // each gable looks away from the middle
        let x = (half - 0.06) * z.signum();
        let pts = [[-x, eave, z], [x, eave, z], [0.0, ridge - 0.03, z]];
        k.face("gable", body, &pts, None);
    }
    k.tube("ridge", foot, &[[0.0, ridge, deep + 0.02], [0.0, ridge, -deep - 0.02]], &[0.022], TubeOpt { sides: 7, ..TubeOpt::default() });
    // the carved stone in the niche: an egg on a disc
    let high = (top - y) * r.within(0.42, 0.6);
    k.lathe("stone", foot, [0.0, y, -0.03], &[[0.0, 0.0], [w * 0.17, 0.0], [w * 0.17, 0.03], [w * 0.08, 0.05], [w * 0.14, high * 0.6], [w * 0.09, high * 0.9], [0.0, high]], LatheOpt { sides: 14, ..LatheOpt::default() });
    let lit = d.s("lit");
    gift(k, "candle", [w * 0.22, y, 0.1], r, &[("holder", "dish"), ("lit", lit)], &[("tall", 0.08)]);
    // flowers laid at the foot
    let stalk = k.mat("#5d7040", Stuff::Leaf, None);
    let blooms = ["#c9a447", "#e6dfd0", "#a8483c"].map(|c| k.mat(c, Stuff::Leaf, None));
    let n = r.within(7.0, 12.0).floor() as usize;
    for _ in 0..n {
        let x = r.within(-w * 0.5, w * 0.5);
        let z = (w + 0.18) / 2.0 + r.within(-0.06, 0.02);
        let end = [x + r.within(-0.1, 0.1), 0.15, z - r.within(0.02, 0.08)];
        k.tube("stalk", stalk, &[[x, 0.01, z + 0.1], end], &[0.005], TubeOpt { sides: 4, cap: false });
        let bloom = *r.of(&blooms);
        k.lathe("bloom", bloom, end, &[[0.0, -0.01], [0.028, 0.004], [0.0, 0.018]], LatheOpt { sides: 6, ..LatheOpt::default() });
    }
    let season = d.s("season");
    let flat = [[-w * 0.3, w * 0.45], [w * 0.3, w * 0.45], [w * 0.3, w * 0.2], [-w * 0.3, w * 0.2]];
    if season == "autumn" || season == "spring" {
        slab(k, "moss", stalk, &[flat[3], flat[2], flat[1], flat[0]], 0.14, 0.146);
    }
    on_top(k, r, season, [0.0, 0.14, 0.0], w + 0.1, w, Some(0.03));
}

/// Adds the altar and the shrine.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra(
        "altar",
        "Altar",
        vec![range("long", "Length", 1.4, 1.0, 1.8, 0.05), range("wear", "Wear", 30.0, 0.0, 100.0, 5.0)],
        vec![Choice::new("cloth", "Runner", &["plain", "red", "blue"]), Choice::new("lit", "Candles lit", &["yes", "no"])],
        altar,
    ));
    all.push(extra(
        "shrine",
        "Wayside shrine",
        vec![range("tall", "Height", 1.6, 1.2, 2.2, 0.05), range("wide", "Width", 0.48, 0.38, 0.64, 0.02), range("wear", "Wear", 35.0, 0.0, 100.0, 5.0)],
        vec![Choice::new("of", "Built of", &["stone", "wood"]), Choice::new("lit", "Light", &["yes", "no"]), season()],
        shrine,
    ));
}
