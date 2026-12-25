//! The kinds of tree: broad crowns (oak, apple), birch and pine.
use super::{bark, bend, blade_on, clump, leaf_axes, leaf_mats, Lean, limb, rand3, roots, season, snow_mat, sphere, times, tree_range, tri, twigs};
use crate::kinds::{Choice, Kind, Group};
use solid::math::{add, cross, len, mix, mixv, mul, noise, round, sub, unit, whole, TAU, V3};
use solid::{BallOpt, Draw, Kit, Stuff, TubeOpt, Val};

const G: Group = Group::Nature;
/// Under this height a body walks: the leaves of a broad crown that a lighter make enlarges stay above it.
const HEAD: f64 = 1.65;

/// The limb of a crown: its direction and the clumps it leads to.
struct End {
    dir: V3,
    of: Vec<V3>,
}

/// The shape of a broad crown, which its limbs are led to and its leaves are set in.
struct Crown {
    /// Where its clumps are.
    spots: Vec<V3>,
    /// Its middle.
    mid: V3,
    /// How far the foot of the middle is leant.
    off: V3,
    /// Its half width, its half height and the size of a clump.
    rx: f64,
    ry: f64,
    clump: f64,
}

/// Broad crowns, oak and apple. Clumps are placed first, inside the shape of the crown; then limbs are led to them,
/// so the crown always has the shape asked for.
fn broad(k: &mut Kit, d: &Val, r: &mut Draw, sort: &str) {
    let apple = sort == "apple";
    let when = d.s("season");
    let winter = when == "winter";
    let mut lighter = Lean::of(d);
    lighter.head = HEAD;
    let wood = bark(k, sort);
    let snow = winter.then(|| snow_mat(k));
    let crown = broad_skeleton(k, d, r, apple, wood, snow, &mut lighter);
    if winter {
        return;
    }
    broad_leaves(k, d, r, sort, &crown, &mut lighter);
    if apple {
        if when == "spring" {
            blossom(k, r, &crown, &mut lighter);
        } else {
            fruit(k, r, when, &crown, &mut lighter);
        }
    }
}

