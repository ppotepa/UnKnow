//! Ground: grass, water, bare soil, a ploughed field, a road and a bridge over water.
//!
//! A tile of ground is drawn knowing its eight neighbours (`Around`) and its place in the world, so
//! that patches, banks and road edges run across tiles with no grid. All positions inside are in
//! units of a 64th of a tile; the picture is the same shape at every size.

use crate::cell::{tier, Cell, Dice};

mod earth;
mod grass;
pub mod noise;
mod water;

pub use water::{ripples, Ripple};

/// The kinds of ground that the catalogue draws alone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Grass,
    Water,
    Soil,
    Field,
    Road,
}

/// Every kind of ground.
pub const ALL: [Ground; 5] = [Ground::Grass, Ground::Water, Ground::Soil, Ground::Field, Ground::Road];

/// What lies on one tile, as the ground sees it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mat {
    #[default]
    Grass,
    /// Grass with a clump of tall blades on it.
    Tuft,
    Water,
    Soil,
    Field,
    Road,
    /// Planks over water; the road runs onto it.
    Bridge,
    /// A doorway: the road runs up to it.
    Door,
}

/// A tile and its eight neighbours, row by row from the north west (the tile itself at index 4), with
/// the wear of each.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Around {
    pub mat: [Mat; 9],
    pub wear: [u8; 9],
}

impl Around {
    /// The same ground all round, unworn.
    pub fn all(mat: Mat) -> Around {
        Around { mat: [mat; 9], wear: [0; 9] }
    }
}

/// Draws one cell of ground of one kind, `size` pixels square, as if the same lay all round.
pub fn draw(kind: Ground, seed: u64, size: i32) -> Cell {
    let mat = match kind {
        Ground::Grass => Mat::Grass,
        Ground::Water => Mat::Water,
        Ground::Soil => Mat::Soil,
        Ground::Field => Mat::Field,
        Ground::Road => Mat::Road,
    };
    // The seed also says where in the world the tile lies.
    let mut d = Dice::new(seed, 1);
    let at = (d.below(4096), d.below(4096));
    patch(&Around::all(mat), seed, at, size, 1)
}

/// The picture of the tile at `(tx, ty)` of a world of `seed`, `size` pixels square, in `season`
/// (0 spring, 1 summer, 2 autumn, 3 winter).
pub fn patch(around: &Around, seed: u64, (tx, ty): (i32, i32), size: i32, season: u8) -> Cell {
    let s = size.max(1);
    let scene = Scene::new(around, seed, (tx, ty), season);
    let mut p = Paint { cell: Cell::new(s, s), size: s, tier: tier(s) };
    let tones = Tones::new(&scene);
    for y in 0..s {
        for x in 0..s {
            let (lx, ly) = (x * 64 / s, y * 64 / s);
            let c = match scene.surface(lx, ly) {
                Surf::Water => water::colour(&scene, &tones, lx, ly),
                Surf::Bridge => water::bridge(&scene, lx, ly),
                Surf::Road(depth) => earth::road(&scene, &tones, lx, ly, depth),
                Surf::Soil => earth::soil(&scene, lx, ly),
                Surf::Field => earth::field(&scene, lx, ly),
                Surf::Bare => earth::bare(&scene, lx, ly),
                Surf::Grass => water::lip(&scene, lx, ly).unwrap_or_else(|| grass::colour(&scene, &tones, lx, ly)),
            };
            p.cell.set(x, y, c);
        }
    }
    earth::details(&scene, &mut p);
    water::details(&scene, &mut p);
    grass::details(&scene, &mut p);
    p.cell
}

/// The broad tones of a tile: grass, road and water.
pub(crate) struct Tones {
    pub grass: Soft,
    pub snow: Soft,
    pub road: Soft,
    pub water: Soft,
}

impl Tones {
    fn new(sc: &Scene) -> Tones {
        let blank = || Soft([0; 17 * 17]);
        Tones {
            grass: Soft::new(|x, y| grass::patch_light(sc, x, y)),
            snow: if sc.season == 3 { Soft::new(|x, y| sc.noise(x, y, 34, 13)) } else { blank() },
            road: if sc.road { Soft::new(|x, y| (sc.noise(x, y, 56, 30) * 2 + sc.noise(x, y, 17, 31)) / 3) } else { blank() },
            water: if sc.water { Soft::new(|x, y| (sc.noise(x, y, 80, 72) * 2 + sc.noise(x, y, 24, 73)) / 3) } else { blank() },
        }
    }
}

