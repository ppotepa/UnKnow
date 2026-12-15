//! Ground, plants and buildings, drawn in sixteenths of the tile size.

use crate::canvas::Canvas;
use crate::palette as pal;

/// One kind of tile picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileArt {
    /// Plain grass.
    Grass,
    /// Grass with tufts.
    Tuft,
    /// Bare earth.
    Dirt,
    /// A worn path.
    Path,
    /// Water with ripples.
    Water,
    /// A tree on grass.
    Tree,
    /// A boulder on grass.
    Rock,
    /// A ploughed field with crops.
    Field,
    /// A fence on grass; it has an arm towards each neighbouring fence.
    Fence,
    /// A building wall.
    Wall,
    /// A shingled roof; joins on every side.
    Roof,
    /// A wall with a door.
    Door,
    /// A well under a little roof.
    Well,
    /// A market stall.
    Stall,
    /// A plank bridge over water, running up and down.
    Bridge,
}

/// Every tile art, in a fixed order.
pub const ALL: [TileArt; 15] = [
    TileArt::Grass,
    TileArt::Tuft,
    TileArt::Dirt,
    TileArt::Path,
    TileArt::Water,
    TileArt::Tree,
    TileArt::Rock,
    TileArt::Field,
    TileArt::Fence,
    TileArt::Wall,
    TileArt::Roof,
    TileArt::Door,
    TileArt::Well,
    TileArt::Stall,
    TileArt::Bridge,
];

struct T {
    x: i32,
    y: i32,
    s: i32,
}

impl T {
    /// Fills a rectangle given in sixteenths; neighbours share edges, so nothing leaves gaps.
    fn r(&self, c: &mut Canvas, gx: i32, gy: i32, gw: i32, gh: i32, color: u8) {
        let x0 = self.x.saturating_add(gx * self.s / 16);
        let y0 = self.y.saturating_add(gy * self.s / 16);
        let x1 = self.x.saturating_add((gx + gw) * self.s / 16);
        let y1 = self.y.saturating_add((gy + gh) * self.s / 16);
        c.fill(x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0), color);
    }
}

/// A small hash of `v` and a salt, in 0..65536.
fn mix(v: u32, k: u32) -> i32 {
    let h = (v ^ k.wrapping_mul(0x9E37_79B1)).wrapping_mul(0x85EB_CA6B);
    ((h ^ (h >> 15)).wrapping_mul(0xC2B2_AE35) >> 16) as i32
}

/// Draws one tile with its top-left corner at (x, y). `variant` differs from tile to tile
/// (the caller passes a hash of the position) and `age` counts frames, for water.
pub fn tile(c: &mut Canvas, x: i32, y: i32, size: i32, art: TileArt, variant: u32, age: u64) {
    tile_joined(c, x, y, size, art, variant, age, 0);
}

/// Neighbour bit for a fence to the north.
pub const NORTH: u8 = 1;
/// Neighbour bit for a fence to the east.
pub const EAST: u8 = 2;
/// Neighbour bit for a fence to the south.
pub const SOUTH: u8 = 4;
/// Neighbour bit for a fence to the west.
pub const WEST: u8 = 8;

/// Mask bit for a wall whose window shows a light.
pub const LIT: u8 = 16;

