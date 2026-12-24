//! Solids: what every thing of the world is built from (`spikes/world-2d5/kit.js`).
//!
//! A thing is built round its own origin on the ground, with its front toward +z, and is whole from every side, so
//! that any camera can look at it. Places on a surface (u, w) are in metres too, so a plank is as wide on a barrel as
//! on a wall. Every sum is made in the order the mock-up makes it, so that both give the same corners.
use crate::math::{add, app, cross, dot, len, mm, mul, rgb, rx, ry, rz, sub, unit, M3, RAD, TAU, V3};
use crate::mesh::{Lamp, Material, Mesh, Stuff, Tex};
use std::collections::HashMap;
use std::f64::consts::PI;

/// A colour: `"#rrggbb"` or its three parts.
pub struct Colour(pub [f64; 3]);
impl From<&str> for Colour {
    fn from(hex: &str) -> Colour {
        Colour(rgb(hex))
    }
}
impl From<&String> for Colour {
    fn from(hex: &String) -> Colour {
        Colour(rgb(hex))
    }
}
impl From<[f64; 3]> for Colour {
    fn from(c: [f64; 3]) -> Colour {
        Colour(c)
    }
}

/// A turn in degrees: round the standing axis, or round x, y and z.
#[derive(Clone, Copy, Debug)]
pub enum Turn {
    Y(f64),
    Xyz([f64; 3]),
}
impl From<f64> for Turn {
    fn from(a: f64) -> Turn {
        Turn::Y(a)
    }
}
impl From<[f64; 3]> for Turn {
    fn from(a: [f64; 3]) -> Turn {
        Turn::Xyz(a)
    }
}

/// What more a material may say.
#[derive(Clone, Copy, Debug)]
pub struct More {
    pub glow: f64,
    pub always: bool,
    pub through: bool,
    pub weight: f64,
}
impl Default for More {
    fn default() -> More {
        More { glow: 0.0, always: false, through: false, weight: 1.0 }
    }
}

/// Other materials for the faces of a block.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoxMats {
    pub top: Option<usize>,
    pub side: Option<usize>,
    pub end: Option<usize>,
    pub foot: Option<usize>,
}
#[derive(Clone, Copy, Debug)]
pub struct BoxOpt {
    pub turn: Turn,
    /// How much of the foot's width (x, z) the top has.
    pub taper: [f64; 2],
    pub mats: BoxMats,
    pub shift: f64,
}
impl Default for BoxOpt {
    fn default() -> BoxOpt {
        BoxOpt { turn: Turn::Y(0.0), taper: [1.0, 1.0], mats: BoxMats::default(), shift: 0.0 }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct BeamOpt {
    /// Which way the beam's height goes.
    pub up: V3,
    /// How far it runs over both ends.
    pub over: f64,
    pub shift: f64,
    pub end: Option<usize>,
}
impl Default for BeamOpt {
    fn default() -> BeamOpt {
        BeamOpt { up: [0.0, 1.0, 0.0], over: 0.0, shift: 0.0, end: None }
    }
}
#[derive(Clone, Copy, Default)]
pub struct SheetOpt<'a> {
    /// (s, t) -> (u, w) in metres; else measured roughly on the sheet.
    pub uv: Option<&'a dyn Fn(f64, f64) -> [f64; 2]>,
    pub closed: bool,
    /// Which way is outward; else away from the middle.
    pub out: Option<V3>,
}
#[derive(Clone, Copy, Debug)]
pub struct LatheOpt {
    pub sides: usize,
    pub from: f64,
    pub to: f64,
}
impl Default for LatheOpt {
    fn default() -> LatheOpt {
        LatheOpt { sides: 14, from: 0.0, to: 360.0 }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct TubeOpt {
    pub sides: usize,
    pub cap: bool,
}
impl Default for TubeOpt {
    fn default() -> TubeOpt {
        TubeOpt { sides: 8, cap: true }
    }
}
#[derive(Clone, Copy)]
pub struct BallOpt<'a> {
    pub rows: usize,
    pub sides: usize,
    /// direction -> what the radius is multiplied by there.
    pub bump: Option<&'a dyn Fn(V3) -> f64>,
    pub from: f64,
    pub to: f64,
}
impl Default for BallOpt<'_> {
    fn default() -> Self {
        BallOpt { rows: 8, sides: 12, bump: None, from: 0.0, to: 1.0 }
    }
}
/// A hole in a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub x0: f64,
    pub x1: f64,
    pub y0: f64,
    pub y1: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct WallMats {
    pub back: Option<usize>,
    pub edge: Option<usize>,
    pub end: Option<usize>,
}

/// Builds the triangles of one thing.
#[derive(Default)]
pub struct Kit {
    pub mesh: Mesh,
    turned: Option<M3>,
    origin: V3,
    stack: Vec<(Option<M3>, V3)>,
    tag: String,
    /// Materials a kind has made already, by a name of its own choosing: one for each colour and surface.
    pub memo: HashMap<String, usize>,
}

impl Kit {
    pub fn new() -> Kit {
        Kit::default()
    }
    pub fn nv(&self) -> usize {
        self.mesh.nv()
    }
    pub fn nt(&self) -> usize {
        self.mesh.nt()
    }

