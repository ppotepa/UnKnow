//! A view of a light: a map of what is nearest to it, and what the map answers about a place (`Shade` of
//! `spikes/world-2d5/draw.js`).
use crate::fill::{Fill, Near, Scratch};
use crate::lens::{Lens, SNAP};
use crate::math::{add, app, clamp, mm, mul, rx, ry, unit, RAD, V3};
use crate::whole::{floor, round};
use crate::world::{Lump, World};
use std::sync::{Arc, OnceLock};

/// The six sides a lamp looks to, in the order of `LitLamp::maps`.
pub const SIDES: [V3; 6] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];

/// Twelve places on a disc of radius one: where a soft edge is asked.
fn disc() -> &'static [[f64; 2]; 12] {
    static DISC: OnceLock<[[f64; 2]; 12]> = OnceLock::new();
    DISC.get_or_init(|| {
        std::array::from_fn(|i| {
            let i = i as f64;
            let (r, a) = (((i + 0.5) / 12.0).sqrt(), i * 2.39996);
            [r * a.cos(), r * a.sin()]
        })
    })
}
/// Thirteen places round a place, in metres, and how much higher a thing must stand there to shut out the sky.
fn wide_places() -> &'static [[f64; 3]; 13] {
    static WIDE: OnceLock<[[f64; 3]; 13]> = OnceLock::new();
    WIDE.get_or_init(|| {
        std::array::from_fn(|i| {
            let i = i as f64;
            let (r, a) = (1.25 * (i / 12.0).sqrt(), i * 2.4);
            [r * a.cos(), r * a.sin(), r * 1.1]
        })
    })
}

/// A map of what is nearest to a light.
#[derive(Clone, Debug)]
pub struct Shade {
    /// Points along each side of the map.
    pub n: usize,
    /// Keys, `n` by `n`, larger is nearer to the light; -1e9 where nothing is. f32, written by `draw` (the fill). A copy
    /// of the map shares them; a map that is drawn anew while a copy lives gets others.
    pub key: Arc<[f32]>,
    /// The lens the light sees through (`T`). Written by `fit` and `aim`.
    pub t: Lens,
}

/// Where a place falls on a map: the space of the view, and the matrix sums in the mock-up's order.
#[inline]
fn seen(t: &Lens, x: f64, y: f64, z: f64) -> V3 {
    let (r, at) = (&t.r, t.at);
    let (a, b, c) = (x - at[0], y - at[1], z - at[2]);
    [r[0][0] * a + r[1][0] * b + r[2][0] * c, r[0][1] * a + r[1][1] * b + r[2][1] * c, r[0][2] * a + r[1][2] * b + r[2][2] * c]
}

/// The keys of a map without anything in it.
fn empty(n: usize) -> Arc<[f32]> {
    std::iter::repeat_n(-1e9, n * n).collect()
}