/// Like `tile`, with a mask of the neighbours that join this tile (`NORTH` and the others
/// or'd together). Fences grow arms towards each neighbour; a wall with `LIT` has a light in its window.
#[allow(clippy::too_many_arguments)]
pub fn tile_joined(c: &mut Canvas, x: i32, y: i32, size: i32, art: TileArt, variant: u32, age: u64, mask: u8) {
    let t = T { x, y, s: size.clamp(0, 4096) };
    match art {
        TileArt::Grass => {
            t.r(c, 0, 0, 16, 16, pal::GRASS);
            for k in 0..2 {
                let (a, b) = (mix(variant, k) % 14, mix(variant, k + 9) % 14);
                t.r(c, a + 1, b + 1, 1, 1, pal::GRASS_ALT);
            }
        }
        TileArt::Tuft => {
            t.r(c, 0, 0, 16, 16, pal::GRASS);
            for k in 0..3 {
                let (a, b) = (mix(variant, k) % 12 + 1, mix(variant, k + 5) % 10 + 2);
                t.r(c, a, b, 1, 3, pal::GRASS_ALT);
                t.r(c, a + 2, b + 1, 1, 2, pal::GRASS_ALT);
                t.r(c, a + 1, b + 1, 1, 2, pal::LEAF_ALT);
            }
        }
        TileArt::Dirt => {
            t.r(c, 0, 0, 16, 16, pal::DIRT);
            for k in 0..6 {
                let (a, b) = (mix(variant, k) % 15, mix(variant, k + 7) % 15);
                let col = if k % 2 == 0 { pal::TRUNK } else { pal::PATH };
                t.r(c, a, b, 1 + (k as i32 % 2), 1, col);
            }
        }
        TileArt::Path => {
            t.r(c, 0, 0, 16, 16, pal::PATH);
            for k in 0..5 {
                let (a, b) = (mix(variant, k) % 14, mix(variant, k + 3) % 14);
                t.r(c, a, b, 2, 1, pal::DIRT);
                t.r(c, a + 1, b + 1, 1, 1, pal::WALL_ALT);
            }
        }
        TileArt::Water => {
            t.r(c, 0, 0, 16, 16, pal::WATER);
            let drift = ((age / 24) as i32 + (mix(variant, 1) % 8)).rem_euclid(8);
            // Short bright waves in staggered rows: the look is of ripples, not of a flat fill.
            for (row, y0) in [2, 6, 10, 14].into_iter().enumerate() {
                let x0 = (drift + row as i32 * 5).rem_euclid(10);
                t.r(c, x0, y0, 6, 1, pal::WATER_ALT);
                t.r(c, (x0 + 7) % 10, y0 + 1, 4, 1, pal::WATER_ALT);
            }
        }
        TileArt::Tree => tree(c, &t, variant),
        TileArt::Rock => {
            t.r(c, 0, 0, 16, 16, pal::GRASS);
            t.r(c, 2, 12, 12, 2, pal::LEAF);
            t.r(c, 3, 7, 10, 6, pal::ROCK);
            t.r(c, 5, 5, 6, 2, pal::ROCK);
            t.r(c, 4, 6, 1, 1, pal::ROCK);
            t.r(c, 11, 6, 1, 1, pal::ROCK);
            t.r(c, 5, 5, 4, 1, pal::ROCK_LIGHT);
            t.r(c, 4, 7, 3, 2, pal::ROCK_LIGHT);
            t.r(c, 3, 12, 10, 1, pal::ROCK_DARK);
            t.r(c, 11, 8, 2, 4, pal::ROCK_DARK);
            if variant.is_multiple_of(2) {
                t.r(c, 8, 9, 2, 1, pal::ROCK_DARK);
            } else {
                t.r(c, 7, 8, 1, 3, pal::ROCK_DARK);
            }
        }
        TileArt::Field => {
            t.r(c, 0, 0, 16, 16, pal::FIELD);
            let shift = mix(variant, 2) % 2;
            // Dark furrows run across the whole tile, with a green sprout on each ridge.
            for row in 0..4 {
                let y0 = row * 4;
                t.r(c, 0, y0 + 2, 16, 2, pal::TRUNK);
                for col in 0..4 {
                    let px = col * 4 + 1 + shift;
                    t.r(c, px, y0, 1, 2, pal::LEAF_ALT);
                    t.r(c, px + 1, y0 + 1, 1, 1, pal::LEAF);
                }
            }
        }
        TileArt::Fence => fence(c, &t, mask),
        TileArt::Wall => wall(c, &t, variant, mask & LIT != 0),
        TileArt::Roof => roof(c, &t, variant),
        TileArt::Door => {
            wall_base(c, &t, 0);
            t.r(c, 2, 1, 12, 2, pal::WALL_ALT);
            t.r(c, 3, 3, 10, 13, pal::TRUNK);
            t.r(c, 4, 4, 8, 12, pal::DOOR);
            t.r(c, 5, 5, 6, 4, pal::TRUNK);
            t.r(c, 6, 6, 4, 2, pal::DOOR);
            t.r(c, 5, 10, 6, 5, pal::TRUNK);
            t.r(c, 6, 11, 4, 3, pal::DOOR);
            t.r(c, 10, 9, 1, 1, pal::CROP);
            t.r(c, 3, 14, 10, 2, pal::ROCK);
            t.r(c, 3, 15, 10, 1, pal::ROCK_DARK);
        }
        TileArt::Well => {
            t.r(c, 0, 0, 16, 16, pal::GRASS);
            t.r(c, 3, 13, 11, 2, pal::LEAF);
            t.r(c, 3, 8, 10, 5, pal::ROCK);
            t.r(c, 3, 12, 10, 1, pal::ROCK_DARK);
            t.r(c, 3, 10, 10, 1, pal::ROCK_DARK);
            t.r(c, 7, 8, 1, 2, pal::ROCK_DARK);
            t.r(c, 4, 5, 8, 3, pal::ROCK_LIGHT);
            t.r(c, 5, 6, 6, 2, pal::INK);
            t.r(c, 6, 7, 3, 1, pal::WATER);
            t.r(c, 3, 2, 1, 7, pal::TRUNK);
            t.r(c, 12, 2, 1, 7, pal::TRUNK);
            t.r(c, 2, 0, 12, 2, pal::ROOF);
            t.r(c, 3, 2, 10, 1, pal::ROOF_ALT);
            t.r(c, 2, 0, 12, 1, pal::ROOF_LIGHT);
            t.r(c, 8, 3, 1, 3, pal::PAPER);
        }
        TileArt::Stall => {
            t.r(c, 0, 0, 16, 16, pal::GRASS);
            t.r(c, 1, 14, 14, 2, pal::LEAF);
            t.r(c, 1, 3, 1, 12, pal::TRUNK);
            t.r(c, 14, 3, 1, 12, pal::TRUNK);
            t.r(c, 0, 8, 16, 4, pal::DOOR);
            t.r(c, 0, 8, 16, 1, pal::FENCE);
            t.r(c, 0, 12, 16, 1, pal::TRUNK);
            let goods = [pal::CROP, pal::ACCENT, pal::LEAF_ALT, pal::ACCENT, pal::CROP];
            for (i, g) in goods.iter().enumerate() {
                let gx = 2 + 3 * i as i32;
                t.r(c, gx, 6, 2, 2, *g);
            }
            for stripe in 0..8 {
                let col = if stripe % 2 == 0 { pal::ROOF } else { pal::PAPER };
                t.r(c, stripe * 2, 0, 2, 5, col);
                t.r(c, stripe * 2, 5, 2, 1, col);
            }
            t.r(c, 0, 0, 16, 1, pal::ROOF_LIGHT);
            t.r(c, 0, 5, 16, 1, pal::SHADE);
        }
        TileArt::Bridge => {
            t.r(c, 0, 0, 16, 16, pal::WATER);
            let drift = ((age / 24) as i32 + (mix(variant, 3) % 8)).rem_euclid(8);
            t.r(c, 0, (drift * 2) % 16, 1, 2, pal::WATER_ALT);
            t.r(c, 15, (drift * 2 + 8) % 16, 1, 2, pal::WATER_ALT);
            t.r(c, 2, 0, 12, 16, pal::FENCE);
            for row in 0..4 {
                t.r(c, 2, row * 4 + 3, 12, 1, pal::TRUNK);
                if (row + variant as i32) % 2 == 0 {
                    t.r(c, 5, row * 4, 1, 3, pal::PATH);
                } else {
                    t.r(c, 10, row * 4, 1, 3, pal::PATH);
                }
            }
            t.r(c, 1, 0, 2, 16, pal::DOOR);
            t.r(c, 13, 0, 2, 16, pal::DOOR);
            t.r(c, 1, 0, 1, 16, pal::TRUNK);
            t.r(c, 14, 0, 1, 16, pal::TRUNK);
            for post in [1, 8, 15] {
                t.r(c, 1, post - 1, 2, 2, pal::FENCE);
                t.r(c, 13, post - 1, 2, 2, pal::FENCE);
            }
        }
    }
}

