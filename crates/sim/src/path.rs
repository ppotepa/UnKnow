//! Walking: tile centres, breadth-first paths and standing spots.

use kernel::{draw_below, stream, Hash64};
use world::{Map, Place, Pos, World};

use crate::Floor;

/// The middle of a tile in 1/256 tile units.
pub fn center(p: Pos) -> (i32, i32) {
    (p.x * 256 + 128, p.y * 256 + 128)
}

/// The tile that contains a position given in 1/256 tile units.
pub fn tile_of(x: i32, y: i32) -> Pos {
    Pos::new(x.div_euclid(256), y.div_euclid(256))
}

#[cfg(any(test, feature = "reference-step"))]
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The shortest walkable path from `from` to `to`, excluding `from` and including `to`.
#[cfg(any(test, feature = "reference-step"))]
pub fn bfs(map: &Map, from: Pos, to: Pos) -> Option<Vec<Pos>> {
    if !map.walkable(to) || !map.walkable(from) {
        return None;
    }
    if from == to {
        return Some(Vec::new());
    }
    let size = map.size();
    let idx = |p: Pos| (p.y * size + p.x) as usize;
    let mut prev: Vec<i32> = vec![-2; (size * size) as usize];
    prev[idx(from)] = -1;
    let mut queue = std::collections::VecDeque::new();
    queue.push_back(from);
    while let Some(cur) = queue.pop_front() {
        if cur == to {
            break;
        }
        for (dx, dy) in DIRS {
            let next = Pos::new(cur.x + dx, cur.y + dy);
            if map.walkable(next) && prev[idx(next)] == -2 {
                prev[idx(next)] = idx(cur) as i32;
                queue.push_back(next);
            }
        }
    }
    if prev[idx(to)] == -2 {
        return None;
    }
    let mut path = Vec::new();
    let mut cur = to;
    while cur != from {
        path.push(cur);
        let p = prev[idx(cur)] as i32;
        cur = Pos::new(p % size, p / size);
    }
    path.reverse();
    Some(path)
}

#[derive(Clone, Debug)]
pub(super) enum Pathfinder {
    #[cfg(any(test, not(feature = "reference-step")))]
    Buffered(FlatRoutes),
    #[cfg(any(test, feature = "reference-step"))]
    Reference,
}

impl Pathfinder {
    pub(super) fn new(map: &Map) -> Self {
        #[cfg(not(feature = "reference-step"))]
        { Self::Buffered(FlatRoutes::new(map)) }
        #[cfg(feature = "reference-step")]
        {
            let _ = map;
            Self::Reference
        }
    }

    /// Rebuilds the cached walkability grid after the map changed.
    pub(super) fn rebuild(&mut self, map: &Map) {
        *self = Self::new(map);
    }

    pub(super) fn find(&mut self, map: &Map, from: Pos, to: Pos) -> Option<Vec<Pos>> {
        let _ = map;
        match self {
            #[cfg(any(test, not(feature = "reference-step")))]
            Self::Buffered(routes) => routes.find(from, to),
            #[cfg(any(test, feature = "reference-step"))]
            Self::Reference => bfs(map, from, to),
        }
    }
}

#[cfg(any(test, not(feature = "reference-step")))]
const OPEN: u8 = 0;
#[cfg(any(test, not(feature = "reference-step")))]
const BLOCKED: u8 = 1;
#[cfg(any(test, not(feature = "reference-step")))]
const FIRST_DIRECTION: u8 = 2;
#[cfg(any(test, not(feature = "reference-step")))]
const START: u8 = 6;

/// A walkability grid bordered by blocked cells, plus reusable search storage.
#[derive(Clone, Debug)]
#[cfg(any(test, not(feature = "reference-step")))]
pub(super) struct FlatRoutes {
    stride: usize,
    tiles: Vec<u8>,
    queue: Vec<usize>,
}

#[cfg(any(test, not(feature = "reference-step")))]
impl FlatRoutes {
    pub(super) fn new(map: &Map) -> Self {
        let size = map.size();
        let stride = size as usize + 2;
        let mut tiles = vec![BLOCKED; stride * stride];
        for y in 0..size {
            for x in 0..size {
                if map.walkable(Pos::new(x, y)) {
                    tiles[(y as usize + 1) * stride + x as usize + 1] = OPEN;
                }
            }
        }
        Self { stride, tiles, queue: Vec::new() }
    }

    fn cell(&self, p: Pos) -> Option<usize> {
        let size = (self.stride - 2) as i32;
        if !(0..size).contains(&p.x) || !(0..size).contains(&p.y) {
            return None;
        }
        let cell = (p.y as usize + 1) * self.stride + p.x as usize + 1;
        (self.tiles[cell] == OPEN).then_some(cell)
    }

    pub(super) fn find(&mut self, from: Pos, to: Pos) -> Option<Vec<Pos>> {
        let from = self.cell(from)?;
        let to = self.cell(to)?;
        if from == to {
            return Some(Vec::new());
        }

        // The reference records the first parent encountered in this order.
        // Discovering the destination fixes its path, even before dequeuing it.
        let stride = self.stride as isize;
        let offsets = [-stride, 1, stride, -1];
        self.tiles[from] = START;
        self.queue.push(from);
        let mut head = 0;
        'search: while let Some(&current) = self.queue.get(head) {
            head += 1;
            for (direction, offset) in offsets.into_iter().enumerate() {
                let next = (current as isize + offset) as usize;
                if self.tiles[next] == OPEN {
                    self.tiles[next] = FIRST_DIRECTION + direction as u8;
                    self.queue.push(next);
                    if next == to {
                        break 'search;
                    }
                }
            }
        }

