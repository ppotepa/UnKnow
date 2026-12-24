//! What stands on the ground: turf, tufts, broad leaves, small stones, flowers and fallen leaves.
use super::bake::Yard;
use super::look::{Floor, Look};
use super::{damp, grass_colours};
use solid::math::{mix, noise, rgb, round, step, whole, TAU, V3};
use solid::{Draw, Kit, Stuff, Val};

/// What the strewn things are built with.
struct Strew<'a> {
    k: &'a mut Kit,
    r: &'a mut Draw,
    part: usize,
    wet: f64,
    blade: [usize; 5],
    leafy: Vec<usize>,
}

impl Strew<'_> {
    fn mat(&mut self, c: [f64; 3], kind: Stuff) -> usize {
        self.k.mat(damp(c, self.wet), kind, None)
    }
    /// One triangle without a surface of its own.
    fn tri(&mut self, mat: usize, a: V3, b: V3, c: V3, n: V3) {
        let i = self.k.vert(a, n, 0.0, 0.0);
        self.k.vert(b, n, 0.0, 0.0);
        self.k.vert(c, n, 0.0, 0.0);
        self.k.tri(i, i + 1, i + 2, mat, self.part);
    }
    /// One standing blade, leaning a little toward `g`.
    #[allow(clippy::too_many_arguments)]
    fn sprig(&mut self, x: f64, z: f64, h: f64, w: f64, g: f64, lean: f64, mat: usize) {
        let (wx, wz) = (-g.sin() * w, g.cos() * w);
        let tip = [x + g.cos() * h * lean, h * (1.0 - lean * 0.35), z + g.sin() * h * lean];
        self.tri(mat, [x - wx, 0.0, z - wz], [x + wx, 0.0, z + wz], tip, [g.cos() * 0.45, 1.0, g.sin() * 0.45 + 0.15]);
    }
    /// A tuft: fine blades that fan out from one root.
    fn tuft(&mut self, x: f64, z: f64, high: f64, n: usize, tone: i64) {
        for _ in 0..n {
            let a = self.r.next() * TAU;
            let o = self.r.next() * 0.07;
            let h = high * self.r.within(0.55, 1.25);
            let w = self.r.within(0.006, 0.012);
            let g = a + self.r.within(-0.9, 0.9);
            let lean = self.r.within(0.1, 0.65);
            let mat = self.blade[(tone + whole(self.r.next() * 3.0) - 1).clamp(0, 4) as usize];
            self.sprig(x + a.cos() * o, z + a.sin() * o, h, w, g, lean, mat);
        }
    }
    fn broadleaf(&mut self, x: f64, z: f64, s: f64, n: usize) {
        let a0 = self.r.next() * TAU;
        for i in 0..n {
            let a = a0 + i as f64 / n as f64 * TAU + self.r.within(-0.4, 0.4);
            let l = s * self.r.within(0.6, 1.2);
            let (c, sn) = (a.cos(), a.sin());
            let m = self.leafy[i % self.leafy.len()];
            let tip = [x + c * l, l * self.r.within(0.15, 0.5), z + sn * l];
            let mid = [x + c * l * 0.55, l * 0.35, z + sn * l * 0.55];
            let root = [x, 0.005, z];
            let w = l * 0.3;
            self.tri(m, root, [mid[0] - sn * w, mid[1], mid[2] + c * w], tip, [0.0, 1.0, 0.1]);
            self.tri(m, root, tip, [mid[0] + sn * w, mid[1] * 0.8, mid[2] - c * w], [c * 0.2, 1.0, sn * 0.2]);
        }
    }
    /// A small stone of five sides.
    fn stone(&mut self, x: f64, z: f64, s: f64, m: usize) {
        let a0 = self.r.next() * TAU;
        let tx = x + self.r.within(-0.3, 0.3) * s;
        let ty = s * self.r.within(0.45, 0.75);
        let tz = z + self.r.within(-0.3, 0.3) * s;
        let top = [tx, ty, tz];
        let mut ring = [[0.0; 3]; 5];
        for (i, at) in ring.iter_mut().enumerate() {
            let a = a0 + i as f64 / 5.0 * TAU;
            let q = s * self.r.within(0.7, 1.3);
            *at = [x + a.cos() * q, 0.0, z + a.sin() * q * 0.85];
        }
        for i in 0..5 {
            let (a, b) = (ring[i], ring[(i + 1) % 5]);
            let (mx, mz) = ((a[0] + b[0]) / 2.0 - x, (a[2] + b[2]) / 2.0 - z);
            let l = mx.hypot(mz);
            let l = if l == 0.0 { 1.0 } else { l };
            self.tri(m, a, b, top, [mx / l * 0.7, 0.72, mz / l * 0.7]);
        }
    }
}