/// The wood of a broad crown: trunk, roots and limbs, with the snow on them and the bare twigs of winter.
fn broad_skeleton(k: &mut Kit, d: &Val, r: &mut Draw, apple: bool, wood: usize, snow: Option<usize>, lighter: &mut Lean) -> Crown {
    let h = d.n("tall");
    let (old, wide) = (d.n("age") / 100.0, d.n("spread") / 100.0);
    let winter = d.s("season") == "winter";
    let thick = h * if apple { 0.034 } else { 0.03 } * (0.6 + 0.8 * old);
    let fork = h * if apple { 0.23 } else { 0.27 } * r.within(0.85, 1.15);
    let lean = d.n("lean") / 100.0 * h * 0.35;
    let la = r.next() * TAU;
    let off = [la.cos() * lean, 0.0, la.sin() * lean * 0.5];
    let rx0 = h * if apple { 0.46 } else { 0.38 } * (0.6 + 0.75 * wide);
    let ry0 = (h - fork) * if apple { 0.47 } else { 0.5 };
    let crown = add([0.0, h - ry0 - h * 0.02, 0.0], off);
    let top = add([0.0, fork, 0.0], mul(off, 0.35));
    let bx = r.within(-0.6, 0.6) * thick;
    let bz = r.within(-0.6, 0.6) * thick;
    let trunk = [[0.0, -0.0, 0.0], [0.0, thick * 1.1, 0.0], add(mixv([0.0; 3], top, 0.55), [bx, 0.0, bz]), top];
    let sides = if lighter.full() { 11 } else { 6 };
    k.tube("wood", wood, &trunk, &[thick * 1.55, thick * 1.08, thick * 0.95, thick * 0.9], TubeOpt { sides, cap: false });
    roots(k, r, wood, thick, if apple { 4 } else { 6 }, lighter);
    // clumps over the shell of the crown (spread evenly, then jolted), a few within
    let n = round(if apple { 24.0 } else { 34.0 } * (0.75 + 0.5 * wide)) as usize;
    let mut spots = Vec::with_capacity(n);
    let a0 = r.next() * TAU;
    let cs = rx0 * if apple { 0.27 } else { 0.245 };
    for i in 0..n {
        let y = 1.0 - (i as f64 + 0.5) / n as f64 * 1.62;
        let s = (1.0 - y * y).max(0.0).sqrt();
        let a = a0 + i as f64 * 2.4 + r.within(-0.45, 0.45);
        let f = if i % 5 == 4 { r.within(0.25, 0.55) } else { r.within(0.72, 1.02) } * (0.85 + 0.3 * noise(a * 1.3 + d.n("seed"), y * 2.2));
        spots.push(add(crown, [a.cos() * s * rx0 * f, y * ry0 * f * if y < 0.0 { 0.8 } else { 1.0 }, a.sin() * s * rx0 * f * 0.92]));
    }
    // limbs: sectors round the trunk and one leader upward
    let m = if apple { 4 } else { 5 };
    let b0 = r.next() * TAU;
    let mut ends = Vec::with_capacity(m + 1);
    for i in 0..m {
        let a = b0 + i as f64 / m as f64 * TAU + r.within(-0.3, 0.3);
        let up = r.within(0.15, 0.55);
        ends.push(End { dir: unit([a.cos(), up, a.sin()]), of: Vec::new() });
    }
    ends.push(End { dir: [0.0, 1.0, 0.0], of: Vec::new() });
    for &p in &spots {
        let v = unit(sub(p, top));
        let (mut best, mut bd) = (0, -9.0);
        for (at, e) in ends.iter().enumerate() {
            let x = solid::math::dot(v, e.dir);
            if x > bd {
                bd = x;
                best = at;
            }
        }
        ends[best].of.push(p);
    }
    for e in &ends {
        if e.of.is_empty() {
            continue;
        }
        let mut mid = [0.0; 3];
        for &p in &e.of {
            mid = add(mid, mul(p, 1.0 / e.of.len() as f64));
        }
        let tip = mixv(top, mid, 0.78);
        let path = bend(r, add(top, [0.0, -thick * 0.7, 0.0]), tip, 5, if apple { 0.16 } else { 0.11 }, if apple { 0.04 } else { 0.09 });
        let r0 = thick * (0.34 + 0.06 * (e.of.len() as f64).min(6.0));
        limb(k, wood, &path, r0, r0 * 0.34, 7, snow, lighter);
        for &p in &e.of {
            let (mut j, mut near) = (1, 1e9);
            for (i, at) in path.iter().enumerate().skip(1) {
                let l = len(sub(*at, p)) + (at[1] - p[1]).max(0.0) * 1.5;
                if l < near {
                    near = l;
                    j = i;
                }
            }
            let t = r0 * mix(1.0, 0.34, j as f64 / (path.len() - 1) as f64) * 0.7;
            let br = bend(r, path[j], p, 3, 0.14, 0.08);
            limb(k, wood, &br, t, thick * 0.07, 5, snow, lighter);
            if winter {
                twigs(k, r, wood, p, unit(sub(p, path[j])), cs * 1.35, if apple { 5 } else { 6 }, thick * 0.075, snow, lighter);
                twigs(k, r, wood, br[2], unit(sub(br[2], br[1])), cs, 2, thick * 0.08, snow, lighter);
            }
        }
    }
    Crown { spots, mid: crown, off, rx: rx0, ry: ry0, clump: cs }
}