/// What the ground is at one point of a tile.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Surf {
    Grass,
    Water,
    Bridge,
    /// The road, with how far inside its edge the point lies, in units.
    Road(i32),
    Soil,
    Field,
    /// Grass walked to bare earth.
    Bare,
}

/// A tile of ground being worked out: the neighbourhood, the world seed and the tile's place.
pub(crate) struct Scene {
    pub around: Around,
    pub seed: u64,
    pub tx: i32,
    pub ty: i32,
    pub season: u8,
    water: bool,
    road: bool,
    field: bool,
    soil: bool,
    worn: bool,
}

impl Scene {
    fn new(around: &Around, seed: u64, (tx, ty): (i32, i32), season: u8) -> Scene {
        let has = |m: &[Mat]| around.mat.iter().any(|k| m.contains(k));
        Scene {
            around: *around,
            seed,
            tx,
            ty,
            season,
            water: has(&[Mat::Water, Mat::Bridge]),
            road: has(&[Mat::Road, Mat::Bridge, Mat::Door]),
            field: has(&[Mat::Field]),
            soil: has(&[Mat::Soil]),
            worn: around.wear.iter().any(|&w| w >= 24),
        }
    }

    /// The world position of a point of the tile, in units.
    pub fn world(&self, lx: i32, ly: i32) -> (i32, i32) {
        (self.tx.wrapping_mul(64).wrapping_add(lx), self.ty.wrapping_mul(64).wrapping_add(ly))
    }

    /// Smooth noise at a point of the tile, 0 to 255, with a lattice of `cell` units.
    pub fn noise(&self, lx: i32, ly: i32, cell: i32, salt: u64) -> i32 {
        let (x, y) = self.world(lx, ly);
        noise::value(self.seed, salt, x, y, cell)
    }

    /// A number for the pixel-sized grain at a point, 0 to 255.
    pub fn grain(&self, lx: i32, ly: i32, salt: u64) -> i32 {
        let (x, y) = self.world(lx, ly);
        (noise::hash(self.seed, salt, x, y) & 255) as i32
    }

    /// How much of the point is taken by ground that `is` accepts, 0 to 256, blended between the
    /// centres of the tiles around it, so that corners come out round.
    pub fn blend(&self, lx: i32, ly: i32, is: impl Fn(usize) -> i32) -> i32 {
        let (x, y) = ((lx + 32).clamp(0, 127), (ly + 32).clamp(0, 127));
        let (cx, fx, cy, fy) = (x / 64, x % 64, y / 64, y % 64);
        let at = |i: i32, j: i32| is((j * 3 + i) as usize);
        let top = at(cx, cy) * (64 - fx) + at(cx + 1, cy) * fx;
        let low = at(cx, cy + 1) * (64 - fx) + at(cx + 1, cy + 1) * fx;
        (top * (64 - fy) + low * fy) / 4096
    }

    fn share(&self, lx: i32, ly: i32, mats: &[Mat]) -> i32 {
        self.blend(lx, ly, |i| if mats.contains(&self.around.mat[i]) { 256 } else { 0 })
    }

    /// How deep in the water a point lies: over 128 is water.
    pub fn wet(&self, lx: i32, ly: i32) -> i32 {
        if !self.water {
            return 0;
        }
        let v = self.share(lx, ly, &[Mat::Water, Mat::Bridge]);
        if v == 0 || v >= 256 {
            return v;
        }
        v + (self.noise(lx, ly, 14, 2) - 128) / 4 + (self.noise(lx, ly, 6, 3) - 128) / 10
    }

    pub fn is_water(&self, lx: i32, ly: i32) -> bool {
        self.wet(lx, ly) >= 128
    }

