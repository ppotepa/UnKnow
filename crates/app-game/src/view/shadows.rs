//! The shadows on the ground and the point lights they hide from (decision 348, K9; decision 350, K12). The sun's
//! and the moon's shadows (only when the scene has a sun, that is out of doors) are silhouettes cast from far
//! away: each is projected by `art::shadow::project`, and the buffer keeps the strongest per pixel (a union, never
//! a sum). A point light's shadow (lamp, fire, candle, window) is height-aware and is cast in `shadows/lamps.rs`.

mod lamps;

use super::layers::{silhouette, Layer, What};
use super::lighting::stepped_sun;
use super::sources::Scene;
use crate::game::Game;
use art::shadow::{project, Cast, Mask};
use lamps::point_hits;
pub(crate) use lamps::{LampBits, LampRow};
use present::light;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

/// The moon casts a shadow only from this much of its light (half or more).
const MOON_SHADOW: u32 = 128;
/// The most bytes of sun projections the cache keeps; past it the least recently used go.
const MASK_BYTES: usize = 32 << 20;
/// How many shared pictures have their hash kept before the dead ones are dropped.
const HASH_LIMIT: usize = 4096;

/// The shadow buffer over the world pixels in view.
pub(crate) struct Shadows {
    origin: (i32, i32),
    w: i32,
    h: i32,
    /// Per pixel, 0 for no shadow, 1 to 3 for how much of the sun's or the moon's light it loses (3 is all).
    /// Empty when neither casts.
    sun: Vec<u8>,
    /// Per point of the scene's points, its shadow over its pool (see `LampBits`).
    lamps: Vec<LampBits>,
}

thread_local! {
    /// The sun buffer of the last shadows dropped, filled again by the next.
    static SPARE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Drops the kept sun buffer, so that the next shadows are made in a new one.
#[cfg(test)]
pub(super) fn forget() {
    SPARE.with(|s| *s.borrow_mut() = Vec::new());
}

impl Drop for Shadows {
    fn drop(&mut self) {
        if !self.sun.is_empty() {
            let sun = std::mem::take(&mut self.sun);
            SPARE.with(|s| *s.borrow_mut() = sun);
        }
    }
}

/// The shadows of the layers over the world rectangle `view` (x, y, w, h in world pixels). `statics` keys the
/// cache of the static things' shadows: out of doors the map's tiles (`outdoor_statics`), in a room a hash of it.
pub(crate) fn shadows(g: &Game, layers: &[Layer], scene: &Scene, view: (i32, i32, i32, i32), statics: u64) -> Shadows {
    let (x0, y0, w, h) = (view.0, view.1, view.2.max(0), view.3.max(0));
    let origin = (x0, y0);
    let t = g.tile;
    let n = (w * h) as usize;
    let now = g.sim.now();
    let minute = now.hour() * 60 + now.minute();
    let casts = if scene.sun { sun_and_moon(minute, now.moon(), t) } else { Vec::new() };
    let mut sun: Vec<u8> = Vec::new();
    if !casts.is_empty() {
        sun = SPARE.with(|s| std::mem::take(&mut *s.borrow_mut()));
        sun.clear();
        sun.resize(n, 0);
    }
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
                let hash = layer_hash(l, cell);
                for (cast, level) in &casts {
                    let m = mask_of(cell, hash, cell_foot, *cast);
                    stamp(&m, foot, origin, (w, h), &mut sun, *level);
                }
            });
        }
    }
    let casting = scene.points.iter().any(|p| p.shadows);
    let lamps = if !casting || n == 0 { Vec::new() } else { point_hits(layers, &scene.points, t, (g.x, g.y), statics, !scene.sun) };
    Shadows { origin, w, h, sun, lamps }
}