    /// A material; gives its number.
    pub fn mat(&mut self, color: impl Into<Colour>, kind: Stuff, tex: impl Into<Option<Tex>>) -> usize {
        self.mat_more(color, kind, tex, More::default())
    }
    pub fn mat_more(&mut self, color: impl Into<Colour>, kind: Stuff, tex: impl Into<Option<Tex>>, more: More) -> usize {
        let m = Material { c: color.into().0, kind, tex: tex.into(), weight: more.weight, glow: more.glow, always: more.always, through: more.through, base: 0 };
        self.mesh.mats.push(m);
        self.mesh.mats.len() - 1
    }

    /// Everything built inside `f` is moved and turned together.
    pub fn at(&mut self, p: V3, turn: impl Into<Turn>, f: impl FnOnce(&mut Kit)) -> &mut Kit {
        self.stack.push((self.turned, self.origin));
        let t = match turn.into() {
            Turn::Y(a) => ry(a * RAD),
            Turn::Xyz(a) => mm(&ry(a[1] * RAD), &mm(&rx(a[0] * RAD), &rz(a[2] * RAD))),
        };
        self.origin = self.put(p);
        self.turned = Some(match &self.turned {
            Some(m) => mm(m, &t),
            None => t,
        });
        f(self);
        if let Some((m, o)) = self.stack.pop() {
            self.turned = m;
            self.origin = o;
        }
        self
    }
    /// Everything built inside `f` carries a tag, so that a view may leave it out.
    pub fn tag(&mut self, name: &str, f: impl FnOnce(&mut Kit)) -> &mut Kit {
        let was = std::mem::replace(&mut self.tag, name.to_string());
        f(self);
        self.tag = was;
        self
    }
    /// The number of a part with this name under the tag at work.
    pub fn part(&mut self, name: &str) -> usize {
        let key = format!("{name}|{}", self.tag);
        if let Some(i) = self.mesh.parts.iter().position(|p| *p == key) {
            return i;
        }
        self.mesh.parts.push(key);
        self.mesh.tag_of.push(self.tag.clone());
        self.mesh.parts.len() - 1
    }
    /// A place of the thing being built, in the thing's own space.
    pub fn put(&self, p: V3) -> V3 {
        match &self.turned {
            Some(m) => add(app(m, p), self.origin),
            None => add(p, self.origin),
        }
    }
    /// A light at `lamp.p`.
    pub fn lamp(&mut self, lamp: Lamp) {
        let p = self.put(lamp.p);
        self.mesh.lamps.push(Lamp { p, ..lamp });
    }
    /// A corner; gives its number.
    pub fn vert(&mut self, p: V3, n: V3, u: f64, w: f64) -> usize {
        let q = self.put(p);
        let m = match &self.turned {
            Some(t) => app(t, n),
            None => n,
        };
        self.mesh.v.extend([q[0] as f32, q[1] as f32, q[2] as f32, m[0] as f32, m[1] as f32, m[2] as f32, u as f32, w as f32]);
        self.nv() - 1
    }
    pub fn tri(&mut self, a: usize, b: usize, c: usize, mat: usize, part: usize) {
        self.mesh.i.extend([a as u32, b as u32, c as u32]);
        self.mesh.tm.push(mat as u16);
        self.mesh.tp.push(part as u16);
    }

