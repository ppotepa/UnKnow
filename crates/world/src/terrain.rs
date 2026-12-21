//! Terrain that changes while the game runs: checked edits, a revision per
//! chunk, and trees that have a size, a yield and regrow over days.
//!
//! The map stays a plain `Map`. `Terrain` wraps it and is the only door for
//! changes, so every change bumps the revision of the chunk it touches and a
//! route can be checked against the revisions it was planned under.
//! Everything here is integer and deterministic.

use crate::{Map, Pos, Tile};
use kernel::hash::Hash64;

/// Tiles along one side of a chunk.
pub const CHUNK: i32 = 16;
/// Days a tree needs to grow one size step. A sapling is mature after 4 steps.
pub const DAYS_PER_SIZE: u32 = 3;
/// The size of a mature tree.
pub const MATURE: u8 = 4;
/// Trees of this size and above block walking.
const BLOCKING: u8 = 2;
/// Wood units by tree size.
const YIELD: [u16; 5] = [0, 0, 2, 4, 8];

/// A revision number.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct Rev(pub u32);

/// One change to the terrain.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edit {
    /// Cut a mature tree. The tile becomes dirt.
    Fell(Pos),
    /// Remove a sapling or a placed obstacle. The tile becomes dirt.
    Clear(Pos),
    /// Lay a path on open ground.
    Road(Pos),
    /// Put an obstacle (a tree tile with no tree record) on open ground.
    Block(Pos),
    /// Plant a sapling on open ground.
    Plant(Pos),
    /// Swing a gate: shut becomes open and open becomes shut.
    Swing(Pos),
}

/// Why an edit was refused. A refused edit changes nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refuse {
    OutOfMap,
    NotTree,
    NotClear,
    Occupied,
    Same,
}

/// A tree with a size from 0 (sapling) to 4 (mature).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tree {
    pub pos: Pos,
    pub size: u8,
    /// The day it was planted. Size follows from the days elapsed since.
    pub planted: u32,
}

/// The chunk revisions a route crossed, sorted by chunk index.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Stamp {
    revs: Vec<(u32, u32)>,
}

/// A map that can be edited, with revisions and trees.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Terrain {
    map: Map,
    per_side: i32,
    revs: Vec<u32>,
    total: u32,
    trees: Vec<Tree>,
}

fn open_ground(t: Tile) -> bool {
    matches!(t, Tile::Grass | Tile::Tuft | Tile::Dirt)
}

const ALL: [Tile; 18] = [
    Tile::Grass, Tile::Tuft, Tile::Dirt, Tile::Path, Tile::Water, Tile::Tree, Tile::Rock, Tile::Field,
    Tile::Fence, Tile::Wall, Tile::Roof, Tile::Door, Tile::Well, Tile::Stall, Tile::Bridge, Tile::Gate, Tile::GateOpen,
    Tile::Lamp,
];

impl Terrain {
    /// Every `Tile::Tree` of the map becomes a mature tree.
    pub fn new(map: Map) -> Terrain {
        let per_side = (map.size() + CHUNK - 1) / CHUNK;
        let mut trees = Vec::new();
        for y in 0..map.size() {
            for x in 0..map.size() {
                let pos = Pos::new(x, y);
                if map.get(pos) == Tile::Tree {
                    trees.push(Tree { pos, size: MATURE, planted: 0 });
                }
            }
        }
        // Rows are scanned in (y, x) order; trees are kept sorted by (x, y) Pos order.
        trees.sort_by_key(|t| t.pos);
        Terrain { map, per_side, revs: vec![0; (per_side * per_side) as usize], total: 0, trees }
    }

    pub fn map(&self) -> &Map {
        &self.map
    }

    pub fn trees(&self) -> &[Tree] {
        &self.trees
    }

    fn chunk_index(&self, p: Pos) -> Option<usize> {
        if !self.map.contains(p) {
            return None;
        }
        Some(((p.y / CHUNK) * self.per_side + p.x / CHUNK) as usize)
    }

    fn tree_at(&self, p: Pos) -> Result<usize, usize> {
        self.trees.binary_search_by_key(&p, |t| t.pos)
    }

    fn bump(&mut self, p: Pos) -> Rev {
        if let Some(i) = self.chunk_index(p) {
            self.revs[i] += 1;
        }
        self.total += 1;
        Rev(self.total)
    }