/// The leaves of a broad crown: a clump at each spot and a few about the middle.
fn broad_leaves(k: &mut Kit, d: &Val, r: &mut Draw, sort: &str, shape: &Crown, lighter: &mut Lean) {
    let h = d.n("tall");
    let apple = sort == "apple";
    let full = d.n("leaves") / 100.0;
    let when = d.s("season");
    let &Crown { ref spots, mid: crown, rx: rx0, ry: ry0, clump: cs, .. } = shape;
    let sets = leaf_mats(k, sort, when);
    let thin = if when == "autumn" {
        0.78
    } else if when == "spring" {
        if apple {
            0.6
        } else {
            0.85
        }
    } else {
        1.0
    };
    let sz = (h / if apple { 4.0 } else { 7.0 }).powf(0.4);
    let l = if apple { 0.11 } else { 0.135 } * sz * (1.12 - 0.12 * thin);
    let per = round(if apple { 300.0 } else { 295.0 } * (0.25 + 0.95 * full) * thin).min(round(if apple { 9000.0 } else { 11000.0 } / spots.len() as f64));
    for &p in spots {
        let set = sets[whole(r.next() * sets.len() as f64) as usize];
        let c = cs * r.within(0.85, 1.25);
        let count = round(per * r.within(0.82, 1.1));
        clump(k, r, p, [c * 1.08, c * 0.76, c * 1.08], count, l, set, crown, ry0, lighter);
    }
    // a few clumps about the middle, so that one does not see straight through the heart of the crown
    for i in 0..4 {
        let x = r.within(-0.35, 0.35) * rx0;
        let y = r.within(-0.25, 0.35) * ry0;
        let z = r.within(-0.35, 0.35) * rx0;
        clump(k, r, add(crown, [x, y, z]), [cs * 1.1, cs * 0.8, cs * 1.1], round(per * 0.4), l * 1.25, sets[i % sets.len()], crown, ry0, lighter);
    }
}

/// The blossom of an apple tree in spring.
fn blossom(k: &mut Kit, r: &mut Draw, shape: &Crown, lighter: &mut Lean) {
    let &Crown { ref spots, clump: cs, .. } = shape;
    let w = [k.mat("#e4cfc4", Stuff::Leaf, None), k.mat("#efe3d6", Stuff::Leaf, None), k.mat("#d9a9a6", Stuff::Leaf, None)];
    let clusters = round(460.0 / spots.len() as f64).min(20.0);
    for &p in spots {
        let mut j = 0.0;
        while j < clusters {
            let q = unit(add(sphere(r), [0.0, 0.25, 0.2]));
            let o = add(p, mul(times(q, [1.0, 0.76, 1.0]), cs * r.within(0.96, 1.13)));
            let m = w[whole(r.next() * 3.0) as usize];
            for _ in 0..8 {
                let n = unit(add(add(q, mul(rand3(r), 0.5)), [0.0, 0.5, 0.0]));
                let mat = if r.is(0.8) { m } else { w[whole(r.next() * 3.0) as usize] };
                let at = add(o, mul(rand3(r), 0.1));
                let axes = leaf_axes(n, r);
                if let Some((longer, wider)) = lighter.leaf(false) {
                    blade_on(k, "leaves", mat, at, axes, n, 0.11 * longer, 0.11 * wider);
                }
            }
            j += 1.0;
        }
    }
}

/// The fruit of an apple tree, on the crown and, in autumn, under it.
fn fruit(k: &mut Kit, r: &mut Draw, when: &str, shape: &Crown, lighter: &mut Lean) {
    let &Crown { ref spots, off, rx: rx0, clump: cs, .. } = shape;
    let skin = [k.mat(if when == "autumn" { "#ad3a2a" } else { "#bf5136" }, Stuff::Cloth, None), k.mat("#c99a34", Stuff::Cloth, None)];
    // a lighter make shows every other fruit, a little larger and rounder by less
    let (rows, sides, size) = if lighter.full() { (3, 6, 0.064) } else { (2, 4, 0.085) };
    let part = if lighter.full() { 1.0 } else { 0.5 };
    let mut fruit = |k: &mut Kit, p: V3, m: usize| {
        if lighter.keeps(part) {
            k.ball("fruit", m, p, [size; 3], BallOpt { rows, sides, ..BallOpt::default() });
        }
    };
    for _ in 0..if when == "autumn" { 90 } else { 60 } {
        let p = spots[whole(r.next() * spots.len() as f64) as usize];
        let q = unit(add(sphere(r), [0.0, -0.1, 0.55]));
        let at = add(p, mul(times(q, [1.0, 0.76, 1.0]), cs * r.within(1.0, 1.1)));
        let m = skin[whole(r.next() * 2.0) as usize];
        fruit(k, at, m);
    }
    if when == "autumn" {
        for _ in 0..10 {
            let a = r.next() * TAU;
            let f = r.within(0.3, 1.0) * rx0;
            let m = skin[whole(r.next() * 2.0) as usize];
            fruit(k, [off[0] + a.cos() * f, 0.05, off[2] + a.sin() * f], m);
        }
    }
}