/// Whether a place is paved: nothing grows there but now and then a tuft.
fn on_paved(f: &Floor) -> bool {
    f.cobble < 0.03 || f.flags < 0.03
}

/// How much is strewn by the setting `strewn`: past the usual amount the slider adds only a little, so that the
/// triangles stay within their budget.
fn much_of(d: &Val) -> f64 {
    let strewn = d.n("strewn");
    if strewn <= 60.0 {
        strewn / 60.0
    } else {
        1.0 + (strewn - 60.0) / 800.0
    }
}
/// The materials of what is strewn, and of the small stones.
fn begin<'a>(k: &'a mut Kit, d: &Val, r: &'a mut Draw) -> (Strew<'a>, [usize; 4]) {
    let part = k.part("ground");
    let season = d.s("season");
    let winter = season == "winter";
    let mut s = Strew { k, r, part, wet: d.n("wet"), blade: [0; 5], leafy: Vec::new() };
    let colours = grass_colours(season);
    s.blade = std::array::from_fn(|i| s.mat(rgb(colours[i]), Stuff::Grass));
    s.leafy = if winter {
        s.blade.to_vec()
    } else {
        ["#587438", "#6b8640"]
            .iter()
            .map(|c| {
                let c = rgb(c);
                let c = if season == "autumn" {
                    let to = rgb("#8a7030");
                    std::array::from_fn(|i| round(mix(c[i], to[i], 0.45)))
                } else {
                    c
                };
                s.mat(c, Stuff::Grass)
            })
            .collect()
    };
    let stones = ["#776e60", "#827868", "#6b655b", "#8a7f6c"].map(|c| s.mat(rgb(c), Stuff::Stone));
    (s, stones)
}

/// The feet of things: a ring of blades just outside each cleared place.
fn feet<'c>(s: &mut Strew, look: &Look, much: f64, calm: impl Iterator<Item = &'c Yard>) {
    for c in calm {
        let [w, h] = c.d.unwrap_or([0.0, 0.0]);
        let around = match c.r {
            Some(rad) => TAU * rad,
            None => 2.0 * (w + h),
        };
        let n = f64::min(70.0, round(around * 3.2 * much));
        let mut i = 0.0;
        while i < n {
            let t = (i + s.r.within(-0.4, 0.4)) / n;
            let (x, z) = if let Some(rad) = c.r {
                let q = rad + s.r.within(0.02, 0.2);
                (c.at[0] + (t * TAU).cos() * q, c.at[1] + (t * TAU).sin() * q)
            } else {
                let p = t * around;
                let o = s.r.within(0.02, 0.2);
                let (x, z) = if p < w {
                    (p - w / 2.0, h / 2.0 + o)
                } else if p < w + h {
                    (w / 2.0 + o, h / 2.0 - (p - w))
                } else if p < 2.0 * w + h {
                    (w / 2.0 - (p - w - h), -h / 2.0 - o)
                } else {
                    (-w / 2.0 - o, p - 2.0 * w - h - h / 2.0)
                };
                (x + c.at[0], z + c.at[1])
            };
            i += 1.0;
            let f = look.floors(x, z);
            if f.earth.min(f.cobble).min(f.flags) < 0.0 || noise(x * 1.7, z * 1.7) < 0.38 {
                continue;
            }
            let high = s.r.within(0.07, 0.17);
            s.tuft(x, z, high, 6, 2);
        }
    }
}

/// Small stones, on the paths and beside them; `spot` draws a place for one.
fn pebbles(s: &mut Strew, look: &Look, stones: [usize; 4], n: usize, spot: &dyn Fn(&mut Draw) -> (f64, f64)) {
    for _ in 0..n {
        let (x, z) = spot(s.r);
        let f = look.floors(x, z);
        let near = f.earth.min(f.cobble);
        if f.foot < 0.0 || on_paved(&f) {
            continue;
        }
        if !(near < 0.4 && near > -0.45) && !s.r.is(0.1) {
            continue;
        }
        let size = s.r.within(0.018, 0.05);
        let size = size * if s.r.is(0.04) { 2.4 } else { 1.0 };
        let m = stones[whole(s.r.next() * 4.0) as usize];
        s.stone(x, z, size, m);
    }
}

