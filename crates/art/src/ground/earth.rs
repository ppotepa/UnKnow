//! Trodden and turned earth: the road with its ruts and pebbles, bare soil, the ploughed field.

use super::{scatter, Mat, Paint, Scene, Surf, Tones};
use present::palette as p;

/// Half the width of a road, in units.
const HALF: i32 = 20;

/// Whether the road joins the neighbour `i`.
fn joins(sc: &Scene, i: usize) -> bool {
    matches!(sc.around.mat[i], Mat::Road | Mat::Bridge | Mat::Door)
}

/// The distance of a point from a box, negative inside it; outer corners are cut.
fn box_distance(x: i32, y: i32, (x0, y0, x1, y1): (i32, i32, i32, i32)) -> i32 {
    let (dx, dy) = ((x0 - x).max(x - x1), (y0 - y).max(y - y1));
    if dx > 0 && dy > 0 {
        dx.max(dy) + dx.min(dy) / 2
    } else {
        dx.max(dy)
    }
}

/// How far a point lies from the roads of the tile and its neighbours: negative on the road.
pub(super) fn road_distance(sc: &Scene, lx: i32, ly: i32) -> i32 {
    let mut best = 99;
    for j in 0..3 {
        for i in 0..3 {
            let k = (j * 3 + i) as usize;
            if !joins(sc, k) {
                continue;
            }
            let (cx, cy) = ((i - 1) * 64 + 32, (j - 1) * 64 + 32);
            best = best.min(box_distance(lx, ly, (cx - HALF, cy - HALF, cx + HALF, cy + HALF)));
            // An arm to the tile to the east and to the south, when it is a road too.
            if i < 2 && joins(sc, k + 1) {
                best = best.min(box_distance(lx, ly, (cx, cy - HALF, cx + 64, cy + HALF)));
            }
            if j < 2 && joins(sc, k + 3) {
                best = best.min(box_distance(lx, ly, (cx - HALF, cy, cx + HALF, cy + 64)));
            }
            // A square of four road tiles is paved through: a yard, not a lattice.
            if i < 2 && j < 2 && joins(sc, k + 1) && joins(sc, k + 3) && joins(sc, k + 4) {
                best = best.min(box_distance(lx, ly, (cx, cy, cx + 64, cy + 64)));
            }
        }
    }
    best
}

/// The trodden earth of a road; `depth` is how far inside the edge the point lies.
pub(super) fn road(sc: &Scene, tones: &Tones, lx: i32, ly: i32, depth: i32) -> u8 {
    let odd = (lx + ly) & 1 == 0;
    let v = tones.road.at(lx, ly) + sc.grain(lx, ly, 35) / 16 - 8;
    let g = sc.grain(lx, ly, 32);
    // The shadow of the grass that stands higher than the road, along its upper and left side.
    if depth <= 3 && (sc.surface(lx, ly - 2) == Surf::Grass || sc.surface(lx - 2, ly) == Surf::Grass) {
        return p::DIRT;
    }
    if depth <= 2 || (depth <= 5 && odd) {
        return if g < 40 { p::DIRT } else { p::FENCE };
    }
    if g < 7 {
        return p::DIRT;
    }
    if g > 249 {
        return p::WALL_ALT;
    }
    // Two wheel ruts along a straight stretch.
    let ns = joins(sc, 1) && joins(sc, 7) && !joins(sc, 3) && !joins(sc, 5);
    let ew = joins(sc, 3) && joins(sc, 5) && !joins(sc, 1) && !joins(sc, 7);
    if ns || ew {
        let across = if ns { lx } else { ly };
        let along = if ns { ly } else { lx };
        let wob = (sc.noise(lx, ly, 34, 33) - 128) / 40;
        for rut in [22, 42] {
            let off = across - rut - wob;
            if (-2..=1).contains(&off) && sc.noise(if ns { 0 } else { along }, if ns { along } else { 0 }, 21, 34 + rut as u64) > 70 {
                return if off == -2 || (off == 1 && odd) { p::FENCE } else if odd { p::DIRT } else { p::FENCE };
            }
            if off == 2 && odd {
                return p::WALL_ALT;
            }
        }
    }
    if v > 178 || (v > 160 && odd) {
        p::WALL_ALT
    } else if v < 82 && odd {
        p::FENCE
    } else {
        p::PLASTER
    }
}

/// Bare soil: dark crumbs and clods.
pub(super) fn soil(sc: &Scene, lx: i32, ly: i32) -> u8 {
    let odd = (lx + ly) & 1 == 0;
    let v = (sc.noise(lx, ly, 30, 40) + sc.noise(lx, ly, 8, 41)) / 2;
    let g = sc.grain(lx, ly, 42);
    if g < 14 {
        p::TRUNK
    } else if g > 244 {
        p::FENCE
    } else if v > 150 || (v > 134 && odd) {
        p::FENCE
    } else {
        p::DIRT
    }
}

/// Grass walked away: earth, with blades left here and there.
pub(super) fn bare(sc: &Scene, lx: i32, ly: i32) -> u8 {
    let c = soil(sc, lx, ly);
    let g = sc.grain(lx, ly, 43);
    if g < 10 {
        p::GRASS_ALT
    } else if c == p::TRUNK && g > 128 {
        p::DIRT
    } else {
        c
    }
}

/// The distance between furrows, in units.
const ROW: i32 = 16;