/// A clump of leaves or twigs a birch hangs at the end of a branch.
struct Tuft {
    p: V3,
    o: V3,
    s: f64,
}

/// Birch: a slim leader (sometimes two), light branches, hanging sprays.
fn birch(k: &mut Kit, d: &Val, r: &mut Draw) {
    let h = d.n("tall");
    let (old, full, wide) = (d.n("age") / 100.0, d.n("leaves") / 100.0, d.n("spread") / 100.0);
    let winter = d.s("season") == "winter";
    let wood = bark(k, "birch");
    let snow = winter.then(|| snow_mat(k));
    let mut lighter = Lean::of(d);
    let dk = k.mat("#514439", Stuff::Bark, None);
    let thick0 = h * 0.016 * (0.7 + 0.7 * old);
    let stems = if r.is(0.35) { 2 } else { 1 };
    let sets = if winter { Vec::new() } else { leaf_mats(k, "birch", d.s("season")) };
    let la = r.next() * TAU;
    let lean = d.n("lean");
    let crown = [la.cos() * lean / 200.0 * h, h * 0.66, la.sin() * lean / 300.0 * h];
    let mut clumps = Vec::new();
    roots(k, r, wood, thick0 * 1.05, 4, &lighter);
    for s in 0..stems {
        let side = if stems > 1 {
            if s != 0 {
                1.0
            } else {
                -1.0
            }
        } else {
            0.0
        };
        let high = h * if s != 0 { r.within(0.72, 0.85) } else { 0.97 };
        let x = side * h * 0.09 + r.within(-0.03, 0.03) * h;
        let z = r.within(-0.04, 0.04) * h;
        let top = add([x, high, z], [crown[0], 0.0, crown[2]]);
        let path = bend(r, [side * thick0 * 0.7, 0.0, 0.0], top, 8, 0.035, 0.0);
        let mut rs: Vec<f64> = (0..path.len()).map(|i| mix(thick0 * if s != 0 { 0.85 } else { 1.0 }, 0.012, (i as f64 / 8.0).powf(1.1))).collect();
        rs[0] *= 1.45;
        let sides = if lighter.full() { 9 } else { 5 };
        k.tube("wood", wood, &path, &rs, TubeOpt { sides, cap: false });
        let at = |t: f64| {
            let i = (whole(t * 8.0) as usize).min(7);
            mixv(path[i], path[i + 1], t * 8.0 - i as f64)
        };
        let n = round(if stems > 1 { 9.0 } else { 15.0 } * (0.8 + 0.3 * wide)) as usize;
        let mut a = r.next() * TAU;
        for i in 0..n {
            let t = mix(0.34, 0.95, (i as f64 + r.within(0.0, 0.7)) / n as f64);
            let from = at(t);
            a += 2.4 + r.within(-0.3, 0.3);
            let l = h * (0.1 + 0.17 * wide) * (1.12 - t * 0.75) * r.within(0.8, 1.25);
            let to = add(from, [a.cos() * l, l * r.within(0.35, 0.8), a.sin() * l]);
            let br = bend(r, from, to, 4, 0.09, 0.16);
            let thick = (thick0 * (1.0 - t) * 0.6).max(0.012);
            limb(k, if t > 0.6 { dk } else { wood }, &br, thick, 0.007, 4, snow, &lighter);
            clumps.push(Tuft { p: br[4], o: unit(sub(br[4], br[3])), s: 1.0 });
            clumps.push(Tuft { p: br[2], o: [0.0, 1.0, 0.0], s: 0.7 });
        }
        clumps.push(Tuft { p: path[8], o: [0.0, 1.0, 0.0], s: 0.9 });
        clumps.push(Tuft { p: path[7], o: [0.0, 1.0, 0.0], s: 1.0 });
    }
    let c_size = h * 0.062 * (0.8 + 0.45 * wide);
    for c in &clumps {
        if winter {
            twigs(k, r, dk, c.p, add(c.o, [0.0, -0.7, 0.0]), c_size * 2.1 * c.s, 4, 0.008, snow, &mut lighter);
            continue;
        }
        let set = sets[whole(r.next() * sets.len() as f64) as usize];
        let m = round((40.0 + 215.0 * full) * c.s);
        clump(k, r, add(c.p, [0.0, -c_size * 0.35, 0.0]), [c_size * 0.95 * c.s, c_size * 1.5 * c.s, c_size * 0.95 * c.s], m, 0.09, set, crown, h * 0.33, &mut lighter);
        // sprays that hang under the clump
        for _ in 0..2 {
            let x = r.within(-c_size, c_size);
            let y = -c_size * r.within(0.6, 1.2);
            let z = r.within(-c_size, c_size);
            let q = add(c.p, [x, y, z]);
            let e = round(5.0 + 13.0 * full) as usize;
            for i in 0..e {
                let x = r.within(-0.07, 0.07);
                let z = r.within(-0.07, 0.07);
                let p = add(q, [x, -(i as f64) * 0.07, z]);
                let o = unit([p[0] - crown[0], 0.4, p[2] - crown[2]]);
                let mat = set[if r.is(0.3) { 0 } else { 1 }];
                let flat = rand3(r);
                let axes = leaf_axes(flat, r);
                if let Some((longer, wider)) = lighter.leaf(false) {
                    blade_on(k, "leaves", mat, p, axes, o, 0.095 * longer, 0.07 * wider);
                }
            }
        }
    }
}

