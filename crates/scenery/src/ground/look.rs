//! What the ground's sheet shows at a place: how far the floors are, and which material is drawn there.
use super::bake::{bake_about, cells, grid_about, hn, inside, near_path, near_yard, Baked, Grid, Path, Surface, Yard};
use super::Materials;
use solid::math::{clamp, noise, round, step};
use solid::tex::seen_at;
use solid::Hit;

/// Points a metre of the coarse grid for the slow patches.
const COARSE: usize = 4;

/// How far inside each kind of floor a place is (negative: inside), and how far the nearest thing stands.
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub earth: f64,
    pub cobble: f64,
    pub flags: f64,
    pub foot: f64,
    /// How far across the nearest way of earth, how far along it and how wide it is.
    pub side: f64,
    pub along: f64,
    pub wide: f64,
}

/// A slow patch of colour or of snow.
#[derive(Clone, Copy, Debug)]
enum Patch {
    Broad,
    Clump,
    Dry,
    Snow,
    White,
}
/// What one slow patch is at a place.
fn patch(what: Patch, x: f64, z: f64, seed: f64) -> f64 {
    let turn_x = x * 0.8 + z * 0.6;
    let turn_z = z * 0.8 - x * 0.6;
    match what {
        Patch::Broad => noise(turn_x * 0.13 + seed, turn_z * 0.13) + 0.5 * noise(turn_z * 0.37, turn_x * 0.37 + seed) - 0.75,
        Patch::Clump => noise(turn_x * 1.9 + seed, turn_z * 1.9) - 0.5,
        Patch::Dry => noise(turn_x * 0.29 + 40.0, turn_z * 0.29 + seed),
        Patch::Snow => 0.5 + (noise(turn_x * 0.45 + seed, turn_z * 0.45) + noise(turn_z * 1.3, turn_x * 1.3) * 0.5 - 0.55) * 0.55,
        Patch::White => noise(x * 0.8 + seed, z * 0.8),
    }
}
/// A patch worked out on the coarse grid and read between its points; outside it is worked out anew.
struct Slow {
    what: Patch,
    seed: f64,
    grid: Grid,
    values: Vec<f32>,
}
impl Slow {
    fn new(what: Patch, seed: f64, mid: [f64; 2]) -> Slow {
        let grid = grid_about(COARSE, mid);
        let mut values = grid.field(0.0);
        for j in 0..grid.n {
            for i in 0..grid.n {
                let (x, z) = grid.place(i, j);
                values[j * grid.n + i] = patch(what, x, z, seed) as f32;
            }
        }
        Slow { what, seed, grid, values }
    }
    fn at(&self, x: f64, z: f64) -> f64 {
        if !inside(x - self.grid.mid[0], z - self.grid.mid[1]) {
            return patch(self.what, x, z, self.seed);
        }
        self.grid.at(x, z).get(&self.values)
    }
}
/// The place the grass near trodden earth is read at, so that its edge is ragged.
fn wx0(x: f64, z: f64) -> f64 {
    x + (noise(z * 5.0, x * 5.0) - 0.5) * 0.09
}

/// The ground of one description, ready to be asked at any place.
pub struct Look {
    paths: Vec<Path>,
    yards: Vec<Yard>,
    baked: Baked,
    /// Past this much nothing of the floors shows.
    most: f64,
    reach: f64,
    wet: f64,
    pub(super) seed: f64,
    winter: bool,
    mats: Materials,
    broad: Slow,
    clump: Slow,
    dry: Slow,
    snow: Option<(Slow, Slow)>,
}

impl Look {
    /// Works out what depends on the place alone. `reach`: how far the worn borders reach.
    #[allow(clippy::too_many_arguments)]
    pub fn new(paths: Vec<Path>, yards: Vec<Yard>, calm: &[Yard], reach: f64, wet: f64, seed: f64, winter: bool, mats: Materials, mid: [f64; 2]) -> Look {
        let most = f64::max(1.0, reach * 1.4 + 0.75);
        let baked = bake_about(mid, &paths, &yards, calm, most, seed);
        Look {
            paths,
            yards,
            baked,
            most,
            reach,
            wet,
            seed,
            winter,
            mats,
            broad: Slow::new(Patch::Broad, seed, mid),
            clump: Slow::new(Patch::Clump, seed, mid),
            dry: Slow::new(Patch::Dry, seed, mid),
            snow: winter.then(|| (Slow::new(Patch::Snow, seed, mid), Slow::new(Patch::White, seed, mid))),
        }
    }

