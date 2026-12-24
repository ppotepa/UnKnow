//! The faces of the walls: timber frames, logs and corner stones.
use super::materials::{stone_span, COURSE, STONE_LONG};
use super::parts::{clear, slab, timber, Face};
use solid::math::{mix, round, TAU};
use solid::{Draw, Kit, TubeOpt};
use std::f64::consts::PI;

/// A little leaning of a timber.
fn jitter(rnd: &mut Draw, wob: f64) -> f64 {
    (rnd.next() - 0.5) * wob
}
/// A brace from (ax, ay) to (bx, by) at depth z, its ends a little off.
#[allow(clippy::too_many_arguments)]
fn brace(k: &mut Kit, c: &Face, rnd: &mut Draw, ax: f64, ay: f64, bx: f64, by: f64, z: f64) {
    let from = ax + jitter(rnd, c.wob);
    let to = bx + jitter(rnd, c.wob);
    timber(k, "brace", c.m.beam2, from, ay, to, by, 0.1, z);
}

pub(crate) fn framing(k: &mut Kit, c: &Face, rnd: &mut Draw) {
    let (l, y0, y1, holes, style) = (c.l, c.y0, c.y1, c.holes, c.style);
    let w = 0.15 - 0.02 * c.rich;
    let (x0, x1) = (-l / 2.0 + w / 2.0, l / 2.0 - w / 2.0);
    let gap = [1.45, 1.6, 0.74, 1.35, 1.15][style as usize];
    // posts: the corners, beside every opening, and between them where the span is long
    let mut marks = vec![x0, x1];
    marks.extend(holes.iter().flat_map(|h| [h.x0 - 0.1, h.x1 + 0.1]));
    marks.sort_by(f64::total_cmp);
    let mut all = vec![marks[0]];
    for i in 1..marks.len() {
        let (a, b) = (marks[i - 1], marks[i]);
        let in_hole = holes.iter().any(|h| (a + b) / 2.0 > h.x0 && (a + b) / 2.0 < h.x1);
        let n = if in_hole { 1 } else { (round((b - a) / gap) as i64).max(1) };
        for q in 1..=n {
            if q == n || !in_hole {
                all.push(a + (b - a) * q as f64 / n as f64);
            }
        }
    }
    let posts: Vec<f64> = all.iter().enumerate().filter(|&(i, &x)| i == 0 || x - all[i - 1] > w * 0.8).map(|(_, &x)| x).collect();
    for &x in &posts {
        if !holes.iter().any(|h| x > h.x0 - 0.02 && x < h.x1 + 0.02) {
            let foot = x + jitter(rnd, c.wob);
            let head = x + jitter(rnd, c.wob);
            let wide = w * (0.85 + rnd.next() * 0.3);
            timber(k, "post", c.m.beam, foot, y0 + 0.009, head, y1 - 0.009, wide, 0.043);
        }
    }
    let high = y1 - y0;
    let rail = y0 + high * c.rail_at;
    let upper = y0 + high * 0.74;
    let mut rails = vec![[y0 + 0.078, 0.14, 0.053], [y1 - 0.078, 0.14, 0.053], [rail, 0.11, 0.033]];
    if style == 3 {
        rails.push([upper, 0.1, 0.033]); // levels: braces .017 and .025, inner rails .033, posts .043, sill and plate .053
    }
    for [y, wide, z] in rails {
        for [a, b] in clear(-l / 2.0, l / 2.0, y - wide / 2.0, y + wide / 2.0, holes, 0.0) {
            let from = y + jitter(rnd, c.wob) * 0.7;
            let to = y + jitter(rnd, c.wob) * 0.7;
            timber(k, "rail", c.m.beam, a, from, b, to, wide, z);
        }
    }
    let free = |a: f64, b: f64| !holes.iter().any(|h| a < h.x1 - 0.05 && b > h.x0 + 0.05 && y0 < h.y1 && y1 > h.y0);
    for i in 0..posts.len().saturating_sub(1) {
        let (a, b) = (posts[i], posts[i + 1]);
        let wide = b - a;
        if wide < 0.45 {
            continue;
        }
        let (first, last) = (i == 0, i == posts.len() - 2);
        let (end, mid) = (first || last, (a + b) / 2.0);
        let [p, q] = if first || !last && mid < 0.0 { [a, b] } else { [b, a] };
        if free(a, b) {
            match style {
                0 => {
                    if end {
                        brace(k, c, rnd, p, y0 + 0.1, q, y1 - 0.1, 0.017);
                    } else if rnd.is(0.35 + c.rich * 0.3) {
                        brace(k, c, rnd, p, rail, q, y1 - 0.1, 0.017);
                    }
                }
                1 => {
                    if end {
                        brace(k, c, rnd, p, rail - 0.5, q, rail, 0.017);
                        brace(k, c, rnd, p, y1 - 0.55, q, y1 - 0.1, 0.017);
                        brace(k, c, rnd, p, rail + 0.5, q, rail, 0.025);
                    } else {
                        brace(k, c, rnd, a, y0 + 0.1, b, rail, 0.017);
                        brace(k, c, rnd, b, y0 + 0.1, a, rail, 0.025);
                    }
                }
                2 => {
                    if end {
                        brace(k, c, rnd, p, y1 - 0.1, q, y0 + 0.1, 0.017);
                    }
                }
                3 => {
                    if end {
                        brace(k, c, rnd, p, y0 + 0.1, q, upper, 0.017);
                    } else {
                        let odd = i & 1 != 0;
                        brace(k, c, rnd, if odd { a } else { b }, upper, if odd { b } else { a }, y1 - 0.1, 0.017);
                    }
                }
                _ => {
                    brace(k, c, rnd, p, y0 + 0.1, q, rail, 0.017);
                    brace(k, c, rnd, p, y1 - 0.1, q, rail, 0.025);
                }
            }
        } else if let Some(h) = holes.iter().find(|h| a < h.x1 - 0.05 && b > h.x0 + 0.05 && h.what == "window") {
            if h.y0 - y0 > 0.55 {
                match style {
                    1 => {
                        brace(k, c, rnd, a, y0 + 0.1, b, h.y0 - 0.06, 0.017);
                        brace(k, c, rnd, b, y0 + 0.1, a, h.y0 - 0.06, 0.025);
                    }
                    3 => brace(k, c, rnd, mid, y0 + 0.1, mid, h.y0 - 0.02, 0.017),
                    4 => {
                        brace(k, c, rnd, a, y0 + 0.1, mid, h.y0 - 0.06, 0.017);
                        brace(k, c, rnd, b, y0 + 0.1, mid, h.y0 - 0.06, 0.025);
                    }
                    0 if c.rich > 0.5 => brace(k, c, rnd, p, y0 + 0.1, q, h.y0 - 0.06, 0.017),
                    _ => {}
                }
            }
        }
    }
}

