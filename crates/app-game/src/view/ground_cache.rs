//! Ground in chunks: 16 by 16 tiles, each chunk drawn once into one cell from the art's ground and kept, so
//! the ground in view is a few pictures, not a few hundred. The key holds what the picture shows: the chunk,
//! the tile size, the season, the wear level and the ground of each tile and of the ring round the chunk. The
//! kept chunks hold at most `BYTES` of pixels; when full those used longest ago are dropped. Water, roads and
//! bridges are part of the picture; the view only moves the light on the water over it.

use super::trees::season_index;
use crate::game::Game;
use art::ground::{self, Around, Mat};
use present::palette as p;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use world::{Map, Pos, Tile};

/// Tiles along a chunk's side.
pub(crate) const SIDE: i32 = 16;
/// The most pixels kept, in bytes: 32 chunks at a tile of 64 (a view takes 9), 128 at a tile of 32.
const BYTES: usize = 32 << 20;

/// Chunk x, chunk y, tile size, season, the hash of the wear levels and the hash of the tile kinds.
pub(crate) type Key = (i32, i32, i32, u8, u64, u64);

struct Store {
    cells: BTreeMap<Key, (u64, Rc<art::Cell>)>,
    next: u64,
    bytes: usize,
}

thread_local! {
    static STORE: RefCell<Store> = const { RefCell::new(Store { cells: BTreeMap::new(), next: 0, bytes: 0 }) };
}

/// The picture for `key`, drawn by `draw` the first time it is asked for.
pub(crate) fn cached(key: Key, draw: impl FnOnce() -> art::Cell) -> Rc<art::Cell> {
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        let age = s.next;
        s.next += 1;
        if let Some(entry) = s.cells.get_mut(&key) {
            entry.0 = age;
            return entry.1.clone();
        }
        let cell = Rc::new(draw());
        while s.bytes + cell.px.len() > BYTES {
            let Some(oldest) = s.cells.iter().min_by_key(|(_, v)| v.0).map(|(k, _)| *k) else { break };
            if let Some((_, gone)) = s.cells.remove(&oldest) {
                s.bytes -= gone.px.len();
            }
        }
        s.bytes += cell.px.len();
        s.cells.insert(key, (age, cell.clone()));
        cell
    })
}

/// What a chunk is drawn from: the world seed and the ground and wear level of its tiles and of the ring of
/// tiles round them, row by row from one tile north west of the chunk. Outside the map lies grass that nobody
/// has walked on.
pub(crate) struct Source {
    pub seed: u64,
    pub mats: Vec<Mat>,
    pub wear: Vec<u8>,
}

/// Tiles along the side of a source: the chunk and one tile more on each side.
const RING: i32 = SIDE + 2;

/// The wear level of a tile: 0 clean, 1 from 24, 2 from 64, 3 from 128. A chunk is redrawn exactly when a
/// level changes, and is drawn from the level's own wear (`WORN`), not from the count.
fn level(w: u8) -> u8 {
    match w {
        0..=23 => 0,
        24..=63 => 1,
        64..=127 => 2,
        _ => 3,
    }
}

/// The wear a level is drawn with.
const WORN: [u8; 4] = [0, 44, 84, 200];

/// A 64-bit hash of a sequence of bytes.
fn fold(vals: impl Iterator<Item = u8>) -> u64 {
    vals.fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ v as u64).wrapping_mul(0x0100_0000_01b3))
}

/// What the ground is on the tile at `q`. A thing that stands (a stall, the well, a rock) stands on the road
/// when three of its sides are road, else on grass.
pub(crate) fn mat_of(map: &Map, q: Pos) -> Mat {
    if !map.contains(q) {
        return Mat::Grass;
    }
    match map.get(q) {
        Tile::Tuft => Mat::Tuft,
        Tile::Dirt | Tile::GateOpen => Mat::Soil,
        Tile::Path => Mat::Road,
        Tile::Water => Mat::Water,
        Tile::Bridge => Mat::Bridge,
        Tile::Field => Mat::Field,
        Tile::Door => Mat::Door,
        Tile::Stall | Tile::Well | Tile::Rock => {
            let paved = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|&&(dx, dy)| {
                let n = Pos::new(q.x + dx, q.y + dy);
                map.contains(n) && map.get(n) == Tile::Path
            });
            if paved.count() >= 3 {
                Mat::Road
            } else {
                Mat::Grass
            }
        }
        _ => Mat::Grass,
    }
}

/// The ground of the chunk (cx, cy) at tile size `t`, from the game's world, drawn once per key.
pub(crate) fn chunk(g: &Game, cx: i32, cy: i32, t: i32) -> Rc<art::Cell> {
    let world = g.sim.world();
    let mut src = Source { seed: world.params.seed, mats: Vec::new(), wear: Vec::new() };
    for dy in -1..=SIDE {
        for dx in -1..=SIDE {
            let p = Pos::new(cx * SIDE + dx, cy * SIDE + dy);
            src.mats.push(mat_of(&world.map, p));
            src.wear.push(if world.map.contains(p) { level(g.sim.wear(p)) } else { 0 });
        }
    }
    let season = season_index(g.sim.now().season());
    let key = (cx, cy, t, season, fold(src.wear.iter().copied()), fold(src.mats.iter().map(|&k| k as u8)));
    cached(key, || draw(&src, cx, cy, t, season))
}

/// The picture of a chunk: each tile drawn knowing its neighbours and its place in the world.
pub(crate) fn draw(src: &Source, cx: i32, cy: i32, t: i32, season: u8) -> art::Cell {
    let mut out = art::Cell::new(SIDE * t, SIDE * t);
    for dy in 0..SIDE {
        for dx in 0..SIDE {
            let mut around = Around::default();
            for j in 0..3 {
                for i in 0..3 {
                    let at = ((dy + j) * RING + dx + i) as usize;
                    around.mat[(j * 3 + i) as usize] = src.mats[at];
                    around.wear[(j * 3 + i) as usize] = WORN[src.wear[at] as usize & 3];
                }
            }
            let cell = ground::patch(&around, src.seed, (cx * SIDE + dx, cy * SIDE + dy), t, season);
            out.blit(&cell, dx * t, dy * t);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunk_is_drawn_once_per_key() {
        let mut drawn = 0;
        let key = (1, 2, 16, 0, 0, 0);
        let a = cached(key, || {
            drawn += 1;
            art::Cell::new(2, 2)
        });
        let b = cached(key, || unreachable!("drawn twice"));
        assert_eq!(drawn, 1);
        assert!(Rc::ptr_eq(&a, &b));
        let c = cached((1, 2, 16, 1, 0, 0), || {
            drawn += 1;
            art::Cell::new(2, 2)
        });
        assert_eq!(drawn, 2, "another season is another key");
        assert!(!Rc::ptr_eq(&a, &c));
    }

    #[test]
    fn more_wear_shows_more_bare_ground() {
        let n = (RING * RING) as usize;
        let src = |wear: u8| Source { seed: 1, mats: vec![Mat::Grass; n], wear: vec![level(wear); n] };
        let bare = |wear: u8| draw(&src(wear), 0, 0, 16, 1).count(p::DIRT);
        let (a, b, c, d) = (bare(0), bare(30), bare(70), bare(200));
        assert!(a < b && b < c && c < d, "bare ground by wear: {a} {b} {c} {d}");
    }
}