    /// Applies one edit, bumping the revision of the chunk it touches.
    pub fn apply(&mut self, e: Edit, day: u32) -> Result<Rev, Refuse> {
        let p = match e {
            Edit::Fell(p) | Edit::Clear(p) | Edit::Road(p) | Edit::Block(p) | Edit::Plant(p) | Edit::Swing(p) => p,
        };
        if !self.map.contains(p) {
            return Err(Refuse::OutOfMap);
        }
        let tile = self.map.get(p);
        let found = self.tree_at(p);
        match e {
            Edit::Fell(_) => match found {
                Ok(i) if self.trees[i].size == MATURE => {
                    self.trees.remove(i);
                    self.map.set(p, Tile::Dirt);
                }
                _ => return Err(Refuse::NotTree),
            },
            Edit::Clear(_) => match found {
                Ok(i) if self.trees[i].size < MATURE => {
                    self.trees.remove(i);
                    self.map.set(p, Tile::Dirt);
                }
                Ok(_) => return Err(Refuse::NotClear),
                Err(_) if tile == Tile::Tree => self.map.set(p, Tile::Dirt),
                Err(_) if tile.walkable() => return Err(Refuse::Same),
                Err(_) => return Err(Refuse::NotClear),
            },
            Edit::Road(_) => {
                if found.is_ok() {
                    return Err(Refuse::Occupied);
                }
                if tile == Tile::Path {
                    return Err(Refuse::Same);
                }
                if !open_ground(tile) {
                    return Err(Refuse::NotClear);
                }
                self.map.set(p, Tile::Path);
            }
            Edit::Block(_) => {
                if found.is_ok() {
                    return Err(Refuse::Occupied);
                }
                if tile == Tile::Tree {
                    return Err(Refuse::Same);
                }
                if !(open_ground(tile) || tile == Tile::Path || tile == Tile::Field) {
                    return Err(Refuse::NotClear);
                }
                self.map.set(p, Tile::Tree);
            }
            Edit::Swing(_) => match tile {
                Tile::Gate => self.map.set(p, Tile::GateOpen),
                Tile::GateOpen => self.map.set(p, Tile::Gate),
                _ => return Err(Refuse::NotClear),
            },
            Edit::Plant(_) => {
                if found.is_ok() {
                    return Err(Refuse::Occupied);
                }
                if !open_ground(tile) {
                    return Err(Refuse::NotClear);
                }
                let at = found.unwrap_err();
                self.trees.insert(at, Tree { pos: p, size: 0, planted: day });
            }
        }
        Ok(self.bump(p))
    }

    /// Wood units a tree at `p` would give, 0 if there is none.
    pub fn yield_of(&self, p: Pos) -> u16 {
        match self.tree_at(p) {
            Ok(i) => YIELD[self.trees[i].size as usize],
            Err(_) => 0,
        }
    }

    /// Grows every tree to the size its age allows on `day`. Returns the
    /// tiles whose walkability changed. Without elapsed days nothing happens.
    pub fn grow(&mut self, day: u32) -> Vec<Pos> {
        let mut changed = Vec::new();
        for i in 0..self.trees.len() {
            let t = self.trees[i];
            let size = ((day.saturating_sub(t.planted) / DAYS_PER_SIZE).min(MATURE as u32)) as u8;
            if size <= t.size {
                continue;
            }
            self.trees[i].size = size;
            if t.size < BLOCKING && size >= BLOCKING {
                self.map.set(t.pos, Tile::Tree);
                self.bump(t.pos);
                changed.push(t.pos);
            }
        }
        changed
    }

    pub fn chunk_rev(&self, p: Pos) -> u32 {
        self.chunk_index(p).map_or(0, |i| self.revs[i])
    }

    /// The total number of applied changes.
    pub fn rev(&self) -> u32 {
        self.total
    }

    /// The chunk revisions a route crossed.
    pub fn stamp(&self, path: &[Pos]) -> Stamp {
        let mut revs: Vec<(u32, u32)> =
            path.iter().filter_map(|&p| self.chunk_index(p).map(|i| (i as u32, self.revs[i]))).collect();
        revs.sort_unstable();
        revs.dedup();
        Stamp { revs }
    }

