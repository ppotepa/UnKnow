//! An eye in a room: what it sees, what covers whom, and what fills its picture.
use super::extent::Block;
use super::Spot;
use crate::plan::PlanRoom;
use solid::math::{cross, unit, RAD, V3};

/// The height of a person.
pub const TALL: f64 = 1.74;
/// A picture four wide to three high: a walker must be seen in the narrowest one.
const NARROW: f64 = 4.0 / 3.0;
/// A picture sixteen wide to nine high.
pub const WIDE: f64 = 16.0 / 9.0;

/// An eye with its three axes; heights over the floor.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub e: V3,
    /// Forward, right and up.
    pub f: V3,
    pub r: V3,
    pub u: V3,
    /// Half the height of the picture at a distance of one.
    pub k: f64,
    pub fov: f64,
    pub roll: f64,
}
/// An eye that looks along `yaw`, `pitch` down (radians), with a height of `fov` and a tilt of `roll` (degrees).
pub fn eye_of(e: V3, yaw: f64, pitch: f64, fov: f64, roll: f64) -> Eye {
    let cp = pitch.cos();
    let f = [yaw.sin() * cp, -pitch.sin(), yaw.cos() * cp];
    let r0 = unit(cross(f, [0.0, 1.0, 0.0]));
    let u0 = cross(r0, f);
    let (s, c) = (roll * RAD).sin_cos();
    Eye {
        e,
        f,
        r: [r0[0] * c + u0[0] * s, u0[1] * s, r0[2] * c + u0[2] * s],
        u: [u0[0] * c - r0[0] * s, u0[1] * c, u0[2] * c - r0[2] * s],
        k: (fov * RAD / 2.0).tan(),
        fov,
        roll,
    }
}
impl Eye {
    /// The place in the picture in units of half its height, and the distance; `None` behind the eye.
    pub fn see(&self, p: V3) -> Option<V3> {
        let (x, y, z) = (p[0] - self.e[0], p[1] - self.e[1], p[2] - self.e[2]);
        let (f, r, u) = (self.f, self.r, self.u);
        let d = f[0] * x + f[1] * y + f[2] * z;
        (d >= 0.2).then(|| [(r[0] * x + r[1] * y + r[2] * z) / (d * self.k), (u[0] * x + u[1] * y + u[2] * z) / (d * self.k), d])
    }
    /// Whether one who stands at a place is seen from head to foot.
    pub fn whole(&self, p: Spot) -> bool {
        match (self.see([p[0], 0.02, p[1]]), self.see([p[0], TALL, p[1]])) {
            (Some(a), Some(b)) => a[0].abs() < NARROW * 0.97 && b[0].abs() < NARROW * 0.97 && a[1] > -0.98 && b[1] < 0.98,
            _ => false,
        }
    }
    /// How much of the height of the picture one who stands at a place takes; 9 when that cannot be told.
    pub fn tall(&self, p: Spot) -> f64 {
        match (self.see([p[0], 0.0, p[1]]), self.see([p[0], TALL, p[1]])) {
            (Some(a), Some(b)) => (b[0] - a[0]).hypot(b[1] - a[1]) / 2.0,
            _ => 9.0,
        }
    }
}

/// Whether the straight way from a to b goes through a box.
fn crosses(a: V3, b: V3, q: &Block) -> bool {
    let (mut lo, mut hi) = (0.0, 1.0);
    for (k, (u, v)) in [(q.x0, q.x1), (q.y0, q.y1), (q.z0, q.z1)].into_iter().enumerate() {
        let o = a[k];
        let d = b[k] - o;
        if d.abs() < 1e-9 {
            if o < u || o > v {
                return false;
            }
            continue;
        }
        let (mut p, mut q) = ((u - o) / d, (v - o) / d);
        if p > q {
            std::mem::swap(&mut p, &mut q);
        }
        if p > lo {
            lo = p;
        }
        if q < hi {
            hi = q;
        }
        if lo > hi {
            return false;
        }
    }
    true
}
/// Whether more than a fifth of the upper body of one who stands at p is covered.
pub fn covered(eye: V3, p: Spot, boxes: &[Block]) -> bool {
    let (dx, dz) = (p[0] - eye[0], p[1] - eye[2]);
    let l = dx.hypot(dz);
    let l = if l == 0.0 { 1.0 } else { l };
    let (sx, sz) = (-dz / l, dx / l);
    let body = [(0.0, 1.66), (-0.17, 1.38), (0.17, 1.38), (-0.13, 1.08), (0.13, 1.08), (0.0, 1.25), (0.0, 1.5)];
    body.into_iter().filter(|(o, y)| boxes.iter().any(|b| crosses(eye, [p[0] + sx * o, *y, p[1] + sz * o], b))).count() > 1
}

