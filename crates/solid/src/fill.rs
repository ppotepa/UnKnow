//! Filling triangles: a world through a lens into a map of keys and of ids (`fill` of `spikes/world-2d5/draw.js`).
//!
//! A key is larger where a thing is nearer. The places of corners on the picture are kept in 32 bits before the
//! triangles are filled, as the mock-up keeps them; that decides which point a slanted edge still covers.
use crate::lens::Lens;
use crate::math::{mix, round, V3};
use crate::world::{Lump, World};

/// The places of the corners on the picture, kept between calls so that nothing is allocated for each.
#[derive(Default)]
pub struct Scratch {
    px: Vec<f32>,
    py: Vec<f32>,
    pk: Vec<f32>,
}

/// Only what lies within `r` metres of `p` is drawn: for the map of a lamp.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    pub p: V3,
    pub r: f64,
}

/// The box of points a fill touched: nothing was touched while `x1 < x0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Touched {
    pub x0: i64,
    pub x1: i64,
    pub y0: i64,
    pub y1: i64,
}
impl Touched {
    pub fn any(&self) -> bool {
        self.x1 >= 0
    }
}

/// What one fill draws: these lumps of a world through a lens into a picture `w` by `h`.
pub struct Fill<'a> {
    pub world: &'a World,
    pub lumps: &'a [Lump],
    pub lens: &'a Lens,
    pub w: usize,
    pub h: usize,
    /// Added to the number of a triangle to make its id.
    pub mark: i32,
    /// (part, material) -> leave this triangle out.
    pub skip: Option<&'a dyn Fn(usize, usize) -> bool>,
    pub near: Option<Near>,
    /// Which lumps are drawn at all.
    pub only: Option<&'a dyn Fn(&Lump) -> bool>,
}

struct Target<'a> {
    w: usize,
    h: usize,
    key: &'a mut [f32],
    ids: Option<&'a mut [i32]>,
    touched: Touched,
}

impl Target<'_> {
    #[allow(clippy::too_many_arguments)]
    fn tri(&mut self, a: V3, b: V3, d: V3, id: i32) {
        let ([ax, ay, ak], [bx, by, bk], [dx, dy, dk]) = (a, b, d);
        let area = (bx - ax) * (dy - ay) - (by - ay) * (dx - ax);
        if area < 1e-6 && area > -1e-6 {
            return;
        }
        let mut lo = if ay < by { ay } else { by };
        let mut hi = if ay > by { ay } else { by };
        if dy < lo {
            lo = dy;
        }
        if dy > hi {
            hi = dy;
        }
        let (y0, y1) = (((lo - 0.5).ceil() as i64).max(0), ((hi - 0.5).ceil() as i64 - 1).min(self.h as i64 - 1));
        if y0 > y1 {
            return;
        }
        let gx = ((bk - ak) * (dy - ay) - (dk - ak) * (by - ay)) / area;
        let gy = ((dk - ak) * (bx - ax) - (bk - ak) * (dx - ax)) / area;
        let top = ak.max(bk).max(dk);
        for y in y0..=y1 {
            let py = y as f64 + 0.5;
            let (mut l, mut r) = (1e9_f64, -1e9_f64);
            let mut cross = |x: f64| {
                if x < l {
                    l = x;
                }
                if x > r {
                    r = x;
                }
            };
            if (ay <= py) != (by <= py) {
                cross(ax + (py - ay) / (by - ay) * (bx - ax));
            }
            if (by <= py) != (dy <= py) {
                cross(bx + (py - by) / (dy - by) * (dx - bx));
            }
            if (dy <= py) != (ay <= py) {
                cross(dx + (py - dy) / (ay - dy) * (ax - dx));
            }
            let (x0, x1) = (((l - 0.5).ceil() as i64).max(0), ((r - 0.5).ceil() as i64 - 1).min(self.w as i64 - 1));
            if x0 > x1 {
                continue;
            }
            let t = &mut self.touched;
            t.x0 = t.x0.min(x0);
            t.x1 = t.x1.max(x1);
            t.y0 = t.y0.min(y);
            t.y1 = t.y1.max(y);
            let mut k = ak + gx * (x0 as f64 + 0.5 - ax) + gy * (py - ay);
            let row = y as usize * self.w;
            for i in row + x0 as usize..=row + x1 as usize {
                let q = if k > top { top } else { k };
                if q > f64::from(self.key[i]) {
                    self.key[i] = q as f32;
                    if let Some(ids) = self.ids.as_deref_mut() {
                        ids[i] = id;
                    }
                }
                k += gx;
            }
        }
    }
}