    /// A flat piece with any number of corners, all in one plane, bulging outward; corners go round it.
    /// `uv`: a place on the surface for each corner, else measured on it.
    pub fn face(&mut self, name: &str, mat: usize, pts: &[V3], uv: Option<&[[f64; 2]]>) {
        let p = self.part(name);
        let last = pts[pts.len() - 1];
        let n = unit(cross(sub(pts[1], pts[0]), sub(last, pts[0])));
        let e = unit(sub(pts[1], pts[0]));
        let f = cross(n, e);
        let s = self.nv();
        for (i, &q) in pts.iter().enumerate() {
            let d = sub(q, pts[0]);
            let (u, w) = match uv {
                Some(uv) => (uv[i][0], uv[i][1]),
                None => (dot(d, e), dot(d, f)),
            };
            self.vert(q, n, u, w);
        }
        for i in 2..pts.len() {
            self.tri(s, s + i - 1, s + i, mat, p);
        }
    }

    /// A block: middle of its foot at `p`, size (x, y, z). u runs along the longer side of each face, w across it,
    /// so that wood grain (lines along u) lies as in a real board.
    pub fn block(&mut self, name: &str, mat: usize, p: V3, size: V3, o: BoxOpt) {
        let [x, y, z] = size;
        let build = |k: &mut Kit| {
            let (a, c, t) = (x / 2.0, z / 2.0, o.taper);
            let q: [V3; 8] = [
                [-a, 0.0, c],
                [a, 0.0, c],
                [a, 0.0, -c],
                [-a, 0.0, -c],
                [-a * t[0], y, c * t[1]],
                [a * t[0], y, c * t[1]],
                [a * t[0], y, -c * t[1]],
                [-a * t[0], y, -c * t[1]],
            ];
            let faces = [(0, 1, 5, 4, o.mats.side), (1, 2, 6, 5, o.mats.end), (2, 3, 7, 6, o.mats.side), (3, 0, 4, 7, o.mats.end), (4, 5, 6, 7, o.mats.top), (3, 2, 1, 0, o.mats.foot)];
            for (i, j, l, m, other) in faces {
                let pts = [q[i], q[j], q[l], q[m]];
                let (u, h, s) = (len(sub(pts[1], pts[0])), len(sub(pts[3], pts[0])), o.shift);
                let uv = if u >= h { [[s, 0.0], [s + u, 0.0], [s + u, h], [s, h]] } else { [[s, 0.0], [s, u], [s + h, u], [s + h, 0.0]] };
                k.face(name, other.unwrap_or(mat), &pts, Some(&uv));
            }
        };
        let turned = match o.turn {
            Turn::Y(a) => a != 0.0,
            Turn::Xyz(_) => true,
        };
        if turned || p.iter().any(|&v| v != 0.0 && !v.is_nan()) {
            self.at(p, o.turn, build);
        } else {
            build(self);
        }
    }

    /// A beam from `a` to `b`, `w` wide and `h` high across.
    #[allow(clippy::too_many_arguments)]
    pub fn beam(&mut self, name: &str, mat: usize, a: V3, b: V3, w: f64, h: f64, o: BeamOpt) {
        let t = unit(sub(b, a));
        let from = sub(a, mul(t, o.over));
        let long = len(sub(b, a)) + 2.0 * o.over;
        let mut s = cross(t, o.up);
        if len(s) < 1e-3 {
            s = cross(t, [1.0, 0.0, 0.0]);
        }
        let s = unit(s);
        let n = cross(s, t);
        let at = |l: f64, i: f64, j: f64| add(from, add(mul(t, l), add(mul(s, i * w / 2.0), mul(n, j * h / 2.0))));
        for (i, j, k, l, wide) in [(-1.0, 1.0, 1.0, 1.0, w), (1.0, 1.0, 1.0, -1.0, h), (1.0, -1.0, -1.0, -1.0, w), (-1.0, -1.0, -1.0, 1.0, h)] {
            let sh = o.shift;
            self.face(name, mat, &[at(0.0, i, j), at(0.0, k, l), at(long, k, l), at(long, i, j)], Some(&[[sh, 0.0], [sh, wide], [sh + long, wide], [sh + long, 0.0]]));
        }
        let end = o.end.unwrap_or(mat);
        self.face(name, end, &[at(0.0, -1.0, -1.0), at(0.0, 1.0, -1.0), at(0.0, 1.0, 1.0), at(0.0, -1.0, 1.0)], None);
        self.face(name, end, &[at(long, -1.0, 1.0), at(long, 1.0, 1.0), at(long, 1.0, -1.0), at(long, -1.0, -1.0)], None);
    }

