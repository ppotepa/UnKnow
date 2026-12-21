//! The light of the town: the places that glow, the shade of the sun, and the lifted tiles near a window or a door.

use super::*;
use std::rc::Rc;

/// The buildings that show a light: those with someone inside who is awake, and a public place
/// while it is open (the inn at its hours). Their windows take the warm colour from the palette,
/// which follows the light of the minute, so a glow fades in as the light falls. Nothing is lit by
/// full day, where the colours are the same.
pub(super) fn lit_places(g: &Game) -> Vec<&world::Place> {
    let now = g.sim.now();
    if !pal::glows(now.hour() * 60 + now.minute()) {
        return Vec::new();
    }
    let awake = |p: &world::Place| g.sim.bodies().iter().any(|b| b.inside == Some(p.id) && b.activity != Activity::Sleep);
    g.sim.world().places.iter().filter(|p| p.indoor && (awake(p) || g.public_open(p.id))).collect()
}

/// Whether the tile (x, y) lies in the footprint of a building.
pub(super) fn in_footprint(p: &world::Place, x: i32, y: i32) -> bool {
    (p.corner.x..p.corner.x + p.width).contains(&x) && (p.corner.y..p.corner.y + p.height).contains(&y)
}

/// Reach of a lit window's light, in tiles: the ground in front of the wall.
pub(super) const WINDOW_REACH: i32 = 2;
/// Reach of a hearth's light through the door of its building, in tiles.
pub(super) const DOOR_REACH: i32 = 3;

/// The sources of local light in view: each window of a lit building (a wall tile of its front
/// row), and the door of a lit building whose room has a hearth, the fire seen through the door.
/// Lamps, torches and fires outside are not in the world, so there are none.
pub(super) fn light_sources(g: &Game, lit: &[&world::Place]) -> Vec<light::Source> {
    let world = g.sim.world();
    let mut out = Vec::new();
    for p in lit {
        for y in p.corner.y..p.corner.y + p.height {
            for x in p.corner.x..p.corner.x + p.width {
                if world.map.get(Pos::new(x, y)) == Tile::Wall {
                    out.push(light::Source { x, y, reach: WINDOW_REACH });
                }
            }
        }
        if rooms::lay(world, p.id).furniture.iter().any(|(f, _)| *f == rooms::Furn::Hearth) {
            out.push(light::Source { x: p.entry.x, y: p.entry.y, reach: DOOR_REACH });
        }
    }
    out
}

/// How tall a tile stands for the shadow it throws, in 16ths of a tile: buildings 20, trees 14,
/// the well, the stall and the lamp 12, rocks 6; fences and flat ground cast none. The tiles with a
/// height block the light of a lamp (`lights::lamp_grid`).
pub(super) fn cast_height(tile: Tile) -> u32 {
    match tile {
        Tile::Wall | Tile::Roof | Tile::Door => 20,
        Tile::Tree => 14,
        Tile::Well | Tile::Stall | Tile::Lamp => 12,
        Tile::Rock => 6,
        _ => 0,
    }
}

/// The sun moves in steps of this many game minutes for the shadows; the mask is rebuilt on a step.
pub(crate) const SUN_STEP: u32 = 10;

/// The shadow mask of the visible tiles at one sun step: for each tile, the pixels (as
/// `py * t + px`) that the sun's shadow darkens, the dither included. Rebuilt only when the sun
/// step, the tile size, the tile range or the heights round it change.
#[derive(Default)]
pub(crate) struct ShadeCache(RefCell<ShadeState>);

#[derive(Default)]
pub(super) struct ShadeState {
    key: Option<(u32, i32, i32, i32, i32, i32, u64)>,
    tiles: Vec<Vec<u16>>,
    builds: u32,
}

impl ShadeCache {
    /// How many times the mask has been built.
    #[cfg(test)]
    pub(crate) fn builds(&self) -> u32 {
        self.0.borrow().builds
    }
}

/// The sun of a minute, held to its step.
pub(super) fn stepped_sun(minute: u32) -> (u32, Option<light::Sun>) {
    let m = minute % (24 * 60) / SUN_STEP * SUN_STEP;
    (m, light::sun(m))
}

/// The pixels of one flat tile that the shadow darkens, as `py * t + px`.
pub(super) fn shade_pixels(sun: &light::Sun, map: &world::Map, tile: (i32, i32), t: i32) -> Vec<u16> {
    let height = |x: i32, y: i32| cast_height(map.get(Pos::new(x, y)));
    let near = (tile.1 - 3..=tile.1 + 3).any(|y| (tile.0 - 3..=tile.0 + 3).any(|x| height(x, y) > 0));
    let mut out = Vec::new();
    if !near {
        return out;
    }
    for py in 0..t {
        for px in 0..t {
            let (wx, wy) = (tile.0 * t + px, tile.1 * t + py);
            if art::lighting::lit_pixel(sun.strength, wx, wy) && light::shadow_at(sun, t, wx, wy, height) {
                out.push((py * t + px) as u16);
            }
        }
    }
    out
}

/// The mask of the visible tile range, borrowed from the cache.
pub(super) struct Shade<'a> {
    state: std::cell::Ref<'a, ShadeState>,
    first: (i32, i32),
    nx: i32,
}

impl Shade<'_> {
    pub(super) fn tile(&self, tx: i32, ty: i32) -> &[u16] {
        let (i, j) = (tx - self.first.0, ty - self.first.1);
        if i < 0 || j < 0 || i >= self.nx {
            return &[];
        }
        self.state.tiles.get((j * self.nx + i) as usize).map_or(&[], |v| v.as_slice())
    }
}

