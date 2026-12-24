//! One slope of a roof, with its snow, icicles and fallen leaves.
use super::covers::RoofMats;
use super::thatch::thatch;
use solid::math::{add, clamp, mix, mul, noise, round, step, whole, TAU, V3};
use solid::{Draw, Kit, SheetOpt, TubeOpt};

/// A point of the underside of a slope, u along the ridge and a metres down from it.
pub type At<'a> = &'a dyn Fn(f64, f64) -> V3;
/// A point of a slope at a height over its underside.
pub(super) type Surface<'a> = &'a dyn Fn(f64, f64, f64) -> V3;

/// One slope of a roof.
pub struct Slope<'a> {
    /// The point of the underside.
    pub at: At<'a>,
    /// Which way is outward.
    pub n: V3,
    /// The two ends along the ridge.
    pub u0: f64,
    /// The far end.
    pub u1: f64,
    /// How long it is down the slope.
    pub l: f64,
    /// Its materials.
    pub mats: &'a RoofMats,
    /// How much moss, 0 to 1.
    pub moss: f64,
    /// How worn, 0 to 1.
    pub worn: f64,
    /// Thickness, or the covering's own.
    pub t: Option<f64>,
    /// Where nothing slides, as over the door.
    pub avoid: Option<f64>,
}

/// Snow lies where it has not slid: how far down the slope it reaches at u.
struct SnowEdge {
    s: f64,
    l: f64,
    slides: Vec<[f64; 3]>,
}
impl SnowEdge {
    fn new(u0: f64, u1: f64, l: f64, rnd: &mut Draw, avoid: Option<f64>) -> SnowEdge {
        let s = rnd.next() * 40.0;
        let count = 1 + usize::from(rnd.next() < 0.5);
        let mut slides = Vec::new();
        for _ in 0..count {
            let c = mix(u0, u1, 0.12 + rnd.next() * 0.76);
            let w = rnd.within(0.75, 1.3);
            let to = l * rnd.within(0.74, 0.84);
            slides.push([c, w, to]);
        }
        slides.retain(|&[c, w, _]| avoid.is_none_or(|a| (c - a).abs() > w + 0.9));
        SnowEdge { s, l, slides }
    }
    fn at(&self, u: f64) -> f64 {
        let s = self.s;
        let mut e = self.l - 0.05 - noise(u * 2.3 + s, 1.5) * 0.16 - noise(u * 6.0 + s, 4.0) * 0.05;
        // a slid place has a broad floor, rounded corners and a broken rim
        for &[c, w, to] in &self.slides {
            let x = (u - c) / w + (noise(u * 4.0 + s, 7.0) - 0.5) * 0.45;
            if x.abs() < 1.0 {
                e -= (e - to - (noise(u * 3.5 + s, 9.0) - 0.5) * 0.55).max(0.0) * (1.0 - x * x * x * x);
            }
        }
        e
    }
}

/// A blanket of snow with gentle waves, a fold along the ridge and a lip that droops over its lower edge. `base`: how
/// high the covering under it stands.
fn blanket(k: &mut Kit, sl: &Slope, p: Surface, edge: &SnowEdge, base: f64, rnd: &mut Draw) {
    let (u0, u1, m) = (sl.u0, sl.u1, sl.mats);
    let cols = ((u1 - u0) / 0.22).ceil().max(5.0) as usize;
    let rows = 7usize;
    let s = rnd.next() * 30.0;
    let deep = |u: f64, a: f64| 0.095 + (noise(u * 0.9 + s, a * 1.3) - 0.5) * 0.06 + 0.04 * (1.0 - step(0.05, 0.45, a));
    // rows: down the slope, then round the lip and back under it
    let pt = |n: usize, c: f64| {
        let u = mix(u0 + 0.012, u1 - 0.012, c);
        let e = edge.at(u);
        let ends = 0.5 + 0.5 * step(0.0, 0.25, (u - u0).min(u1 - u));
        if n <= rows {
            let a = n as f64 / rows as f64 * e;
            return p(u, a, base + deep(u, a) * ends);
        }
        let th = deep(u, e) * ends;
        if n == rows + 1 {
            p(u, e + 0.055, base + th * 0.72)
        } else if n == rows + 2 {
            p(u, e + 0.075, base + th * 0.2 - 0.012)
        } else {
            p(u, e + 0.012, base - 0.02)
        }
    };
    let uv = |t: f64, c: f64| [mix(u0, u1, c), t * sl.l];
    let f = |t: f64, c: f64| pt(round(t * (rows + 3) as f64) as usize, c);
    k.sheet("snow", m.snow, rows + 3, cols, f, SheetOpt { uv: Some(&uv), closed: false, out: Some(sl.n) });
    for c in [0.0, 1.0] {
        for n in 0..rows + 2 {
            let u = mix(u0 + 0.012, u1 - 0.012, c);
            let e = edge.at(u);
            let under = |i: usize| p(u, (e + 0.012).min(e * i as f64 / rows as f64), base - 0.02);
            k.face("snow end", m.snow, &[under(n), pt(n, c), pt(n + 1, c), under(n + 1)], None);
        }
    }
}

