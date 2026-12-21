//! The lamps of the town and the light they give. A lit lamp lights the tiles round it that it can
//! see: its grid is cast tile by tile (`present::light::lit_grid`, decision 317), with the standing
//! tiles as blockers, and it is kept in a cache until those tiles change. Which lamps burn, and
//! when, is `world::lamps`. The standing tiles' shadows are cast by `shadows.rs`, not here.

use super::lighting::{cast_height, light_sources, lit_places, stops_light};
use super::*;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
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
    cells: BTreeMap<(i32, i32, i32), (u64, Rc<light::Grid>)>,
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
pub(super) fn lamp_grid(map: &world::Map, pos: (i32, i32), reach: i32) -> Rc<light::Grid> {
    let hash = blockers_hash(map, pos, reach);
    LAMPS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let key = (pos.0, pos.1, reach);
        if let Some((h, grid)) = cache.cells.get(&key) {
            if *h == hash {
                return Rc::clone(grid);
            }
        }
        let grid = Rc::new(light::lit_grid(pos, reach, |x, y| (x, y) != pos && lamp_blocks(map, x, y)));
        cache.builds += 1;
        cache.cells.insert(key, (hash, Rc::clone(&grid)));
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
) -> Vec<(light::Source, Rc<light::Grid>)> {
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
pub(super) fn lamp_sources(g: &Game, first: (i32, i32), n: (i32, i32)) -> Vec<(light::Source, Rc<light::Grid>)> {
    let now = g.sim.now();
    let world = g.sim.world();
    lamps_in(&world.map, &world.places, now.hour() * 60 + now.minute(), |id| g.public_open(id), first, n)
}

/// The sources of local light that reach one tile, cast at this minute: the windows that see it and
/// the lamps (by their index in `Lights::lamps`) whose grid lights it.
#[derive(Clone, Default)]
pub(super) struct Near {
    windows: Vec<light::Source>,
    lamps: Vec<usize>,
}

impl Near {
    /// Whether no light reaches the tile.
    pub(super) fn is_empty(&self) -> bool {
        self.windows.is_empty() && self.lamps.is_empty()
    }
}

/// The local light of one frame, built once by `lights` and read by the ground (`lighting::lift_tile`),
/// the night's darkness (`scene::air`) and the figures (`dress`). It holds the windows and lamps lit at
/// this minute, and for each tile of the frame with a tile round it the sources that reach that tile.
pub(crate) struct Lights {
    fade: u32,
    windows: Vec<light::Source>,
    lamps: Vec<(light::Source, Rc<light::Grid>)>,
    origin: (i32, i32),
    w: i32,
    h: i32,
    near: Vec<Near>,
    /// Pixels per tile, for the light recorded below.
    tile: i32,
    /// The light the tile pass computed for each pixel of the frame, plus one (0 where none was recorded).
    recorded: RefCell<Vec<u16>>,
}

/// The local light of the frame whose tiles are `first` to `first + n`, with a tile round them. None
/// by day, and nothing is built then.
pub(crate) fn lights(g: &Game, first: (i32, i32), n: (i32, i32)) -> Lights {
    let now = g.sim.now();
    let minute = now.hour() * 60 + now.minute();
    let fade = light::fade(minute);
    let origin = (first.0 - 1, first.1 - 1);
    let (w, h) = (n.0 + 2, n.1 + 2);
    let tile = g.tile.max(0);
    let pixels = if fade == 0 { 0 } else { (w * tile) as usize * (h * tile) as usize };
    let recorded = RefCell::new(vec![0; pixels]);
    if fade == 0 {
        return Lights { fade, windows: Vec::new(), lamps: Vec::new(), origin, w, h, near: Vec::new(), tile, recorded };
    }
    let world = g.sim.world();
    let windows = light_sources(g, &lit_places(g));
    let lamps = lamp_sources(g, first, n);
    let mut out = Lights { fade, windows, lamps, origin, w, h, near: Vec::new(), tile, recorded };
    let mut near = Vec::with_capacity((w * h) as usize);
    for y in origin.1..origin.1 + h {
        for x in origin.0..origin.0 + w {
            near.push(out.cast(&world.map, (x, y)));
        }
    }
    out.near = near;
    out
}

impl Lights {
    /// The index of a world pixel in the frame's record, if it lies in the frame.
    fn record_index(&self, wx: i32, wy: i32) -> Option<usize> {
        let t = self.tile;
        let (x, y) = (wx - self.origin.0 * t, wy - self.origin.1 * t);
        (t > 0 && x >= 0 && y >= 0 && x < self.w * t && y < self.h * t).then(|| (y * self.w * t + x) as usize)
    }

    /// Records the light a tile pass computed for a world pixel, so that the darkness of this frame reads it.
    pub(super) fn record(&self, wx: i32, wy: i32, lit: u32) {
        if let Some(i) = self.record_index(wx, wy) {
            self.recorded.borrow_mut()[i] = lit as u16 + 1;
        }
    }

    /// The light recorded for a world pixel this frame, if a tile pass computed it.
    pub(super) fn recorded(&self, wx: i32, wy: i32) -> Option<u32> {
        let v = self.recorded.borrow().get(self.record_index(wx, wy)?).copied()?;
        (v != 0).then(|| u32::from(v) - 1)
    }

    /// The windows lit at this minute, as the water's glints take them (`scene::water`).
    pub(super) fn windows(&self) -> &[light::Source] {
        &self.windows
    }

    /// The lamps lit at this minute, as the water's glints take them (`scene::water`).
    pub(super) fn lamps(&self) -> &[(light::Source, Rc<light::Grid>)] {
        &self.lamps
    }

    /// The sources that reach a tile: the windows that see it, and the lamps whose grid lights it.
    fn cast(&self, map: &world::Map, tile: (i32, i32)) -> Near {
        let blocks = |x: i32, y: i32| stops_light(map, x, y);
        let windows = self.windows.iter().copied().filter(|s| light::sees_tile(s, tile, &blocks)).collect();
        let lamps = self
            .lamps
            .iter()
            .enumerate()
            .filter(|(_, (s, g))| (tile.0 - s.x).abs() <= s.reach && (tile.1 - s.y).abs() <= s.reach && g.lit(tile.0, tile.1) != 0)
            .map(|(i, _)| i)
            .collect();
        Near { windows, lamps }
    }

    /// The sources that reach a tile: from the frame's list when the tile is in the frame, else cast.
    pub(super) fn near_of(&self, map: &world::Map, tile: (i32, i32)) -> Cow<'_, Near> {
        let (i, j) = (tile.0 - self.origin.0, tile.1 - self.origin.1);
        if (0..self.w).contains(&i) && (0..self.h).contains(&j) {
            if let Some(near) = self.near.get((j * self.w + i) as usize) {
                return Cow::Borrowed(near);
            }
        }
        Cow::Owned(self.cast(map, tile))
    }

    /// The local light at a pixel, 0 to `FULL`, from the sources of its tile `near`, faded as the minute
    /// says. A lamp whose bit is set in `blocked` (bit k for the lamp k of `lamps()`) does not light the
    /// pixel: the pixel is in its shadow. Lamps past the 32nd are never blocked.
    pub(super) fn value(&self, near: &Near, t: i32, wx: i32, wy: i32, blocked: u32) -> u32 {
        let lamps = near.lamps.iter().filter(|&&i| !(i < 32 && blocked & (1 << i) != 0)).map(|&i| &self.lamps[i]);
        let lit = light::intensity_at(&near.windows, t, wx, wy).max(light::intensity_with(lamps, t, wx, wy));
        // The pool is round and soft: its share is squared, so it dies out well inside the reach (about
        // four of the five tiles of a lamp) instead of spreading down the streets.
        let lit = lit * lit / light::FULL;
        (lit * self.fade / light::FULL).min(light::FULL)
    }

    /// The local light at the world pixel (wx, wy) with the lamps in `blocked` shut out (see `value`).
    pub(crate) fn at_blocked(&self, map: &world::Map, t: i32, wx: i32, wy: i32, blocked: u32) -> u32 {
        if self.fade == 0 || t <= 0 {
            return 0;
        }
        let near = self.near_of(map, (wx.div_euclid(t), wy.div_euclid(t)));
        self.value(&near, t, wx, wy, blocked)
    }

    /// The local light at the world pixel (wx, wy), 0 to `FULL`, with every lamp lit.
    pub(crate) fn at(&self, map: &world::Map, t: i32, wx: i32, wy: i32) -> u32 {
        self.at_blocked(map, t, wx, wy, 0)
    }
}