    /// How far the floors are from a place, their borders made ragged.
    pub fn floors(&self, x: f64, z: f64) -> Floor {
        let (most, seed, near) = (self.most, self.seed, self.most - 0.001);
        let mut floor = Floor { earth: 1e9, cobble: 1e9, flags: 1e9, foot: 1e9, side: 0.0, along: 0.0, wide: 0.0 };
        let (mut e, mut c, mut f, mut w) = (most, most, most, 0.0);
        if inside(x - self.baked.grid.mid[0], z - self.baked.grid.mid[1]) {
            let b = &self.baked;
            let at = b.grid.at(x, z);
            let foot = at.get(&b.foot);
            floor.foot = if foot < near { foot } else { 1e9 };
            e = at.get(&b.earth);
            c = at.get(&b.cobble);
            f = at.get(&b.flags);
            if e < near || c < near || f < near {
                w = at.get(&b.warp);
                if e < near {
                    floor.side = at.get(&b.side);
                    floor.along = at.get(&b.along);
                    floor.wide = at.get(&b.wide);
                }
            }
        } else {
            for p in &self.paths {
                let [v, side, along] = near_path(p, x, z);
                if p.surface == Surface::Cobble {
                    if v < c {
                        c = v;
                    }
                } else if v < e {
                    e = v;
                    floor.side = side + (noise(along * 0.5, seed) - 0.5) * 0.22;
                    floor.along = along;
                    floor.wide = p.wide;
                }
            }
            for y in &self.yards {
                let v = near_yard(y, x, z);
                let into = match y.surface {
                    Surface::Cobble => &mut c,
                    Surface::Flags => &mut f,
                    Surface::Earth => &mut e,
                };
                if v < *into {
                    *into = v;
                }
            }
            if e < most || c < most || f < most {
                w = (noise(x * 0.9 + seed, z * 0.9) - 0.5) * 0.75 + (noise(x * 3.1, z * 3.1 + seed) - 0.5) * 0.28;
            }
        }
        if e < near || c < near || f < near {
            w += (noise(x * 11.0, z * 11.0) - 0.5) * 0.11;
            floor.earth = if e < near { e + w * 0.95 } else { 1e9 };
            floor.cobble = if c < near { c + w * 0.35 } else { 1e9 };
            floor.flags = if f < near { f + w * 0.35 } else { 1e9 };
        }
        floor
    }

    /// The ground is bare only where feet wear it: beside ways and yards and round the feet of things.
    pub(super) fn worn(&self, x: f64, z: f64, f: &Floor) -> f64 {
        let mut far = if f.earth < f.cobble { f.earth } else { f.cobble };
        if f.flags < far {
            far = f.flags;
        }
        if f.foot < far {
            far = f.foot;
        }
        if far > self.reach * 1.4 {
            return -1.0;
        }
        let (ux, uz, seed) = (x * 0.8 + z * 0.6, z * 0.8 - x * 0.6, self.seed);
        self.reach * (noise(ux * 1.1 + seed, uz * 1.1) * 1.5 + noise(uz * 3.4, ux * 3.4) * 0.6 - 0.65) - far
    }
    /// How deep the snow lies at a place: over 0.5 white, a little under it rime on the blades. Only in winter.
    pub(super) fn snow_at(&self, x: f64, z: f64) -> f64 {
        self.snow.as_ref().map_or(0.0, |(s, _)| s.at(x, z) + (noise(x * 7.0, z * 7.0) - 0.5) * 0.14)
    }
    fn white(&self, x: f64, z: f64) -> usize {
        let slow = self.snow.as_ref().map_or(0.0, |(_, w)| w.at(x, z));
        if slow + (noise(x * 19.0, z * 19.0) - 0.5) * 0.35 > 0.55 {
            self.mats.snow2
        } else {
            self.mats.snow
        }
    }