fn icicles(k: &mut Kit, sl: &Slope, p: Surface, a: f64, lift: f64, rnd: &mut Draw) {
    let (u0, u1, ice) = (sl.u0, sl.u1, sl.mats.ice);
    let s = rnd.next() * 50.0;
    let mut u = u0 + 0.08;
    while u < u1 - 0.08 {
        let clump = noise(u * 1.4 + s, 2.5);
        if clump >= 0.59 {
            let top = p(u, a, lift);
            let long = (clump - 0.5) * 1.15 * (0.35 + rnd.next() * 0.65);
            k.tube("icicle", ice, &[top, [top[0], top[1] - long, top[2]]], &[0.02, 0.002], TubeOpt { sides: 4, cap: false });
        }
        u += 0.075 + rnd.next() * 0.05;
    }
}

/// Fallen leaves, lying in little drifts.
fn litter(k: &mut Kit, sl: &Slope, p: Surface, lift: f64, rnd: &mut Draw) {
    let (u0, u1, l) = (sl.u0, sl.u1, sl.l);
    let count = round((u1 - u0) * l * 0.34) as i64;
    for _ in 0..count {
        let u = rnd.within(u0 + 0.2, u1 - 0.3);
        let (r1, r2) = (rnd.next(), rnd.next());
        let a = l * (1.0 - r1 * r2 * 0.9) - 0.15;
        let mat = *rnd.of(&sl.mats.leaves);
        for _ in 0..3 {
            let x = u + rnd.within(-0.18, 0.18);
            let y = a + rnd.within(-0.14, 0.14);
            let g = rnd.next() * TAU;
            let r = 0.05 + rnd.next() * 0.035;
            let (c, d) = (g.cos() * r, g.sin() * r);
            let pts = [p(x + c, y + d, lift + 0.012), p(x - d * 0.6, y + c * 0.6, lift), p(x - c, y - d, lift + 0.006), p(x + d * 0.6, y - c * 0.6, lift)];
            k.face("fallen leaf", mat, &pts, None);
        }
    }
}

