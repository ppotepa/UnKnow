//! The shadows on the ground and the lamps they hide from (decision 321, K9). The sun's and the moon's shadows
//! are silhouettes cast from far away: each is projected by `art::shadow::project`, and the buffer keeps the
//! strongest per pixel (a union, never a sum). A lamp's shadow is height-aware: each pixel of a standing thing
//! lands on the ground along the line from the lamp's head through it, at H / (H - h) of its distance from the
//! lamp, and a pixel at the lamp's height or above reaches the end of the pool. The landings of a static thing
//! are kept across frames; a moving figure or beast is landed again each frame.

use super::layers::{overlaps, silhouette, Layer, What};
use super::lighting::stepped_sun;
use super::lights::{Lamp, Lights};
use crate::game::Game;
use art::shadow::{project, Cast, Mask};
use present::light;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The moon casts a shadow only from this much of its light (half or more).
const MOON_SHADOW: u32 = 128;
/// How many sun projections the cache keeps; past it the least recently used one goes.
const MASK_CACHE: usize = 4096;

/// The shadow buffer over the world pixels in view.
pub(crate) struct Shadows {
    origin: (i32, i32),
    w: i32,
    h: i32,
    /// Per pixel, 0 for no shadow, 1 to 3 for how much of the sun's or the moon's light it loses (3 is all).
    /// Empty when neither casts.
    sun: Vec<u8>,
    /// Per lamp of the frame's lamps, its shadow over its pool (see `LampBits`).
    lamps: Vec<LampBits>,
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
    if t > 1 && n > 0 && !casts.is_empty() {
        // The longest cast is four tiles: a layer farther than that from the view casts nothing into it.
        let reach = 4 * t;
        for l in layers {
            let (bx, by, bw, bh) = l.bounds(t);
            if bx + bw + reach < x0 || bx - reach > x0 + w || by + bh + reach < y0 || by - reach > y0 + h {
                continue;
            }
            let foot = (l.x, l.base);
            silhouette(l, t, |cell, cell_foot| {
                let hash = hash_of(cell);
                for (cast, level) in &casts {
                    let m = mask_of(cell, hash, cell_foot, *cast);
                    stamp(&m, foot, origin, w, h, |i| sun[i] = sun[i].max(*level));
                }
            });
        }
    }
    let lamps = if local.lamps().is_empty() || n == 0 { Vec::new() } else { lamp_hits(layers, local.lamps(), t, &g.sim.world().map, (g.x, g.y)) };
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

/// A lamp's shadow as the light map reads it: the bits over its pool box (`x0`, `y0`, `w` by `h`, world pixels),
/// bit i for the pixel i of the box, row by row. Empty for a lamp past the first 32 or by day.
#[derive(Default)]
pub(crate) struct LampBits {
    geom: Geom,
    bits: Vec<u32>,
}

impl LampBits {
    /// Whether the lamp's light is cut off from the world pixel (wx, wy).
    pub(crate) fn hidden(&self, wx: i32, wy: i32) -> bool {
        !self.bits.is_empty() && self.geom.has(&self.bits, wx, wy)
    }
}

/// A pool box in world pixels.
#[derive(Clone, Copy, Default)]
struct Geom {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
}

impl Geom {
    /// The bits of a pool: one per 2 by 2 world pixels, so that the pool is kept at half resolution.
    fn cells(&self) -> usize {
        (((self.w + 1) / 2) * ((self.h + 1) / 2)).max(0) as usize
    }

    /// The sides of the pool that the world pixel (x, y) lies beyond: 1 left, 2 right, 4 above, 8 below.
    fn side(&self, x: i32, y: i32) -> u8 {
        u8::from(x < self.x0) | (u8::from(x >= self.x0 + self.w) << 1) | (u8::from(y < self.y0) << 2) | (u8::from(y >= self.y0 + self.h) << 3)
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (dx, dy) = (x - self.x0, y - self.y0);
        (dx >= 0 && dy >= 0 && dx < self.w && dy < self.h).then(|| ((dy / 2) * ((self.w + 1) / 2) + dx / 2) as usize)
    }

