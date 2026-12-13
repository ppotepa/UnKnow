//! Walking: tile centres, breadth-first paths and standing spots.

use kernel::{draw_below, stream, Hash64};
use world::{Map, Place, Pos, World};

/// The middle of a tile in 1/256 tile units.
pub fn center(p: Pos) -> (i32, i32) {
    (p.x * 256 + 128, p.y * 256 + 128)
}

/// The tile that contains a position given in 1/256 tile units.
pub fn tile_of(x: i32, y: i32) -> Pos {
    Pos::new(x.div_euclid(256), y.div_euclid(256))
}

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The shortest walkable path from `from` to `to`, excluding `from` and including `to`.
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