impl Shade {
    /// An empty map of `n` by `n` points that looks at nothing yet.
    pub fn new(n: usize) -> Shade {
        let half = n as f64 / 2.0;
        Shade { n, key: empty(n), t: Lens::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3], 1.0, half, half, 400.0, true) }
    }
    /// The sun or the sky: everything between `lo` and `hi`, seen along `dir`. What the map shows is old until `draw`.
    pub fn fit(&mut self, dir: V3, lo: V3, hi: V3) -> &mut Shade {
        let r = mm(&rx(clamp(dir[1], -1.0, 1.0).asin()), &ry(-dir[0].atan2(dir[2])));
        let mid = mul(add(lo, hi), 0.5);
        let (mut ex, mut ey) = (0.1_f64, 0.1_f64);
        for c in 0..8 {
            let v = app(&r, std::array::from_fn(|a| if c & (1 << a) != 0 { hi[a] - mid[a] } else { lo[a] - mid[a] }));
            ex = ex.max(v[0].abs());
            ey = ey.max(v[1].abs());
        }
        let n = self.n as f64;
        self.t = Lens::new(r, mid, n * 0.49 / ex.max(ey), n / 2.0, n / 2.0, 400.0, true);
        self
    }
    /// The sun or the sky over a box of the world, `s` points to a metre, counted from the place `from`: a map of another
    /// box beside it has its points at the same places, so that both answer alike. The map gets the size it needs. What
    /// it shows is old until `draw`.
    pub fn over(&mut self, dir: V3, from: V3, s: f64, lo: V3, hi: V3) -> &mut Shade {
        let r = mm(&rx(clamp(dir[1], -1.0, 1.0).asin()), &ry(-dir[0].atan2(dir[2])));
        let (mut least, mut most) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for c in 0..8 {
            let v = app(&r, std::array::from_fn(|a| if c & (1 << a) != 0 { hi[a] - from[a] } else { lo[a] - from[a] }));
            for a in 0..2 {
                (least[a], most[a]) = (least[a].min(v[a] * s), most[a].max(v[a] * s));
            }
        }
        // room for those who ask beside a place, 1.25 metres at the most
        let room = (1.25 * s).ceil() + 8.0;
        let (cx, cy) = (room - least[0].floor(), room + most[1].ceil());
        let n = (most[0].ceil() - least[0].floor()).max(most[1].ceil() - least[1].floor()) + 2.0 * room;
        let n = (n as usize).next_multiple_of(64);
        if n != self.n {
            *self = Shade::new(n);
        }
        self.t = Lens::new(r, from, s, cx, cy, 400.0, true);
        self.t.snap = SNAP;
        self
    }
    /// A lamp at `p` that looks along `dir`, `wide` degrees; nothing nearer than `near` is seen. What the map shows is
    /// old until `draw`.
    pub fn aim(&mut self, p: V3, dir: V3, wide: f64, near: f64) -> &mut Shade {
        let d = unit(dir);
        let r = mm(&rx(clamp(-d[1], -1.0, 1.0).asin()), &ry(-(-d[0]).atan2(-d[2])));
        let n = self.n as f64;
        self.t = Lens::new(r, add(p, d), n / 2.0 / (wide * RAD / 2.0).tan(), n / 2.0, n / 2.0, 1.0, false);
        self.t.near = near;
        self
    }
    /// Empties the map and draws lumps of a world into it, on at most `threads` threads. `skip`: (part, material) -> throws
    /// no shadow.
    pub fn draw(&mut self, threads: usize, world: &World, lumps: &[Lump], skip: &dyn Fn(usize, usize) -> bool, near: Option<Near>, scratch: &mut Scratch) -> &mut Shade {
        if Arc::get_mut(&mut self.key).is_none() {
            self.key = empty(self.n);
        }
        if let Some(key) = Arc::get_mut(&mut self.key) {
            Fill { world, lumps, lens: &self.t, w: self.n, h: self.n, mark: 0, skip: Some(skip), near, only: None }.run_on(threads, scratch, true, key, None);
        }
        self
    }

    /// Whether a place lies well inside the map (a flat one).
    pub fn holds(&self, x: f64, y: f64, z: f64) -> bool {
        let (t, v) = (&self.t, seen(&self.t, x, y, z));
        let (px, py, n) = (t.cx + v[0] * t.s, t.cy - v[1] * t.s, self.n as f64);
        px > 3.0 && py > 3.0 && px < n - 4.0 && py < n - 4.0
    }
    /// The point of the map a place falls on, its key and how many points of the map go to a metre there; `more` is
    /// taken from its distance to the light. `None` at the light itself.
    #[inline]
    fn on(&self, x: f64, y: f64, z: f64, bias: f64, more: f64) -> Option<[f64; 4]> {
        let (t, v) = (&self.t, seen(&self.t, x, y, z));
        if t.flat {
            return Some([t.cx + v[0] * t.s, t.cy - v[1] * t.s, v[2] + bias + more, t.s]);
        }
        let d = t.dist - v[2];
        if d < 0.05 {
            return None;
        }
        let f = t.s * t.dist / d;
        Some([t.cx + v[0] * f, t.cy - v[1] * f, 1.0 / (d - bias - more).max(0.02), f])
    }
    /// Whether anything of the map may stand between the light and a place: a quick first question.
    pub fn meets(&self, x: f64, y: f64, z: f64, bias: f64) -> bool {
        let Some([px, py, k, _]) = self.on(x, y, z, bias, 0.0) else {
            return false;
        };
        let (n, i, j) = (self.n as i64, floor(px - 0.5), floor(py - 0.5));
        if i < 1 || j < 1 || i > n - 3 || j > n - 3 {
            return false;
        }
        let (o, n) = ((j * n + i) as usize, self.n);
        [o, o + 1, o + n, o + n + 1].iter().any(|&o| f64::from(self.key[o]) > k)
    }
    /// How much of the light of the sky reaches a place, 0 to 1: far less sharp than any other light (a flat map).
    pub fn wide(&self, x: f64, y: f64, z: f64, bias: f64) -> f64 {
        let (t, v) = (&self.t, seen(&self.t, x, y, z));
        let (px, py, k, n) = (t.cx + v[0] * t.s, t.cy - v[1] * t.s, v[2] + bias, self.n as i64);
        let mut s = 0;
        for q in wide_places() {
            let (a, b) = (round(px + q[0] * t.s), round(py + q[1] * t.s));
            if a < 0 || b < 0 || a >= n || b >= n || k + q[2] >= f64::from(self.key[(b * n + a) as usize]) {
                s += 1;
            }
        }
        f64::from(s) / 13.0
    }
    /// How much of the light reaches a place, 0 to 1, softened over its neighbours. `soft`: 1 (the mock-up's default)
    /// for the four points round the place, above it nine places so many points apart.
    pub fn open(&self, x: f64, y: f64, z: f64, bias: f64, soft: f64) -> f64 {
        let Some([px, py, k, _]) = self.on(x, y, z, bias, 0.0) else {
            return 1.0;
        };
        let n = self.n as i64;
        let (qx, qy) = (px - 0.5, py - 0.5);
        let (i, j) = (floor(qx), floor(qy));
        if i < 1 || j < 1 || i > n - 3 || j > n - 3 {
            return 1.0;
        }
        if soft <= 1.0 {
            let (u, v) = (qx - i as f64, qy - j as f64);
            let (o, n) = ((j * n + i) as usize, self.n);
            let lit = |o: usize, much: f64| if k >= f64::from(self.key[o]) { much } else { 0.0 };
            return lit(o, (1.0 - u) * (1.0 - v)) + lit(o + 1, u * (1.0 - v)) + lit(o + n, (1.0 - u) * v) + lit(o + n + 1, u * v);
        }
        let mut s = 0;
        for q in 0..9 {
            let (a, b) = (round(px + f64::from(q % 3 - 1) * soft), round(py + f64::from(q / 3 - 1) * soft));
            if a < 0 || b < 0 || a >= n || b >= n || k >= f64::from(self.key[(b * n + a) as usize]) {
                s += 1;
            }
        }
        f64::from(s) / 9.0
    }
    /// The same with a soft edge `r` metres wide; `spin` turns the places asked, so that no steps show.
    pub fn soft(&self, x: f64, y: f64, z: f64, bias: f64, r: f64, spin: f64) -> f64 {
        self.soft_turned(x, y, z, bias, r, [spin.cos(), spin.sin()])
    }
    /// `soft` for one who asks many maps with one `spin`: its cosine and its sine.
    pub(crate) fn soft_turned(&self, x: f64, y: f64, z: f64, bias: f64, r: f64, [cos, sin]: [f64; 2]) -> f64 {
        let Some([px, py, k, to_metre]) = self.on(x, y, z, bias, r * 0.7) else {
            return 1.0;
        };
        let (m, n) = (r * to_metre, self.n as i64);
        if m < 1.0 {
            return self.open(x, y, z, bias, 1.0);
        }
        let edge = (n - 2) as f64;
        if px < 1.0 || py < 1.0 || px > edge || py > edge {
            return 1.0;
        }
        let (u, v) = (cos * m, sin * m);
        let mut s = 0;
        for d in disc() {
            let (a, b) = (floor(px + d[0] * u - d[1] * v), floor(py + d[0] * v + d[1] * u));
            if a < 0 || b < 0 || a >= n || b >= n || k >= f64::from(self.key[(b * n + a) as usize]) {
                s += 1;
            }
        }
        f64::from(s) / 12.0
    }
}
