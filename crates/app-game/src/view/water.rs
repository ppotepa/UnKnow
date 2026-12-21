//! Water over the ground: foam on the water's edge where it meets land, and glints in the water below the
//! lamps and the lit windows. Both are drawn after the tiles, one pixel at a time, from integers only; the
//! rules are pure functions of the tiles, the seed and the animation counter.

use super::trees::mix;
use crate::game::Game;
use present::canvas::Canvas;
use present::palette as p;
use world::{Pos, Tile};

/// One pixel of water-over: the tile x and y, and the pixel inside the tile.
pub(crate) type Px = (i32, i32, i32, i32);

/// The four neighbours and the edge each one is across: west, east, north, south.
const SIDES: [((i32, i32), u8); 4] = [((-1, 0), 0), ((1, 0), 1), ((0, -1), 2), ((0, 1), 3)];

/// Foam: on the edge pixels of each water tile in `first..first+n` that has land beside it, two of every
/// three pixels. The gaps move with `phase`, so the line breaks differently in each of the four frames.
pub(crate) fn foam(first: (i32, i32), n: (i32, i32), t: i32, seed: u64, phase: u64, is_water: impl Fn(i32, i32) -> bool) -> Vec<Px> {
    let mut out = Vec::new();
    let salt = seed ^ phase.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for ty in first.1..first.1 + n.1 {
        for tx in first.0..first.0 + n.0 {
            if !is_water(tx, ty) {
                continue;
            }
            for ((dx, dy), side) in SIDES {
                if is_water(tx + dx, ty + dy) {
                    continue;
                }
                for k in 0..t {
                    let (lx, ly) = match side {
                        0 => (0, k),
                        1 => (t - 1, k),
                        2 => (k, 0),
                        _ => (k, t - 1),
                    };
                    if mix(salt, tx * 4 + side as i32, ty * t + k) % 3 != 0 {
                        out.push((tx, ty, lx, ly));
                    }
                }
            }
        }
    }
    out
}

/// Glints: for each lit tile, a short vertical column of two pixels on the water one to three tiles south
/// of it. The column wobbles one pixel sideways as the animation counter moves.
pub(crate) fn glints(lights: &[(i32, i32)], t: i32, anim: u64, is_water: impl Fn(i32, i32) -> bool) -> Vec<Px> {
    let mut out = Vec::new();
    let wob = ((anim / 8) % 2) as i32;
    let x = (t / 2 + wob).min(t - 1);
    for &(lx, ly) in lights {
        for d in 1..=3 {
            let (tx, ty) = (lx, ly + d);
            if !is_water(tx, ty) {
                continue;
            }
            let y = t / 4;
            out.push((tx, ty, x, y));
            out.push((tx, ty, x, (y + 1).min(t - 1)));
        }
    }
    out
}

/// Draws the foam and the glints of the tiles in view, after the tiles. `cam` is the camera's pixel
/// offset, `first` the first tile in view and `n` the tiles across and down, `lights` the lit tiles, and
/// `v` the world rectangle in canvas pixels.
pub(super) fn water_over(c: &mut Canvas, g: &Game, v: pane::Rect, cam: (i32, i32), first: (i32, i32), n: (i32, i32), lights: &[(i32, i32)]) {
    let t = g.tile;
    let world = g.sim.world();
    let is_water = |x: i32, y: i32| {
        let q = Pos::new(x, y);
        world.map.contains(q) && world.map.get(q) == Tile::Water
    };
    let seed = world.params.seed;
    let phase = (g.anim / 16) % 4;
    let mut put = |tx: i32, ty: i32, lx: i32, ly: i32, colour: u8| {
        let (x, y) = (tx * t - cam.0 + lx, ty * t - cam.1 + ly);
        if v.contains(x, y) {
            c.pixel(x, y, colour);
        }
    };
    for (tx, ty, lx, ly) in foam(first, n, t, seed, phase, &is_water) {
        put(tx, ty, lx, ly, p::FOAM);
    }
    for (tx, ty, lx, ly) in glints(lights, t, g.anim, &is_water) {
        put(tx, ty, lx, ly, p::GLINT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lake: water from column 4 on, in rows 1 to 5.
    fn lake(tx: i32, ty: i32) -> bool {
        tx >= 4 && (1..6).contains(&ty)
    }

    #[test]
    fn foam_lies_only_on_water_by_land() {
        let px = foam((0, 0), (12, 8), 16, 7, 1, lake);
        assert!(!px.is_empty());
        for (tx, ty, lx, ly) in px {
            assert!(lake(tx, ty), "foam on land at {tx},{ty}");
            assert!([(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| !lake(tx + dx, ty + dy)), "foam at {tx},{ty} with no land beside");
            assert!((0..16).contains(&lx) && (0..16).contains(&ly));
            assert!(lx == 0 || lx == 15 || ly == 0 || ly == 15, "foam inside the tile at {lx},{ly}");
        }
    }

    #[test]
    fn no_glint_without_a_light() {
        assert!(glints(&[], 16, 0, |_, _| true).is_empty());
        let found = glints(&[(5, 2)], 16, 0, lake);
        assert!(!found.is_empty());
        for (tx, ty, _, _) in found {
            assert!(lake(tx, ty));
            assert!(tx == 5 && (3..=5).contains(&ty), "glint at {tx},{ty} is not under the light");
        }
    }
}