/// A fence post with a rail towards each neighbour in `mask`: across, up and down, corners,
/// ends, T-joins and a crossing all come from the four bits.
fn fence(c: &mut Canvas, t: &T, mask: u8) {
    t.r(c, 0, 0, 16, 16, pal::GRASS);
    t.r(c, 3, 13, 10, 1, pal::GRASS_ALT);
    if mask & WEST != 0 {
        rails_across(c, t, 0, 8);
    }
    if mask & EAST != 0 {
        rails_across(c, t, 8, 8);
    }
    if mask & NORTH != 0 {
        rail_up(c, t, 0, 8);
    }
    if mask & SOUTH != 0 {
        rail_up(c, t, 8, 8);
    }
    t.r(c, 6, 3, 4, 11, pal::FENCE);
    t.r(c, 9, 3, 1, 11, pal::TRUNK);
    t.r(c, 6, 2, 4, 1, pal::PATH);
    t.r(c, 6, 13, 4, 1, pal::TRUNK);
}

/// Two rails that run left or right from the post, `w` sixteenths long from `x`.
fn rails_across(c: &mut Canvas, t: &T, x: i32, w: i32) {
    t.r(c, x, 5, w, 2, pal::FENCE);
    t.r(c, x, 7, w, 1, pal::TRUNK);
    t.r(c, x, 9, w, 2, pal::FENCE);
    t.r(c, x, 11, w, 1, pal::TRUNK);
}