    /// A curved sheet: `f(s, t)` -> point, s and t 0 to 1; rows along s, cols along t.
    pub fn sheet(&mut self, name: &str, mat: usize, rows: usize, cols: usize, f: impl Fn(f64, f64) -> V3, o: SheetOpt) {
        let p = self.part(name);
        let mut pts = Vec::with_capacity((rows + 1) * (cols + 1));
        for r in 0..=rows {
            for c in 0..=cols {
                pts.push(f(r as f64 / rows as f64, c as f64 / cols as f64));
            }
        }
        let g = |r: usize, c: usize| pts[r * (cols + 1) + c];
        let s = self.nv();
        let (mut lu, mut lw) = (vec![0.0], vec![0.0]);
        if o.uv.is_none() {
            for r in 1..=rows {
                lu.push(lu[r - 1] + len(sub(g(r, 0), g(r - 1, 0))));
            }
            let m = rows >> 1;
            for c in 1..=cols {
                lw.push(lw[c - 1] + len(sub(g(m, c), g(m, c - 1))));
            }
        }
        let (mut slopes, mut sign, mut mid) = (Vec::with_capacity(pts.len()), 0.0, [0.0; 3]);
        for &q in &pts {
            mid = add(mid, mul(q, 1.0 / pts.len() as f64));
        }
        for r in 0..=rows {
            for c in 0..=cols {
                let c0 = if c > 0 {
                    c - 1
                } else if o.closed {
                    cols - 1
                } else {
                    0
                };
                let c1 = if c < cols {
                    c + 1
                } else if o.closed {
                    1
                } else {
                    cols
                };
                let a = sub(g(r, c1), g(r, c0));
                let b = sub(g((r + 1).min(rows), c), g(r.saturating_sub(1), c));
                let n = cross(a, b);
                let n = if len(n) < 1e-9 { [0.0; 3] } else { unit(n) };
                slopes.push(n);
                sign += dot(n, o.out.unwrap_or_else(|| sub(g(r, c), mid)));
            }
        }
        // at a pole the slope is that of the next row
        for (r, q) in [(0, 1), (rows, rows - 1)] {
            for c in 0..=cols {
                let (i, next) = (r * (cols + 1) + c, q * (cols + 1) + c);
                if len(slopes[i]) < 0.5 {
                    slopes[i] = if len(slopes[next]) < 0.5 { [0.0, 1.0, 0.0] } else { slopes[next] };
                }
            }
        }
        for r in 0..=rows {
            for c in 0..=cols {
                let [u, w] = match o.uv {
                    Some(uv) => uv(r as f64 / rows as f64, c as f64 / cols as f64),
                    None => [lu[r], lw[c]],
                };
                let n = slopes[r * (cols + 1) + c];
                self.vert(g(r, c), if sign < 0.0 { mul(n, -1.0) } else { n }, u, w);
            }
        }
        for r in 0..rows {
            for c in 0..cols {
                let a = s + r * (cols + 1) + c;
                self.tri(a, a + 1, a + cols + 1, mat, p);
                self.tri(a + 1, a + cols + 2, a + cols + 1, mat, p);
            }
        }
    }

