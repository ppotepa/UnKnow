//! What depends on the place alone, worked out once over the middle of the ground and read back between the points of
//! a grid; and the stones fitted to one another.
use solid::math::{clamp, hash, noise};
use solid::Val;
use std::sync::OnceLock;

/// Half the width of the middle that is worked out on a grid.
const HALF: f64 = 30.0;
/// Points a metre of the fine grid.
const FINE: usize = 10;

/// What a floor is paved with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Earth,
    Cobble,
    Flags,
}
impl Surface {
    fn named(name: &str) -> Surface {
        match name {
            "cobble" => Surface::Cobble,
            "flags" => Surface::Flags,
            _ => Surface::Earth,
        }
    }
}
/// A way of one width through points of the ground (x, z). A way of flags is one of earth.
#[derive(Clone, Debug)]
pub struct Path {
    pub pts: Vec<[f64; 2]>,
    /// How wide, or 1.6 m when nothing is said.
    pub wide: f64,
    pub surface: Surface,
}
impl Path {
    /// A way as a description says it: `pts`, `wide`, `kind`.
    pub fn of(v: &Val) -> Path {
        let wide = v.at("wide").num().filter(|w| *w != 0.0).unwrap_or(1.6);
        Path { pts: v.at("pts").list().iter().map(Val::row::<2>).collect(), wide, surface: Surface::named(v.s("kind")) }
    }
}
/// A yard: round (`r`) or a rectangle (`d`: wide and deep, 4 by 3 m when nothing is said).
#[derive(Clone, Copy, Debug)]
pub struct Yard {
    pub at: [f64; 2],
    pub r: Option<f64>,
    pub d: Option<[f64; 2]>,
    pub surface: Surface,
}
impl Yard {
    /// A yard or a calm place as a description says it: `at`, `r` or `d`, `kind`.
    pub fn of(v: &Val) -> Yard {
        let d = (!v.at("d").list().is_empty()).then(|| v.at("d").row::<2>());
        Yard { at: v.at("at").row::<2>(), r: v.at("r").num(), d, surface: Surface::named(v.s("kind")) }
    }
}