/// A rail seen from the front that runs up or down from the post: a plank column with a
/// dark edge, `h` sixteenths long from `y`.
fn rail_up(c: &mut Canvas, t: &T, y: i32, h: i32) {
    t.r(c, 6, y, 3, h, pal::FENCE);
    t.r(c, 9, y, 1, h, pal::TRUNK);
    t.r(c, 7, y, 1, h, pal::PATH);
}

fn tree(c: &mut Canvas, t: &T, variant: u32) {
    t.r(c, 0, 0, 16, 16, pal::GRASS);
    t.r(c, 3, 12, 11, 3, pal::LEAF);
    t.r(c, 6, 9, 3, 5, pal::TRUNK);
    t.r(c, 8, 9, 1, 5, pal::DOOR);
    t.r(c, 5, 1, 6, 1, pal::LEAF);
    t.r(c, 3, 2, 10, 1, pal::LEAF);
    t.r(c, 2, 3, 12, 5, pal::LEAF);
    t.r(c, 3, 8, 10, 1, pal::LEAF);
    t.r(c, 4, 9, 8, 1, pal::LEAF);
    // Lit leaves on the upper left; the side flips with the variant.
    if variant.is_multiple_of(2) {
        t.r(c, 4, 2, 4, 2, pal::LEAF_ALT);
        t.r(c, 3, 4, 3, 2, pal::LEAF_ALT);
        t.r(c, 8, 5, 2, 1, pal::LEAF_ALT);
    } else {
        t.r(c, 8, 2, 4, 2, pal::LEAF_ALT);
        t.r(c, 10, 4, 3, 2, pal::LEAF_ALT);
        t.r(c, 5, 5, 2, 1, pal::LEAF_ALT);
    }
    t.r(c, 3, 8, 10, 1, pal::LEAF);
    t.r(c, 4, 9, 8, 1, pal::LEAF);
}

