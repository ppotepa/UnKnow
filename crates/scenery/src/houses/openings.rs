//! Windows, shutters, shops and doorways.
use super::parts::{heap, slab, timber_deep, Face};
use crate::plan::PlanHole;
use solid::math::{noise, round};
use solid::mesh::Lamp;
use solid::{BallOpt, BeamOpt, Draw, Kit, LatheOpt, Stuff, Turn};

#[allow(clippy::too_many_arguments)]
fn shutter_leaf(k: &mut Kit, c: &Face, rnd: &mut Draw, x: f64, y0: f64, y1: f64, wide: f64, dir: f64, angle: f64) {
    let z = c.proud + 0.045;
    // hinge at x; dir +1: the leaf swings from over the opening to the right of the hinge
    k.at([x, y0, z], Turn::Xyz([0.0, 0.0, 0.0]), |k| {
        k.at([0.0, 0.0, 0.0], Turn::Y(if dir > 0.0 { -angle } else { 180.0 + angle }), |k| {
            let h = y1 - y0;
            let m = *rnd.of(&c.m.shutter);
            let n: u32 = if c.many {
                1
            } else if c.walls == "log" {
                2
            } else {
                3
            };
            for i in 0..n {
                let x0 = 0.008 + f64::from(i) * wide / f64::from(n);
                let x1 = f64::from(i + 1) * wide / f64::from(n) - 0.002;
                let top = h - rnd.next() * 0.015;
                slab(k, "shutter", m, x0, x1, 0.0, top, -0.018, 0.018);
            }
            // (on a house with very many windows only the upper bar)
            let bars: &[f64] = if c.many { &[0.78] } else { &[0.16, 0.78] };
            for f in bars {
                let y = h * f;
                slab(k, "shutter bar", c.m.dark, 0.02, wide - 0.03, y, y + 0.08, -0.032, 0.032);
            }
        });
    });
}

