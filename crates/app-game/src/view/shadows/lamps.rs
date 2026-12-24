//! The shadows of point lights (lamps, fires, candles, windows; decision 350, K12). A point's shadow is
//! height-aware: each pixel of a standing thing lands on the ground along the line from the point's head through
//! it, at H / (H - h) of its distance from the point, and a pixel at the head's height or above reaches the end of
//! the pool. The landings of a static thing are kept across frames; a moving figure or beast is landed again each
//! frame.

use super::super::layers::{overlaps, silhouette, Layer, What};
use super::super::sources::Point;
use super::layer_hash;
use std::cell::RefCell;
use std::collections::BTreeMap;

/// A point's shadow as the light map reads it: the bits over its pool box (`x0`, `y0`, `w` by `h`, world
/// pixels), bit i for the pixel i of the box, row by row. Empty for a point that casts none or past the first 32.
#[derive(Default)]
pub(crate) struct LampBits {
    geom: Geom,
    bits: Vec<u32>,
}

impl LampBits {
    /// Whether the point's light is cut off from the world pixel (wx, wy).
    pub(crate) fn hidden(&self, wx: i32, wy: i32) -> bool {
        !self.bits.is_empty() && self.geom.has(&self.bits, wx, wy)
    }

    /// The point's shadow on the world row `wy`; none when nothing of it is there.
    pub(crate) fn row(&self, wy: i32) -> Option<LampRow<'_>> {
        let g = &self.geom;
        (!self.bits.is_empty() && (g.y0..g.y0 + g.h).contains(&wy))
            .then(|| LampRow { bits: &self.bits, from: ((wy - g.y0) >> g.shift) * g.across(), x0: g.x0, w: g.w, shift: g.shift })
    }
}

/// A row of a point's shadow: `hidden` of its pixels without finding the row each time.
#[derive(Clone, Copy)]
pub(crate) struct LampRow<'a> {
    bits: &'a [u32],
    from: i32,
    x0: i32,
    w: i32,
    shift: u32,
}

impl LampRow<'_> {
    /// Whether the point's light is cut off from the row's world pixel `wx`.
    pub(crate) fn hidden(&self, wx: i32) -> bool {
        let dx = wx - self.x0;
        if dx < 0 || dx >= self.w {
            return false;
        }
        let i = (self.from + (dx >> self.shift)) as usize;
        self.bits[i / 32] & (1 << (i % 32)) != 0
    }
}

/// A pool box in world pixels.
#[derive(Clone, Copy, Default)]
struct Geom {
    x0: i32,
    y0: i32,
    w: i32,
    h: i32,
    /// A bit stands for a square of `1 << shift` world pixels each way (see `shift_of`).
    shift: u32,
}

/// The shift of the squares a pool is kept in at tile size `t`: 2 by 2 world pixels up to a tile of 32, 4 by 4 at 64,
/// so that the pool is as fine on the screen whatever the tile.
fn shift_of(t: i32) -> u32 {
    ((t / 16).max(2) as u32).ilog2()
}

impl Geom {
    /// How many bits a row of the pool has.
    fn across(&self) -> i32 {
        (self.w + (1 << self.shift) - 1) >> self.shift
    }

    /// The bits of a pool, one per square.
    fn cells(&self) -> usize {
        (self.across() * ((self.h + (1 << self.shift) - 1) >> self.shift)).max(0) as usize
    }