/// The statics key out of doors: a hash of all the map's tiles, so that a change of the ground (a tree felled, a
/// wall built) casts the points' static shadows again. 0 when no point casts, as then nothing is kept.
pub(crate) fn outdoor_statics(g: &Game, scene: &Scene) -> u64 {
    if !scene.points.iter().any(|p| p.shadows) {
        return 0;
    }
    let map = &g.sim.world().map;
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for ty in 0..map.size() {
        for tx in 0..map.size() {
            h = (h ^ u64::from(map.get(world::Pos::new(tx, ty)) as u8)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    h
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

thread_local! {
    /// The hashes of the pictures that layers share, by their address; the weak handle keeps the address its own.
    static HASHES: RefCell<BTreeMap<usize, (Weak<art::Cell>, u64)>> = const { RefCell::new(BTreeMap::new()) };
}

/// The hash of the cell a layer draws (`hash_of`), worked out once for a picture the layer shares.
fn layer_hash(l: &Layer, cell: &art::Cell) -> u64 {
    let What::Sprite(shared, _, _) = &l.what else { return hash_of(cell) };
    HASHES.with(|m| {
        let mut m = m.borrow_mut();
        let at = Rc::as_ptr(shared) as usize;
        if let Some((_, h)) = m.get(&at) {
            return *h;
        }
        if m.len() >= HASH_LIMIT {
            m.retain(|_, (w, _)| w.strong_count() > 0);
            if m.len() >= HASH_LIMIT {
                m.clear();
            }
        }
        let h = hash_of(cell);
        m.insert(at, (Rc::downgrade(shared), h));
        h
    })
}

/// A cache of values by key that keeps the most recently used up to a number of bytes: when it is full, the entries
/// used longest ago go, one at a time, so a full cache never empties at once.
struct Lru<K, V> {
    entries: BTreeMap<K, (V, u64, usize)>,
    tick: u64,
    bytes: usize,
}

impl<K: Ord + Copy, V: Clone> Lru<K, V> {
    fn empty() -> Lru<K, V> {
        Lru { entries: BTreeMap::new(), tick: 0, bytes: 0 }
    }

    /// The value of `key`, made by `make` when it is not kept, its size given by `size`; the entry is marked as used
    /// now.
    fn get_or(&mut self, key: K, cap: usize, size: impl FnOnce(&V) -> usize, make: impl FnOnce() -> V) -> V {
        self.tick += 1;
        let tick = self.tick;
        if let Some(e) = self.entries.get_mut(&key) {
            e.1 = tick;
            return e.0.clone();
        }
        let v = make();
        let n = size(&v);
        while self.bytes + n > cap {
            let Some(old) = self.entries.iter().min_by_key(|(_, e)| e.1).map(|(k, _)| *k) else { break };
            if let Some(gone) = self.entries.remove(&old) {
                self.bytes -= gone.2;
            }
        }
        self.bytes += n;
        self.entries.insert(key, (v.clone(), tick, n));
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
    // An entry's own size is its mask and about a hundred bytes for the rest.
    MASKS.with(|cache| cache.borrow_mut().get_or(key, MASK_BYTES, |m| m.bits.len() + 100, || Rc::new(project(cell, foot, cast))))
}

/// Raises to `level` every pixel of the buffer (origin, `w` by `h`) under the mask, which is relative to the world
/// foot `foot`. What lies outside the buffer is dropped.
fn stamp(m: &Mask, foot: (i32, i32), origin: (i32, i32), (w, h): (i32, i32), sun: &mut [u8], level: u8) {
    let (left, top) = (foot.0 + m.x - origin.0, foot.1 + m.y - origin.1);
    let (i0, i1) = ((-left).max(0), (w - left).min(m.w));
    let (j0, j1) = ((-top).max(0), (h - top).min(m.h));
    if i0 >= i1 || j0 >= j1 {
        return;
    }
    for j in j0..j1 {
        let line = &m.bits[(j * m.w + i0) as usize..(j * m.w + i1) as usize];
        let at = ((top + j) * w + left + i0) as usize;
        for (d, &bit) in sun[at..at + line.len()].iter_mut().zip(line) {
            *d = (*d).max(if bit != 0 { level } else { 0 });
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

    /// Whether the point `k` of the scene's points is cut off from the world pixel (wx, wy). A point that casts no
    /// shadows is never hidden.
    pub(crate) fn lamp_hidden(&self, k: usize, wx: i32, wy: i32) -> bool {
        self.lamps.get(k).is_some_and(|l| l.hidden(wx, wy))
    }

    /// The shadow of the point `k` on the world row `wy`; none when nothing of it is there.
    pub(crate) fn lamp_row(&self, k: usize, wy: i32) -> Option<LampRow<'_>> {
        self.lamps.get(k)?.row(wy)
    }

    /// Whether the buffers are over the world rectangle `origin` (x, y) of `w` by `h`: then a pixel's index in
    /// the view is its index here.
    pub(crate) fn covers(&self, origin: (i32, i32), w: i32, h: i32) -> bool {
        self.origin == origin && self.w == w && self.h == h
    }

    /// The sun's levels of `len` pixels from index `start`; none when no sun shadow is cast at all (all level 0).
    pub(crate) fn sun_row(&self, start: usize, len: usize) -> Option<&[u8]> {
        self.sun.get(start..start + len)
    }
}

#[cfg(test)]
mod tests {
    use super::super::lights::lights;
    use super::super::sources::{outdoor_scene, Point};
    use super::*;
    use present::lighting::Light;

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

    /// A scene out of doors without a point light.
    fn open_air(g: &Game) -> Scene {
        outdoor_scene(g, &lights(g, (0, 0), (1, 1)))
    }

    /// A tree two pixels wide and twenty tall, its foot at the cell's pixel (1, 19), standing at world (x, base).
    fn tree(x: i32, base: i32) -> Layer {
        Layer { base, rank: 2, x, what: What::Sprite(Rc::new(art::Cell::filled(2, 20, 1)), 1, 19) }
    }

    const VIEW: (i32, i32, i32, i32) = (300, 300, 400, 200);

    #[test]
    fn a_tree_at_noon_casts_north() {
        let g = game_at(12);
        let sh = shadows(&g, &[tree(500, 400)], &open_air(&g), VIEW, 0);
        assert!((1..=9).any(|d| sh.sun_at(500, 400 - d) > 0), "the shadow lies north of the foot");
        assert_eq!(sh.sun_at(500, 403), 0, "nothing lies south of the foot at noon");
    }

    #[test]
    fn the_evening_shadow_falls_east() {
        // Half an hour before sunset the sun is low in the west, so the shadow runs east of the foot.
        let g = game_at(17);
        let sh = shadows(&g, &[tree(500, 400)], &open_air(&g), VIEW, 0);
        assert!((2..=20).any(|d| sh.sun_at(500 + d, 400) > 0), "the shadow lies east of the foot");
        assert!((-20..=-3).all(|d| sh.sun_at(500 + d, 400) == 0), "nothing lies west of the foot");
    }

    #[test]
    fn no_sun_shadow_at_night() {
        let g = game_at(23);
        assert!(stepped_sun(23 * 60).1.is_none(), "the sun is down at 23:00");
        let sh = shadows(&g, &[tree(500, 400)], &open_air(&g), VIEW, 0);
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
        let scene = open_air(&g);
        let one = shadows(&g, &[tree(500, 400)], &scene, VIEW, 0);
        let two = shadows(&g, &[tree(500, 400), tree(500, 400)], &scene, VIEW, 0);
        assert!(one.sun_at(500, 395) > 0, "the tree casts");
        for y in VIEW.1..VIEW.1 + VIEW.3 {
            for x in VIEW.0..VIEW.0 + VIEW.2 {
                assert_eq!(one.sun_at(x, y), two.sun_at(x, y), "two shadows over {x},{y} darken it once");
            }
        }
    }

    #[test]
    fn a_room_scene_has_no_sun_shadow() {
        let g = game_at(12);
        let room = Scene { sun: false, ..open_air(&g) };
        let sh = shadows(&g, &[tree(500, 400)], &room, VIEW, 0);
        assert!((300..700).all(|x| (300..500).all(|y| sh.sun_at(x, y) == 0)), "no sun and no moon indoors");
    }

    #[test]
    fn a_point_without_shadows_hides_nothing() {
        // A post lamp on tile (3, 11) at 16 pixels a tile, a wall past it on its line (see lamps.rs).
        let wall = Layer { base: 200, rank: 2, x: 108, what: What::Sprite(Rc::new(art::Cell::filled(16, 40, 1)), 8, 40) };
        let point = |shadows: bool| Point { x: 56, y: 184, h: 24, reach: 80, light: Light::default(), id: 5, shadows, cone: false };
        let mut g16 = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 16);
        clock_at(&mut g16, 23);
        let scene = |shadows: bool| Scene { level: [Light::default(); 5], points: vec![point(shadows)], windows: Vec::new(), sun: false, bounds: None };
        let view = (0, 0, 300, 300);
        let behind = |sh: &Shadows| (128..=134).any(|x| (202..=208).any(|y| sh.lamp_hidden(0, x, y)));
        let cast = shadows(&g16, std::slice::from_ref(&wall), &scene(true), view, 1);
        assert!(behind(&cast), "a point that casts is cut off behind the wall");
        let none = shadows(&g16, std::slice::from_ref(&wall), &scene(false), view, 1);
        assert!(!behind(&none), "a point without shadows is never hidden");
        assert!((0..300).all(|x| (0..300).all(|y| !none.lamp_hidden(0, x, y))), "nowhere");
    }
}