/// Signed distance to a way (negative inside), how far across it a place is (signed by the side) and how far along.
pub fn near_path(p: &Path, x: f64, z: f64) -> [f64; 3] {
    let (mut best, mut side, mut along, mut run) = (1e9, 0.0, 0.0, 0.0);
    for pair in p.pts.windows(2) {
        let ([ax, az], [bx, bz]) = (pair[0], pair[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let l = dx.hypot(dz);
        let l = if l == 0.0 { 1e-6 } else { l };
        let t = clamp(((x - ax) * dx + (z - az) * dz) / (l * l), 0.0, 1.0);
        let d = (x - ax - dx * t).hypot(z - az - dz * t);
        if d < best {
            best = d;
            side = if (x - ax) * dz - (z - az) * dx < 0.0 { -d } else { d };
            along = run + t * l;
        }
        run += l;
    }
    [best - p.wide / 2.0, side, along]
}
/// Signed distance to a yard (negative inside).
pub fn near_yard(y: &Yard, x: f64, z: f64) -> f64 {
    let (a, b) = (x - y.at[0], z - y.at[1]);
    if let Some(r) = y.r {
        return a.hypot(b) - r;
    }
    let [w, h] = y.d.unwrap_or([4.0, 3.0]);
    let (u, v) = (a.abs() - w / 2.0, b.abs() - h / 2.0);
    if u.max(v) <= 0.0 {
        u.max(v)
    } else {
        u.max(0.0).hypot(v.max(0.0))
    }
}

/// A grid of values `per` of a metre apart over the middle of the ground.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub per: usize,
    /// The place (x, z) the grid lies round.
    pub mid: [f64; 2],
    /// Points along one side.
    pub n: usize,
}
/// Where a grid is read: the first of four points and how much each counts.
#[derive(Clone, Copy, Debug)]
pub struct At {
    o: usize,
    n: usize,
    w: [f64; 4],
}
impl At {
    /// A field between the four points round the place.
    pub fn get(&self, a: &[f32]) -> f64 {
        let (o, n) = (self.o, self.n);
        f64::from(a[o]) * self.w[0] + f64::from(a[o + 1]) * self.w[1] + f64::from(a[o + n]) * self.w[2] + f64::from(a[o + n + 1]) * self.w[3]
    }
}
/// A grid of `per` points a metre.
pub fn grid_of(per: usize) -> Grid {
    grid_about(per, [0.0; 2])
}
/// A grid of `per` points a metre round the place `mid`.
pub fn grid_about(per: usize, mid: [f64; 2]) -> Grid {
    Grid { per, mid, n: HALF as usize * 2 * per + 1 }
}
impl Grid {
    /// A field of the grid, every value `v`.
    pub fn field(&self, v: f64) -> Vec<f32> {
        vec![v as f32; self.n * self.n]
    }
    /// Where the grid is read for a place inside it.
    pub fn at(&self, x: f64, z: f64) -> At {
        let (u, w) = ((x - self.mid[0] + HALF) * self.per as f64, (z - self.mid[1] + HALF) * self.per as f64);
        let (i, j) = (u as usize, w as usize);
        let (p, q) = (u - i as f64, w - j as f64);
        At { o: j * self.n + i, n: self.n, w: [(1.0 - p) * (1.0 - q), p * (1.0 - q), (1.0 - p) * q, p * q] }
    }
    /// The place of a point of the grid.
    pub fn place(&self, i: usize, j: usize) -> (f64, f64) {
        (i as f64 / self.per as f64 - HALF + self.mid[0], j as f64 / self.per as f64 - HALF + self.mid[1])
    }
}
/// Whether a place lies in the middle that the grids cover.
pub(super) fn inside(x: f64, z: f64) -> bool {
    x > -HALF && x < HALF - 0.001 && z > -HALF && z < HALF - 0.001
}

/// The distances to the floors and the feet of things, and how the ways run, at every point of a fine grid.
#[derive(Clone, Debug)]
pub struct Baked {
    pub grid: Grid,
    pub earth: Vec<f32>,
    pub cobble: Vec<f32>,
    pub flags: Vec<f32>,
    pub foot: Vec<f32>,
    pub side: Vec<f32>,
    pub along: Vec<f32>,
    pub wide: Vec<f32>,
    pub warp: Vec<f32>,
    pub seen: Vec<u8>,
}

/// Every point of the grid within a box, with its number and place.
fn over(g: Grid, x0: f64, x1: f64, z0: f64, z1: f64, mut f: impl FnMut(usize, f64, f64)) {
    let (n, per) = (g.n as i64, g.per as f64);
    let [x0, x1, z0, z1] = [x0 - g.mid[0], x1 - g.mid[0], z0 - g.mid[1], z1 - g.mid[1]];
    let i0 = (((x0 + HALF) * per).floor() as i64).max(0);
    let i1 = (((x1 + HALF) * per).ceil() as i64).min(n - 1);
    let j0 = (((z0 + HALF) * per).floor() as i64).max(0);
    let j1 = (((z1 + HALF) * per).ceil() as i64).min(n - 1);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let (x, z) = g.place(i as usize, j as usize);
            f((j * n + i) as usize, x, z);
        }
    }
}
/// Writes the distance to a yard into a field, within the box round it, no farther than `most`.
fn mark_yard(g: Grid, y: &Yard, a: &mut [f32], most: f64, seen: Option<&mut [u8]>) {
    let [w, h] = match y.r {
        Some(r) => [r * 2.0, r * 2.0],
        None => y.d.unwrap_or([4.0, 3.0]),
    };
    let mut seen = seen;
    over(g, y.at[0] - w / 2.0 - most, y.at[0] + w / 2.0 + most, y.at[1] - h / 2.0 - most, y.at[1] + h / 2.0 + most, |o, x, z| {
        let v = near_yard(y, x, z);
        if v < f64::from(a[o]) {
            a[o] = v as f32;
            if let Some(seen) = seen.as_deref_mut() {
                seen[o] = 1;
            }
        }
    });
}