/// A place of the disc round the middle that the mock-up strews over.
fn disc(reach: f64) -> impl Fn(&mut Draw) -> (f64, f64) {
    move |r| {
        let a = r.next() * TAU;
        let dist = r.next().sqrt() * reach * 0.85;
        (a.cos() * dist, a.sin() * dist)
    }
}

/// Strews small things on the ground of a description: `look` is the ground itself, `calm` the places round the feet of
/// things.
pub fn strew(k: &mut Kit, d: &Val, r: &mut Draw, look: &Look, calm: &[Yard]) {
    let much = much_of(d);
    if much <= 0.0 {
        return;
    }
    let reach = f64::min(22.0, d.n("size") - 0.5);
    let season = d.s("season");
    let (winter, seed) = (season == "winter", look.seed);
    let (mut s, stones) = begin(k, d, r);
    let r1 = f64::min(9.5, reach);
    turf(&mut s, look, much, [-r1, -r1, r1, r1], &|x, z| x.hypot(z), r1, winter);
    grasses(&mut s, look, much, [-reach, -reach, reach, reach], &|x, z| x.hypot(z), reach, winter);
    feet(&mut s, look, much, calm.iter());
    pebbles(&mut s, look, stones, round(520.0 * much) as usize, &disc(reach));
    // flowers, in drifts of one sort
    if season == "spring" || season == "summer" {
        flowers(&mut s, look, round(55.0 * much * if season == "spring" { 1.6 } else { 1.0 }) as usize, &disc(reach), season == "spring");
    }
    // fallen leaves: in heaps and along the borders, curled so that they catch the light
    if season == "autumn" || winter {
        leaves(&mut s, look, round(if season == "autumn" { 3800.0 } else { 500.0 } * much), &disc(reach), seed, season == "autumn");
    }
}

/// Strews one rectangle `[x0, z0, x1, z1]` of a ground that goes on: as thick as the mock-up strews round its middle,
/// by the place alone, so that the rectangle looks the same whatever lies beside it. `r` is drawn from the rectangle's
/// own seed.
pub fn strew_patch(k: &mut Kit, d: &Val, r: &mut Draw, look: &Look, calm: &[Yard], rect: [f64; 4]) {
    let much = much_of(d);
    if much <= 0.0 {
        return;
    }
    let season = d.s("season");
    let (winter, seed) = (season == "winter", look.seed);
    let [x0, z0, x1, z1] = rect;
    let (mut s, stones) = begin(k, d, r);
    // the disc of the mock-up that its counts go by is 1100 square metres
    let share = (x1 - x0) * (z1 - z0) / 1100.0;
    let inside = move |r: &mut Draw| {
        let x = r.within(x0, x1);
        (x, r.within(z0, z1))
    };
    turf(&mut s, look, much, rect, &|_, _| 7.0, f64::INFINITY, winter);
    grasses(&mut s, look, much, rect, &|_, _| 8.0, f64::INFINITY, winter);
    feet(&mut s, look, much, calm.iter().filter(|c| c.at[0] >= x0 && c.at[0] < x1 && c.at[1] >= z0 && c.at[1] < z1));
    pebbles(&mut s, look, stones, round(520.0 * much * share) as usize, &inside);
    if season == "spring" || season == "summer" {
        flowers(&mut s, look, round(55.0 * much * share * if season == "spring" { 1.6 } else { 1.0 }) as usize, &inside, season == "spring");
    }
    if season == "autumn" || winter {
        leaves(&mut s, look, round(if season == "autumn" { 3800.0 } else { 500.0 } * much * share), &inside, seed, season == "autumn");
    }
}

