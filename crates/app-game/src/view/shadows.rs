//! The shadows on the ground of everything that stands (decision 321): each silhouette cast by the sun, the moon
//! and each lamp near it, gathered in one buffer so that two shadows over one pixel darken it once (a union, never a
//! sum). A sun or moon shadow is a level from 1 to 3 per pixel; a lamp's shadow is one bit per lamp of
//! `Lights::lamps`. Each silhouette comes from `layers::silhouette` and is projected by `art::shadow::project`. A
//! projection depends only on the cell and its foot, so it is kept in a cache keyed by a hash of the cell's pixels.

use super::layers::{silhouette, Layer};
use super::lighting::stepped_sun;
use super::lights::Lights;
use crate::game::Game;
use art::shadow::{project, Cast, Mask};
use present::canvas::Canvas;
use present::light;
use present::palette as pal;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The moon casts a shadow only from this much of its light (half or more).
const MOON_SHADOW: u32 = 128;
/// How many projections the cache keeps. When it is full, the one used longest ago goes, one at a time.
const MASK_CACHE: usize = 4096;

/// The shadow buffer over the world pixels in view.
pub(crate) struct Shadows {
    origin: (i32, i32),
    w: i32,
    h: i32,
    /// Per pixel, 0 for no shadow, 1 to 3 for the strength of the sun's or the moon's. Empty when neither casts.
    sun: Vec<u8>,
    /// Per pixel, bit k set when the pixel is in the shadow of lamp k of `Lights::lamps`. Empty when no lamp burns.
    lamps: Vec<u32>,
}

/// The shadows of the layers over the world rectangle `view` (x, y, w, h in world pixels).
pub(crate) fn shadows(g: &Game, layers: &[Layer], local: &Lights, view: (i32, i32, i32, i32)) -> Shadows {
    let (x0, y0, w, h) = (view.0, view.1, view.2.max(0), view.3.max(0));
    let origin = (x0, y0);
    let t = g.tile;
    let n = (w * h) as usize;
    let now = g.sim.now();
    let minute = now.hour() * 60 + now.minute();
    let casts = sun_and_moon(minute, now.moon(), t);
    let mut sun: Vec<u8> = if casts.is_empty() { Vec::new() } else { vec![0; n] };
    let mut lamps: Vec<u32> = if local.lamps().is_empty() { Vec::new() } else { vec![0; n] };
    if t > 1 && n > 0 {
        // The longest cast is four tiles: a layer farther than that from the view casts nothing into it.
        let reach = 4 * t;
        for l in layers {
            let (bx, by, bw, bh) = l.bounds(t);
            if bx + bw + reach < x0 || bx - reach > x0 + w || by + bh + reach < y0 || by - reach > y0 + h {
                continue;
            }
            let foot = (l.x, l.base);
            let hits = lamp_casts(local, foot, t);
            if casts.is_empty() && hits.is_empty() {
                continue;
            }
            silhouette(l, t, |cell, cell_foot| {
                let hash = hash_of(cell);
                for (cast, level) in &casts {
                    let m = mask_of(cell, hash, cell_foot, *cast);
                    stamp(&m, foot, origin, w, h, |i| sun[i] = sun[i].max(*level));
                }
                for (k, cast) in &hits {
                    let m = mask_of(cell, hash, cell_foot, *cast);
                    stamp(&m, foot, origin, w, h, |i| lamps[i] |= 1 << k);
                }
            });
        }
    }
    // A lamp, or a window, that lights a pixel at night takes the sun's or the moon's shadow away from it.
    if !sun.is_empty() && light::fade(minute) > 0 {
        let map = &g.sim.world().map;
        for (i, s) in sun.iter_mut().enumerate() {
            if *s > 0 {
                let (x, y) = (x0 + i as i32 % w, y0 + i as i32 / w);
                if local.at(map, t, x, y) > 0 {
                    *s = 0;
                }
            }
        }
    }
    Shadows { origin, w, h, sun, lamps }
}

/// The sun's shadow or, at night under a bright enough moon, the moon's: each as a cast and a level. The moon's
/// direction is the sun's twelve hours on, and its shadow is faint (level 1).
fn sun_and_moon(minute: u32, moon: u32, t: i32) -> Vec<(Cast, u8)> {
    if let (_, Some(sun)) = stepped_sun(minute) {
        if sun.strength == 0 {
            return Vec::new();
        }
        let level = (1 + sun.strength * 2 / light::FULL) as u8;
        return vec![(Cast { dx: sun.dx, dy: sun.dy, cap: 3 * t }, level)];
    }
    if light::fade(minute) == 0 || moon < MOON_SHADOW {
        return Vec::new();
    }
    match stepped_sun(minute + 12 * 60).1 {
        Some(m) => vec![(Cast { dx: m.dx, dy: m.dy, cap: 4 * t }, 1)],
        None => Vec::new(),
    }
}