/// The local light at the world pixel (wx, wy) by a direct walk over the town, for the tests: the
/// reference that `Lights::at` must match.
#[cfg(test)]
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
    let lit = light::intensity_at(&seen, t, wx, wy).max(light::intensity_with(lamps.iter(), t, wx, wy));
    (lit * fade / light::FULL).min(light::FULL)
}

/// The warm level of the light `f` (0 to `FULL`): none for no light, up to `WARM_LEVELS - 1` for full
/// light, in whole levels: `f` rounded to the nearest band. No dither, so a pool is a set of plain rings.
pub(crate) fn warm_level(f: u32) -> u8 {
    let top = u32::from(pal::WARM_LEVELS) - 1;
    ((f.min(light::FULL) * top + light::FULL / 2) / light::FULL) as u8
}

thread_local! {
    // The shades the view draws with: the ground, the night and the figures all read them.
    static SHADES: RefCell<Rc<pal::Shades>> = RefCell::new(Rc::new(initial_shades()));
}

/// The shades of the noon palette, the view's own until `set_shades` gives it the frame's.
fn initial_shades() -> pal::Shades {
    let mut frame = platform::Frame::new(1, 1);
    pal::apply(&pal::light(12 * 60), &mut frame);
    pal::Shades::of(&frame.palette)
}

