//! Walking: tile centres, breadth-first paths and standing spots.

use kernel::{draw_below, stream, Hash64};
pub use world::built::{tile_of, units_of_tile as center};
use world::{Map, Place, Pos, World};

use crate::Floor;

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

const OPEN: u8 = 0;
const BLOCKED: u8 = 1;
const FIRST_DIRECTION: u8 = 2;
const START: u8 = 6;

/// The one breadth-first search over a grid of states whose border is blocked: from `from`, the neighbours in the order
/// of `offsets`, onto the cells still `OPEN` that `open` allows. It stops at the first cell found that `done` names and
/// gives it back. Each cell reached holds the direction it was first reached by, and `queue` every cell written.
fn flood(state: &mut [u8], queue: &mut Vec<usize>, offsets: [isize; 4], from: usize, mut open: impl FnMut(usize) -> bool, mut done: impl FnMut(usize) -> bool) -> Option<usize> {
    state[from] = START;
    queue.push(from);
    if done(from) {
        return Some(from);
    }
    let mut head = 0;
    while let Some(&current) = queue.get(head) {
        head += 1;
        for (direction, offset) in offsets.into_iter().enumerate() {
            let next = (current as isize + offset) as usize;
            if state[next] == OPEN && open(next) {
                state[next] = FIRST_DIRECTION + direction as u8;
                queue.push(next);
                if done(next) {
                    return Some(next);
                }
            }
        }
    }
    None
}

/// The cells of the way `flood` found to `to`, excluding `from` and including `to`.
fn trace(state: &[u8], offsets: [isize; 4], from: usize, to: usize) -> Vec<usize> {
    let mut path = Vec::new();
    let mut cell = to;
    while cell != from {
        path.push(cell);
        cell = (cell as isize - offsets[(state[cell] - FIRST_DIRECTION) as usize]) as usize;
    }
    path.reverse();
    path
}

impl crate::Sim {
    /// The shortest way over the tiles by a rule of the caller: from `from`, the neighbours in the order of `order`,
    /// onto the tiles `open` allows that are at most `reach` from the start along either axis, to the first tile `done`
    /// names. The start is left out and is not asked of `open`; none when no such tile is reached. Of ways as short the
    /// one whose tiles were found first is taken, so the order of the neighbours decides ties.
    pub fn search(from: Pos, reach: i32, order: [(i32, i32); 4], mut open: impl FnMut(Pos) -> bool, mut done: impl FnMut(Pos) -> bool) -> Option<Vec<Pos>> {
        let side = reach.max(0) as usize * 2 + 1;
        let stride = side + 2;
        let mut state = vec![BLOCKED; stride * stride];
        for row in 1..=side {
            state[row * stride + 1..row * stride + 1 + side].fill(OPEN);
        }
        let pos = |cell: usize| Pos::new(from.x - reach.max(0) - 1 + (cell % stride) as i32, from.y - reach.max(0) - 1 + (cell / stride) as i32);
        let offsets = order.map(|(dx, dy)| dy as isize * stride as isize + dx as isize);
        let start = (reach.max(0) as usize + 1) * (stride + 1);
        let to = flood(&mut state, &mut Vec::new(), offsets, start, |c| open(pos(c)), |c| done(pos(c)))?;
        Some(trace(&state, offsets, start, to).into_iter().map(pos).collect())
    }
}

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
        let found = flood(&mut self.tiles, &mut self.queue, offsets, from, |_| true, |c| c == to);
        let path = found.map(|to| {
            let at = |c: usize| Pos::new((c % self.stride) as i32 - 1, (c / self.stride) as i32 - 1);
            trace(&self.tiles, offsets, from, to).into_iter().map(at).collect()
        });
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
    fn search_by_the_simulation_rule_equals_reference() {
        const UP_RIGHT_DOWN_LEFT: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        for seed in 0..200u64 {
            let map = drawn_map(seed);
            let q = |a: u64| Pos::new(
                draw_below(seed, stream::TERRAIN, 10 + a, 0, 2, 64) as i32,
                draw_below(seed, stream::TERRAIN, 20 + a, 0, 2, 64) as i32,
            );
            let (a, b) = (q(0), q(1));
            if !map.walkable(a) || !map.walkable(b) {
                continue;
            }
            let way = crate::Sim::search(a, 64, UP_RIGHT_DOWN_LEFT, |p| map.walkable(p), |p| p == b);
            assert_eq!(way, bfs(&map, a, b), "seed {seed}");
        }
    }

    #[test]
    fn the_order_of_the_neighbours_decides_ties_and_the_reach_bounds_the_way() {
        let (a, b) = (Pos::new(5, 5), Pos::new(6, 6));
        let by = |order| crate::Sim::search(a, 3, order, |_| true, |p| p == b).unwrap();
        assert_eq!(by([(0, -1), (0, 1), (-1, 0), (1, 0)]), vec![Pos::new(5, 6), b]);
        assert_eq!(by([(1, 0), (-1, 0), (0, 1), (0, -1)]), vec![Pos::new(6, 5), b]);
        let far = |reach| crate::Sim::search(a, reach, [(0, -1), (0, 1), (-1, 0), (1, 0)], |_| true, |p| p.x == 9);
        assert_eq!(far(3), None);
        assert_eq!(far(4).map(|w| w.len()), Some(4));
        assert_eq!(crate::Sim::search(a, 3, [(0, -1); 4], |_| false, |p| p == a), Some(Vec::new()));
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
