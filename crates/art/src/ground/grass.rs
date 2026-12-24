//! Grass: two soft tones in patches wider than a tile, short blades, a few clumps and flowers.

use super::{scatter, Mat, Paint, Scene, Surf, Tones};
use present::palette as p;

/// How bright the patch at a point is, 0 to 255: the broad patches with a little mottle over them.
pub(super) fn patch_light(sc: &Scene, lx: i32, ly: i32) -> i32 {
    (sc.noise(lx, ly, 150, 10) * 5 + sc.noise(lx, ly, 46, 11) * 2 + sc.noise(lx, ly, 17, 12)) / 8
}

/// The ground between the blades: the darker tone, the lighter in broad patches, a checker between.
pub(super) fn colour(sc: &Scene, tones: &Tones, lx: i32, ly: i32) -> u8 {
    let v = tones.grass.at(lx, ly) + sc.grain(lx, ly, 15) / 24;
    let odd = (lx + ly) & 1 == 0;
    let c = if v > 172 || (v > 154 && odd) { p::GRASS } else { p::GRASS_ALT };
    if sc.season == 3 {
        let snow = tones.snow.at(lx, ly) + sc.noise(lx, ly, 9, 14) / 3;
        if snow > 186 {
            return p::SNOW + 2;
        }
        if snow > 166 && (odd || snow > 176) {
            return p::SNOW + 1;
        }
    }
    c
}

/// Whether grass (not road, water or bare earth) lies at a point.
fn grassy(sc: &Scene, lx: i32, ly: i32) -> bool {
    sc.surface(lx, ly) == Surf::Grass
}

/// A blade from its foot upwards, `len` units, leaning `lean` units at the tip.
fn blade(pt: &mut Paint, x: i32, y: i32, len: i32, lean: i32, c: u8, tip: u8) {
    for i in 0..len {
        let dx = if 2 * i >= len { lean } else { 0 };
        pt.dot(x + dx, y - i, if i == len - 1 { tip } else { c });
    }
}

/// Blades, clumps, flowers and fallen things.
pub(super) fn details(sc: &Scene, pt: &mut Paint) {
    if pt.tier == 0 {
        return;
    }
    let winter = sc.season == 3;
    scatter(sc, 8, 8, 20, |x, y, h| {
        if h % 5 > 2 || !grassy(sc, x, y) {
            return;
        }
        // A blade is of the other tone than the ground it stands on.
        let light = patch_light(sc, x, y) > 160;
        let c = if light { p::GRASS_ALT } else { p::GRASS };
        let tip = if winter { p::SNOW + 1 } else { c };
        let len = 3 + (h >> 4) as i32 % 4;
        let lean = (h >> 8) as i32 % 3 - 1;
        blade(pt, x, y, len, lean, c, tip);
        if h & 0x1000 != 0 {
            blade(pt, x + 2, y + 1, len - 1, lean.max(0), c, tip);
        }
        // The shadow at its foot, only in the dark patches.
        if !light && h & 0x6000 == 0 {
            pt.dot(x + 1, y + 1, p::LEAF_ALT);
        }
    });
    let tuft = sc.around.mat[4] == Mat::Tuft;
    scatter(sc, 41, 16, 21, |x, y, h| {
        if h % 4 != 0 || !grassy(sc, x, y) {
            return;
        }
        clump(pt, x, y, h >> 3, winter);
    });
    if tuft {
        scatter(sc, 17, 4, 22, |x, y, h| {
            if (6..58).contains(&x) && (12..60).contains(&y) && grassy(sc, x, y) {
                clump(pt, x, y, h, winter);
            }
        });
    }
    scatter(sc, 30, 8, 23, |x, y, h| {
        if !grassy(sc, x, y) {
            return;
        }
        // Flowers grow in drifts: most where a broad noise is high.
        let drift = sc.noise(x, y, 190, 24);
        let often = if sc.season == 0 { 3 } else { 8 };
        match sc.season {
            0 | 1 if pt.tier >= 2 && drift > 150 && h % often < 2 => flower(pt, x, y, h >> 6),
            2 if h % 7 == 0 => {
                let c = if h & 64 == 0 { p::LEAF_AUTUMN } else { p::LEAF_AUTUMN + 1 };
                pt.block(x, y, 3, 2, c);
                pt.dot(x + 3, y + 1, c);
                pt.dot(x + 1, y + 2, p::LEAF_ALT);
            }
            _ if h % 53 == 0 && !winter => {
                // A small stone.
                pt.block(x, y, 4, 2, p::SHADE);
                pt.block(x + 1, y - 1, 2, 1, p::PLASTER);
                pt.block(x, y + 2, 4, 1, p::LEAF_ALT);
            }
            _ => {}
        }
    });
}

/// A clump of long blades fanning out of one dark foot.
fn clump(pt: &mut Paint, x: i32, y: i32, h: u64, winter: bool) {
    let tip = if winter { p::SNOW + 1 } else { p::GRASS };
    pt.block(x - 3, y, 7, 2, p::LEAF_ALT);
    for (k, dx) in [-4, -2, 0, 2, 4].into_iter().enumerate() {
        let len = 4 + ((h >> (k * 2)) % 4) as i32 + if dx == 0 { 2 } else { 0 };
        let c = if k % 2 == 0 { p::GRASS_ALT } else { p::LEAF_ALT };
        blade(pt, x + dx * 2 / 3, y, len, dx.signum() * 2, c, if k < 3 { tip } else { p::GRASS_ALT });
    }
}

/// A flower: four petals round a heart on a short stem.
fn flower(pt: &mut Paint, x: i32, y: i32, h: u64) {
    let petal = [p::PLASTER + 3, p::PLASTER + 3, p::CROP, p::TRIM + 6, p::LEAF_AUTUMN][(h % 5) as usize];
    let heart = if petal == p::CROP { p::LEAF_AUTUMN + 1 } else { p::CROP };
    pt.dot(x, y + 1, p::LEAF_ALT);
    pt.dot(x, y + 2, p::LEAF_ALT);
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        pt.dot(x + dx, y + dy, petal);
    }
    pt.dot(x, y, heart);
    if h & 32 != 0 {
        pt.dot(x + 4, y + 3, petal);
        pt.dot(x + 4, y + 4, p::LEAF_ALT);
    }
}
