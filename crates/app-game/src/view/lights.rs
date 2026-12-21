//! The lamps of the town and the light they give. A lit lamp lights the tiles round it that it can
//! see: its grid is cast tile by tile (`present::light::lit_grid`, decision 317), with the standing
//! tiles as blockers, and it is kept in a cache until those tiles change. Which lamps burn, and
//! when, is `world::lamps`. The standing tiles also take a shade on the side away from the sun.

use super::lighting::{cast_height, light_sources, lit_places, stops_light};
use super::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use world::lamps::{lamp_kind, lamp_lit, LampKind};

/// How far a lamp's light reaches, in tiles: a lantern and a post 5, a brazier 4.
fn lamp_reach(kind: LampKind) -> i32 {
    match kind {
        LampKind::Brazier => 4,
        LampKind::Lantern | LampKind::Post => 5,
    }
}

/// Whether a tile stops a lamp's light: a tile that stands (`cast_height`), but not the lamp's own.
fn lamp_blocks(map: &world::Map, x: i32, y: i32) -> bool {
    cast_height(map.get(world::Pos::new(x, y))) > 0
}

/// Whether the tile lies within two tiles of a place's footprint: a lamp there belongs to the place.
fn near_place(p: &world::Place, pos: world::Pos) -> bool {
    (p.corner.x - 2..p.corner.x + p.width + 2).contains(&pos.x) && (p.corner.y - 2..p.corner.y + p.height + 2).contains(&pos.y)
}

/// The lamp grids by lamp tile and reach: each grid with the hash of the blocking tiles round it
/// when it was cast. `builds` counts the casts.
#[derive(Default)]
struct LampCache {
    cells: BTreeMap<(i32, i32, i32), (u64, light::Grid)>,
    builds: u32,
}

thread_local! {
    static LAMPS: RefCell<LampCache> = RefCell::new(LampCache::default());
}