/// A jagged pointed piece of needles from `p` along `a`, spread to the side `b`.
#[allow(clippy::too_many_arguments)]
fn spray(k: &mut Kit, p: V3, a: V3, b: V3, l: f64, w: f64, n: V3, mat: usize) {
    let tip = add(p, mul(a, l));
    let m = add(p, mul(a, l * 0.42));
    tri(k, "leaves", mat, p, add(add(m, mul(b, w)), [0.0, -l * 0.08, 0.0]), add(p, mul(a, l * 0.62)), n);
    tri(k, "leaves", mat, p, add(add(m, mul(b, -w)), [0.0, -l * 0.08, 0.0]), add(p, mul(a, l * 0.62)), n);
    tri(k, "leaves", mat, add(m, mul(b, w * 0.38)), add(m, mul(b, -w * 0.38)), tip, n);
}

/// Pine: rings of drooping boughs, each a fan of ragged needle sprays.
fn pine(k: &mut Kit, d: &Val, r: &mut Draw) {
    let h = d.n("tall");
    let (old, full, wide) = (d.n("age") / 100.0, d.n("leaves") / 100.0, d.n("spread") / 100.0);
    let when = d.s("season");
    let wood = bark(k, "pine");
    let thick0 = h * 0.02 * (0.65 + 0.75 * old);
    let colours = match when {
        "spring" => ["#2f4a38", "#42603f", "#5f7c48"],
        "autumn" => ["#32452f", "#455a39", "#5f7043"],
        "winter" => ["#32453f", "#43584d", "#63766a"],
        _ => ["#2b4437", "#3b5940", "#53704a"],
    };
    let tint = colours.map(|c| k.mat(c, Stuff::Leaf, None));
    let snow = (when == "winter").then(|| snow_mat(k));
    let la = r.next() * TAU;
    let lx = la.cos() * d.n("lean") / 100.0 * h * 0.14;
    let lz = la.sin() * d.n("lean") / 100.0 * h * 0.14;
    let axis = |t: f64| [lx * t * t, h * t, lz * t * t];
    let trunk = [0.0, 0.04, 0.15, 0.4, 0.6, 0.8, 0.99].map(axis);
    let radii = [thick0 * 1.5, thick0 * 1.08, thick0 * 0.95, thick0 * 0.75, thick0 * 0.55, thick0 * 0.33, 0.02];
    let mut lighter = Lean::of(d);
    let sides = if lighter.full() { 10 } else { 5 };
    k.tube("wood", wood, &trunk, &radii, TubeOpt { sides, cap: false });
    roots(k, r, wood, thick0, 5, &lighter);
    let low = r.within(0.17, 0.27) + old * 0.08;
    let tiers = round(mix(10.0, 13.0, (h - 3.0) / 9.0)) as i64;
    let sz = (h / 8.0).powf(0.6);
    let reach = h * (0.13 + 0.2 * wide);
    // a few dead stubs under the crown
    for _ in 0..5 {
        let t = r.within(0.08, low);
        let a = r.next() * TAU;
        let f = axis(t);
        let tip = add(f, [a.cos() * thick0 * 2.6, -thick0 * 0.3, a.sin() * thick0 * 2.6]);
        if lighter.full() {
            k.tube("wood", wood, &[f, tip], &[thick0 * 0.16, 0.008], TubeOpt { sides: 4, cap: false });
        }
    }
    let mut a = r.next() * TAU;
    for i in 0..tiers {
        let u = i as f64 / (tiers - 1) as f64;
        let t = mix(low, 0.93, u);
        let lt = (reach * (1.0 - u).powf(0.72) + 0.28 * sz) * if i != 0 { 1.0 } else { 0.85 };
        let n = if i > tiers - 3 { 4 } else { 5 };
        for _ in 0..n {
            a += TAU / n as f64 + r.within(-0.35, 0.35);
            let l = lt * r.within(0.72, 1.18);
            let dir = [a.cos(), 0.0, a.sin()];
            let side = [-dir[2], 0.0, dir[0]];
            let f = add(axis(t + r.within(-0.025, 0.025)), [0.0; 3]);
            let droop = r.within(0.2, 0.42) * (1.0 - u * 0.8);
            let along = |s: f64| add(f, [dir[0] * l * s, l * (0.16 * s - droop * (s * 2.2).sin() + (s - 0.65).max(0.0) * 0.5 * droop + u * 0.35 * s), dir[2] * l * s]);
            let path = [0.0, 0.3, 0.6, 0.85].map(along);
            // the needles hide the boughs: a lighter make leaves them out, but not their snow
            if lighter.full() {
                limb(k, wood, &path, (thick0 * (1.0 - t) * 0.55).max(0.012), 0.006, 4, snow, &lighter);
            }
            let bough = Bough { dir, side, length: l, out: u };
            needles(k, r, &bough, along, (full, sz), tint, snow, &mut lighter);
        }
    }
    pine_top(k, r, h, sz, axis, tint);
}