    /// The sides of the pool that the world pixel (x, y) lies beyond: 1 left, 2 right, 4 above, 8 below.
    fn side(&self, x: i32, y: i32) -> u8 {
        u8::from(x < self.x0) | (u8::from(x >= self.x0 + self.w) << 1) | (u8::from(y < self.y0) << 2) | (u8::from(y >= self.y0 + self.h) << 3)
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let (dx, dy) = (x - self.x0, y - self.y0);
        (dx >= 0 && dy >= 0 && dx < self.w && dy < self.h).then(|| ((dy >> self.shift) * self.across() + (dx >> self.shift)) as usize)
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

/// A point's pool across frames: the bits of the static things cast so far (a static thing is cast once, and
/// kept), each with its box in world pixels, so that the pool is not cast again for each frame.
struct PoolShade {
    geom: Geom,
    /// The statics key of the frame when its bits were cast, mixed with the point's id: a change of the ground
    /// (a tree felled) or of the room (a piece moved) casts the pool again.
    sig: u64,
    bits: Vec<u32>,
    stamped: BTreeMap<LKey, (i32, i32, i32, i32)>,
}

/// A static thing: its cell's hash and size, its foot in the cell, and its world foot.
type LKey = (u64, i32, i32, i32, i32, i32, i32);

/// A pool's key: the point's id, its ground point, its reach and head, and the tile size.
type PoolKey = (u64, i32, i32, i32, i32, i32);

thread_local! {
    // The pool shadows by point.
    static POOLS: RefCell<BTreeMap<PoolKey, PoolShade>> = RefCell::new(BTreeMap::new());
}

/// One point's pool of a frame: its index among the points, its key, its box and its static key.
struct Pool {
    k: usize,
    key: PoolKey,
    geom: Geom,
    sig: u64,
}

/// The points whose light a pixel of the view does not get, one `LampBits` per point of `points` (empty for a
/// point with `shadows` false or past the first 32 that cast). A standing thing hides a point's light where its
/// pixels land on the ground. A static thing is cast into the point's pool once; a moving one (a figure, a
/// beast) is cast each frame. In a room (`room`) the static things are the layers of rank 1 and below (the
/// furniture and the back wall), and everything above them moves. A point's own picture casts nothing from its
/// own light. The pool is cast again when `statics` changes (the tiles outdoors, the room's hash indoors).
pub(crate) fn point_hits(layers: &[Layer], points: &[Point], t: i32, near: (i32, i32), statics: u64, room: bool) -> Vec<LampBits> {
    let mut out: Vec<LampBits> = points.iter().map(|_| LampBits::default()).collect();
    if t <= 1 || points.is_empty() {
        return out;
    }
    // The pool of each of the first 32 points that cast shadows. A window's light falls south of its wall only,
    // so its pool is the half box below it.
    let pools: Vec<Pool> = points
        .iter()
        .enumerate()
        .filter(|(_, p)| p.shadows)
        .take(32)
        .map(|(k, p)| {
            let shift = shift_of(t);
            let geom = if p.cone {
                Geom { x0: p.x - p.reach, y0: p.y, w: 2 * p.reach, h: p.reach, shift }
            } else {
                Geom { x0: p.x - p.reach, y0: p.y - p.reach, w: 2 * p.reach, h: 2 * p.reach, shift }
            };
            let key = (p.id, p.x, p.y, p.reach, p.h, t);
            Pool { k, key, geom, sig: statics.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ p.id }
        })
        .collect();
    // The layers over some pool, once: static ones with their keys, moving ones apart.
    let mut fixed: Vec<(usize, LKey, (i32, i32, i32, i32))> = Vec::new();
    let mut movers: Vec<usize> = Vec::new();
    for (li, l) in layers.iter().enumerate() {
        let b = l.bounds(t);
        if !pools.iter().any(|p| overlaps((p.geom.x0, p.geom.y0, p.geom.w, p.geom.h), b)) {
            continue;
        }
        if matches!(l.what, What::Person(..) | What::Beast(..)) || (room && l.rank > 1) {
            movers.push(li);
        } else if let Some(key) = silhouette(l, t, |cell, cf| (layer_hash(l, cell), cell.w, cell.h, cf.0, cf.1, l.x, l.base)) {
            fixed.push((li, key, b));
        }
    }
    POOLS.with(|pools_cell| {
        let mut shades = pools_cell.borrow_mut();
        // The pools nearest the player first. One pool's static build is made a frame: the others light without
        // their static shadows until their turn, which reads better than a lamp held dark while it waits.
        let mut order: Vec<usize> = (0..pools.len()).collect();
        order.sort_by_key(|&j| {
            let p = &points[pools[j].k];
            let (dx, dy) = (i64::from(p.x - near.0), i64::from(p.y - near.1));
            dx * dx + dy * dy
        });
        let mut budget = 1u32;
        for &j in &order {
            let pool = &pools[j];
            let p = &points[pool.k];
            let (head, height, geom) = ((p.x, p.y), p.h, pool.geom);
            let pool_box = (geom.x0, geom.y0, geom.w, geom.h);
            let tile = (p.x.div_euclid(t), p.y.div_euclid(t));
            // A point's own picture casts nothing from its own light: outdoors the thing on its tile, in a room the
            // standing piece its head is in (the hearth round its flame, the table under its candles, the wall of a
            // window); a person in front of a fire still casts.
            let inside = |l: &Layer| {
                let (bx, by, bw, bh) = l.bounds(t);
                (bx..bx + bw).contains(&p.x) && (by..by + bh).contains(&(p.y - p.h))
            };
            let own = |l: &Layer| if room { l.rank <= 1 && inside(l) } else { (l.x.div_euclid(t), (l.base - 1).div_euclid(t)) == tile };
            let shade = shades.entry(pool.key).or_insert_with(|| PoolShade {
                geom,
                sig: 0,
                bits: vec![0; (geom.cells() + 31) / 32],
                stamped: BTreeMap::new(),
            });
            if shade.sig != pool.sig {
                shade.sig = pool.sig;
                shade.bits.iter_mut().for_each(|b| *b = 0);
                shade.stamped.clear();
            }
            let here: Vec<&(usize, LKey, (i32, i32, i32, i32))> =
                fixed.iter().filter(|(li, _, b)| overlaps(pool_box, *b) && !own(&layers[*li])).collect();
            let pending = here.iter().any(|&&(_, key, _)| !shade.stamped.contains_key(&key));
            if pending && budget > 0 {
                budget -= 1;
                for &&(li, key, b) in &here {
                    if shade.stamped.contains_key(&key) {
                        continue;
                    }
                    cast_outline(&layers[li], t, head, height, &shade.geom, &mut shade.bits);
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
                cast_outline(l, t, head, height, &shade.geom, &mut bits);
            }
            out[pool.k] = LampBits { geom: shade.geom, bits };
        }
    });
    out
}

/// Casts a layer's outline into a pool, as the light of a point whose head is at `lamp` (ground x, y) and `height`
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

/// Where the light of a point whose head is at `lamp` (ground x, y) and `height` above the ground, through a point
/// `q` on the ground `h` pixels below the head's height, lands on the ground: at `height / (height - h)` of its
/// distance from the point. A point at or past the head's height reaches far, to the end of the pool, which is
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

#[cfg(test)]
mod tests {
    use super::*;
    use present::lighting::Light;
    use std::rc::Rc;

    /// A post lamp on tile (3, 11) at 16 pixels a tile: its head 24 pixels up, over the ground at (56, 184).
    fn post(shadows: bool) -> Point {
        Point { x: 3 * 16 + 8, y: 11 * 16 + 8, h: 24, reach: 5 * 16, light: Light::default(), id: 7, shadows, cone: false }
    }

    /// A wall 16 pixels wide and 40 high, its foot on the ground line 200 at x 108.
    fn wall(rank: u8) -> Layer {
        Layer { base: 200, rank, x: 108, what: What::Sprite(Rc::new(art::Cell::filled(16, 40, 1)), 8, 40) }
    }

    /// A low fence 16 pixels wide and 4 high, its foot on the ground line 200 at x 108.
    fn fence() -> Layer {
        Layer { base: 200, rank: 2, x: 108, what: What::Sprite(Rc::new(art::Cell::filled(16, 4, 1)), 8, 4) }
    }

    /// Whether the pixels of the wall's shadow, past it on the point's line and inside its reach (the pool spans
    /// x -24 to 136), are hidden.
    fn shaded(bits: &LampBits) -> bool {
        (128..=134).any(|x| (202..=208).any(|y| bits.hidden(x, y)))
    }

    #[test]
    fn a_wall_blocks_lamp_light_by_its_shape() {
        let bits = point_hits(&[wall(2)], &[post(true)], 16, (0, 0), 1, false);
        let at = |x: i32, y: i32| bits[0].hidden(x, y);
        // The lamp's line through the wall's middle, past the wall: its shadow.
        assert!(shaded(&bits[0]), "the ground past the wall, on the lamp's line, is shaded");
        // Forty pixels to the side of that line: the lamp reaches it.
        assert!(!at(130, 168), "the ground beside the wall's shadow is lit");
        assert!(!at(50, 190), "the ground near the lamp is lit");
    }

    #[test]
    fn a_low_fence_casts_a_short_lamp_shadow() {
        let bits = point_hits(&[fence()], &[post(true)], 16, (0, 0), 1, false);
        let at = |x: i32, y: i32| bits[0].hidden(x, y);
        // A fence four pixels high lands within a fifth of its distance from the lamp.
        assert!((110..=118).any(|x| (200..=205).any(|y| at(x, y))), "the fence's shadow falls just past it");
        assert!(!at(160, 216), "and no further: at twice the distance the ground is lit");
    }

    #[test]
    fn a_room_static_cache_is_keyed_by_statics() {
        // In a room the layers of rank 1 are cast once and kept for as long as the statics key stays.
        let lit = [post(true)];
        let first = point_hits(&[wall(1)], &lit, 16, (0, 0), 11, true);
        assert!(shaded(&first[0]), "the furniture shades the floor");
        // The piece is gone from the list but the key is the same: the cast stays (cached).
        let kept = point_hits(&[], &lit, 16, (0, 0), 11, true);
        assert!(shaded(&kept[0]), "the same statics key keeps the cached cast");
        // Another key (the room changed): the pool is cast again, from the list as it is now.
        let cleared = point_hits(&[], &lit, 16, (0, 0), 12, true);
        assert!(!shaded(&cleared[0]), "a new statics key casts the pool again");
        // A mover of a room (rank 3) is never kept: gone from the list, gone from the shadow.
        let moving = point_hits(&[wall(3)], &lit, 16, (0, 0), 12, true);
        assert!(shaded(&moving[0]), "a mover casts each frame");
        let gone = point_hits(&[], &lit, 16, (0, 0), 12, true);
        assert!(!shaded(&gone[0]), "and leaves no trace in the cache");
    }
}