/// What fills a picture: shares of it, each as a whole and in its middle part.
#[derive(Clone, Debug)]
pub struct Net {
    /// Bare floor.
    pub floor: f64,
    /// Bare ceiling.
    pub ceil: f64,
    /// Each box.
    pub got: Vec<f64>,
    /// Things close to the eye in the middle of the picture.
    pub front: f64,
    /// Things right before the eye.
    pub close: f64,
    /// Which boxes the border cuts.
    pub edge: Vec<bool>,
}
/// A net of rays from an eye into the room.
pub fn net_of(c: &Eye, boxes: &[Block], r: &PlanRoom) -> Net {
    const NX: usize = 24;
    const NY: usize = 12;
    const ONE: f64 = 1.0 / (NX * NY) as f64;
    const ONE_MID: f64 = 1.0 / ((NX - 6) * NY) as f64;
    let (mut floor, mut ceil) = ([0.0_f64; 2], [0.0_f64; 2]);
    let mut out = Net { floor: 0.0, ceil: 0.0, got: vec![0.0; boxes.len()], front: 0.0, close: 0.0, edge: vec![false; boxes.len()] };
    let [ex, ey, ez] = c.e;
    for j in 0..NY {
        for i in 0..NX {
            let a = ((i as f64 + 0.5) / NX as f64 * 2.0 - 1.0) * c.k * WIDE;
            let b = (1.0 - (j as f64 + 0.5) / NY as f64 * 2.0) * c.k;
            let d: V3 = std::array::from_fn(|n| c.f[n] + c.r[n] * a + c.u[n] * b);
            let (ix, iy, iz) = (1.0 / d[0], 1.0 / d[1], 1.0 / d[2]);
            let mut near = ((if d[0] > 0.0 { r.x1 } else { r.x0 } - ex) * ix).min((if d[2] > 0.0 { r.z1 } else { r.z0 } - ez) * iz);
            // 0 a wall, 1 the floor, 2 the ceiling
            let mut what = 0;
            let flat = (if d[1] > 0.0 { r.h } else { 0.0 } - ey) * iy;
            if flat < near {
                near = flat;
                what = if d[1] > 0.0 { 2 } else { 1 };
            }
            let mut hit = None;
            for (n, q) in boxes.iter().enumerate() {
                let (mut lo, mut hi) = ordered((q.x0 - ex) * ix, (q.x1 - ex) * ix);
                let (p0, p1) = ordered((q.z0 - ez) * iz, (q.z1 - ez) * iz);
                lo = if p0 > lo { p0 } else { lo };
                hi = if p1 < hi { p1 } else { hi };
                if hi < lo || lo >= near {
                    continue;
                }
                let (p0, p1) = ordered((q.y0 - ey) * iy, (q.y1 - ey) * iy);
                lo = if p0 > lo { p0 } else { lo };
                hi = if p1 < hi { p1 } else { hi };
                if hi >= lo && hi > 0.0 && lo < near {
                    near = lo;
                    hit = Some(n);
                }
            }
            let mid = (3..NX - 3).contains(&i);
            // the top of a wall counts as ceiling
            if hit.is_none() && what == 0 && ey + near * d[1] > r.h - 0.25 {
                what = 2;
            }
            if let Some(n) = hit {
                out.got[n] += ONE;
                if near < 1.8 && (6..NX - 6).contains(&i) && j > 1 {
                    out.front += ONE;
                }
                if near < 1.3 {
                    out.close += ONE;
                }
                if j == 0 || j == NY - 1 || !(4..NX - 4).contains(&i) {
                    out.edge[n] = true;
                }
            } else if what != 0 {
                let t = if what == 1 { &mut floor } else { &mut ceil };
                t[0] += ONE;
                if mid {
                    t[1] += ONE_MID;
                }
            }
        }
    }
    out.floor = floor[0].max(floor[1]);
    out.ceil = ceil[0].max(ceil[1]);
    out
}
fn ordered(p: f64, q: f64) -> (f64, f64) {
    if p > q {
        (q, p)
    } else {
        (p, q)
    }
}