/// The short turf round the middle: small upright blades that make the flat sheet read as grass from near.
fn turf(s: &mut Strew, look: &Look, much: f64, rect: [f64; 4], far_of: &dyn Fn(f64, f64) -> f64, r1: f64, winter: bool) {
    let step1 = 0.29 / much.sqrt();
    let mut count = 0;
    let mut gz = rect[1];
    while gz < rect[3] {
        let mut gx = rect[0];
        while gx < rect[2] {
            let x = gx + s.r.next() * step1;
            let z = gz + s.r.next() * step1;
            gx += step1;
            let dist = far_of(x, z);
            if dist > r1 || count > 10000 || look.floors(x, z).foot < 0.0 {
                continue;
            }
            let f = look.floors(x, z);
            if f.earth.min(f.cobble).min(f.flags) < 0.06 || look.worn(x, z, &f) > -0.06 || (winter && look.snow_at(x, z) > 0.4 && !s.r.is(0.12)) {
                continue;
            }
            let tone = 1 + whole(s.r.next() * 3.0);
            let n = if dist < 6.0 {
                4
            } else if dist < 8.0 {
                3
            } else {
                2
            };
            for i in 0..n {
                let px = x + s.r.within(-0.14, 0.14);
                let pz = z + s.r.within(-0.14, 0.14);
                let h = s.r.within(0.045, 0.1);
                let w = s.r.within(0.006, 0.011);
                let g = s.r.next() * TAU;
                let lean = s.r.within(0.08, 0.45);
                let mat = s.blade[if i & 1 != 0 { 4 } else { (tone - 1) as usize }];
                s.sprig(px, pz, h, w, g, lean, mat);
                count += 1;
            }
        }
        gz += step1;
    }
}

/// Taller grass in loose groups: along paths and walls, round trunks and stones, and where the noise gathers it.
fn grasses(s: &mut Strew, look: &Look, much: f64, rect: [f64; 4], far_of: &dyn Fn(f64, f64) -> f64, reach: f64, winter: bool) {
    let step0 = 0.5 / much.sqrt();
    let mut count = 0;
    let mut gz = rect[1];
    while gz < rect[3] {
        let mut gx = rect[0];
        while gx < rect[2] {
            let x = gx + s.r.next() * step0;
            let z = gz + s.r.next() * step0;
            gx += step0;
            let dist = far_of(x, z);
            if dist > reach || count > 15000 || look.floors(x, z).foot < 0.0 {
                continue;
            }
            let f = look.floors(x, z);
            let near = f.earth.min(f.cobble).min(f.flags);
            let foot = f.foot;
            if on_paved(&f) {
                if s.r.is(0.012) {
                    s.tuft(x, z, 0.06, 4, 2);
                    count += 4;
                }
                continue;
            }
            if f.earth < 0.0 {
                if f.earth < -0.3 {
                    if f.wide > 1.5 && f.side.abs() < f.wide * 0.15 && s.r.is(0.35) {
                        s.tuft(x, z, 0.07, 6, 2);
                        count += 6;
                    }
                    continue;
                }
                if !s.r.is(0.3) {
                    continue;
                }
            }
            let edge = (near > -0.1 && near < 0.5) || foot < 0.45;
            let thick = noise(x * 0.55 + look.seed, z * 0.55);
            let far = if reach.is_finite() { 1.0 - 0.5 * step(12.0, reach, dist) } else { 1.0 };
            if !edge && look.worn(x, z, &f) > 0.0 {
                continue;
            }
            let close = 1.0 - step(5.0, 11.0, dist);
            let chance = if edge {
                0.85
            } else if thick > 0.58 {
                0.65
            } else {
                0.12 + 0.34 * close
            };
            if !s.r.is(chance * far) {
                continue;
            }
            let tall = if foot < 0.45 {
                0.18
            } else if edge {
                0.13
            } else if thick > 0.68 {
                0.16
            } else {
                0.09
            };
            let n = if edge {
                9
            } else if thick > 0.58 {
                8
            } else {
                6
            };
            let high = tall * s.r.within(0.7, 1.3);
            s.tuft(x, z, high, n, if thick > 0.6 { 2 } else { 3 });
            count += n;
            if edge && s.r.is(0.35) {
                let px = x + s.r.within(-0.2, 0.2);
                let pz = z + s.r.within(-0.2, 0.2);
                s.tuft(px, pz, tall * 0.65, 5, 2);
                count += 5;
            }
            if !winter && s.r.is(0.08) {
                let px = x + s.r.within(-0.2, 0.2);
                let pz = z + s.r.within(-0.2, 0.2);
                let size = s.r.within(0.06, 0.12);
                let n = 5 + whole(s.r.next() * 3.0) as usize;
                s.broadleaf(px, pz, size, n);
                count += 12;
            }
        }
        gz += step0;
    }
}