/// Logs lie on one another and cross at the corners.
pub(super) fn logs(k: &mut Kit, c: &Face, rnd: &mut Draw) {
    let (l, y0, y1) = (c.l, c.y0, c.y1);
    let r = if c.many { 0.158 } else { 0.146 };
    let step = r * 1.86;
    let mut y = y0 + r * if c.odd { 1.9 } else { 1.0 };
    while y < y1 - r * 0.4 {
        let over = 0.17 + rnd.next() * 0.1;
        let a = -l / 2.0 - over;
        let b = l / 2.0 + (0.17 + rnd.next() * 0.1);
        let m = *rnd.of(&c.m.log);
        let rad = r * (0.93 + rnd.next() * 0.13);
        let sag = (rnd.next() - 0.5) * 0.025;
        for [p, q] in clear(a, b, y - r * 0.7, y + r * 0.7, c.holes, 0.05) {
            let n = (((q - p) / if c.many { 4.0 } else { 3.4 }).ceil() as usize).max(2);
            let mut pts = Vec::new();
            for s in 0..=n {
                let f = s as f64 / n as f64;
                let x = mix(p, q, f);
                let bend = if s != 0 && s < n { (rnd.next() - 0.5) * 0.012 } else { 0.0 };
                pts.push([x, y + sag * (f * PI).sin() + bend, -0.045]);
            }
            k.tube("log", m, &pts, &[rad], TubeOpt { sides: 5, cap: false });
            for (e, dir) in [(p, -1.0), (q, 1.0)] {
                let ring: Vec<[f64; 3]> = (0..5)
                    .map(|s| {
                        let g = dir * f64::from(s) / 5.0 * TAU;
                        [e, y + g.sin() * rad, -0.045 + g.cos() * rad]
                    })
                    .collect();
                k.face("log end", c.m.ends, &ring, None);
            }
        }
        y += step;
    }
}