/// The lamps whose light a standing thing with its foot at `foot` (world pixels) may shadow: within reach, and
/// not the lamp's own tile. The cast runs from the lamp's centre through the foot, 256ths of a pixel per pixel of
/// height, the lamp's head being 1.5 tiles up.
fn lamp_casts(local: &Lights, foot: (i32, i32), t: i32) -> Vec<(usize, Cast)> {
    let ft = (foot.0.div_euclid(t), (foot.1 - 1).div_euclid(t));
    let height = (3 * t / 2).max(1);
    local
        .lamps()
        .iter()
        .enumerate()
        .filter_map(|(k, (s, _))| {
            if k >= 32 || ft == (s.x, s.y) || (ft.0 - s.x).abs() > s.reach || (ft.1 - s.y).abs() > s.reach {
                return None;
            }
            let (cx, cy) = (s.x * t + t / 2, s.y * t + t / 2);
            let (dx, dy) = (foot.0 - cx, foot.1 - cy);
            Some((k, Cast { dx: dx * 256 / height, dy: dy * 256 / height, cap: 3 * t }))
        })
        .collect()
}

/// FNV-1a over the cell's size and pixels: two cells with the same hash are taken to be the same picture.
fn hash_of(cell: &art::Cell) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in [cell.w, cell.h] {
        h = (h ^ u64::from(v as u32)).wrapping_mul(0x0100_0000_01b3);
    }
    for &p in &cell.px {
        h = (h ^ u64::from(p)).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

type Key = (u64, i32, i32, i32, i32, i32, i32, i32);

/// A cached projection and the tick it was last used at.
struct Entry {
    mask: Rc<Mask>,
    used: u64,
}

/// The projections by cell hash, foot and cast, with the tick that ages them.
#[derive(Default)]
struct Masks {
    entries: BTreeMap<Key, Entry>,
    tick: u64,
}

thread_local! {
    static MASKS: RefCell<Masks> = RefCell::new(Masks::default());
}

/// The projection of a cell standing with its foot at `foot` (in the cell), kept in the cache.
fn mask_of(cell: &art::Cell, hash: u64, foot: (i32, i32), cast: Cast) -> Rc<Mask> {
    let key = (hash, cell.w, cell.h, foot.0, foot.1, cast.dx, cast.dy, cast.cap);
    MASKS.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.tick += 1;
        let tick = cache.tick;
        if let Some(e) = cache.entries.get_mut(&key) {
            e.used = tick;
            return Rc::clone(&e.mask);
        }
        if cache.entries.len() >= MASK_CACHE {
            // Only the projection used longest ago goes, so a full cache never empties at once.
            let old = cache.entries.iter().min_by_key(|(_, e)| e.used).map(|(k, _)| *k);
            if let Some(old) = old {
                cache.entries.remove(&old);
            }
        }
        let m = Rc::new(project(cell, foot, cast));
        cache.entries.insert(key, Entry { mask: Rc::clone(&m), used: tick });
        m
    })
}

/// Calls `put` with the index in the buffer (origin, w, h) of every pixel of the mask, which is relative to
/// the world foot `foot`. Pixels outside the buffer are dropped.
fn stamp(m: &Mask, foot: (i32, i32), origin: (i32, i32), w: i32, h: i32, mut put: impl FnMut(usize)) {
    for j in 0..m.h {
        for i in 0..m.w {
            if m.bits[(j * m.w + i) as usize] == 0 {
                continue;
            }
            let (x, y) = (foot.0 + m.x + i - origin.0, foot.1 + m.y + j - origin.1);
            if x >= 0 && y >= 0 && x < w && y < h {
                put((y * w + x) as usize);
            }
        }
    }
}