    /// Turned on a lathe round a standing axis at `p`: profile (radius, height) from the foot up. w goes up, u round
    /// it. A corner given twice stays sharp.
    pub fn lathe(&mut self, name: &str, mat: usize, p: V3, profile: &[[f64; 2]], o: LatheOpt) {
        let (from, to, sides) = (o.from, o.to, o.sides);
        let f = |i: usize, t: f64| {
            let [r, y] = profile[i];
            let a = (from + (to - from) * t) * RAD;
            [p[0] + a.sin() * r, p[1] + y, p[2] + a.cos() * r]
        };
        let part = self.part(name);
        let big = profile.iter().fold(f64::NEG_INFINITY, |m, q| m.max(q[0]));
        let mut h = 0.0;
        for i in 0..profile.len().saturating_sub(1) {
            let ([r0, y0], [r1, y1]) = (profile[i], profile[i + 1]);
            let l = (r1 - r0).hypot(y1 - y0);
            if l < 1e-6 {
                continue;
            }
            let across = |a: usize, b: usize| -> Option<[f64; 2]> {
                let ([ra, ya], [rb, yb]) = (profile[a], profile[b]);
                let m = (rb - ra).hypot(yb - ya);
                (m >= 1e-6).then(|| [(yb - ya) / m, (ra - rb) / m])
            };
            let slope = |upper: bool| -> [f64; 2] {
                let here = across(i, i + 1).unwrap_or([1.0, 0.0]);
                let q = if upper {
                    (i + 2 < profile.len()).then(|| across(i + 1, i + 2)).flatten()
                } else {
                    (i > 0).then(|| across(i - 1, i)).flatten()
                };
                match q {
                    Some(q) if q[0] * here[0] + q[1] * here[1] >= 0.5 => {
                        let m = (q[0] + here[0]).hypot(q[1] + here[1]);
                        [(q[0] + here[0]) / m, (q[1] + here[1]) / m]
                    }
                    _ => here,
                }
            };
            let (n0, n1, s) = (slope(false), slope(true), self.nv());
            for c in 0..=sides {
                let a = (from + (to - from) * c as f64 / sides as f64) * RAD;
                let (x, z, u) = (a.sin(), a.cos(), a * big);
                let t = c as f64 / sides as f64;
                self.vert(f(i, t), [x * n0[0], n0[1], z * n0[0]], u, h);
                self.vert(f(i + 1, t), [x * n1[0], n1[1], z * n1[0]], u, h + l);
            }
            for c in 0..sides {
                let a = s + c * 2;
                self.tri(a, a + 2, a + 1, mat, part);
                self.tri(a + 2, a + 3, a + 1, mat, part);
            }
            h += l;
        }
    }

    /// A round rod, branch, rope or pipe along points; `r`: one radius, or one for each point. u goes along it, w
    /// round it.
    pub fn tube(&mut self, name: &str, mat: usize, pts: &[V3], r: &[f64], o: TubeOpt) {
        let (n, sides) = (pts.len(), o.sides);
        let radius = |i: usize| if r.len() == 1 { r[0] } else { r[i] };
        let part = self.part(name);
        let s = self.nv();
        let (mut side, mut l, mut ring): (Option<V3>, f64, Vec<V3>) = (None, 0.0, Vec::with_capacity(n));
        for i in 0..n {
            let t = unit(sub(pts[(i + 1).min(n - 1)], pts[i.saturating_sub(1)]));
            let a = match side {
                Some(side) => sub(side, mul(t, dot(side, t))),
                None => cross(t, if t[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }),
            };
            let a = unit(a);
            side = Some(a);
            let b = cross(t, a);
            if i > 0 {
                l += len(sub(pts[i], pts[i - 1]));
            }
            ring.push(t);
            for c in 0..=sides {
                let g = c as f64 / sides as f64 * TAU;
                let d = add(mul(a, g.cos()), mul(b, g.sin()));
                self.vert(add(pts[i], mul(d, radius(i))), d, l, c as f64 / sides as f64 * TAU * radius(i));
            }
        }
        for i in 0..n.saturating_sub(1) {
            for c in 0..sides {
                let a = s + i * (sides + 1) + c;
                self.tri(a, a + 1, a + sides + 1, mat, part);
                self.tri(a + 1, a + sides + 2, a + sides + 1, mat, part);
            }
        }
        if o.cap {
            for (i, k) in [(0, -1.0), (n - 1, 1.0)] {
                let t = mul(ring[i], k);
                let m = self.vert(pts[i], t, 0.0, 0.0);
                let q = self.nv();
                for c in 0..=sides {
                    // the place of a corner of the ring as it stands already, taken as it is
                    let from = (s + i * (sides + 1) + c) * 8;
                    let p = [self.mesh.v[from], self.mesh.v[from + 1], self.mesh.v[from + 2]];
                    let g = c as f64 / sides as f64 * TAU;
                    let z = self.vert([0.0; 3], t, g.cos() * radius(i), g.sin() * radius(i)) * 8;
                    self.mesh.v[z..z + 3].copy_from_slice(&p);
                }
                for c in 0..sides {
                    self.tri(m, q + c, q + c + 1, mat, part);
                }
            }
        }
    }