pub(super) fn quoins(k: &mut Kit, c: &Face, rnd: &mut Draw) {
    let (l, y0, y1, side) = (c.l, c.y0, c.y1, c.side);
    let long = matches!(side, crate::plan::Side::Front | crate::plan::Side::Back);
    let mut y = y0;
    let mut i = 0;
    while y < y1 - 0.1 {
        let h = (y1 - y).min(0.24 + rnd.next() * 0.08);
        let e = if long { 0.048 } else { 0.058 };
        for s in [-1.0, 1.0] {
            let len = if (i & 1) == i32::from(!long) { 0.52 } else { 0.3 } + rnd.next() * 0.07;
            let (mut x0, mut x1) = (if s < 0.0 { -l / 2.0 - e } else { l / 2.0 - len }, if s < 0.0 { -l / 2.0 + len } else { l / 2.0 + e });
            // an opening right at the corner cuts the stone short
            let cut = |q: &crate::plan::PlanHole, x0: f64, x1: f64| q.y0 < y + h && q.y1 > y && q.x0 < x1 && q.x1 > x0;
            for q in c.holes {
                if !cut(q, x0, x1) {
                    continue;
                }
                (x0, x1) = if s < 0.0 { (x0, q.x0) } else { (q.x1, x1) };
            }
            let z1 = if long { 0.032 } else { 0.018 } + rnd.next() * 0.008;
            slab(k, "quoin", c.m.cut, x0, x1, y + 0.012, y + h - 0.012, -0.12, z1);
        }
        y += h;
        i += 1;
    }
    // single stones of the courses stand out from the face
    let mut r = (y0 / COURSE).ceil() as i64;
    while (r + 1) as f64 * COURSE < y1 - 0.02 {
        let mut n = (-l / 2.0 / STONE_LONG).floor() as i64;
        while (n as f64) * STONE_LONG < l / 2.0 {
            let here = n;
            n += 1;
            if !rnd.is(0.16) {
                continue;
            }
            let [a, b] = stone_span(r, here);
            let (p, q) = (a + 0.016, b - 0.016);
            let (e, f) = (r as f64 * COURSE + 0.016, (r + 1) as f64 * COURSE - 0.016);
            let z = 0.01 + rnd.next() * 0.012;
            if p < -l / 2.0 + 0.6 || q > l / 2.0 - 0.6 || c.holes.iter().any(|h| p < h.x1 + 0.18 && q > h.x0 - 0.18 && e < h.y1 + 0.24 && f > h.y0 - 0.14) {
                continue;
            }
            let m = *rnd.of(&c.m.tones);
            k.face("proud stone", m, &[[p, e, z], [q, e, z], [q, f, z], [p, f, z]], Some(&[[p, e], [q, e], [q, f], [p, f]]));
            for [u, v, s, t] in [[p, f, q, f], [q, e, p, e], [p, e, p, f], [q, f, q, e]] {
                k.face("proud stone", m, &[[u, v, 0.0], [s, t, 0.0], [s, t, z], [u, v, z]], None);
            }
        }
        r += 1;
    }
}