    /// One calm green with wide soft passages; near the eye small upright flecks, far away hardly anything.
    fn grass(&self, x: f64, z: f64, q: &mut Hit, f: &Floor) {
        let m = &self.mats;
        let px = q.px;
        let (ux, uz) = (x * 0.8 + z * 0.6, z * 0.8 - x * 0.6);
        let (broad, clumps, seen) = (self.broad.at(x, z), self.clump.at(x, z), seen_at(0.05, px));
        let wx = x + (noise(z * 5.0, x * 5.0) - 0.5) * 0.05;
        let stroke = if seen != 0.0 { (noise(wx * 27.0, z * 13.0) - 0.5) * seen } else { 0.0 };
        let near = clamp((0.016 - px) / 0.01, 0.0, 1.0);
        let fine = if near != 0.0 { ((noise(wx * 55.0, z * 23.0) - 0.5) + (noise(uz * 90.0 + 9.0, ux * 70.0) - 0.5) * 0.8) * near } else { 0.0 };
        let t = 2.0 + broad * 2.4 + clumps * 0.9 + stroke * 2.6 * (1.0 - 0.5 * near) + fine * 3.6;
        let dry = self.dry.at(x, z);
        q.m = if dry > 0.4 && t > 1.6 && noise(wx * 13.0 + 3.0, z * 8.0) + fine * 1.2 + stroke < (dry - 0.62) * 1.9 { m.grass[5] } else { m.grass[clamp(round(t), 0.0, 4.0) as usize] };
        let w = self.worn(x, z, f);
        if w > -0.3 {
            let speck = if near != 0.0 { (noise(x * 31.0, z * 31.0) - 0.5) * 0.3 * near } else { 0.0 };
            let v = w + stroke * 0.45 + fine * 0.35 + (noise(x * 8.0, z * 8.0) - 0.5) * 0.14 + speck;
            if v > 0.0 {
                let tone = 2.4 + (noise(ux * 2.1, uz * 2.1) + noise(uz * 5.3, ux * 5.3) - 1.0) * 1.2 + (stroke + fine) * 1.2;
                q.m = m.earth[clamp(round(tone), 1.0, 4.0) as usize];
            } else if v > -0.14 {
                q.m = m.grass[if stroke > 0.0 { 1 } else { 2 }];
            }
        }
        if self.winter {
            let s = self.snow_at(x, z) + stroke * 0.18 + fine * 0.3 - if w > 0.0 { 0.08 } else { 0.0 };
            if s > 0.42 {
                q.m = self.white(x, z);
            } else if s > 0.36 {
                q.m = m.rime;
            }
        }
    }