fn wall_base(c: &mut Canvas, t: &T, kind: u32) {
    t.r(c, 0, 0, 16, 16, pal::WALL);
    match kind {
        1 => {
            // Stones in offset rows.
            for row in 0..4 {
                t.r(c, 0, row * 4 + 3, 16, 1, pal::WALL_ALT);
                let off = if row % 2 == 0 { 3 } else { 7 };
                t.r(c, off, row * 4, 1, 3, pal::WALL_ALT);
                t.r(c, off + 8, row * 4, 1, 3, pal::WALL_ALT);
            }
        }
        _ => {
            // Vertical boards.
            for k in 0..4 {
                t.r(c, k * 4 + 3, 0, 1, 16, pal::WALL_ALT);
                t.r(c, k * 4 + 1, 1 + (k * 5) % 7, 1, 1, pal::WALL_ALT);
            }
        }
    }
    t.r(c, 0, 0, 16, 1, pal::ROOF_ALT);
    t.r(c, 0, 1, 16, 1, pal::WALL_ALT);
    t.r(c, 0, 13, 16, 3, pal::ROCK);
    t.r(c, 0, 13, 16, 1, pal::ROCK_LIGHT);
    t.r(c, 0, 15, 16, 1, pal::ROCK_DARK);
    for k in 0..4 {
        t.r(c, k * 4 + 2, 13, 1, 3, pal::ROCK_DARK);
    }
}

fn wall(c: &mut Canvas, t: &T, variant: u32, lit: bool) {
    let kind = variant % 3;
    wall_base(c, t, if kind == 1 { 1 } else { 0 });
    if kind == 0 {
        t.r(c, 3, 3, 10, 8, pal::TRUNK);
        t.r(c, 4, 4, 8, 6, if lit { pal::WINDOW_LIT } else { pal::WINDOW });
        t.r(c, 7, 4, 2, 6, pal::TRUNK);
        t.r(c, 4, 6, 8, 1, pal::TRUNK);
        t.r(c, 5, 4, 1, 2, pal::PAPER);
        t.r(c, 10, 7, 1, 2, pal::PAPER);
        t.r(c, 2, 11, 12, 1, pal::DOOR);
    }
}

