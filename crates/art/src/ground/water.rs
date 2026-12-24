//! Water: deep in the middle, a bank of earth on its far side, a wet lip on the near one, calm
//! ripples; and the planks of a bridge over it.

use super::{earth, noise, scatter, Around, Mat, Paint, Scene, Tones};
use present::palette as p;

/// How far the far bank shows its face, in units.
const FACE: i32 = 10;

/// How many units above the point the land begins, up to `FACE` and a little more; `None` when the
/// water goes on.
fn land_above(sc: &Scene, lx: i32, ly: i32) -> Option<i32> {
    if !sc.is_water(lx, ly - (FACE + 5)) || !sc.is_water(lx, ly - 7) || !sc.is_water(lx, ly - 2) {
        return (1..=FACE + 5).find(|&k| !sc.is_water(lx, ly - k));
    }
    None
}

/// A point of open water: the far bank's earth face with its shadow, or the water itself.
pub(super) fn colour(sc: &Scene, tones: &Tones, lx: i32, ly: i32) -> u8 {
    let odd = (lx + ly) & 1 == 0;
    let g = sc.grain(lx, ly, 70);
    let near = sc.wet(lx, ly) < 236;
    if near {
        if let Some(k) = land_above(sc, lx, ly) {
            let (x, _) = sc.world(lx, ly);
            let deep = FACE + (sc.noise(lx - x.rem_euclid(5), 0, 5, 71) - 128) / 64;
            if k <= 2 {
                return if g < 90 { p::DIRT } else { p::LEAF_ALT };
            }
            if k <= deep - 4 {
                return if g < 60 { p::FENCE } else if g > 225 { p::TRUNK } else { p::DIRT };
            }
            if k <= deep {
                return if g < 70 { p::DIRT } else { p::TRUNK };
            }
            if k == deep + 1 && g > 90 {
                return p::WATER_ALT;
            }
            if k <= deep + 4 {
                return p::WATER_DEEP;
            }
        }
        // A narrow dark edge along the other banks.
        if !sc.is_water(lx - 3, ly) || !sc.is_water(lx + 3, ly) || !sc.is_water(lx, ly + 3) {
            return if odd { p::WATER_DEEP } else { p::WATER };
        }
    }
    let v = tones.water.at(lx, ly) + g / 24 - 5;
    if v < 92 || (v < 108 && odd) {
        p::WATER_DEEP
    } else {
        p::WATER
    }
}

/// The land just beside water: the wet earth and stones of the bank; `None` farther off.
pub(super) fn lip(sc: &Scene, lx: i32, ly: i32) -> Option<u8> {
    if !sc.water || sc.wet(lx, ly) < 24 {
        return None;
    }
    let reach = 3 + sc.noise(lx, ly, 8, 74) / 64;
    let below = sc.is_water(lx, ly + reach);
    let side = sc.is_water(lx - reach, ly) || sc.is_water(lx + reach, ly);
    let above = sc.is_water(lx, ly - 3);
    if !(below || side || above) {
        return None;
    }
    let g = sc.grain(lx, ly, 75);
    if sc.is_water(lx, ly + 1) || sc.is_water(lx - 1, ly) || sc.is_water(lx + 1, ly) || sc.is_water(lx, ly - 1) {
        return Some(if g < 80 { p::DIRT } else { p::TRUNK });
    }
    Some(if g < 40 { p::FENCE } else if g > 220 { p::LEAF_ALT } else { p::DIRT })
}