/// FNV-1a over whether each tile round the lamp (its square of `reach`, the lamp's own tile left out)
/// blocks light. A grid is cast again only when this changes.
fn blockers_hash(map: &world::Map, pos: (i32, i32), reach: i32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for y in pos.1 - reach..=pos.1 + reach {
        for x in pos.0 - reach..=pos.0 + reach {
            let blocks = (x, y) != pos && lamp_blocks(map, x, y);
            h = (h ^ u64::from(blocks)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// The grid of the light of a lamp at `pos`, reaching `reach` tiles. It is cast once and kept
/// until the tiles round the lamp that block light change.
pub(super) fn lamp_grid(map: &world::Map, pos: (i32, i32), reach: i32) -> light::Grid {
    let hash = blockers_hash(map, pos, reach);
    LAMPS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = (pos.0, pos.1, reach);
        if let Some((h, grid)) = cache.cells.get(&key) {
            if *h == hash {
                return grid.clone();
            }
        }
        let grid = light::lit_grid(pos, reach, |x, y| (x, y) != pos && lamp_blocks(map, x, y));
        cache.builds += 1;
        cache.cells.insert(key, (hash, grid.clone()));
        grid
    })
}

/// How many lamp grids have been cast on this thread.
#[cfg(test)]
pub(super) fn lamp_grid_builds() -> u32 {
    LAMPS.with(|cache| cache.borrow().builds)
}

/// The lamps lit at `minute` in and near a range of tiles, as light sources with their grids: every
/// lamp tile within eight tiles of the range `first` to `first + n` (the view and a margin). A lamp
/// is lit by its kind and by whether a place within two tiles of it is open (`open`).
pub(super) fn lamps_in(
    map: &world::Map,
    places: &[world::Place],
    minute: u32,
    open: impl Fn(kernel::PlaceId) -> bool,
    first: (i32, i32),
    n: (i32, i32),
) -> Vec<(light::Source, light::Grid)> {
    let mut out = Vec::new();
    for y in first.1 - 8..first.1 + n.1 + 8 {
        for x in first.0 - 8..first.0 + n.0 + 8 {
            let pos = world::Pos::new(x, y);
            if map.get(pos) != world::Tile::Lamp {
                continue;
            }
            let kind = lamp_kind(map, places, pos);
            let place_open = places.iter().any(|p| near_place(p, pos) && open(p.id));
            if !lamp_lit(kind, minute, place_open) {
                continue;
            }
            let reach = lamp_reach(kind);
            out.push((light::Source { x, y, reach }, lamp_grid(map, (x, y), reach)));
        }
    }
    out
}

/// The lamps lit now in and near a range of tiles, from the game (see `lamps_in`).
pub(super) fn lamp_sources(g: &Game, first: (i32, i32), n: (i32, i32)) -> Vec<(light::Source, light::Grid)> {
    let now = g.sim.now();
    let world = g.sim.world();
    lamps_in(&world.map, &world.places, now.hour() * 60 + now.minute(), |id| g.public_open(id), first, n)
}

/// The local light at the world pixel (wx, wy) at this minute, 0 to `FULL`, for the figures: the
/// windows that see the pixel and the lamps, the stronger of the two, faded as `lift_tile` fades
/// it. None by day.
// Read by the figures' light in round 3 of the fidelity work.
#[allow(dead_code)]
pub(crate) fn light_on(g: &Game, wx: i32, wy: i32) -> u32 {
    let now = g.sim.now();
    let fade = light::fade(now.hour() * 60 + now.minute());
    let t = g.tile;
    if fade == 0 || t <= 0 {
        return 0;
    }
    let tile = (wx.div_euclid(t), wy.div_euclid(t));
    let world = g.sim.world();
    let windows = light_sources(g, &lit_places(g));
    let seen = light::seen_by(&windows, tile, |x, y| stops_light(&world.map, x, y));
    let lamps = lamp_sources(g, tile, (1, 1));
    let lit = light::intensity_at(&seen, t, wx, wy).max(light::intensity_with(&lamps, t, wx, wy));
    (lit * fade / light::FULL).min(light::FULL)
}

/// How dark the far half of a standing tile goes in the dither: half of its pixels.
const UPRIGHT_SHADE: u32 = 128;

/// Darkens the half of a standing tile that the sun does not reach: the east half when the sun is
/// to the west (`sun_side` below 0), the west half when it is to the east (above 0), and nothing
/// when 0. Only the ground colours round a tile take the shadow colour (`palette::shaded`), by the
/// same dither as the sun's shadow on flat ground. `at` is the tile's place on the screen and
/// `tile` its tile; the dither is fixed to the world.
pub(crate) fn shade_upright(c: &mut Canvas, v: pane::Rect, at: (i32, i32), tile: (i32, i32), t: i32, sun_side: i32) {
    if sun_side == 0 {
        return;
    }
    let (lo, hi) = if sun_side < 0 { (t / 2, t) } else { (0, t / 2) };
    for py in 0..t {
        for px in lo..hi {
            let (sx, sy) = (at.0 + px, at.1 + py);
            if !v.contains(sx, sy) {
                continue;
            }
            let (wx, wy) = (tile.0 * t + px, tile.1 * t + py);
            if !art::lighting::lit_pixel(UPRIGHT_SHADE, wx, wy) {
                continue;
            }
            if let Some(dark) = c.at(sx, sy).and_then(pal::shaded) {
                c.pixel(sx, sy, dark);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map of grass, `size` tiles square.
    fn grass(size: u16) -> world::Map {
        world::Map::new(size, world::Tile::Grass)
    }

    #[test]
    fn a_lamp_behind_a_wall_does_not_light_the_far_side() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 6), world::Tile::Wall);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        let g = lamp_grid(&map, (5, 5), 5);
        assert_eq!(g.lit(5, 6), 2, "the wall's face is lit");
        assert_eq!(g.lit(6, 6), 2, "the open ground beside the wall is lit");
        assert_eq!(g.lit(5, 10), 0, "the far side of the wall is in shadow");
        let lamp = [(light::Source { x: 5, y: 5, reach: 5 }, g.clone())];
        assert_eq!(light::intensity_with(&lamp, 16, 5 * 16 + 8, 10 * 16 + 8), 0, "and gives it no light");
    }

    #[test]
    fn a_lit_lamp_brightens_the_tile_beside_it_at_night() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        let at_night = lamps_in(&map, &[], 23 * 60, |_| false, (0, 0), (12, 12));
        assert_eq!(at_night.len(), 1, "the post is lit at night");
        let beside = light::intensity_with(&at_night, 16, 6 * 16 + 8, 5 * 16 + 8);
        assert!(beside > 0, "the tile beside the lamp is lit at night");
        let by_day = lamps_in(&map, &[], 12 * 60, |_| false, (0, 0), (12, 12));
        assert!(by_day.is_empty(), "no lamp is lit at noon, so nothing is lit beside it");
    }

    #[test]
    fn a_lamp_gives_no_light_by_day() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        for minute in [6 * 60, 9 * 60, 12 * 60, 18 * 60] {
            assert!(lamps_in(&map, &[], minute, |_| false, (0, 0), (12, 12)).is_empty(), "minute {minute}");
        }
        assert_eq!(light::fade(12 * 60), 0, "the fade of the local light is 0 at noon");
    }

    #[test]
    fn the_lamp_grid_is_cached_until_the_map_changes() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        let before = lamp_grid_builds();
        let a = lamp_grid(&map, (5, 5), 5);
        let b = lamp_grid(&map, (5, 5), 5);
        assert_eq!(a, b, "the same map gives the same grid");
        assert_eq!(lamp_grid_builds() - before, 1, "cast once while the map stays the same");
        // A wall two tiles south of the lamp changes the blockers round it: the grid is cast again.
        map.set(world::Pos::new(5, 7), world::Tile::Wall);
        let c = lamp_grid(&map, (5, 5), 5);
        assert_eq!(lamp_grid_builds() - before, 2, "cast again once the map changed");
        assert_ne!(a, c, "the wall changes the grid");
        assert_eq!(c.lit(5, 7), 2, "the wall's face is lit");
    }
}