fn roof(c: &mut Canvas, t: &T, variant: u32) {
    t.r(c, 0, 0, 16, 16, pal::ROOF);
    for row in 0..4 {
        let y0 = row * 4;
        t.r(c, 0, y0, 16, 1, pal::ROOF_LIGHT);
        t.r(c, 0, y0 + 3, 16, 1, pal::ROOF_ALT);
        let off = if row % 2 == 0 { 7 } else { 15 };
        t.r(c, off, y0, 1, 3, pal::ROOF_ALT);
        t.r(c, (off + 8) % 16, y0, 1, 3, pal::ROOF_ALT);
    }
    // A worn shingle here and there; every tile is the same at its edges, so roofs still join.
    if variant.is_multiple_of(5) {
        t.r(c, 3, 5, 3, 2, pal::ROOF_LIGHT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;
    /// The size of the frames these tests draw on.
    const SCREEN_W: usize = 640;
    const SCREEN_H: usize = 480;

    const SENTINEL: u8 = 31;

    #[test]
    fn nothing_panics_at_any_size_or_place() {
        let mut f = Frame::new(640, 480);
        let mut c = Canvas::new(&mut f);
        for art in ALL {
            for size in [0, 1, 16, 24, 32, 100_000] {
                for (x, y) in [(-100, -100), (-5, 3), (0, 0), (620, 470), (10_000, 10_000), (i32::MAX, i32::MIN)] {
                    for v in [0u32, 1, 2, 3, u32::MAX] {
                        tile(&mut c, x, y, size, art, v, u64::MAX);
                    }
                }
            }
        }
    }

    #[test]
    fn every_art_fills_its_square_and_stays_inside() {
        for art in ALL {
            for size in [16i32, 24, 32] {
                for variant in 0..6u32 {
                    let mut f = Frame::new(640, 480);
                    f.pixels.fill(SENTINEL);
                    let (ox, oy) = (40, 50);
                    tile(&mut Canvas::new(&mut f), ox, oy, size, art, variant, 100);
                    for y in 0..SCREEN_H as i32 {
                        for x in 0..SCREEN_W as i32 {
                            let inside = (ox..ox + size).contains(&x) && (oy..oy + size).contains(&y);
                            let p = f.pixels[y as usize * SCREEN_W + x as usize];
                            assert_eq!(p != SENTINEL, inside, "{art:?} size {size} at {x},{y}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn roofs_join_seamlessly() {
        // The pattern repeats with the tile, so two tiles side by side and one above another
        // show the same edge rows and columns.
        for size in [16i32, 32] {
            let mut f = Frame::new(640, 480);
            let mut c = Canvas::new(&mut f);
            tile(&mut c, 0, 0, size, TileArt::Roof, 1, 0);
            let at = |f: &Frame, x: i32, y: i32| f.pixels[y as usize * SCREEN_W + x as usize];
            let u = size / 16;
            assert_eq!(at(&f, 0, 0), at(&f, 0, 4 * u));
            assert_eq!(at(&f, 7 * u, 0), at(&f, 7 * u, 8 * u));
        }
    }

    /// The share of a tile's pixels, in thousandths, whose brightness differs from the
    /// most common brightness by at least 24.
    fn contrast_share(art: TileArt, palette: &crate::palette::Palette) -> usize {
        let mut f = Frame::new(640, 480);
        tile(&mut Canvas::new(&mut f), 0, 0, 32, art, 0, 0);
        let luma = |p: u8| {
            let c = palette.colors[p as usize];
            (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
        };
        let mut seen = Vec::new();
        for y in 0..32usize {
            for x in 0..32usize {
                seen.push(luma(f.pixels[y * SCREEN_W + x]));
            }
        }
        let base = *seen.iter().max_by_key(|l| seen.iter().filter(|m| *m == *l).count()).unwrap();
        seen.iter().filter(|l| (**l - base).abs() >= 24).count() * 1000 / seen.len()
    }

    #[test]
    fn water_and_field_read_without_colour() {
        for p in crate::palette::PALETTES {
            for art in [TileArt::Water, TileArt::Field] {
                let share = contrast_share(art, p);
                assert!(share >= 120, "{} {art:?}: only {share} per thousand of the tile contrasts", p.name);
            }
        }
    }

    #[test]
    fn fences_grow_arms_towards_their_neighbours() {
        let drawn = |mask: u8| {
            let mut f = Frame::new(640, 480);
            tile_joined(&mut Canvas::new(&mut f), 0, 0, 32, TileArt::Fence, 0, 0, mask);
            f.pixels
        };
        let (grass, post) = (pal::GRASS, drawn(0));
        let at = |px: &[u8], x: usize, y: usize| px[y * SCREEN_W + x] != grass;
        // Probe points a few pixels inside each edge, on the rails.
        let probes = [(NORTH, 14, 3), (EAST, 29, 12), (SOUTH, 15, 29), (WEST, 2, 12)];
        for (bit, x, y) in probes {
            assert!(!at(&post, x, y), "a lone post has no arm at {bit}");
            for other in [NORTH, EAST, SOUTH, WEST] {
                let px = drawn(other);
                assert_eq!(at(&px, x, y), other == bit, "mask {other} at probe {bit}");
            }
        }
        let all = (0..16u8).map(drawn).collect::<Vec<_>>();
        for i in 0..16 {
            for j in i + 1..16 {
                assert!(all[i] != all[j], "masks {i} and {j} look the same");
            }
        }
    }

    #[test]
    fn water_moves_with_age() {
        let mut a = Frame::new(640, 480);
        let mut b = Frame::new(640, 480);
        tile(&mut Canvas::new(&mut a), 0, 0, 32, TileArt::Water, 0, 0);
        tile(&mut Canvas::new(&mut b), 0, 0, 32, TileArt::Water, 0, 24);
        assert!(a.pixels != b.pixels);
    }

    /// A tile as a grey picture: the brightness of each of its pixels in `palette`, 32 by 32.
    fn grey(art: TileArt, palette: &crate::palette::Palette, variant: u32, age: u64) -> Vec<u8> {
        let mut f = Frame::new(640, 480);
        tile(&mut Canvas::new(&mut f), 0, 0, 32, art, variant, age);
        let mut out = Vec::with_capacity(32 * 32);
        for y in 0..32usize {
            for x in 0..32usize {
                let c = palette.colors[f.pixels[y * SCREEN_W + x] as usize];
                out.push(((c.r as u32 * 30 + c.g as u32 * 59 + c.b as u32 * 11) / 100) as u8);
            }
        }
        out
    }

    /// The texture of a grey tile: its mean brightness, and its edges, the pixels whose right or
    /// lower neighbour differs in brightness by at least 24, in thousandths of its pixels.
    fn texture(grey: &[u8]) -> (i32, i32) {
        let mean = grey.iter().map(|&v| v as i32).sum::<i32>() / grey.len() as i32;
        let mut edges = 0i32;
        for y in 0..32usize {
            for x in 0..32usize {
                let a = grey[y * 32 + x] as i32;
                let right = x + 1 < 32 && (a - grey[y * 32 + x + 1] as i32).abs() >= 24;
                let below = y + 1 < 32 && (a - grey[(y + 1) * 32 + x] as i32).abs() >= 24;
                if right || below {
                    edges += 1;
                }
            }
        }
        (mean, edges * 1000 / 1024)
    }

    /// Two kinds read apart without colour when their mean brightness differs by 24 (the bound
    /// of the palettes) or their edges differ by 100 thousandths (a texture of its own). The
    /// ground kinds are compared with each other; the tree stands on grass and is compared with
    /// grass. A tree and water are not compared: their canopy and their ripples are the same
    /// brightness and the same edge count, and only the shape of the canopy tells them apart.
    #[test]
    fn every_terrain_reads_without_colour() {
        let ground = [("grass", TileArt::Grass), ("dirt", TileArt::Dirt), ("path", TileArt::Path), ("water", TileArt::Water), ("field", TileArt::Field)];
        let mut pairs: Vec<(&str, &str, TileArt, TileArt)> = Vec::new();
        for (i, (na, a)) in ground.iter().enumerate() {
            for (nb, b) in &ground[i + 1..] {
                pairs.push((na, nb, *a, *b));
            }
        }
        pairs.push(("tree", "grass", TileArt::Tree, TileArt::Grass));
        let mut bad = Vec::new();
        for p in crate::palette::PALETTES {
            for (na, nb, a, b) in &pairs {
                let (ma, ea) = texture(&grey(*a, p, 0, 0));
                let (mb, eb) = texture(&grey(*b, p, 0, 0));
                if (ma - mb).abs() < 24 && (ea - eb).abs() < 100 {
                    bad.push(format!("{}: {na} and {nb} (mean {ma}/{mb}, edges {ea}/{eb})", p.name));
                }
            }
        }
        assert!(bad.is_empty(), "not told apart without colour: {bad:?}");
    }

    /// Water moves: its grey picture changes between two frames in every palette.
    #[test]
    fn water_moves_in_every_palette() {
        for p in crate::palette::PALETTES {
            assert!(grey(TileArt::Water, p, 0, 0) != grey(TileArt::Water, p, 0, 24), "{}: still water", p.name);
        }
    }
}