impl Shadows {
    fn index(&self, wx: i32, wy: i32) -> Option<usize> {
        let (x, y) = (wx - self.origin.0, wy - self.origin.1);
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// The strength of the sun's or the moon's shadow at a world pixel: 0 none, up to 3.
    pub(crate) fn sun_at(&self, wx: i32, wy: i32) -> u8 {
        self.index(wx, wy).and_then(|i| self.sun.get(i).copied()).unwrap_or(0)
    }

    /// The lamps whose light a world pixel does not get, as bits of `Lights::lamps`.
    pub(crate) fn lamp_blocked(&self, wx: i32, wy: i32) -> u32 {
        self.index(wx, wy).and_then(|i| self.lamps.get(i).copied()).unwrap_or(0)
    }

    /// Darkens the ground of one tile, whose north-west corner is `world` in world pixels and `at` on the screen,
    /// where the sun's or the moon's shadow lies, solid at its level: 3 is the shadow copy (`palette::in_shadow`),
    /// 2 and 1 the shades of the night's darkness at that level (`palette::Shades::dark`). No dither.
    pub(crate) fn shade_tile(&self, c: &mut Canvas, v: pane::Rect, at: (i32, i32), world: (i32, i32), t: i32) {
        if self.sun.is_empty() {
            return;
        }
        let shades = super::lights::shades();
        for py in 0..t {
            for px in 0..t {
                let (sx, sy) = (at.0 + px, at.1 + py);
                let s = self.sun_at(world.0 + px, world.1 + py);
                if s == 0 || !v.contains(sx, sy) {
                    continue;
                }
                if let Some(i) = c.at(sx, sy) {
                    let shaded = if s >= 3 { pal::in_shadow(i) } else { shades.dark(i, s) };
                    c.pixel(sx, sy, shaded);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::layers::What;
    use super::super::lights::{lamp_grid, lamps_only, lights};
    use super::*;

    /// The clock set to an hour of the day, as the view tests set it.
    fn clock_at(g: &mut Game, hour: u64) {
        let now = g.sim.now().0 % kernel::GameTime::DAY;
        let want = hour * kernel::GameTime::HOUR;
        g.sim.advance(((want + kernel::GameTime::DAY - now) % kernel::GameTime::DAY) as u32);
    }

    fn game_at(hour: u64) -> Game {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        clock_at(&mut g, hour);
        g
    }

    /// A tree two pixels wide and twenty tall, its foot at the cell's pixel (1, 19), standing at world (x, base).
    fn tree(x: i32, base: i32) -> Layer {
        Layer { base, rank: 2, x, what: What::Sprite(Rc::new(art::Cell::filled(2, 20, 1)), 1, 19) }
    }

    const VIEW: (i32, i32, i32, i32) = (300, 300, 400, 200);

    #[test]
    fn a_tree_at_noon_casts_north() {
        let g = game_at(12);
        let local = lights(&g, (0, 0), (1, 1));
        let sh = shadows(&g, &[tree(500, 400)], &local, VIEW);
        assert!((1..=9).any(|d| sh.sun_at(500, 400 - d) > 0), "the shadow lies north of the foot");
        assert_eq!(sh.sun_at(500, 403), 0, "nothing lies south of the foot at noon");
    }

    #[test]
    fn the_evening_shadow_falls_east() {
        // Half an hour before sunset the sun is low in the west, so the shadow runs east of the foot.
        let g = game_at(17);
        let local = lights(&g, (0, 0), (1, 1));
        let sh = shadows(&g, &[tree(500, 400)], &local, VIEW);
        assert!((2..=20).any(|d| sh.sun_at(500 + d, 400) > 0), "the shadow lies east of the foot");
        assert!((-20..=-3).all(|d| sh.sun_at(500 + d, 400) == 0), "nothing lies west of the foot");
    }

    #[test]
    fn no_sun_shadow_at_night() {
        let g = game_at(23);
        assert!(stepped_sun(23 * 60).1.is_none(), "the sun is down at 23:00");
        let local = lights(&g, (0, 0), (1, 1));
        let sh = shadows(&g, &[tree(500, 400)], &local, VIEW);
        for y in 380..410 {
            for x in 480..530 {
                assert!(sh.sun_at(x, y) <= 1, "only the moon's faint shadow at night, at {x},{y}");
            }
        }
    }

    #[test]
    fn a_full_moon_casts_faint_shadows_and_a_new_moon_none() {
        let full = sun_and_moon(23 * 60, light::FULL, 32);
        assert_eq!(full.len(), 1, "a full moon casts");
        assert_eq!(full[0].1, 1, "the moon's shadow is faint");
        assert_eq!(full[0].0.cap, 4 * 32, "the moon's shadow is long");
        assert!(sun_and_moon(23 * 60, 0, 32).is_empty(), "a new moon casts none");
        let noon = sun_and_moon(12 * 60, 0, 32);
        assert_eq!(noon.first().map(|c| c.1), Some(3), "by day the sun casts at full strength, whatever the moon");
    }

    #[test]
    fn a_person_beside_a_lamp_casts_away_from_it() {
        let g = game_at(23);
        let mut map = world::Map::new(14, world::Tile::Grass);
        map.set(world::Pos::new(5, 5), world::Tile::Lamp);
        let grid = lamp_grid(&map, (5, 5), 5);
        let local = lamps_only(light::FULL, vec![(light::Source { x: 5, y: 5, reach: 5 }, grid)]);
        // A figure on the ground south-east of the lamp, its foot at (208, 200).
        let figure = Layer { base: 200, rank: 3, x: 208, what: What::Sprite(Rc::new(art::Cell::filled(2, 20, 1)), 1, 19) };
        let sh = shadows(&g, &[figure], &local, (150, 150, 120, 120));
        let mut hit = Vec::new();
        for y in 150..270 {
            for x in 150..270 {
                if sh.lamp_blocked(x, y) & 1 != 0 {
                    hit.push((x, y));
                }
            }
        }
        assert!(!hit.is_empty(), "the lamp shadows the figure's ground");
        assert!(hit.iter().all(|&(x, y)| x >= 207 && y >= 200), "the shadow falls away from the lamp: {hit:?}");
    }

    #[test]
    fn shadows_do_not_double() {
        let g = game_at(12);
        let local = lights(&g, (0, 0), (1, 1));
        let one = shadows(&g, &[tree(500, 400)], &local, VIEW);
        let two = shadows(&g, &[tree(500, 400), tree(500, 400)], &local, VIEW);
        assert!(one.sun_at(500, 395) > 0, "the tree casts");
        for y in VIEW.1..VIEW.1 + VIEW.3 {
            for x in VIEW.0..VIEW.0 + VIEW.2 {
                assert_eq!(one.sun_at(x, y), two.sun_at(x, y), "two shadows over {x},{y} darken it once");
            }
        }
    }
}