    /// True when no chunk the stamp names has changed since.
    pub fn still_valid(&self, s: &Stamp) -> bool {
        s.revs.iter().all(|&(i, r)| self.revs.get(i as usize) == Some(&r))
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.bytes(b"terrain").i32(self.map.size()).u32(self.total);
        for &r in &self.revs {
            h.u32(r);
        }
        for y in 0..self.map.size() {
            for x in 0..self.map.size() {
                h.u8(self.map.get(Pos::new(x, y)) as u8);
            }
        }
        h.u64(self.trees.len() as u64);
        for t in &self.trees {
            h.i32(t.pos.x).i32(t.pos.y).u8(t.size).u32(t.planted);
        }
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&(self.map.size() as u16).to_le_bytes());
        out.extend_from_slice(&self.total.to_le_bytes());
        for &r in &self.revs {
            out.extend_from_slice(&r.to_le_bytes());
        }
        for y in 0..self.map.size() {
            for x in 0..self.map.size() {
                out.push(self.map.get(Pos::new(x, y)) as u8);
            }
        }
        out.extend_from_slice(&(self.trees.len() as u32).to_le_bytes());
        for t in &self.trees {
            out.extend_from_slice(&(t.pos.x as u16).to_le_bytes());
            out.extend_from_slice(&(t.pos.y as u16).to_le_bytes());
            out.push(t.size);
            out.extend_from_slice(&t.planted.to_le_bytes());
        }
    }

    /// Reads what `encode` wrote. Anything malformed gives `None`.
    pub fn decode(b: &[u8]) -> Option<Terrain> {
        let mut at = 0usize;
        let mut take = |n: usize| -> Option<&[u8]> {
            let s = b.get(at..at.checked_add(n)?)?;
            at += n;
            Some(s)
        };
        let size = u16::from_le_bytes(take(2)?.try_into().ok()?);
        let total = u32::from_le_bytes(take(4)?.try_into().ok()?);
        let per_side = (size as i32 + CHUNK - 1) / CHUNK;
        let mut revs = Vec::new();
        for _ in 0..per_side * per_side {
            revs.push(u32::from_le_bytes(take(4)?.try_into().ok()?));
        }
        let mut map = Map::new(size, Tile::Grass);
        let tiles = take(size as usize * size as usize)?;
        for (i, &t) in tiles.iter().enumerate() {
            let tile = *ALL.get(t as usize)?;
            map.set(Pos::new(i as i32 % size as i32, i as i32 / size as i32), tile);
        }
        let n = u32::from_le_bytes(take(4)?.try_into().ok()?);
        let mut trees: Vec<Tree> = Vec::new();
        for _ in 0..n {
            let x = u16::from_le_bytes(take(2)?.try_into().ok()?) as i32;
            let y = u16::from_le_bytes(take(2)?.try_into().ok()?) as i32;
            let tsize = take(1)?[0];
            let planted = u32::from_le_bytes(take(4)?.try_into().ok()?);
            let pos = Pos::new(x, y);
            if tsize > MATURE || !map.contains(pos) || trees.last().is_some_and(|l| l.pos >= pos) {
                return None;
            }
            trees.push(Tree { pos, size: tsize, planted });
        }
        if at != b.len() {
            return None;
        }
        Some(Terrain { map, per_side, revs, total, trees })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn forest() -> Terrain {
        let mut m = Map::new(40, Tile::Grass);
        m.set(Pos::new(5, 5), Tile::Tree);
        m.set(Pos::new(20, 5), Tile::Tree);
        Terrain::new(m)
    }

    #[test]
    fn felling_a_mature_tree_opens_the_tile_and_bumps_one_chunk() {
        let mut t = forest();
        let p = Pos::new(5, 5);
        assert_eq!(t.yield_of(p), 8);
        assert!(!t.map().walkable(p));
        let before_other = t.chunk_rev(Pos::new(20, 5));
        assert_eq!(t.apply(Edit::Fell(p), 1), Ok(Rev(1)));
        assert!(t.map().walkable(p));
        assert_eq!(t.chunk_rev(p), 1);
        assert_eq!(t.chunk_rev(Pos::new(20, 5)), before_other);
        assert_eq!(t.chunk_rev(Pos::new(39, 39)), 0);
        assert_eq!(t.yield_of(p), 0);
        let snap = t.clone();
        assert_eq!(t.apply(Edit::Fell(Pos::new(6, 6)), 1), Err(Refuse::NotTree));
        assert_eq!(t.apply(Edit::Fell(Pos::new(99, 0)), 1), Err(Refuse::OutOfMap));
        assert_eq!(t, snap);
    }

    #[test]
    fn other_edits_are_checked() {
        let mut t = forest();
        assert_eq!(t.apply(Edit::Road(Pos::new(1, 1)), 0), Ok(Rev(1)));
        assert_eq!(t.apply(Edit::Road(Pos::new(1, 1)), 0), Err(Refuse::Same));
        assert_eq!(t.apply(Edit::Road(Pos::new(5, 5)), 0), Err(Refuse::Occupied));
        assert_eq!(t.apply(Edit::Block(Pos::new(2, 2)), 0), Ok(Rev(2)));
        assert!(!t.map().walkable(Pos::new(2, 2)));
        assert_eq!(t.apply(Edit::Fell(Pos::new(2, 2)), 0), Err(Refuse::NotTree));
        assert_eq!(t.apply(Edit::Clear(Pos::new(2, 2)), 0), Ok(Rev(3)));
        assert_eq!(t.apply(Edit::Clear(Pos::new(2, 2)), 0), Err(Refuse::Same));
        assert_eq!(t.apply(Edit::Plant(Pos::new(5, 5)), 0), Err(Refuse::Occupied));
    }

    #[test]
    fn a_sapling_matures_after_the_stated_days() {
        let mut t = forest();
        let p = Pos::new(8, 8);
        t.apply(Edit::Plant(p), 10).unwrap();
        assert_eq!(t.yield_of(p), 0);
        assert!(t.grow(10).is_empty());
        let changed = t.grow(10 + DAYS_PER_SIZE * 2);
        assert_eq!(changed, vec![p]);
        assert!(!t.map().walkable(p));
        let snap = t.clone();
        assert!(t.grow(10 + DAYS_PER_SIZE * 2).is_empty());
        assert_eq!(t, snap);
        t.grow(10 + DAYS_PER_SIZE * 4 - 1);
        assert_ne!(t.yield_of(p), YIELD[4]);
        assert_eq!(t.trees().iter().find(|x| x.pos == p).unwrap().size, 3);
        t.grow(10 + DAYS_PER_SIZE * 4);
        assert_eq!(t.yield_of(p), YIELD[4]);
        // Mature trees of the original map never add wood.
        let w = t.yield_of(Pos::new(5, 5));
        t.grow(1000);
        assert_eq!(t.yield_of(Pos::new(5, 5)), w);
    }

    #[test]
    fn stamps_see_only_their_chunks() {
        let mut t = forest();
        let route = [Pos::new(1, 1), Pos::new(2, 1)];
        let s = t.stamp(&route);
        t.apply(Edit::Fell(Pos::new(20, 5)), 0).unwrap();
        assert!(t.still_valid(&s));
        t.apply(Edit::Road(Pos::new(2, 2)), 0).unwrap();
        assert!(!t.still_valid(&s));
    }

    #[test]
    fn round_trip_and_digest() {
        let mut t = forest();
        t.apply(Edit::Plant(Pos::new(8, 8)), 4).unwrap();
        t.apply(Edit::Fell(Pos::new(5, 5)), 4).unwrap();
        t.apply(Edit::Block(Pos::new(30, 30)), 4).unwrap();
        let mut bytes = Vec::new();
        t.encode(&mut bytes);
        let back = Terrain::decode(&bytes).unwrap();
        assert_eq!(back, t);
        let (mut a, mut b) = (Hash64::new(), Hash64::new());
        t.digest(&mut a);
        back.digest(&mut b);
        assert_eq!(a.finish(), b.finish());
        let mut c = Hash64::new();
        forest().digest(&mut c);
        assert_ne!(a.finish(), c.finish());
        assert!(Terrain::decode(&bytes[..bytes.len() - 1]).is_none());
    }

    #[test]
    fn a_terrain_with_a_lamp_encodes_and_decodes() {
        let mut m = Map::new(20, Tile::Grass);
        m.set(Pos::new(4, 4), Tile::Lamp);
        m.set(Pos::new(5, 4), Tile::Path);
        let t = Terrain::new(m);
        let mut bytes = Vec::new();
        t.encode(&mut bytes);
        let back = Terrain::decode(&bytes).expect("a lamp is a known tile");
        assert_eq!(back.map().get(Pos::new(4, 4)), Tile::Lamp);
        assert_eq!(back, t);
        // Layout: size (2), total (4), one revision per chunk (2 x 2 chunks for 20 tiles, 4 bytes each),
        // then the tiles row by row. The lamp at (4, 4) is tile 84 of 400.
        assert_eq!(ALL[Tile::Lamp as usize], Tile::Lamp);
        let mut bad = bytes.clone();
        let lamp_byte = 2 + 4 + 4 * 4 + 4 * 20 + 4;
        assert_eq!(bytes[lamp_byte], Tile::Lamp as u8);
        bad[lamp_byte] = ALL.len() as u8;
        assert!(Terrain::decode(&bad).is_none(), "a code past the tile table is refused");
    }

    #[test]
    fn a_road_through_a_barrier_joins_two_areas() {
        let mut m = Map::new(32, Tile::Grass);
        for y in 0..32 {
            m.set(Pos::new(16, y), Tile::Tree);
        }
        let mut t = Terrain::new(m);
        let reach = |t: &Terrain| {
            // flood fill from the west edge
            let mut seen = vec![false; 32 * 32];
            let mut q = vec![Pos::new(0, 10)];
            seen[10 * 32] = true;
            while let Some(c) = q.pop() {
                for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                    let n = Pos::new(c.x + dx, c.y + dy);
                    if t.map().walkable(n) && !seen[(n.y * 32 + n.x) as usize] {
                        seen[(n.y * 32 + n.x) as usize] = true;
                        q.push(n);
                    }
                }
            }
            seen[(10 * 32 + 31) as usize]
        };
        assert!(!reach(&t));
        t.apply(Edit::Fell(Pos::new(16, 10)), 0).unwrap();
        assert!(reach(&t));
    }
}