pub(super) fn window_at(k: &mut Kit, c: &Face, rnd: &mut Draw, h: &PlanHole) {
    let (rich, proud, m) = (c.rich, c.proud, c.m);
    let (x0, x1, y0, y1) = (h.x0, h.x1, h.y0, h.y1);
    let (w, high) = (x1 - x0, y1 - y0);
    let shop = h.kind == "shop";
    let z = proud + 0.022;
    let lit = rnd.is(0.72);
    let tilt = (rnd.next() - 0.5) * 0.025 * (1.0 - rich);
    let mid = (x0 + x1) / 2.0;
    if !shop {
        let pts = [[x0, y0, -0.11], [x1, y0, -0.11], [x1, y1, -0.11], [x0, y1, -0.11]];
        k.face("glass", if lit { m.lit } else { m.unlit }, &pts, Some(&[[0.0, 0.0], [w, 0.0], [w, high], [0.0, high]]));
        // the casement: a border, a post in the middle and a bar
        if c.many {
            for [a, b, e, f, g] in [
                [x0 - 0.008, x0 + 0.045, y0, y1, -0.08],
                [x1 - 0.045, x1 + 0.008, y0, y1, -0.08],
                [x0, x1, y0 - 0.008, y0 + 0.045, -0.072],
                [x0, x1, y1 - 0.045, y1 + 0.008, -0.072],
            ] {
                k.face("casement", m.frame, &[[a, e, g], [b, e, g], [b, f, g], [a, f, g]], None);
            }
        } else {
            for x in [x0 + 0.018, x1 - 0.018] {
                timber_deep(k, "casement", m.frame, x, y0 - 0.016, x, y1 + 0.016, 0.05, -0.072, 0.05);
            }
            for y in [y0 + 0.018, y1 - 0.018] {
                timber_deep(k, "casement", m.frame, x0 - 0.008, y, x1 + 0.008, y, 0.05, -0.08, 0.05);
            }
        }
        timber_deep(k, "mullion", m.frame, mid, y0 - 0.009, mid, y1 + 0.009, 0.06, -0.055, 0.06);
        timber_deep(k, "mullion", m.frame, x0, y0 + high * 0.62, x1, y0 + high * 0.62, 0.04, -0.066, 0.04);
    }
    let stoneish = c.walls == "stone" || c.walls == "brick";
    // jambs, lintel and sill
    for x in [x0 - 0.04, x1 + 0.04] {
        timber_deep(k, "jamb", if stoneish { m.beam2 } else { m.beam }, x, y0 - 0.02, x, y1 + 0.02, 0.085, z, z + 0.1);
    }
    if c.walls == "stone" {
        slab(k, "lintel", m.cut, x0 - 0.16, x1 + 0.16, y1, y1 + 0.2, -0.1, z + 0.014);
    } else if c.walls == "brick" {
        let n = round((w + 0.2) / 0.095) as i64;
        for i in 0..n {
            let x = x0 - 0.1 + (i as f64 + 0.5) * (w + 0.2) / n as f64;
            let a = (x - (x0 + x1) / 2.0) * 0.22;
            let f = z + if i & 1 != 0 { 0.012 } else { 0.004 };
            let half = 0.037;
            let pts = [[x - a * 0.3 - half, y1 + 0.005, f], [x - a * 0.3 + half, y1 + 0.005, f], [x + a * 0.3 + half, y1 + 0.24, f], [x + a * 0.3 - half, y1 + 0.24, f]];
            k.face("arch", m.brick_show, &pts, None);
        }
    } else {
        timber_deep(k, "lintel", m.beam2, x0 - 0.12, y1 + 0.055 + tilt, x1 + 0.12, y1 + 0.055 - tilt, 0.13, z + 0.014, 0.14);
    }
    slab(k, "sill", if stoneish { m.cut } else { m.beam2 }, x0 - 0.11, x1 + 0.11, y0 - 0.09, y0 + 0.004, -0.1, proud + 0.11);
    if c.season == "winter" {
        heap(k, m.snow, mid, y0 + 0.004, proud + 0.035, w * 0.56, 0.07, 0.085);
    }
    if shop {
        return shop_at(k, c, rnd, h);
    }
    // inside: a deep sill board, a lintel and boards down the sides, the casement's cross
    let b = -c.wall;
    slab(k, "inner sill", m.boards, x0 - 0.09, x1 + 0.09, y0 - 0.055, y0 + 0.003, b - 0.11, -0.12);
    if (c.many || c.walls == "log") && !c.ground {
        return dress(k, c, rnd, h);
    }
    timber_deep(k, "inner lintel", m.beam, x0 - 0.13, y1 + 0.065, x1 + 0.13, y1 + 0.065, 0.13, b + 0.004, 0.035);
    for x in [x0 - 0.035, x1 + 0.035] {
        timber_deep(k, "inner jamb", m.beam, x, y0, x, y1, 0.07, b - 0.002, 0.025);
    }
    timber_deep(k, "inner bar", m.frame, mid, y0 - 0.009, mid, y1 + 0.009, 0.045, -0.118, 0.035);
    dress(k, c, rnd, h);
}

/// Outside a window: shutters, where there is room beside it, and a flower box.
fn dress(k: &mut Kit, c: &Face, rnd: &mut Draw, h: &PlanHole) {
    let (rich, proud, l, m) = (c.rich, c.proud, c.l, c.m);
    let (x0, x1, y0, y1) = (h.x0, h.x1, h.y0, h.y1);
    let w = x1 - x0;
    // shutters, where there is room beside the window
    let sw = w / 2.0 + 0.02;
    let room = x0 - sw - 0.05 > -l / 2.0 && x1 + sw + 0.05 < l / 2.0 && c.holes.iter().all(|o| std::ptr::eq(o, h) || o.x1 < x0 - sw - 0.1 || o.x0 > x1 + sw + 0.1);
    if c.storey_shut && rich > 0.02 {
        for (x, dir) in [(x0 - 0.015, -1.0), (x1 + 0.015, 1.0)] {
            let half = rnd.is(0.16 + c.wear * 0.14);
            let a = if room {
                if half {
                    rnd.within(35.0, 105.0)
                } else {
                    180.0 - rnd.next() * (3.0 + 9.0 * c.wear)
                }
            } else {
                rnd.within(75.0, 100.0)
            };
            // hinged on the jamb: shut lies over the glass, 180 lies back on the wall
            shutter_leaf(k, c, rnd, x, y0, y1, sw, dir, 180.0 - a);
        }
    }
    let front = c.side == crate::plan::Side::Front;
    let back = c.side == crate::plan::Side::Back;
    if c.season != "winter" && (c.ground && rnd.is(rich * 0.55) && !back || front && !c.ground && rnd.is(0.25 + rich * 0.4)) {
        let zb = proud + 0.11;
        slab(k, "flower box", m.beam2, x0 + 0.02, x1 - 0.02, y0 - 0.25, y0 - 0.09, proud, zb + 0.08);
        let mut x = x0 + 0.09;
        while x < x1 - 0.07 {
            let z = zb + rnd.next() * 0.03;
            let high = 0.08 + rnd.next() * 0.04;
            let bump = |v: [f64; 3]| 0.7 + 0.6 * noise(v[0] * 4.0 + x * 9.0, v[1] * 4.0);
            k.ball("leaves", m.leaf, [x, y0 - 0.06, z], [0.09, high, 0.08], BallOpt { rows: 2, sides: 5, bump: Some(&bump), ..BallOpt::default() });
            if rnd.is(if c.season == "autumn" {
                0.2
            } else if c.season == "spring" {
                0.95
            } else {
                0.7
            }) {
                let bx = x + rnd.within(-0.04, 0.04);
                let by = y0 + 0.015 + rnd.next() * 0.06;
                k.ball("bloom", m.bloom, [bx, by, zb + 0.05], [0.035, 0.03, 0.035], BallOpt { rows: 2, sides: 4, ..BallOpt::default() });
            }
            x += if c.many { 0.2 } else { 0.13 };
        }
        for x in [x0 + 0.12, x1 - 0.12] {
            k.beam("bracket", m.iron, [x, y0 - 0.36, proud], [x, y0 - 0.25, zb + 0.03], 0.025, 0.025, BeamOpt::default());
        }
    }
}