    /// A round lump: middle at `p`, half sizes `r`. For crowns of trees, stones, sacks, loaves.
    pub fn ball(&mut self, name: &str, mat: usize, p: V3, r: V3, o: BallOpt) {
        let (from, to, bump) = (o.from, o.to, o.bump);
        let uv = |s: f64, t: f64| [t * TAU * r[0], s * PI * r[1]];
        self.sheet(
            name,
            mat,
            o.rows,
            o.sides,
            |s, t| {
                let (a, b) = ((from + (to - from) * s) * PI, t * TAU);
                let d = [a.sin() * b.sin(), a.cos(), a.sin() * b.cos()];
                let k = bump.map_or(1.0, |f| f(d));
                [p[0] + d[0] * r[0] * k, p[1] + d[1] * r[1] * k, p[2] + d[2] * r[2] * k]
            },
            SheetOpt { uv: Some(&uv), closed: true, out: None },
        );
    }

    /// A wall in the plane z = 0 of the place where it is built, from x0 to x1 and y0 to y1, `thick` deep behind it,
    /// with holes.
    #[allow(clippy::too_many_arguments)]
    pub fn wall(&mut self, name: &str, mat: usize, x0: f64, x1: f64, y0: f64, y1: f64, thick: f64, holes: &[Hole], mats: WallMats) {
        let cuts = |ends: [f64; 2], of: &dyn Fn(&Hole) -> [f64; 2]| {
            let mut all: Vec<f64> = ends.into_iter().chain(holes.iter().flat_map(of)).filter(|v| *v >= ends[0] && *v <= ends[1]).collect();
            all.sort_by(f64::total_cmp);
            all.dedup();
            all
        };
        let (xs, ys) = (cuts([x0, x1], &|h| [h.x0, h.x1]), cuts([y0, y1], &|h| [h.y0, h.y1]));
        let (back, edge, end) = (mats.back.unwrap_or(mat), mats.edge.unwrap_or(mat), mats.end.unwrap_or(mat));
        let open = |x: f64, y: f64| holes.iter().any(|h| x > h.x0 && x < h.x1 && y > h.y0 && y < h.y1);
        let (behind, t) = (format!("{name} back"), -thick);
        // one strip from the foot to the top wherever nothing is cut out of it
        for i in 0..xs.len().saturating_sub(1) {
            let (a, b) = (xs[i], xs[i + 1]);
            let mut from: Option<f64> = None;
            for j in 0..ys.len() {
                let cut = j + 1 >= ys.len() || open((a + b) / 2.0, (ys[j] + ys[j + 1]) / 2.0);
                if !cut && from.is_none() {
                    from = Some(ys[j]);
                }
                if let (true, Some(c)) = (cut, from) {
                    let d = ys[j];
                    self.face(name, mat, &[[a, c, 0.0], [b, c, 0.0], [b, d, 0.0], [a, d, 0.0]], Some(&[[a, c], [b, c], [b, d], [a, d]]));
                    self.face(&behind, back, &[[b, c, t], [a, c, t], [a, d, t], [b, d, t]], Some(&[[b, c], [a, c], [a, d], [b, d]]));
                    from = None;
                }
            }
        }
        let rim = format!("{name} edge");
        for h in holes {
            let (a, b, c, d) = (h.x0, h.x1, h.y0, h.y1);
            self.face(&rim, edge, &[[a, c, 0.0], [a, d, 0.0], [a, d, t], [a, c, t]], None);
            self.face(&rim, edge, &[[b, d, 0.0], [b, c, 0.0], [b, c, t], [b, d, t]], None);
            self.face(&rim, edge, &[[a, d, 0.0], [b, d, 0.0], [b, d, t], [a, d, t]], None);
            if c > y0 + 1e-3 {
                self.face(&rim, edge, &[[b, c, 0.0], [a, c, 0.0], [a, c, t], [b, c, t]], None);
            }
        }
        let ends = format!("{name} end");
        self.face(&ends, end, &[[x0, y0, t], [x0, y0, 0.0], [x0, y1, 0.0], [x0, y1, t]], None);
        self.face(&ends, end, &[[x1, y0, 0.0], [x1, y0, t], [x1, y1, t], [x1, y1, 0.0]], None);
        self.face(&format!("{name} top"), edge, &[[x0, y1, 0.0], [x1, y1, 0.0], [x1, y1, t], [x0, y1, t]], None);
    }
}