/// One bough of a pine: the way it goes and to its side, how long it is, and how high its tier is (0 to 1).
struct Bough {
    dir: V3,
    side: V3,
    length: f64,
    out: f64,
}

/// The needles of a bough and the snow on them; `along` is its path, `full` and `sz` those of the tree.
#[allow(clippy::too_many_arguments)]
fn needles(k: &mut Kit, r: &mut Draw, bough: &Bough, along: impl Fn(f64) -> V3, (full, sz): (f64, f64), tint: [usize; 3], snow: Option<usize>, lighter: &mut Lean) {
    let &Bough { dir, side, length: l, out: u } = bough;
    let steps = round(l / (0.2 * sz) * (0.55 + 0.6 * full)).max(3.0) as usize;
    for q in 0..steps {
        let s = mix(0.18, 0.98, (q as f64 + 0.5) / steps as f64);
        let p = along(s);
        let w = l * 0.3 * (1.15 - s * 0.7) + 0.09 * sz;
        let v = u * 0.9 + s * 0.55 + r.within(-0.45, 0.45);
        let mat = tint[if v < 0.45 {
            0
        } else if v > 1.1 {
            2
        } else {
            1
        }];
        let nrm = unit(add(mul(dir, 0.55), [0.0, 0.85, 0.0]));
        for e in [-1.0, 1.0] {
            let way = add(mul(side, e), mul(dir, r.within(0.25, 0.8)));
            let g = unit(add(way, [0.0, r.within(-0.3, 0.05), 0.0]));
            let long = w * r.within(0.8, 1.25);
            if let Some((longer, wider)) = lighter.leaf(false) {
                spray(k, p, g, unit(cross(g, [0.0, 1.0, 0.0])), long * longer, w * 0.27 * wider, unit(add(nrm, mul(side, e * 0.35))), mat);
            }
        }
        let g = unit(add(dir, [0.0, r.within(-0.15, 0.2), 0.0]));
        if let Some((longer, wider)) = lighter.leaf(false) {
            spray(k, add(p, [0.0, 0.03, 0.0]), g, side, w * 0.85 * longer, w * 0.34 * wider, nrm, mat);
        }
        if let Some(snow) = snow {
            if s > 0.3 && r.is(0.75) {
                let g = unit(add(dir, [0.0, r.within(-0.1, 0.12), 0.0]));
                let o = add(p, add(mul(side, r.within(-0.4, 0.4) * w), [0.0, 0.055, 0.0]));
                let c0 = add(o, mul(side, w * r.within(0.2, 0.42)));
                let c1 = add(o, mul(g, w * r.within(0.45, 0.75)));
                let c2 = add(o, mul(side, -w * r.within(0.2, 0.42)));
                tri(k, "snow", snow, c0, c1, c2, [0.0, 1.0, 0.2]);
                tri(k, "snow", snow, add(o, mul(side, w * 0.2)), add(o, mul(g, -w * 0.35)), add(o, mul(side, -w * 0.2)), [0.0, 1.0, 0.0]);
            }
        }
        if q % 2 != 0 {
            let x = r.within(-0.3, 0.3);
            let z = r.within(-0.3, 0.3);
            let way = unit(add(mul(dir, 0.4), [x, -1.0, z]));
            if let Some((longer, wider)) = lighter.leaf(true) {
                spray(k, add(p, [0.0, -0.01, 0.0]), way, side, w * 0.55 * longer, w * 0.22 * wider, unit(add(dir, [0.0, -0.1, 0.0])), tint[0]);
            }
        }
    }
    spray(k, along(0.96), unit(add(dir, [0.0, 0.25, 0.0])), side, 0.22 * sz, 0.08 * sz, [0.0, 1.0, 0.0], tint[2]);
}