/// The shop: a counter board let down on chains and a shutter propped above it.
fn shop_at(k: &mut Kit, c: &Face, rnd: &mut Draw, h: &PlanHole) {
    let (m, proud, trade) = (c.m, c.proud, c.trade);
    let (x0, x1, y0, y1) = (h.x0, h.x1, h.y0, h.y1);
    let z = proud;
    let pts = [[x0, y0, -0.2], [x1, y0, -0.2], [x1, y1, -0.2], [x0, y1, -0.2]];
    k.face("glass", m.unlit, &pts, Some(&[[0.0, 0.0], [x1 - x0, 0.0], [x1 - x0, y1 - y0], [0.0, y1 - y0]]));
    k.lamp(Lamp { p: [(x0 + x1) / 2.0, y1 - 0.25, -0.04], color: [1.1, 0.72, 0.36], reach: 2.6, strength: 0.55, ..Lamp::default() });
    slab(k, "counter", m.boards, x0 - 0.08, x1 + 0.08, y0 - 0.02, y0 + 0.045, z - 0.05, z + 0.46);
    for x in [x0 + 0.04, x1 - 0.04] {
        k.beam("strut", m.beam, [x, y0 - 0.5, z - 0.01], [x, y0 - 0.03, z + 0.36], 0.06, 0.07, BeamOpt::default());
    }
    k.at([(x0 + x1) / 2.0, y1 + 0.02, z + 0.07], Turn::Xyz([-24.0, 0.0, 0.0]), |k| {
        let w = x1 - x0 + 0.1;
        let n = 5;
        for i in 0..n {
            let i_f = f64::from(i);
            let a = -w / 2.0 + i_f * w / f64::from(n) + 0.004;
            let b = -w / 2.0 + f64::from(i + 1) * w / f64::from(n) - 0.004;
            slab(k, "awning", m.shutter[(i & 1) as usize], a, b, -0.015, 0.02, 0.0, 0.55 + f64::from(i & 1) * 0.012);
        }
    });
    for x in [x0 + 0.03, x1 - 0.03] {
        k.beam("prop", m.beam2, [x, y0 + 0.04, z + 0.34], [x, y1 + 0.2, z + 0.5], 0.035, 0.035, BeamOpt::default());
    }
    let mut x = x0 + 0.2;
    while x < x1 - 0.1 {
        let baker = trade == "baker";
        let col = if baker { "#b98a52" } else { *rnd.of(&["#9c8a63", "#86603f", "#7f8b84"]) };
        let mat = k.mat(col, if baker { Stuff::Leather } else { Stuff::Cloth }, None);
        if baker {
            let z2 = z + 0.2 + rnd.next() * 0.1;
            k.ball("loaf", mat, [x, y0 + 0.1, z2], [0.11, 0.065, 0.09], BallOpt { rows: 4, sides: 6, ..BallOpt::default() });
        } else if rnd.is(0.5) {
            k.lathe("jar", mat, [x, y0 + 0.044, z + 0.2], &[[0.06, 0.0], [0.1, 0.08], [0.05, 0.18], [0.065, 0.22], [0.0, 0.22]], LatheOpt { sides: 9, ..LatheOpt::default() });
        } else {
            let top = y0 + 0.13 + rnd.next() * 0.08;
            slab(k, "bale", mat, x - 0.1, x + 0.1, y0 + 0.044, top, z + 0.08, z + 0.3);
        }
        x += 0.26;
    }
}