/// A point of a bridge's deck: planks across the way, with grain, nails and a rail at each side.
pub(super) fn bridge(sc: &Scene, lx: i32, ly: i32) -> u8 {
    // `u` goes across the deck, `v` along the way over it.
    let (u, v, width) = if earth::runs_north(sc) { (lx - 8, ly, 48) } else { (ly - 8, lx, 50) };
    let (wx, wy) = sc.world(lx, ly);
    let along = if earth::runs_north(sc) { wy } else { wx };
    let (plank, at) = (along.div_euclid(8), along.rem_euclid(8));
    let g = sc.grain(lx, ly, 76);
    let _ = v;
    if u < 5 || u >= width - 5 {
        // The rail: a beam, lit on the upper left, with a post every half tile.
        let inner = if u < 5 { u } else { u - (width - 5) };
        let post = along.rem_euclid(32) < 6;
        return match inner {
            0 => p::TRUNK,
            1 => p::WOOD + 2,
            4 => p::WOOD,
            _ if post => p::WOOD + 2,
            _ => p::WOOD + 1,
        };
    }
    if u < 8 {
        return p::WOOD;
    }
    if at == 0 {
        return p::WOOD;
    }
    if at == 1 {
        return if g < 190 { p::WOOD + 2 } else { p::WOOD + 1 };
    }
    if (u == 9 || u == width - 8) && at == 4 {
        return p::INK;
    }
    let h = noise::hash(sc.seed, 77, plank, 0);
    let grain = noise::value(sc.seed, 78 + (h % 7), u, at * 9, 9);
    if grain > 170 {
        p::WOOD
    } else if grain < 70 || (h % 3 == 0 && (lx + ly) & 1 == 0) {
        p::WOOD + 2
    } else {
        p::WOOD + 1
    }
}

/// Where a ripple of light lies on water, in units from the tile's corner.
pub struct Ripple {
    pub x: i32,
    pub y: i32,
    pub len: i32,
}

/// The ripples of one tile of water at animation step `step` (they drift and change): only where
/// open water lies, well away from the banks.
pub fn ripples(around: &Around, seed: u64, (tx, ty): (i32, i32), step: u64) -> Vec<Ripple> {
    let sc = Scene::new(around, seed, (tx, ty), 1);
    let mut out = Vec::new();
    scatter(&sc, 23, 0, 80, |x, y, h| {
        // Each ripple lives a while and drifts, out of step with its neighbours.
        let age = (step + h % 8) % 8;
        if age > 4 {
            return;
        }
        let len = [3, 6, 9, 6, 3][age as usize];
        let x = x + age as i32 * 2 - len / 2;
        let open = |dx: i32| sc.is_water(x + dx, y - 14) && sc.is_water(x + dx, y + 5);
        if (0..64 - len).contains(&x) && (0..62).contains(&y) && open(-3) && open(len + 3) {
            out.push(Ripple { x, y, len });
        }
    });
    out
}

/// Stones at the water's edge, reeds, and flecks of light.
pub(super) fn details(sc: &Scene, pt: &mut Paint) {
    if !sc.water || pt.tier == 0 {
        return;
    }
    scatter(sc, 13, 6, 81, |x, y, h| {
        let v = sc.wet(x, y);
        if (104..150).contains(&v) && h % 5 == 0 {
            // A stone half in the water.
            let w = 3 + (h >> 5) as i32 % 4;
            pt.block(x, y, w, 3, p::ROCK);
            pt.block(x + 1, y - 1, w - 2, 1, p::ROCK_LIGHT);
            pt.block(x, y, w - 2, 1, p::ROCK_LIGHT);
            pt.block(x + 1, y + 2, w - 1, 1, p::ROCK_DARK);
            pt.block(x, y + 3, w + 1, 1, p::WATER_DEEP);
        } else if (116..132).contains(&v) && h % 5 == 1 && sc.season != 3 {
            // Reeds.
            for (dx, len) in [(0, 11), (2, 15), (4, 9), (-2, 8)] {
                for i in 0..len {
                    pt.dot(x + dx + if i > len * 2 / 3 { dx.signum() } else { 0 }, y - i, if i < 3 { p::LEAF } else { p::LEAF_ALT });
                }
                pt.dot(x + dx + dx.signum(), y - len, p::GRASS);
            }
            pt.block(x + 2, y - 17, 2, 4, p::TRUNK);
        }
    });
    if sc.around.mat[4] != Mat::Bridge {
        for r in ripples(&sc.around, sc.seed, (sc.tx, sc.ty), 2) {
            pt.block(r.x, r.y, r.len, 1, p::WATER);
            pt.block(r.x + 2, r.y + 1, r.len - 2, 1, p::WATER_DEEP);
        }
    }
}