impl Fill<'_> {
    /// Draws into `key` and, when given, `ids`; tells the box it touched.
    pub fn run(&self, scratch: &mut Scratch, key: &mut [f32], ids: Option<&mut [i32]>) -> Touched {
        let (f, t, w, h) = (self.world, self.lens, self.w, self.h);
        let (jump, grid) = (t.jump, if t.grid != 0.0 { t.grid } else { 1.0 });
        let n = f.nv();
        if scratch.px.len() < n {
            scratch.px.resize(n, 0.0);
            scratch.py.resize(n, 0.0);
            scratch.pk.resize(n, 0.0);
        }
        let (px, py, pk) = (&mut scratch.px, &mut scratch.py, &mut scratch.pk);
        let (r, at, s, cx, cy, dist, flat, lim) = (&t.r, t.at, t.s, t.cx, t.cy, t.dist, t.flat, t.near);
        let with_ids = ids.is_some();
        let mut out = Target { w, h, key, ids, touched: Touched { x0: w as i64, x1: -1, y0: h as i64, y1: -1 } };
        let mut cut: Vec<V3> = Vec::with_capacity(6);
        for l in self.lumps {
            if self.only.is_some_and(|only| !only(l)) {
                continue;
            }
            if let Some(near) = self.near {
                if (0..3).any(|a| l.lo[a] > near.p[a] + near.r || l.hi[a] < near.p[a] - near.r) {
                    continue;
                }
            }
            // a crown the eye stands in is left out, else its leaves would hide the world
            if with_ids && l.airy && !flat && (0..3).all(|a| t.eye[a] > l.lo[a] - 0.6 && t.eye[a] < l.hi[a] + 0.6) {
                continue;
            }
            // a thing wholly outside the picture is passed over
            if !l.ground {
                let (mut a, mut b, mut c, mut d, mut all) = (1e9_f64, -1e9_f64, 1e9_f64, -1e9_f64, true);
                for n in 0..8 {
                    let corner = [if n & 1 != 0 { l.hi[0] } else { l.lo[0] }, if n & 2 != 0 { l.hi[1] } else { l.lo[1] }, if n & 4 != 0 { l.hi[2] } else { l.lo[2] }];
                    match t.see(corner) {
                        None => {
                            all = false;
                            break;
                        }
                        Some(q) => {
                            a = a.min(q[0]);
                            b = b.max(q[0]);
                            c = c.min(q[1]);
                            d = d.max(q[1]);
                        }
                    }
                }
                if all && (b < 0.0 || a > w as f64 || d < 0.0 || c > h as f64) {
                    continue;
                }
            }
            for n in l.v0..l.v1 {
                let o = n * 8;
                let (x, y, z) = (f64::from(f.v[o]) - at[0], f64::from(f.v[o + 1]) - at[1], f64::from(f.v[o + 2]) - at[2]);
                let vx = r[0][0] * x + r[1][0] * y + r[2][0] * z;
                let vy = r[0][1] * x + r[1][1] * y + r[2][1] * z;
                let vz = r[0][2] * x + r[1][2] * y + r[2][2] * z;
                if flat {
                    px[n] = (cx + vx * s) as f32;
                    py[n] = (cy - vy * s) as f32;
                    pk[n] = vz as f32;
                } else {
                    let d = dist - vz;
                    if d < lim {
                        pk[n] = -1.0;
                        px[n] = n as f32;
                    } else {
                        let k = s * dist / d;
                        px[n] = (cx + vx * k) as f32;
                        py[n] = (cy - vy * k) as f32;
                        pk[n] = (1.0 / d) as f32;
                    }
                }
            }
            // corners that jump from point to point, as on machines that counted in whole points
            if jump != 0.0 {
                for n in l.v0..l.v1 {
                    if flat || pk[n] > 0.0 {
                        let (x, y) = (f64::from(px[n]), f64::from(py[n]));
                        px[n] = mix(x, round(x / grid) * grid, jump) as f32;
                        py[n] = mix(y, round(y / grid) * grid, jump) as f32;
                    }
                }
            }
            for tr in l.t0..l.t1 {
                if self.skip.is_some_and(|skip| skip(usize::from(f.tp[tr]), usize::from(f.tm[tr]))) {
                    continue;
                }
                let (a, b, c) = (f.i[tr * 3] as usize, f.i[tr * 3 + 1] as usize, f.i[tr * 3 + 2] as usize);
                let id = self.mark + tr as i32;
                if !flat && (pk[a] < 0.0 || pk[b] < 0.0 || pk[c] < 0.0) {
                    if pk[a] < 0.0 && pk[b] < 0.0 && pk[c] < 0.0 {
                        continue;
                    }
                    // a corner is behind the eye: only what lies before it is drawn
                    cut.clear();
                    let seen = [a, b, c].map(|n| {
                        let o = n * 8;
                        let q = t.view([f64::from(f.v[o]), f64::from(f.v[o + 1]), f64::from(f.v[o + 2])]);
                        [q[0], q[1], dist - q[2]]
                    });
                    for n in 0..3 {
                        let (p, q) = (seen[n], seen[(n + 1) % 3]);
                        if p[2] >= lim {
                            cut.push(p);
                        }
                        if (p[2] >= lim) != (q[2] >= lim) {
                            let u = (lim - p[2]) / (q[2] - p[2]);
                            cut.push([mix(p[0], q[0], u), mix(p[1], q[1], u), lim]);
                        }
                    }
                    let on = |p: V3| {
                        let k = s * dist / p[2];
                        [cx + p[0] * k, cy - p[1] * k, 1.0 / p[2]]
                    };
                    for n in 2..cut.len() {
                        out.tri(on(cut[0]), on(cut[n - 1]), on(cut[n]), id);
                    }
                    continue;
                }
                let corner = |n: usize| [f64::from(px[n]), f64::from(py[n]), f64::from(pk[n])];
                out.tri(corner(a), corner(b), corner(c), id);
            }
        }
        out.touched
    }
}