    /// Trodden earth: patches of paler and darker soil, grit, small stones, two ruts with a crown of grass between.
    fn earth(&self, x: f64, z: f64, q: &mut Hit, f: &Floor) {
        let (m, seed, wet) = (&self.mats, self.seed, self.wet);
        let px = q.px;
        let broad = noise(x * 0.8 + seed, z * 0.8) + 0.5 * noise(x * 2.6, z * 2.6 + seed) - 0.75;
        let grit = (noise(x * 17.0, z * 17.0) - 0.5) * seen_at(0.07, px) + (noise(x * 47.0, z * 47.0) - 0.5) * seen_at(0.025, px);
        let mut t = 2.0 + broad * 2.3 + grit * 2.0;
        if f.wide > 1.5 {
            let off = f64::min(0.62, f.wide * 0.27);
            let a = (f.side.abs() - off).abs();
            let rut = a + (noise(x * 4.0, z * 4.0) - 0.5) * 0.16;
            if rut < 0.13 && noise(f.along * 0.7, if f.side > 0.0 { 3.0 } else { 9.0 + seed }) > 0.22 {
                t -= if rut < 0.075 { 1.5 } else { 0.7 };
            } else if rut > 0.17 && rut < 0.27 {
                t += 0.7;
            }
            // a strip of low grass between the ruts, thinning out here and there, ragged blade by blade
            let strip = 1.0 - f.side.abs() / (off * 0.62);
            if strip > 0.0 {
                let g = strip * 0.55
                    + noise(f.along * 0.6, seed + 5.0) * 0.75
                    + (noise(wx0(x, z) * 24.0, z * 11.0) - 0.5) * 0.7 * seen_at(0.04, px)
                    + (noise(x * 6.0 + z * 3.0, z * 6.0 - x * 3.0) - 0.5) * 0.35;
                if g > 0.78 {
                    q.m = m.grass[clamp(round(1.8 + (g - 0.78) * 3.0 + grit * 2.0), 0.0, 4.0) as usize];
                    if self.winter && self.snow_at(x, z) > 0.46 {
                        q.m = self.white(x, z);
                    }
                    return;
                }
            }
        }
        // snow lies beside the trodden middle and on the crown of the way; a brown-grey slush lies between it and the bare soil
        if self.winter {
            let wide = if f.wide != 0.0 { f.wide } else { 1.6 };
            let off = f64::min(0.62, wide * 0.27);
            let mid = if f.wide > 1.5 { clamp(1.0 - f.side.abs() / (off * 0.6), 0.0, 1.0) } else { 0.0 };
            let edge = clamp(1.0 + f.earth / (wide / 2.0), 0.0, 1.0);
            let v = edge * 0.62 + mid * 0.42 + (noise(x * 1.1 + seed, z * 1.1) - 0.5) * 0.4 + (noise(x * 6.0, z * 6.0) - 0.5) * 0.1 + grit * 0.1;
            if v > 0.76 {
                q.m = self.white(x, z);
                return;
            }
            if v > 0.64 {
                q.m = m.slush;
                return;
            }
        }
        let c = cells(x + seed, z, 0.21, 0.19, 0.95);
        let h = hn(c.id);
        if h > 0.83 {
            let rad = 0.016 + (h - 0.83) * 0.22;
            let dd = c.dx.hypot(c.dz * 1.2);
            if dd < rad {
                q.m = if !c.id.is_multiple_of(3) { m.shade } else { m.stone[c.id % 5] };
                q.l += if c.dz < 0.0 { 0.12 } else { -0.14 };
                return;
            }
            if dd < rad + 0.012 && c.dz > 0.0 {
                t -= 1.2;
            }
        }
        q.m = m.earth[clamp(round(t), 0.0, 4.0) as usize];
        if wet > 0.05 {
            let rutted = f.wide > 1.5 && (f.side.abs() - f64::min(0.62, f.wide * 0.27)).abs() < 0.15;
            let p = noise(x * 0.75 + seed * 3.0, z * 0.75) + (noise(x * 2.7, z * 2.7) - 0.5) * 0.3 - if rutted { 0.09 } else { 0.0 };
            if p < wet * 0.36 {
                q.m = m.puddle;
            } else if p < wet * 0.36 + 0.04 {
                q.m = m.earth[0];
            }
        }
    }

    /// Single round stones bedded in earth, moss here and there.
    fn cobble(&self, x: f64, z: f64, q: &mut Hit, edge: f64) {
        let (m, seed, wet) = (&self.mats, self.seed, self.wet);
        let c = cells(x + (noise(x * 2.1, z * 2.1 + seed) - 0.5) * 0.12, z + (noise(x * 2.1 + 7.0, z * 2.1) - 0.5) * 0.12, 0.19, 0.165, 0.62);
        let (px, id) = (q.px, c.id);
        let h = hn(id * 7 + 3);
        let gap = 0.022 + h * 0.018 + f64::max(0.0, edge + 0.18) * 0.12;
        if self.winter && self.snow_at(x, z) > if c.edge < gap { 0.42 } else { 0.66 } {
            q.m = self.white(x, z);
            return;
        }
        if c.edge < gap {
            q.m = if noise(x * 1.3 + seed, z * 1.3) > 0.63 {
                m.moss
            } else if noise(x * 30.0, z * 30.0) > 0.62 {
                m.earth[1]
            } else {
                m.joint_earth
            };
            if wet > 0.3 && noise(x * 0.8, z * 0.8 + seed) < wet * 0.4 {
                q.m = m.puddle;
            }
            return;
        }
        // the edge of each stone falls away: dark toward the south, lit toward the north-west
        let rim = 1.0 - step(gap, gap + 0.04, c.edge);
        let face = (c.dx * 0.55 + c.dz * 0.83) / (c.dx.hypot(c.dz) + 1e-6);
        let n = (id * 3) % 5;
        q.m = if rim > 0.45 && face > 0.25 {
            m.shade
        } else if rim > 0.4 && face < -0.3 {
            m.pale[n]
        } else {
            m.stone[n]
        };
        if q.m == m.stone[n] && noise(x * 38.0 + n as f64, z * 38.0) > 0.73 && px < 0.02 {
            q.m = m.pale[n];
        }
        if noise(x * 55.0, z * 55.0) < 0.24 && px < 0.012 {
            q.m = m.stone[(n + 2) % 5];
        }
    }