pub(super) fn door_at(k: &mut Kit, c: &Face, rnd: &mut Draw, h: &PlanHole) {
    let (rich, proud, trade, m) = (c.rich, c.proud, c.trade, c.m);
    let (x0, x1, y0, y1) = (h.x0, h.x1, h.y0, h.y1);
    let w = x1 - x0;
    let z = proud + 0.03;
    let wide = h.kind == "wide";
    let stone_frame = c.walls == "stone" || c.walls == "brick" && rich > 0.5;
    for x in [x0 - 0.065, x1 + 0.065] {
        if stone_frame {
            let mut y = y0;
            let mut i = 0;
            while y < y1 - 0.05 {
                let s = (y1 - y).min(0.3 + rnd.next() * 0.12);
                let o = f64::from(i & 1) * 0.08;
                let a = x - 0.075 - if x < x0 { o } else { 0.0 };
                let b = x + 0.075 + if x > x1 { o } else { 0.0 };
                slab(k, "door stone", m.cut, a, b, y + 0.008, y + s - 0.008, -0.1, z + 0.008);
                y += s;
                i += 1;
            }
        } else {
            timber_deep(k, "door post", m.beam, x, y0, x, y1, 0.14, z + 0.008, z + 0.12);
        }
    }
    timber_deep(k, "door head", if stone_frame { m.cut } else { m.beam2 }, x0 - 0.2, y1 + 0.085, x1 + 0.2, y1 + 0.085, 0.19, z + 0.028, 0.17);
    if rich > 0.6 {
        slab(k, "hood", m.beam, x0 - 0.22, x1 + 0.22, y1 + 0.2, y1 + 0.27, -0.02, z + 0.2);
        if c.season == "winter" {
            heap(k, m.snow, (x0 + x1) / 2.0, y1 + 0.27, proud + 0.1, w * 0.62, 0.1, 0.13);
        }
        for x in [x0 - 0.1, x1 + 0.1] {
            k.beam("hood brace", m.beam2, [x, y1 - 0.15, proud], [x, y1 + 0.2, z + 0.17], 0.06, 0.07, BeamOpt::default());
        }
    }
    // the leaves are things of their own (see the door parts); their draws are still taken here, so that the rest of
    // the house stays as it was
    let boards = (round((if wide { w / 2.0 - 0.02 } else { w - 0.024 }) / 0.2) as i64).max(3);
    for _ in 0..if wide { 2 } else { 1 } {
        for _ in 0..boards * 3 {
            rnd.next();
        }
    }
    if wide || !(trade == "tavern" && rnd.is(0.4)) {
        rnd.next();
    }
    slab(k, "threshold", m.cut, x0 - 0.02, x1 + 0.02, y0 - 0.06, y0 + 0.018, -c.wall - 0.02, proud + 0.09);
    // steps down to the street
    let n = (round(y0 / 0.17) as i64).max(1);
    for i in 0..n {
        let top = y0 - i as f64 * y0 / n as f64 - 0.012;
        let out = 0.3 + i as f64 * 0.29;
        let half = w / 2.0 + 0.18 + i as f64 * 0.07 + rnd.next() * 0.05;
        if top < 0.04 {
            break;
        }
        let right = (x0 + x1) / 2.0 + half + rnd.next() * 0.06;
        slab(k, "step", if i & 1 != 0 { m.foot } else { m.cut }, (x0 + x1) / 2.0 - half, right, 0.0, top, proud, proud + out);
        if c.season == "winter" {
            for s in [-1.0, 1.0] {
                heap(k, m.snow, (x0 + x1) / 2.0 + s * (half - 0.13), top, proud + out - 0.15, 0.15, 0.07, 0.13);
            }
        }
    }
}