        let path = if self.tiles[to] == OPEN {
            None
        } else {
            let mut path = Vec::new();
            let mut cell = to;
            while cell != from {
                let x = (cell % self.stride) as i32 - 1;
                let y = (cell / self.stride) as i32 - 1;
                path.push(Pos::new(x, y));
                let direction = (self.tiles[cell] - FIRST_DIRECTION) as usize;
                cell = (cell as isize - offsets[direction]) as usize;
            }
            path.reverse();
            Some(path)
        };
        for cell in self.queue.drain(..) {
            self.tiles[cell] = OPEN;
        }
        path
    }
}

/// A walkable tile in or beside the footprint of an outdoor place, drawn per person and occasion.
pub fn spot(world: &World, place: &Place, who: u32, salt: u64) -> Pos {
    let mut options = Vec::new();
    for y in place.corner.y - 1..place.corner.y + place.height + 1 {
        for x in place.corner.x - 1..place.corner.x + place.width + 1 {
            let p = Pos::new(x, y);
            if world.map.walkable(p) {
                options.push(p);
            }
        }
    }
    if options.is_empty() {
        return place.entry;
    }
    let i = draw_below(world.params.seed, stream::ROUTINE, who as u64, salt, 7, options.len() as u32);
    options[i as usize]
}

/// Mixes a position into a hash.
pub fn hash_pos(h: &mut Hash64, p: Pos) {
    h.i32(p.x).i32(p.y);
}

/// Mixes a floor into a hash.
pub fn hash_floor(h: &mut Hash64, floor: Floor) {
    h.u32(floor.place().map_or(u32::MAX, |p| p.0)).u8(floor.level() as u8);
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::stream;
    use world::terrain::{Edit, Terrain};
    use world::Tile;

    fn drawn_map(seed: u64) -> Map {
        let mut m = Map::new(64, Tile::Grass);
        for y in 0..64 {
            for x in 0..64 {
                let d = draw_below(seed, stream::TERRAIN, x as u64, y as u64, 0, 100);
                let t = if d < 25 { Tile::Tree } else if d < 30 { Tile::Water } else { Tile::Grass };
                m.set(Pos::new(x, y), t);
            }
        }
        m
    }

    fn edit_of(seed: u64, n: u64) -> Edit {
        let p = Pos::new(
            draw_below(seed, stream::TERRAIN, 1, n, 1, 64) as i32,
            draw_below(seed, stream::TERRAIN, 2, n, 1, 64) as i32,
        );
        match draw_below(seed, stream::TERRAIN, 3, n, 1, 5) {
            0 => Edit::Fell(p),
            1 => Edit::Clear(p),
            2 => Edit::Road(p),
            3 => Edit::Block(p),
            _ => Edit::Plant(p),
        }
    }

    #[test]
    fn search_equals_reference_after_drawn_edits() {
        for seq in 0..1000u64 {
            let mut t = Terrain::new(drawn_map(seq));
            let mut finder = Pathfinder::new(t.map());
            for n in 0..8 {
                let _ = t.apply(edit_of(seq, n), n as u32);
                if n % 4 == 3 {
                    t.grow(n as u32 * 3);
                }
                finder.rebuild(t.map());
            }
            for k in 0..2u64 {
                let q = |a: u64| Pos::new(
                    draw_below(seq, stream::TERRAIN, 10 + a, k, 2, 64) as i32,
                    draw_below(seq, stream::TERRAIN, 20 + a, k, 2, 64) as i32,
                );
                let (a, b) = (q(0), q(1));
                let fast = finder.find(t.map(), a, b);
                let slow = bfs(t.map(), a, b);
                assert_eq!(fast, slow, "sequence {seq}");
            }
        }
    }

    #[test]
    fn a_blocked_route_is_stale_and_the_replan_avoids_it() {
        let mut t = Terrain::new(Map::new(64, Tile::Grass));
        let mut finder = Pathfinder::new(t.map());
        let (a, b) = (Pos::new(2, 2), Pos::new(60, 2));
        let route = finder.find(t.map(), a, b).unwrap();
        let stamp = t.stamp(&route);
        let on_way = route[10];
        // A far chunk changes: the route stays valid.
        t.apply(Edit::Block(Pos::new(60, 60)), 0).unwrap();
        assert!(t.still_valid(&stamp));
        t.apply(Edit::Block(on_way), 0).unwrap();
        assert!(!t.still_valid(&stamp));
        finder.rebuild(t.map());
        let again = finder.find(t.map(), a, b).unwrap();
        assert!(!again.contains(&on_way));
        assert!(t.still_valid(&t.stamp(&again)));
    }

    #[test]
    fn a_road_through_a_forest_barrier_connects_two_areas() {
        let mut m = Map::new(64, Tile::Grass);
        for y in 0..64 {
            m.set(Pos::new(32, y), Tile::Tree);
        }
        let mut t = Terrain::new(m);
        let mut finder = Pathfinder::new(t.map());
        let (a, b) = (Pos::new(5, 30), Pos::new(60, 30));
        assert!(finder.find(t.map(), a, b).is_none());
        t.apply(Edit::Fell(Pos::new(32, 30)), 0).unwrap();
        t.apply(Edit::Road(Pos::new(32, 30)), 0).unwrap();
        finder.rebuild(t.map());
        let route = finder.find(t.map(), a, b).unwrap();
        assert!(route.contains(&Pos::new(32, 30)));
    }
}