    /// Big flat stones with narrow joints.
    fn flags(&self, x: f64, z: f64, q: &mut Hit) {
        let (m, seed, wet) = (&self.mats, self.seed, self.wet);
        let c = cells(x + (noise(x * 1.7, z * 1.7 + seed) - 0.5) * 0.14, z + (noise(x * 1.7 + 3.0, z * 1.7) - 0.5) * 0.14, 0.66, 0.52, 0.5);
        let (px, id) = (q.px, c.id);
        let n = id % 5;
        let joint = c.edge < f64::max(0.016 + hn(id) * 0.012, px * 0.7);
        if self.winter && self.snow_at(x, z) > if joint { 0.4 } else { 0.62 } {
            q.m = self.white(x, z);
            return;
        }
        if joint {
            q.m = if noise(x * 2.3 + seed, z * 2.3) > 0.6 { m.moss } else { m.joint_flag };
            return;
        }
        // each stone its own tone, a few pale flecks, a shaded lower edge
        let crack = (noise(x * 3.3 + n as f64 * 9.0, z * 3.3) - 0.5).abs();
        q.m = m.flag[n];
        if (crack < 0.014 && hn(id + 91) > 0.6) || (c.edge < 0.045 && c.dz > 0.0) {
            q.m = m.shade;
        } else if noise(x * 31.0 + n as f64, z * 31.0) > 0.72 && px < 0.016 {
            q.m = m.flag[(n + 1) % 5];
        }
        if wet > 0.3 && noise(x * 0.6 + seed, z * 0.6) < wet * 0.34 {
            q.m = m.puddle;
        }
    }

    /// The texture of the sheet at (u, w), which are the place (x, z).
    pub fn paint(&self, x: f64, z: f64, q: &mut Hit) {
        let m = &self.mats;
        let seed = self.seed;
        let f = self.floors(x, z);
        // open meadow: nothing of the floors is near
        if f.earth > 1e8 && f.cobble > 1e8 && f.flags > 1e8 {
            return self.grass(x, z, q, &f);
        }
        if f.flags < 0.0 {
            return self.flags(x, z, q);
        }
        if f.cobble < 0.0 {
            return self.cobble(x, z, q, f.cobble);
        }
        let mix1 = if f.earth < 0.3 { (noise(x * 13.0, z * 13.0 + seed) - 0.5) * 0.2 } else { 0.0 };
        // snow covers the ragged borders
        if self.winter && (f.earth + mix1 >= 0.0) && f.earth.min(f.cobble).min(f.flags) < 0.3 && self.snow_at(x, z) > 0.4 {
            q.m = self.white(x, z);
            return;
        }
        if f.cobble < 0.14 && noise(x * 5.0, z * 5.0) > 0.35 {
            q.m = m.earth[if noise(x * 9.0, z * 9.0) > 0.55 { 1 } else { 0 }];
            return;
        }
        if f.flags < 0.1 {
            q.m = if noise(x * 9.0, z * 9.0) > 0.55 { m.moss } else { m.earth[1] };
            return;
        }
        if f.earth + mix1 < 0.0 {
            return self.earth(x, z, q, &f);
        }
        // a fringe: grass thinning into the soil
        if f.earth < 0.3 && noise(wx0(x, z) * 17.0, z * 8.0) + f.earth * 1.6 < 0.62 {
            q.m = m.earth[if noise(x * 6.0, z * 6.0) > 0.5 { 2 } else { 1 }];
            return;
        }
        self.grass(x, z, q, &f);
    }
}