/// Builds one slope.
pub fn roof_slope(k: &mut Kit, sl: &Slope, rnd: &mut Draw) {
    let (n, u0, u1, l, m) = (sl.n, sl.u0, sl.u1, sl.l, sl.mats);
    let big = clamp((l * (u1 - u0) / 30.0).sqrt(), 1.0, 2.3);
    let mut c = m.cover;
    c.high *= big;
    c.wide *= big;
    let t = sl.t.unwrap_or(c.t);
    let at = sl.at;
    let p = |u: f64, a: f64, lift: f64| add(at(u, a), mul(n, lift));
    let cols = ((u1 - u0) / 0.8).ceil().max(2.0) as usize;
    let lu = |i: f64| mix(u0, u1, i);
    let (winter, autumn) = (m.season == "winter", m.season == "autumn");
    let edge = winter.then(|| SnowEdge::new(u0, u1, l, rnd, sl.avoid));
    let uv = |s: f64, i: f64| [s * l, lu(i)];
    k.sheet("roof under", m.under, 3, cols, |s, i| p(lu(i), s * l, 0.0), SheetOpt { uv: Some(&uv), closed: false, out: Some(mul(n, -1.0)) });
    if m.kind == "thatch" {
        let coat = thatch(k, sl, &p, t, rnd);
        let top = |u: f64, a: f64, lift: f64| coat.surface(&p, u, a, lift);
        if let Some(edge) = &edge {
            blanket(k, sl, &top, edge, t + 0.05, rnd);
            icicles(k, sl, &p, l + t * 0.35, 0.02, rnd);
        }
        if autumn {
            litter(k, sl, &top, t + 0.09, rnd);
        }
        return;
    }
    let uv = |s: f64, i: f64| [lu(i), l - s * l];
    k.sheet("roof bed", m.shade[1], 3, cols, |s, i| p(lu(i), s * l, t), SheetOpt { uv: Some(&uv), closed: false, out: Some(n) });
    // the edges of the slab: the eave board and the two verges
    for i in 0..cols {
        let (a, b) = (lu(i as f64 / cols as f64), lu((i + 1) as f64 / cols as f64));
        k.face("eave", m.board, &[p(a, l, 0.0), p(b, l, 0.0), p(b, l, t), p(a, l, t)], None);
        k.face("eave", m.board, &[p(b, 0.0, 0.0), p(a, 0.0, 0.0), p(a, 0.0, t), p(b, 0.0, t)], None);
    }
    for u in [u0, u1] {
        for i in 0..3 {
            let (a, b) = (l * f64::from(i) / 3.0, l * f64::from(i + 1) / 3.0);
            k.face("verge", m.board, &[p(u, a, 0.0), p(u, b, 0.0), p(u, b, t), p(u, a, t)], None);
        }
    }
    let rows = (round(l / c.high) as i64).max(2);
    let h = l / rows as f64;
    let worn = sl.worn;
    let patch0 = rnd.within(u0, u1);
    let patch1 = rnd.within(0.2, 0.9) * l;
    let spot = rnd.next() * 60.0;
    if let Some(edge) = &edge {
        blanket(k, sl, &p, edge, t + c.lift + 0.004, rnd);
        icicles(k, sl, &p, l + 0.03, t * 0.3, rnd);
    }
    if autumn {
        litter(k, sl, &p, t + c.lift + 0.012, rnd);
    }
    for r in 0..rows {
        let a0 = if r != 0 { r as f64 * h - 0.04 } else { 0.0 };
        let shift = (r & 1) as f64 * c.wide * 0.5 + (rnd.next() - 0.5) * c.wide * 0.3;
        let mut x = u0 - shift;
        while x < u1 {
            let (b, e) = (u0.max(x) + c.gap / 2.0, u1.min(x + c.wide) - c.gap / 2.0);
            x += c.wide;
            if e - b < 0.05 {
                continue;
            }
            // hidden under the snow
            if edge.as_ref().is_some_and(|edge| (r + 1) as f64 * h < edge.at((b + e) / 2.0) - 0.45) {
                continue;
            }
            let j = (rnd.next() - 0.45) * (0.02 + 0.06 * worn + if c.even != 0.0 { 0.0 } else { 0.04 });
            let a1 = (r + 1) as f64 * h + if r == rows - 1 { 0.05 } else { 0.0 } + j;
            let low = t + c.lift + rnd.next() * (0.008 + 0.022 * worn);
            let (up, mid) = (t + 0.008, (b + e) / 2.0);
            // moss lies in patches, thicker toward the eaves; new pieces where someone has mended
            let damp = noise(mid * 1.1 + spot, a1 * 1.3 + spot) * 0.6 + noise(mid * 4.0, a1 * 4.0 + spot) * 0.22 + a1 / l * 0.35;
            let mossy = damp > 1.12 - sl.moss * 0.55 && rnd.next() < 0.7;
            let mended = worn > 0.3 && (mid - patch0).hypot(a1 - patch1) < 0.45 * worn + rnd.next() * 0.2;
            let mat = if mossy {
                m.moss
            } else if mended {
                m.new
            } else {
                let at = whole((noise(mid * 0.8, a1 * 0.9) - 0.5) * 2.4 + rnd.next() * 1.1 + 0.95).clamp(0, 2);
                m.shade[at as usize]
            };
            let name = if r & 1 != 0 { "course b" } else { "course a" };
            let mut q = vec![p(b, a0, up), p(e, a0, up), p(e, a1, low)];
            if c.round != 0.0 {
                q.push(p(mid, a1 + c.round * (0.8 + rnd.next() * 0.4), low));
            }
            q.push(p(b, a1, low));
            let uv: Vec<[f64; 2]> = if c.round != 0.0 {
                vec![[b, l - a0], [e, l - a0], [e, l - a1], [mid, l - a1 - c.round], [b, l - a1]]
            } else {
                vec![[b, l - a0], [e, l - a0], [e, l - a1], [b, l - a1]]
            };
            k.face(name, mat, &q, Some(&uv));
            let under = t - 0.004;
            if c.round != 0.0 {
                let tip = a1 + c.round;
                k.face(name, mat, &[p(b, a1, under), p(b, a1, low), p(mid, tip, low), p(e, a1, low), p(e, a1, under)], None);
            } else {
                k.face(name, mat, &[p(b, a1, low), p(e, a1, low), p(e, a1, under), p(b, a1, under)], None);
            }
        }
    }
}