/// Flowers of spring and summer: drifts of one sort, each bloom of five petals round a heart.
fn flowers(s: &mut Strew, look: &Look, drifts: usize, spot: &dyn Fn(&mut Draw) -> (f64, f64), spring: bool) {
    let colours = if spring { ["#e8e2cc", "#d9b13e", "#9a7fae", "#d58f9c"] } else { ["#e6dfc8", "#d8a73a", "#b4493a", "#7d70a8"] };
    let hues = colours.map(|c| s.mat(rgb(c), Stuff::Cloth));
    let heart = s.mat(rgb("#b7872c"), Stuff::Cloth);
    let stalk = s.mat(rgb("#5f7638"), Stuff::Grass);
    for _ in 0..drifts {
        let (cx, cz) = spot(s.r);
        let hue = hues[whole(s.r.next() * hues.len() as f64) as usize];
        let m = 3 + whole(s.r.next() * 9.0);
        let high = s.r.within(0.07, 0.19);
        for _ in 0..m {
            let x = cx + s.r.within(-0.45, 0.45);
            let z = cz + s.r.within(-0.35, 0.35);
            let f = look.floors(x, z);
            if f.foot < 0.0 || f.earth.min(f.cobble).min(f.flags) < 0.08 {
                continue;
            }
            let h = high * s.r.within(0.7, 1.25);
            let px = x + s.r.within(-0.03, 0.03);
            let pz = z + s.r.within(-0.03, 0.03);
            let p = [px, h, pz];
            let size = s.r.within(0.022, 0.036);
            let t = s.r.next() * TAU;
            s.tri(stalk, [x - 0.005, 0.0, z], [x + 0.005, 0.0, z], p, [0.0, 0.8, 0.6]);
            let at = |g: f64, q: f64, y: f64| [p[0] + (t + g).cos() * q, p[1] + y, p[2] + (t + g).sin() * q];
            for q in 0..5 {
                let g = f64::from(q) / 5.0 * TAU;
                s.tri(hue, p, at(g - 0.55, size, 0.006), at(g + 0.55, size, 0.006), [0.0, 1.0, 0.25]);
            }
            s.tri(heart, at(0.0, size * 0.35, 0.012), at(2.1, size * 0.35, 0.012), at(4.2, size * 0.35, 0.012), [0.0, 1.0, 0.3]);
        }
    }
}

/// The fallen leaves of autumn, and what is left of them in winter.
fn leaves(s: &mut Strew, look: &Look, n: f64, spot: &dyn Fn(&mut Draw) -> (f64, f64), seed: f64, autumn: bool) {
    let colours: &[&str] = if autumn { &["#a57a32", "#95532b", "#aa8a3c", "#836330", "#74462a"] } else { &["#7d6544", "#6d583e", "#8a7250"] };
    let hues: Vec<usize> = colours.iter().map(|c| s.mat(rgb(c), Stuff::Cloth)).collect();
    let (mut i, mut done) = (0.0, 0.0);
    while i < n && done < n * 0.6 {
        i += 1.0;
        let (x, z) = spot(s.r);
        let f = look.floors(x, z);
        let near = f.earth.min(f.cobble).min(f.flags);
        let heap = noise(x * 0.7 + seed * 5.0, z * 0.7);
        if f.foot < 0.0 || heap < 0.5 && !(near.abs() < 0.25 && s.r.is(0.6)) {
            continue;
        }
        let l = s.r.within(0.032, 0.07);
        let g = s.r.next() * TAU;
        let (c, sn) = (g.cos() * l, g.sin() * l);
        let y = s.r.within(0.012, 0.035);
        // the mock-up asks for a second number when the first sum is not zero
        let first = heap * 23.0 + s.r.next() * 2.2;
        let pick = if first != 0.0 { ((heap * 23.0 + s.r.next() * 2.2).floor() % hues.len() as f64) as usize } else { 0 };
        let hue = hues[pick];
        let lift = s.r.within(-0.018, 0.018);
        let nx = s.r.within(-0.4, 0.4);
        let nz = s.r.within(-0.3, 0.5);
        let n2 = [nx, 1.0, nz];
        s.tri(hue, [x - c, y, z - sn], [x - sn * 0.55, y + lift, z + c * 0.55], [x + c, y, z + sn], n2);
        s.tri(hue, [x - c, y, z - sn], [x + c, y, z + sn], [x + sn * 0.55, y - lift * 0.5, z - c * 0.55], n2);
        done += 1.0;
    }
}