/// Gives the view the shades of a frame's palette, as `palette::apply` made it (main.rs). Nothing
/// changes when the key is the same.
pub(crate) fn set_shades(s: pal::Shades) {
    SHADES.with(|cell| {
        if cell.borrow().key() != s.key() {
            *cell.borrow_mut() = Rc::new(s);
        }
    });
}

/// The shades the view draws with now.
pub(crate) fn shades() -> Rc<pal::Shades> {
    SHADES.with(|cell| Rc::clone(&cell.borrow()))
}

/// A frame whose light is only these lamps, for the tests of the shadows.
#[cfg(test)]
pub(super) fn lamps_only(fade: u32, lamps: Vec<(light::Source, Rc<light::Grid>)>) -> Lights {
    Lights { fade, windows: Vec::new(), lamps, origin: (0, 0), w: 0, h: 0, near: Vec::new(), tile: 0, recorded: RefCell::new(Vec::new()) }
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
        assert_eq!(light::intensity_with(lamp.iter(), 16, 5 * 16 + 8, 10 * 16 + 8), 0, "and gives it no light");
    }

    #[test]
    fn a_lit_lamp_brightens_the_tile_beside_it_at_night() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        let at_night = lamps_in(&map, &[], 23 * 60, |_| false, (0, 0), (12, 12));
        assert_eq!(at_night.len(), 1, "the post is lit at night");
        let beside = light::intensity_with(at_night.iter(), 16, 6 * 16 + 8, 5 * 16 + 8);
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

    /// The clock set to an hour of the day, as the view tests set it.
    fn clock_at(g: &mut Game, hour: u64) {
        let now = g.sim.now().0 % kernel::GameTime::DAY;
        let want = hour * kernel::GameTime::HOUR;
        g.sim.advance(((want + kernel::GameTime::DAY - now) % kernel::GameTime::DAY) as u32);
    }

    #[test]
    fn lights_at_matches_light_on() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        for hour in [12, 23] {
            clock_at(&mut g, hour);
            let t = g.tile;
            let (cx, cy) = (g.x.div_euclid(t), g.y.div_euclid(t));
            let (first, n) = ((cx - 6, cy - 6), (12, 12));
            let local = lights(&g, first, n);
            let map = &g.sim.world().map;
            for wy in ((first.1 * t)..((first.1 + n.1) * t)).step_by(9) {
                for wx in ((first.0 * t)..((first.0 + n.0) * t)).step_by(9) {
                    assert_eq!(local.at(map, t, wx, wy), light_on(&g, wx, wy), "at {wx},{wy} at {hour}h");
                }
            }
        }
    }
    #[test]
    fn a_pixel_in_a_lamps_shadow_is_not_lifted_by_it() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        map.set(world::Pos::new(5, 6), world::Tile::Wall);
        let lamp = (light::Source { x: 5, y: 5, reach: 5 }, lamp_grid(&map, (5, 5), 5));
        let local = lamps_only(light::FULL, vec![lamp]);
        // The open ground beside the wall, lit by the lamp.
        let (wx, wy) = (6 * 16 + 8, 6 * 16 + 8);
        let lit = local.at(&map, 16, wx, wy);
        assert!(lit > 0, "the open ground beside the wall is lit by the lamp");
        assert_eq!(local.at_blocked(&map, 16, wx, wy, 0), lit, "no shadow: the lamp lights it as before");
        assert_eq!(local.at_blocked(&map, 16, wx, wy, 1), 0, "the lamp whose shadow it is does not light it");
    }

    #[test]
    fn lamp_light_keeps_the_hue() {
        let mut frame = platform::Frame::new(1, 1);
        pal::apply(&pal::light(12 * 60), &mut frame);
        let shades = pal::Shades::of(&frame.palette);
        for i in [5u8, 6, 40, 80, 110] {
            assert_eq!(shades.warm(i, 0), i, "level 0 keeps colour {i}");
            let w = shades.warm(i, 7);
            let (a, b) = (frame.palette[usize::from(i)], frame.palette[usize::from(w)]);
            // Warm light gains red over blue: the warm colour is not cooler than the one it lights.
            let warmth = |c: platform::Rgb| i32::from(c.r) - i32::from(c.b);
            assert!(warmth(b) >= warmth(a) - 8, "colour {i} turns cooler: {a:?} to {b:?}");
        }
    }

    #[test]
    fn a_lamp_pool_is_whole_warm_bands() {
        let mut map = grass(14);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        let lamp = (light::Source { x: 5, y: 5, reach: 5 }, lamp_grid(&map, (5, 5), 5));
        let local = lamps_only(light::FULL, vec![lamp]);
        let t = 16;
        let (cx, cy) = (5 * t + t / 2, 5 * t + t / 2);
        let warm = |wx: i32, wy: i32| warm_level(local.at(&map, t, wx, wy));
        assert!(warm(cx, cy) >= 6, "the lamp's own tile is at the top bands");
        assert!(warm(cx + t, cy) >= 6, "the tile beside it is at the top bands too");
        assert!(warm(cx + 3 * t, cy) >= 1, "the warmth is seen three tiles out");
        for dy in (-40..=40).step_by(4) {
            for dx in (-40..=40).step_by(4) {
                if dx * dx + dy * dy <= 40 * 40 {
                    assert!(warm(cx + dx, cy + dy) > 0, "no warmth at {dx},{dy}, inside half the reach");
                }
            }
        }
        for wx in cx - 5 * t..cx + 5 * t {
            let (a, b) = (warm(wx, cy), warm(wx + 1, cy));
            assert!(a.abs_diff(b) <= 1, "pixels {wx} and {}: bands {a} and {b}", wx + 1);
        }
    }
}