/// Makes the mask current for the tile range (rebuilding it only if something it depends on has
/// changed) and gives it back; `None` by night.
pub(super) fn shade_for<'a>(cache: &'a ShadeCache, minute: u32, map: &world::Map, first: (i32, i32), n: (i32, i32), t: i32) -> Option<Shade<'a>> {
    let (step, sun) = stepped_sun(minute);
    let sun = sun?;
    // The heights of the tiles the shadows can come from: the range and four tiles round it.
    let mut hash = 0xcbf29ce484222325u64;
    for y in first.1 - 4..first.1 + n.1 + 4 {
        for x in first.0 - 4..first.0 + n.0 + 4 {
            hash = (hash ^ u64::from(cast_height(map.get(Pos::new(x, y))))).wrapping_mul(0x100000001b3);
        }
    }
    let key = (step, t, first.0, first.1, n.0, n.1, hash);
    {
        let mut s = cache.0.borrow_mut();
        if s.key != Some(key) {
            s.tiles.clear();
            for ty in first.1..first.1 + n.1 {
                for tx in first.0..first.0 + n.0 {
                    s.tiles.push(shade_pixels(&sun, map, (tx, ty), t));
                }
            }
            s.key = Some(key);
            s.builds += 1;
        }
    }
    Some(Shade { state: cache.0.borrow(), first, nx: n.0 })
}

/// Darkens the pixels of one flat tile that are in the shadow mask, at its place `at` on the screen.
pub(super) fn shade_tile(c: &mut Canvas, v: pane::Rect, mask: &[u16], at: (i32, i32), t: i32) {
    for &p in mask {
        let (sx, sy) = (at.0 + i32::from(p) % t, at.1 + i32::from(p) / t);
        if !v.contains(sx, sy) {
            continue;
        }
        if let Some(dark) = c.at(sx, sy).and_then(pal::shaded) {
            c.pixel(sx, sy, dark);
        }
    }
}

/// Whether a tile stops light: the walls and roofs of buildings, their doors, trees and rocks.
pub(super) fn stops_light(map: &world::Map, x: i32, y: i32) -> bool {
    matches!(map.get(Pos::new(x, y)), Tile::Wall | Tile::Roof | Tile::Door | Tile::Tree | Tile::Rock)
}

/// Lifts the ground of one flat tile at its place on the screen `at`, `t` pixels a tile, where the
/// local light reaches it: the intensity from the sources that see the tile, scaled by the fade of
/// the minute, decides by a dither (`art::lighting::lit_pixel`) which pixels take the lifted colour of
/// their ground (`palette::lifted`). The pattern is fixed to the world, not the camera.
#[allow(clippy::too_many_arguments)]
pub(super) fn lift_tile(
    c: &mut Canvas,
    v: pane::Rect,
    sources: &[light::Source],
    lamps: &[(light::Source, Rc<light::Grid>)],
    map: &world::Map,
    tile: (i32, i32),
    at: (i32, i32),
    t: i32,
    fade: u32,
) {
    // Up to this many windows and lamps that reach the tile are kept on the stack; more take the
    // slower path below, with the same result. A tile so crowded is rare, so no tile allocates.
    const NEAR: usize = 16;
    let blocks = |x: i32, y: i32| stops_light(map, x, y);
    let mut windows = [light::Source { x: 0, y: 0, reach: 0 }; NEAR];
    let mut n_windows = 0;
    let mut more_windows: Vec<light::Source> = Vec::new();
    for s in sources.iter().filter(|s| light::sees_tile(s, tile, &blocks)) {
        if n_windows < NEAR {
            windows[n_windows] = *s;
            n_windows += 1;
        } else {
            more_windows.push(*s);
        }
    }
    let mut lamp_at = [0usize; NEAR];
    let mut n_lamps = 0;
    let mut more_lamps = false;
    for (i, (s, g)) in lamps.iter().enumerate() {
        // The square of a lamp is checked before its grid is read.
        if (tile.0 - s.x).abs() > s.reach || (tile.1 - s.y).abs() > s.reach || g.lit(tile.0, tile.1) == 0 {
            continue;
        }
        if n_lamps == NEAR {
            more_lamps = true;
            break;
        }
        lamp_at[n_lamps] = i;
        n_lamps += 1;
    }
    if n_windows == 0 && more_windows.is_empty() && n_lamps == 0 && !more_lamps {
        return;
    }
    for py in 0..t {
        for px in 0..t {
            let (sx, sy) = (at.0 + px, at.1 + py);
            if !v.contains(sx, sy) {
                continue;
            }
            let (wx, wy) = (tile.0 * t + px, tile.1 * t + py);
            // Windows light the ground in front of them; lamps light all round (`lights.rs`). The
            // stronger of the two lifts the pixel.
            let window = light::intensity_at(&windows[..n_windows], t, wx, wy).max(light::intensity_at(&more_windows, t, wx, wy));
            let lamp = if more_lamps {
                light::intensity_with(lamps.iter(), t, wx, wy)
            } else {
                light::intensity_with(lamp_at[..n_lamps].iter().map(move |&i| &lamps[i]), t, wx, wy)
            };
            let f = window.max(lamp) * fade / light::FULL;
            if f == 0 || !art::lighting::lit_pixel(f, wx, wy) {
                continue;
            }
            if let Some(lifted) = c.at(sx, sy).and_then(pal::lifted) {
                c.pixel(sx, sy, lifted);
            }
        }
    }
}