    /// What lies at a point of the tile (a little outside it too).
    pub fn surface(&self, lx: i32, ly: i32) -> Surf {
        let inside = (0..64).contains(&lx) && (0..64).contains(&ly);
        if inside && self.around.mat[4] == Mat::Bridge && earth::deck(self, lx, ly) {
            return Surf::Bridge;
        }
        if self.is_water(lx, ly) {
            return Surf::Water;
        }
        if self.road {
            let d = earth::road_distance(self, lx, ly);
            if d < 14 {
                let d = d + (self.noise(lx, ly, 9, 4) - 128) / 18 + (self.noise(lx, ly, 26, 5) - 128) / 28;
                if d < 0 {
                    return Surf::Road(-d);
                }
            }
        }
        if self.field && self.share(lx, ly, &[Mat::Field]) + (self.noise(lx, ly, 8, 6) - 128) / 8 >= 128 {
            return Surf::Field;
        }
        if self.soil && self.share(lx, ly, &[Mat::Soil]) + (self.noise(lx, ly, 14, 7) - 128) / 3 >= 128 {
            return Surf::Soil;
        }
        if self.worn {
            let w = self.blend(lx, ly, |i| self.around.wear[i] as i32);
            let cover = (w - 20) * 256 / 108;
            if cover > 0 && self.noise(lx, ly, 11, 8) * 3 / 4 + self.grain(lx, ly, 9) / 4 < cover {
                return Surf::Bare;
            }
        }
        Surf::Grass
    }
}

/// The cell being painted, drawn on in units.
pub(crate) struct Paint {
    pub cell: Cell,
    pub size: i32,
    pub tier: u8,
}

impl Paint {
    /// Sets the pixel that holds the unit point.
    pub fn dot(&mut self, lx: i32, ly: i32, c: u8) {
        let (x, y) = ((lx * self.size).div_euclid(64), (ly * self.size).div_euclid(64));
        self.cell.set(x, y, c);
    }

    /// Sets every pixel of the rectangle of units, at least one.
    pub fn block(&mut self, lx: i32, ly: i32, w: i32, h: i32, c: u8) {
        let at = |u: i32| (u * self.size).div_euclid(64);
        let (x, y) = (at(lx), at(ly));
        self.cell.rect(x, y, (at(lx + w) - x).max(1), (at(ly + h) - y).max(1), c);
    }
}

/// A slowly changing value of a tile, worked out every four units and blended between: the broad
/// patches cost a few hundred looks, not one a pixel.
pub(crate) struct Soft([i32; 17 * 17]);

impl Soft {
    pub fn new(f: impl Fn(i32, i32) -> i32) -> Soft {
        let mut v = [0; 17 * 17];
        for (i, slot) in v.iter_mut().enumerate() {
            *slot = f(i as i32 % 17 * 4, i as i32 / 17 * 4);
        }
        Soft(v)
    }

    /// The value at a point of the tile; a point outside takes the nearest edge.
    pub fn at(&self, lx: i32, ly: i32) -> i32 {
        let (x, y) = (lx.clamp(0, 63), ly.clamp(0, 63));
        let at = |i: i32, j: i32| self.0[(j * 17 + i) as usize];
        let (gx, gy, fx, fy) = (x / 4, y / 4, x % 4, y % 4);
        let top = at(gx, gy) * (4 - fx) + at(gx + 1, gy) * fx;
        let low = at(gx, gy + 1) * (4 - fx) + at(gx + 1, gy + 1) * fx;
        (top * (4 - fy) + low * fy) / 16
    }
}

/// Calls `f` with the anchor (in units of the tile) and a random number for every point of a
/// jittered lattice of `cell` world units that lies within `margin` units of the tile.
pub(crate) fn scatter(sc: &Scene, cell: i32, margin: i32, salt: u64, mut f: impl FnMut(i32, i32, u64)) {
    let (x0, y0) = sc.world(0, 0);
    for gy in (y0 - margin).div_euclid(cell)..=(y0 + 63 + margin).div_euclid(cell) {
        for gx in (x0 - margin).div_euclid(cell)..=(x0 + 63 + margin).div_euclid(cell) {
            let h = noise::hash(sc.seed, salt, gx, gy);
            let jx = ((h & 0xFF) as i32 * cell) >> 8;
            let jy = (((h >> 8) & 0xFF) as i32 * cell) >> 8;
            f(gx * cell + jx - x0, gy * cell + jy - y0, h >> 16);
        }
    }
}

#[cfg(test)]
mod tests;
