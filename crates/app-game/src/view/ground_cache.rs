//! Ground in chunks: 16 by 16 tiles, each chunk drawn once into one cell from the art's ground and kept, so
//! the ground in view is a few pictures, not a few hundred. The key holds what the picture shows: the chunk,
//! the tile size, the season, the wear level of each tile and the kind of each tile. At most 64 chunks are kept;
//! when full the oldest is dropped. Water and bridges are drawn as flat water (the view animates them over the
//! chunk); standing tiles are drawn as the grass they stand on.

use super::trees::{mix, season_index};
use crate::game::Game;
use art::ground::{self, Ground};
use present::palette as p;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use world::{Pos, Tile};

/// Tiles along a chunk's side.
pub(crate) const SIDE: i32 = 16;
/// Most chunks kept.
const LIMIT: usize = 64;

/// Chunk x, chunk y, tile size, season, the hash of the wear levels and the hash of the tile kinds.
pub(crate) type Key = (i32, i32, i32, u8, u64, u64);

struct Store {
    cells: BTreeMap<Key, (u64, Rc<art::Cell>)>,
    next: u64,
}

thread_local! {
    static STORE: RefCell<Store> = const { RefCell::new(Store { cells: BTreeMap::new(), next: 0 }) };
}

/// The picture for `key`, drawn by `draw` the first time it is asked for.
pub(crate) fn cached(key: Key, draw: impl FnOnce() -> art::Cell) -> Rc<art::Cell> {
    STORE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some((_, cell)) = s.cells.get(&key) {
            return cell.clone();
        }
        if s.cells.len() >= LIMIT {
            if let Some(oldest) = s.cells.iter().min_by_key(|(_, v)| v.0).map(|(k, _)| *k) {
                s.cells.remove(&oldest);
            }
        }
        let cell = Rc::new(draw());
        let age = s.next;
        s.next += 1;
        s.cells.insert(key, (age, cell.clone()));
        cell
    })
}

/// What a chunk is drawn from: the world seed and the tile kinds and wear of its tiles, row by row from the
/// chunk's top left. Tiles outside the map are grass that nobody has walked on.
pub(crate) struct Source {
    pub seed: u64,
    pub tiles: Vec<Tile>,
    pub wear: Vec<u8>,
}

/// The wear level of a tile: 0 clean, 1 from 24, 2 from 64, 3 from 128. The thresholds are the ones `ground::wear`
/// draws at, so a chunk is redrawn exactly when one of them is crossed.
fn level(w: u8) -> u8 {
    match w {
        0..=23 => 0,
        24..=63 => 1,
        64..=127 => 2,
        _ => 3,
    }
}

/// A 64-bit hash of a sequence of bytes.
fn fold(vals: impl Iterator<Item = u8>) -> u64 {
    vals.fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ v as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The ground of the chunk (cx, cy) at tile size `t`, from the game's world, drawn once per key.
pub(crate) fn chunk(g: &Game, cx: i32, cy: i32, t: i32) -> Rc<art::Cell> {
    let world = g.sim.world();
    let mut src = Source { seed: world.params.seed, tiles: Vec::new(), wear: Vec::new() };
    for dy in 0..SIDE {
        for dx in 0..SIDE {
            let p = Pos::new(cx * SIDE + dx, cy * SIDE + dy);
            let (tile, wear) = if world.map.contains(p) { (world.map.get(p), g.sim.wear(p)) } else { (Tile::Grass, 0) };
            src.tiles.push(tile);
            src.wear.push(wear);
        }
    }
    let season = season_index(g.sim.now().season());
    let key = (cx, cy, t, season, fold(src.wear.iter().map(|&w| level(w))), fold(src.tiles.iter().map(|&k| k as u8)));
    cached(key, || draw(&src, cx, cy, t, season))
}

/// The picture of a chunk: each tile drawn from its kind, seeded by its position, then seasoned and worn.
pub(crate) fn draw(src: &Source, cx: i32, cy: i32, t: i32, season: u8) -> art::Cell {
    let mut out = art::Cell::new(SIDE * t, SIDE * t);
    for (i, (&tile, &wear)) in src.tiles.iter().zip(src.wear.iter()).enumerate() {
        let (dx, dy) = (i as i32 % SIDE, i as i32 / SIDE);
        let p = Pos::new(cx * SIDE + dx, cy * SIDE + dy);
        let seed = mix(src.seed, p.x, p.y);
        out.blit(&tile_cell(tile, seed, t, season, wear), dx * t, dy * t);
    }
    out
}

/// One tile of ground at size `t`.
fn tile_cell(tile: Tile, seed: u64, t: i32, season: u8, wear: u8) -> art::Cell {
    let kind = match tile {
        Tile::Grass | Tile::Tuft | Tile::Gate => Ground::Grass,
        Tile::Dirt | Tile::GateOpen => Ground::Soil,
        Tile::Path => Ground::Road,
        Tile::Field => Ground::Field,
        _ => {
            let colour = if matches!(tile, Tile::Water | Tile::Bridge) { p::WATER } else { p::GRASS };
            return art::Cell::filled(t, t, colour);
        }
    };
    let mut c = ground::draw(kind, seed, t);
    ground::season(&mut c, kind, season, seed);
    ground::wear(&mut c, kind, wear, seed);
    c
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
        let src = |wear: u8| Source { seed: 1, tiles: vec![Tile::Grass; 256], wear: vec![wear; 256] };
        let bare = |wear: u8| draw(&src(wear), 0, 0, 16, 1).count(p::DIRT);
        let (a, b, c, d) = (bare(0), bare(30), bare(70), bare(200));
        assert!(a < b && b < c && c < d, "bare ground by wear: {a} {b} {c} {d}");
    }
}
