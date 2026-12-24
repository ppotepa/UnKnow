//! Water over the ground: ripples of light that drift on the open water, and glints below the lamps and the
//! lit windows. The banks and the deep and shallow water are part of the ground chunks (`art::ground`);
//! only what moves is drawn here, from integers, as pure functions of the tiles, the seed and the counter.

use super::ground_cache::mat_of;
use crate::game::Game;
use art::ground::{self, Around};
use present::canvas::Canvas;
use present::palette as p;
use world::{Map, Pos, Tile};

/// One pixel of water-over: the tile x and y, and the pixel inside the tile.
pub(crate) type Px = (i32, i32, i32, i32);

/// The side of a dot of glint, in world pixels: two at a tile of 64, following the tile.
fn dot(t: i32) -> i32 {
    (t / 32).max(1)
}

/// The ground round the tile (tx, ty).
fn around(map: &Map, tx: i32, ty: i32) -> Around {
    let mut a = Around::default();
    for j in 0..3 {
        for i in 0..3 {
            a.mat[(j * 3 + i) as usize] = mat_of(map, Pos::new(tx + i - 1, ty + j - 1));
        }
    }
    a
}

/// Glints: for each lit tile, a short vertical column of two dots on the water one to three tiles south
/// of it. The column wobbles one dot sideways as the animation counter moves.
pub(crate) fn glints(lights: &[(i32, i32)], t: i32, anim: u64, is_water: impl Fn(i32, i32) -> bool) -> Vec<Px> {
    let mut out = Vec::new();
    let wob = ((anim / 8) % 2) as i32;
    let s = dot(t);
    let x = (t / 2 + wob * s).min(t - s);
    for &(lx, ly) in lights {
        for d in 1..=3 {
            let (tx, ty) = (lx, ly + d);
            if !is_water(tx, ty) {
                continue;
            }
            let y = t / 4;
            out.push((tx, ty, x, y));
            out.push((tx, ty, x, (y + s).min(t - s)));
        }
    }
    out
}

/// Draws the ripples and the glints of the tiles in view, after the tiles. `cam` is the camera's pixel
/// offset, `first` the first tile in view and `n` the tiles across and down, `lights` the lit tiles, and
/// `v` the world rectangle in canvas pixels.
pub(super) fn water_over(c: &mut Canvas, g: &Game, v: pane::Rect, cam: (i32, i32), first: (i32, i32), n: (i32, i32), lights: &[(i32, i32)]) {
    let t = g.tile;
    let world = g.sim.world();
    let is_water = |x: i32, y: i32| {
        let q = Pos::new(x, y);
        world.map.contains(q) && world.map.get(q) == Tile::Water
    };
    let mut put = |tx: i32, ty: i32, lx: i32, ly: i32, w: i32, h: i32, colour: u8| {
        let (x, y) = (tx * t - cam.0 + lx, ty * t - cam.1 + ly);
        let (x0, y0, x1, y1) = (x.max(v.x), y.max(v.y), (x + w).min(v.x + v.w), (y + h).min(v.y + v.h));
        if x0 < x1 && y0 < y1 {
            c.fill(x0, y0, x1 - x0, y1 - y0, colour);
        }
    };
    let seed = world.params.seed;
    let step = g.anim / 14;
    for ty in first.1..first.1 + n.1 {
        for tx in first.0..first.0 + n.0 {
            if !is_water(tx, ty) {
                continue;
            }
            for r in ground::ripples(&around(&world.map, tx, ty), seed, (tx, ty), step) {
                let (x, y, len) = (r.x * t / 64, r.y * t / 64, (r.len * t / 64).max(1));
                let h = (t / 64).max(1);
                put(tx, ty, x, y, len, h, p::WATER_ALT);
                put(tx, ty, x + len / 3, y + 2 * h, len * 2 / 3, h, p::WATER_DEEP);
            }
        }
    }
    let s = dot(t);
    for (tx, ty, lx, ly) in glints(lights, t, g.anim, &is_water) {
        put(tx, ty, lx, ly, s, s, p::GLINT);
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