/// The leader of a pine: short sprays round its top and the tip itself.
fn pine_top(k: &mut Kit, r: &mut Draw, h: f64, sz: f64, axis: impl Fn(f64) -> V3, tint: [usize; 3]) {
    for i in 0..26 {
        let t = r.within(0.86, 0.995);
        let g = r.next() * TAU;
        let dir = unit([g.cos(), r.within(0.1, 0.9), g.sin()]);
        let f = axis(t);
        spray(k, f, dir, unit(cross(dir, [0.0, 1.0, 0.0])), (1.02 - t) * h * 0.3 + 0.14, 0.07, unit(add(dir, [0.0, 0.7, 0.0])), tint[1 + (i & 1)]);
    }
    for i in 0..3 {
        let x = r.within(-0.2, 0.2);
        let z = r.within(-0.2, 0.2);
        spray(k, axis(0.96 + i as f64 * 0.012), [x, 1.0, z], [1.0, 0.0, 0.0], 0.3 * sz, 0.07, [0.0, 0.6, 0.8], tint[2]);
    }
}

fn oak(k: &mut Kit, d: &Val, r: &mut Draw) {
    broad(k, d, r, "oak");
}
fn apple(k: &mut Kit, d: &Val, r: &mut Draw) {
    broad(k, d, r, "apple");
}
fn tree(k: &mut Kit, d: &Val, r: &mut Draw) {
    match d.s("sort") {
        "birch" => birch(k, d, r),
        "pine" => pine(k, d, r),
        "apple" => apple(k, d, r),
        _ => oak(k, d, r),
    }
}

/// Adds the kinds of tree, in the mock-up's order.
pub(super) fn register(all: &mut Vec<Kind>) {
    type Make = fn(&mut Kit, &Val, &mut Draw);
    let sorts: [(&str, &str, [f64; 3], Make); 4] =
        [("oak", "Oak", [7.0, 3.0, 11.0], oak), ("birch", "Birch", [7.5, 3.0, 12.0], birch), ("pine", "Pine", [8.0, 3.0, 12.0], pine), ("apple", "Apple tree", [4.0, 2.5, 6.0], apple)];
    for (name, label, [tall, min, max], make) in sorts {
        all.push(Kind { name, label, group: G, range: tree_range(tall, min, max), choose: vec![season()], make, parts: None });
    }
    all.push(Kind {
        name: "tree",
        label: "Tree",
        group: G,
        range: tree_range(6.0, 2.5, 12.0),
        choose: vec![Choice::new("sort", "Sort", &["oak", "birch", "pine", "apple"]), season()],
        make: tree,
        parts: None,
    });
}