    fn put(&self, bits: &mut [u32], x: i32, y: i32) {
        if let Some(i) = self.index(x, y) {
            bits[i / 32] |= 1 << (i % 32);
        }
    }

    fn has(&self, bits: &[u32], x: i32, y: i32) -> bool {
        self.index(x, y).is_some_and(|i| bits[i / 32] & (1 << (i % 32)) != 0)
    }
}

/// A lamp's pool across frames: the bits of the static things cast so far (a static thing is cast once, and
/// kept), each with its box in world pixels, so that the pool is not cast again for each frame.
struct PoolShade {
    geom: Geom,
    /// The hash of the tiles of the pool when its bits were cast: a change of the ground (a tree felled) casts it again.
    sig: u64,
    bits: Vec<u32>,
    stamped: BTreeMap<LKey, (i32, i32, i32, i32)>,
}

/// A static thing: its cell's hash and size, its foot in the cell, and its world foot.
type LKey = (u64, i32, i32, i32, i32, i32, i32);

thread_local! {
    // The pool shadows by lamp (x, y, reach, tile size).
    static POOLS: RefCell<BTreeMap<(i32, i32, i32, i32), PoolShade>> = RefCell::new(BTreeMap::new());
}

/// The lamps whose light a pixel of the view `view` (x, y, w, h, in world pixels) does not get, one `LampBits`
/// per lamp of `lamps`. A standing thing hides a lamp's light where its pixels land on the ground. A static thing
/// is cast into the lamp's pool once; a moving one (a figure, a beast) is cast each frame. A lamp's own picture
/// casts nothing from its own light. The pool is cast again when the tiles under it change.
pub(crate) fn lamp_hits(layers: &[Layer], lamps: &[Lamp], t: i32, map: &world::Map, near: (i32, i32)) -> Vec<LampBits> {
    let mut out: Vec<LampBits> = lamps.iter().map(|_| LampBits::default()).collect();
    if t <= 1 || lamps.is_empty() {
        return out;
    }
    let height = 3 * t / 2;
    // The pool of each of the first 32 lamps: its key, its tile, its head's ground point and its box.
    let pools: Vec<(usize, (i32, i32, i32, i32), (i32, i32), Geom)> = lamps
        .iter()
        .enumerate()
        .take(32)
        .map(|(k, lamp)| {
            let reach = lamp.reach * t;
            let centre = (lamp.x * t + t / 2, lamp.y * t + t / 2);
            let geom = Geom { x0: centre.0 - reach, y0: centre.1 - reach, w: 2 * reach, h: 2 * reach };
            (k, (lamp.x, lamp.y, reach, t), centre, geom)
        })
        .collect();
    // The layers over some pool, once: static ones with their keys, moving ones apart.
    let mut statics: Vec<(usize, LKey, (i32, i32, i32, i32))> = Vec::new();
    let mut movers: Vec<usize> = Vec::new();
    for (li, l) in layers.iter().enumerate() {
        let b = l.bounds(t);
        if !pools.iter().any(|p| overlaps((p.3.x0, p.3.y0, p.3.w, p.3.h), b)) {
            continue;
        }
        if matches!(l.what, What::Person(..) | What::Beast(..)) {
            movers.push(li);
        } else if let Some(key) = silhouette(l, t, |cell, cf| (hash_of(cell), cell.w, cell.h, cf.0, cf.1, l.x, l.base)) {
            statics.push((li, key, b));
        }
    }
    POOLS.with(|pools_cell| {
        let mut shades = pools_cell.borrow_mut();
        // The pools nearest the player first. One pool's static build is made a frame: the others light without
        // their static shadows until their turn, which reads better than a lamp held dark while it waits.
        let mut order: Vec<usize> = (0..pools.len()).collect();
        order.sort_by_key(|&j| {
            let c = pools[j].2;
            let (dx, dy) = (i64::from(c.0 - near.0), i64::from(c.1 - near.1));
            dx * dx + dy * dy
        });
        let mut budget = 1u32;
        for &j in &order {
            let (k, key, centre, geom) = pools[j];
            let (lx, ly) = (lamps[k].x, lamps[k].y);
            let pool_box = (geom.x0, geom.y0, geom.w, geom.h);
            let own = |l: &Layer| (l.x.div_euclid(t), (l.base - 1).div_euclid(t)) == (lx, ly);
            let sig = tiles_sig(map, geom, t);
            let shade = shades.entry(key).or_insert_with(|| PoolShade {
                geom,
                sig: 0,
                bits: vec![0; (geom.cells() + 31) / 32],
                stamped: BTreeMap::new(),
            });
            if shade.sig != sig {
                shade.sig = sig;
                shade.bits.iter_mut().for_each(|b| *b = 0);
                shade.stamped.clear();
            }
            let here: Vec<&(usize, LKey, (i32, i32, i32, i32))> =
                statics.iter().filter(|(li, _, b)| overlaps(pool_box, *b) && !own(&layers[*li])).collect();
            let pending = here.iter().any(|&&(_, key, _)| !shade.stamped.contains_key(&key));
            if pending && budget > 0 {
                budget -= 1;
                for &&(li, key, b) in &here {
                    if shade.stamped.contains_key(&key) {
                        continue;
                    }
                    cast_outline(&layers[li], t, centre, height, &shade.geom, &mut shade.bits);
                    shade.stamped.insert(key, b);
                }
            }
            // This frame's movers over the pool, on a copy of the static bits.
            let mut bits = shade.bits.clone();
            for &li in &movers {
                let l = &layers[li];
                if !overlaps(pool_box, l.bounds(t)) || own(l) {
                    continue;
                }
                cast_outline(l, t, centre, height, &shade.geom, &mut bits);
            }
            out[k] = LampBits { geom: shade.geom, bits };
        }
    });
    out
}

/// The hash of the tiles under a pool box, in tiles, one byte each: it changes when the ground changes.
fn tiles_sig(map: &world::Map, geom: Geom, t: i32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for ty in geom.y0.div_euclid(t)..=(geom.y0 + geom.h - 1).div_euclid(t) {
        for tx in geom.x0.div_euclid(t)..=(geom.x0 + geom.w - 1).div_euclid(t) {
            h = (h ^ u64::from(map.get(world::Pos::new(tx, ty)) as u8)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
}

/// Casts a layer's outline into a pool, as the light of a lamp whose head is at `lamp` (ground x, y) and `height`
/// above the ground lands on the ground (see `outline`).
fn cast_outline(l: &Layer, t: i32, lamp: (i32, i32), height: i32, geom: &Geom, bits: &mut [u32]) {
    silhouette(l, t, |cell, cf| outline(cell, cf, (l.x, l.base), lamp, height, geom, bits));
}

/// The outline of a cell standing with its foot at `cell_foot` (in the cell) on the ground point `foot`: for each
/// column, the lowest and the highest standing pixel on or above the foot. A column's pixels share one ground line,
/// so the light of those between the two ends lands on the line between their landings; the ends of neighbouring
/// columns are joined too, so that a thin shape casts a whole shadow and not dots.
fn outline(cell: &art::Cell, cell_foot: (i32, i32), foot: (i32, i32), lamp: (i32, i32), height: i32, geom: &Geom, bits: &mut [u32]) {
    let (fx, fy) = cell_foot;
    let rows = (fy + 1).min(cell.h).max(0);
    let mut prev: Option<((i32, i32), (i32, i32))> = None;
    for px in 0..cell.w {
        let top = (0..rows).find(|&py| cell.get(px, py) != art::CLEAR);
        let bottom = (0..rows).rev().find(|&py| cell.get(px, py) != art::CLEAR);
        let (Some(top), Some(bottom)) = (top, bottom) else {
            prev = None;
            continue;
        };
        let q = (foot.0 + px - fx, foot.1);
        let (near, far) = (lamp_landing(lamp, q, fy - bottom, height), lamp_landing(lamp, q, fy - top, height));
        put_line(geom, bits, near, far);
        if let Some((pn, pf)) = prev {
            put_line(geom, bits, pn, near);
            put_line(geom, bits, pf, far);
        }
        prev = Some((near, far));
    }
}

/// Where the light of a lamp whose head is at `lamp` (ground x, y) and `height` above the ground, through a point
/// `q` on the ground `h` pixels below the head's height, lands on the ground: at `height / (height - h)` of its
/// distance from the lamp. A point at or past the lamp's height reaches far, to the end of the pool, which is
/// capped at 64 times its distance.
fn lamp_landing(lamp: (i32, i32), q: (i32, i32), h: i32, height: i32) -> (i32, i32) {
    let (dx, dy) = (i64::from(q.0 - lamp.0), i64::from(q.1 - lamp.1));
    let (hh, h) = (i64::from(height), i64::from(h));
    let k = if hh - h <= 1 { 64 * 256 } else { (hh * 256 / (hh - h)).min(64 * 256) };
    (lamp.0 + (dx * k / 256) as i32, lamp.1 + (dy * k / 256) as i32)
}

/// Puts the pool bits of the world points on the line from `a` to `b`. A line wholly beyond one side of the pool is
/// not walked; otherwise the walk stops once it has left the pool, as a straight line enters a box only once.
fn put_line(geom: &Geom, bits: &mut [u32], a: (i32, i32), b: (i32, i32)) {
    if geom.side(a.0, a.1) & geom.side(b.0, b.1) != 0 {
        return;
    }
    let (dx, dy) = (i64::from(b.0 - a.0), i64::from(b.1 - a.1));
    let n = dx.abs().max(dy.abs()).max(1);
    let mut inside = false;
    for i in 0..=n {
        let (x, y) = ((i64::from(a.0) + dx * i / n) as i32, (i64::from(a.1) + dy * i / n) as i32);
        if geom.index(x, y).is_some() {
            geom.put(bits, x, y);
            inside = true;
        } else if inside {
            break;
        }
    }
}

/// A hash of the cell's size and pixels, eight pixels at a time: two cells with the same hash are taken to be the
/// same picture.
fn hash_of(cell: &art::Cell) -> u64 {
    const K: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut h = ((cell.w as u32 as u64) << 32 | cell.h as u32 as u64).wrapping_mul(K) ^ cell.px.len() as u64;
    let mut words = cell.px.chunks_exact(8);
    for c in &mut words {
        let v = u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
        h = (h ^ v).wrapping_mul(K).rotate_left(31);
    }
    for &p in words.remainder() {
        h = (h ^ u64::from(p)).wrapping_mul(K);
    }
    h ^ (h >> 29)
}

/// A cache of values by key that keeps the most recently used `cap` of them: when it is full, the entry used
/// longest ago goes, one at a time, so a full cache never empties at once.
struct Lru<K, V> {
    entries: BTreeMap<K, (V, u64)>,
    tick: u64,
}

impl<K: Ord + Copy, V: Clone> Lru<K, V> {
    fn empty() -> Lru<K, V> {
        Lru { entries: BTreeMap::new(), tick: 0 }
    }

    /// The value of `key`, made by `make` when it is not kept; the entry is marked as used now.
    fn get_or(&mut self, key: K, cap: usize, make: impl FnOnce() -> V) -> V {
        self.tick += 1;
        let tick = self.tick;
        if let Some(e) = self.entries.get_mut(&key) {
            e.1 = tick;
            return e.0.clone();
        }
        if self.entries.len() >= cap {
            let old = self.entries.iter().min_by_key(|(_, e)| e.1).map(|(k, _)| *k);
            if let Some(old) = old {
                self.entries.remove(&old);
            }
        }
        let v = make();
        self.entries.insert(key, (v.clone(), tick));
        v
    }
}

type Key = (u64, i32, i32, i32, i32, i32, i32, i32);

thread_local! {
    // The sun's and the moon's projections by cell hash, foot and cast.
    static MASKS: RefCell<Lru<Key, Rc<Mask>>> = RefCell::new(Lru::empty());
}

/// The projection of a cell standing with its foot at `foot` (in the cell), kept in the cache.
fn mask_of(cell: &art::Cell, hash: u64, foot: (i32, i32), cast: Cast) -> Rc<Mask> {
    let key = (hash, cell.w, cell.h, foot.0, foot.1, cast.dx, cast.dy, cast.cap);
    MASKS.with(|cache| cache.borrow_mut().get_or(key, MASK_CACHE, || Rc::new(project(cell, foot, cast))))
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

    /// The share of the sun's or the moon's light a world pixel loses to a shadow: 0 none, up to 3 (all of it).
    pub(crate) fn sun_at(&self, wx: i32, wy: i32) -> u8 {
        self.index(wx, wy).and_then(|i| self.sun.get(i).copied()).unwrap_or(0)
    }

    /// Whether the lamp `k` of the frame's lamps is cut off from the world pixel (wx, wy).
    pub(crate) fn lamp_hidden(&self, k: usize, wx: i32, wy: i32) -> bool {
        self.lamps.get(k).is_some_and(|l| l.hidden(wx, wy))
    }

    /// Whether the buffers are over the world rectangle `origin` (x, y) of `w` by `h`: then a pixel's index in
    /// the view is its index here.
    pub(crate) fn covers(&self, origin: (i32, i32), w: i32, h: i32) -> bool {
        self.origin == origin && self.w == w && self.h == h
    }

    /// The sun's or the moon's shadow of the pixel with index `i` of the view (see `covers`); 0 when none.
    /// The sun's levels of `len` pixels from index `start`; none when no sun shadow is cast at all (all level 0).
    pub(crate) fn sun_row(&self, start: usize, len: usize) -> Option<&[u8]> {
        self.sun.get(start..start + len)
    }
}

#[cfg(test)]
mod tests {
    use super::super::layers::What;
    use super::super::lights::lights;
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

    /// A post lamp on tile (3, 11) at 16 pixels a tile: its head 24 pixels up, over the ground at (56, 184).
    const POST: [Lamp; 1] = [Lamp { x: 3, y: 11, reach: 5, kind: 0 }];

    /// A grass map of 14 tiles square, with the lamp of `POST` on its tile (3, 11).
    fn map() -> world::Map {
        let mut m = world::Map::new(14, world::Tile::Grass);
        m.set(world::Pos::new(3, 11), world::Tile::Lamp);
        m
    }

    /// A wall 16 pixels wide and 40 high, its foot on the ground line 200 at x 108.
    fn wall() -> Layer {
        Layer { base: 200, rank: 2, x: 108, what: What::Sprite(Rc::new(art::Cell::filled(16, 40, 1)), 8, 40) }
    }

    /// A low fence 16 pixels wide and 4 high, its foot on the ground line 200 at x 108.
    fn fence() -> Layer {
        Layer { base: 200, rank: 2, x: 108, what: What::Sprite(Rc::new(art::Cell::filled(16, 4, 1)), 8, 4) }
    }

    #[test]
    fn a_wall_blocks_lamp_light_by_its_shape() {
        let bits = lamp_hits(&[wall()], &POST, 16, &map(), (0, 0));
        let at = |x: i32, y: i32| bits[0].hidden(x, y);
        // The lamp's line through the wall's middle, past the wall: its shadow.
        assert!((210..=214).any(|x| (230..=234).any(|y| at(x, y))), "the ground past the wall, on the lamp's line, is shaded");
        // Forty pixels to the side of that line: the lamp reaches it.
        assert!(!at(212, 192), "the ground beside the wall's shadow is lit");
        assert!(!at(30, 30), "the ground near the lamp is lit");
    }

    #[test]
    fn a_low_fence_casts_a_short_lamp_shadow() {
        let bits = lamp_hits(&[fence()], &POST, 16, &map(), (0, 0));
        let at = |x: i32, y: i32| bits[0].hidden(x, y);
        // A fence four pixels high lands within a fifth of its distance from the lamp.
        assert!((110..=118).any(|x| (200..=205).any(|y| at(x, y))), "the fence's shadow falls just past it");
        assert!(!at(160, 216), "and no further: at twice the distance the ground is lit");
    }
}