/// Distances to the earth, the cobbles, the flags and the feet of things, no farther than `most` (beyond it nothing of
/// them shows). Each way, yard and foot writes only into the box round it.
pub fn bake(paths: &[Path], yards: &[Yard], calm: &[Yard], most: f64, seed: f64) -> Baked {
    bake_about([0.0; 2], paths, yards, calm, most, seed)
}
/// [`bake`] with the grid round the place `mid`.
pub fn bake_about(mid: [f64; 2], paths: &[Path], yards: &[Yard], calm: &[Yard], most: f64, seed: f64) -> Baked {
    let grid = grid_about(FINE, mid);
    let n = grid.n;
    let mut b = Baked {
        grid,
        earth: grid.field(most),
        cobble: grid.field(most),
        flags: grid.field(most),
        foot: grid.field(most),
        side: grid.field(0.0),
        along: grid.field(0.0),
        wide: grid.field(0.0),
        warp: grid.field(0.0),
        seen: vec![0; n * n],
    };
    for p in paths {
        let own = p.surface != Surface::Cobble;
        let half = p.wide / 2.0;
        let r = half + most;
        let mut run = 0.0;
        for pair in p.pts.windows(2) {
            let ([ax, az], [bx, bz]) = (pair[0], pair[1]);
            let (dx, dz) = (bx - ax, bz - az);
            let l = dx.hypot(dz);
            let l = if l == 0.0 { 1e-6 } else { l };
            let from = run;
            run += l;
            over(grid, ax.min(bx) - r, ax.max(bx) + r, az.min(bz) - r, az.max(bz) + r, |o, x, z| {
                let t = clamp(((x - ax) * dx + (z - az) * dz) / (l * l), 0.0, 1.0);
                let (u, w) = (x - ax - dx * t, z - az - dz * t);
                let d = (u * u + w * w).sqrt();
                let v = d - half;
                let a = if own { &mut b.earth } else { &mut b.cobble };
                if v >= f64::from(a[o]) {
                    return;
                }
                a[o] = v as f32;
                b.seen[o] = 1;
                if own {
                    b.side[o] = if (x - ax) * dz - (z - az) * dx < 0.0 { -d } else { d } as f32;
                    b.along[o] = (from + t * l) as f32;
                    b.wide[o] = (half * 2.0) as f32;
                }
            });
        }
    }
    // the ruts wander a little; a yard of earth does not move them
    for o in 0..n * n {
        if b.wide[o] != 0.0 {
            b.side[o] = (f64::from(b.side[o]) + (noise(f64::from(b.along[o]) * 0.5, seed) - 0.5) * 0.22) as f32;
        } else {
            b.wide[o] = 1.6;
        }
    }
    for y in yards {
        let a = match y.surface {
            Surface::Cobble => &mut b.cobble,
            Surface::Flags => &mut b.flags,
            Surface::Earth => &mut b.earth,
        };
        mark_yard(grid, y, a, most, Some(&mut b.seen));
    }
    for c in calm {
        mark_yard(grid, c, &mut b.foot, most, None);
    }
    // the slow raggedness of the borders, only where there is a border (and one point round it, for the reading between)
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            let o = j * n + i;
            let s = &b.seen;
            if [o, o - 1, o + 1, o - n, o + n, o - n - 1, o + n + 1, o - n + 1, o + n - 1].iter().all(|&q| s[q] == 0) {
                continue;
            }
            let (x, z) = grid.place(i, j);
            b.warp[o] = ((noise(x * 0.9 + seed, z * 0.9) - 0.5) * 0.75 + (noise(x * 3.1, z * 3.1 + seed) - 0.5) * 0.28) as f32;
        }
    }
    b
}

/// The number of the shared noise table at `i` (kept in 32 bits).
pub(super) fn hn(i: usize) -> f64 {
    static TABLE: OnceLock<Vec<f32>> = OnceLock::new();
    f64::from(TABLE.get_or_init(|| (0..4096).map(|i| hash(f64::from(i) * 1.37 + 0.5) as f32).collect())[i & 4095])
}
/// How far each row of stones is shifted.
fn shift(j: i32) -> f64 {
    static SHIFT: OnceLock<Vec<f64>> = OnceLock::new();
    SHIFT.get_or_init(|| (0..1024).map(|i| hash(f64::from(i - 512) * 13.7) * 0.9).collect())[(j.wrapping_add(512) & 1023) as usize]
}
/// The stone a place lies on.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    /// The gap to the next stone.
    pub edge: f64,
    /// The stone's own number.
    pub id: usize,
    /// The way from its middle.
    pub dx: f64,
    pub dz: f64,
}
/// Stones fitted to one another: cells of `sx` by `sz` with a jolted middle each.
pub fn cells(x: f64, z: f64, sx: f64, sz: f64, jolt: f64) -> Cell {
    let u = x / sx;
    let row = (z / sz).floor() as i32;
    let (mut f1, mut f2, mut id, mut dx, mut dz) = (1e9, 1e9, 0, 0.0, 0.0);
    for j in row - 1..=row + 1 {
        let shift = shift(j);
        let col = (u + shift).floor() as i32;
        for i in col - 1..=col + 1 {
            let n = (i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663)) as u32 as usize;
            let (h1, h2) = (hn(n), hn(n >> 7));
            let cx = (f64::from(i) + 0.5 - shift + (h1 - 0.5) * jolt) * sx;
            let cz = (f64::from(j) + 0.5 + (h2 - 0.5) * jolt) * sz;
            let (a, b) = (x - cx, z - cz);
            let d = a * a + b * b;
            if d < f1 {
                f2 = f1;
                f1 = d;
                id = (n >> 3) & 4095;
                dx = a;
                dz = b;
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    Cell { edge: f2.sqrt() - f1.sqrt(), id, dx, dz }
}