/// A ploughed field: ridges from west to east, lit on top, a dark furrow below each.
pub(super) fn field(sc: &Scene, lx: i32, ly: i32) -> u8 {
    let (x, y) = sc.world(lx, ly);
    let wob = (sc.noise(lx, ly, 26, 50) - 128) / 56;
    let at = (y + wob).rem_euclid(ROW);
    let odd = (x + y) & 1 == 0;
    let g = sc.grain(lx, ly, 51);
    let c = match at {
        0..=2 => {
            if g < 120 || odd {
                p::FIELD
            } else {
                p::FENCE
            }
        }
        3..=6 => p::FENCE,
        7..=8 => {
            if odd {
                p::FENCE
            } else {
                p::DIRT
            }
        }
        9..=13 => p::DIRT,
        _ => {
            if odd {
                p::TRUNK
            } else {
                p::DIRT
            }
        }
    };
    if sc.season == 3 && at >= 9 && sc.noise(lx, ly, 13, 52) > 120 {
        return if at == 9 || at >= 14 { p::SNOW } else { p::SNOW + 1 };
    }
    if g < 8 {
        p::TRUNK
    } else {
        c
    }
}

/// Whether the deck of a bridge lies at a point of its tile.
pub(super) fn deck(sc: &Scene, lx: i32, ly: i32) -> bool {
    // It runs across the water: north to south where road or bridge lies there, else east to west.
    if runs_north(sc) {
        (8..56).contains(&lx)
    } else {
        (8..58).contains(&ly)
    }
}

/// Whether a bridge tile carries its way from north to south.
pub(super) fn runs_north(sc: &Scene) -> bool {
    let water = |i: usize| sc.around.mat[i] == Mat::Water;
    water(3) || water(5) || (!water(1) && !water(7) && (joins(sc, 1) || joins(sc, 7)) && !joins(sc, 3) && !joins(sc, 5))
}

/// Pebbles on the road, stones in the soil, the crops of the field.
pub(super) fn details(sc: &Scene, pt: &mut Paint) {
    if pt.tier == 0 {
        return;
    }
    let has = |m: &[Mat]| sc.around.mat.iter().any(|k| m.contains(k));
    if has(&[Mat::Road, Mat::Soil]) || sc.around.wear.iter().any(|&w| w >= 64) {
        scatter(sc, 19, 6, 60, |x, y, h| {
            let on = match sc.surface(x, y) {
                Surf::Road(depth) => depth > 5 && h % 3 == 0,
                Surf::Soil | Surf::Bare => h % 3 == 0,
                _ => false,
            };
            if on {
                pebble(pt, x, y, h >> 4);
            }
        });
    }
    if has(&[Mat::Field]) && sc.season != 3 {
        // Plants stand on the crest of each ridge; the row is fixed, the place along it is not.
        let (wx, wy) = sc.world(0, 0);
        for row in (wy - 16).div_euclid(ROW)..=(wy + 80).div_euclid(ROW) {
            for col in (wx - 8).div_euclid(9)..=(wx + 72).div_euclid(9) {
                let h = super::noise::hash(sc.seed, 61, col, row);
                let x = col * 9 + (h % 5) as i32 - wx;
                let y = row * ROW + 3 - wy;
                if sc.surface(x, y) == Surf::Field {
                    crop(pt, x, y, h >> 8, sc.season);
                }
            }
        }
    }
}

/// A pebble lit from the upper left, with its shadow.
fn pebble(pt: &mut Paint, x: i32, y: i32, h: u64) {
    let w = 2 + (h % 3) as i32;
    pt.block(x, y, w, 2, p::SHADE);
    pt.block(x, y - 1, w - 1, 1, p::WALL_ALT);
    pt.dot(x, y, p::WALL_ALT);
    pt.block(x + 1, y + 2, w, 1, p::DIRT);
}

/// One plant of the field: a sprout in spring, a leafy plant in summer, ripe grain in autumn.
fn crop(pt: &mut Paint, x: i32, y: i32, h: u64, season: u8) {
    let tall = (h % 3) as i32;
    match season {
        0 => {
            if h % 7 != 0 {
                pt.block(x, y - 2, 1, 3, p::LEAF_ALT);
                pt.dot(x - 1, y - 3, p::GRASS);
                pt.dot(x + 1, y - 3, p::GRASS);
            }
        }
        2 => {
            pt.dot(x + 1, y + 1, p::TRUNK);
            for (dx, up) in [(-2, 7), (0, 10), (2, 8)] {
                let up = up + tall;
                pt.block(x + dx, y - up + 3, 1, up - 2, p::FENCE);
                pt.block(x + dx, y - up, 2, 3, p::CROP);
                pt.dot(x + dx, y - up, p::FIELD);
                pt.dot(x + dx + 1, y - up + 3, p::FENCE);
            }
        }
        _ => {
            pt.block(x - 2, y + 1, 6, 1, p::TRUNK);
            pt.block(x, y - 6 - tall, 1, 7 + tall, p::LEAF_ALT);
            for (dx, dy) in [(-1, -2), (-2, -3), (-3, -4), (1, -3), (2, -4), (3, -4), (-1, -5), (-2, -6), (1, -6 - tall)] {
                pt.dot(x + dx, y + dy, if dx < 0 { p::GRASS } else { p::GRASS_ALT });
                pt.dot(x + dx, y + dy + 1, p::LEAF_ALT);
            }
            pt.dot(x, y - 7 - tall, p::GRASS);
        }
    }
}
