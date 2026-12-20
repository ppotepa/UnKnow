//! Walking costs and the planned road between two tiles.

use super::*;

pub(super) fn like(ties: &[(PersonId, PersonId, i8)], a: PersonId, b: PersonId) -> i32 {
    ties.binary_search_by_key(&(a, b), |t| (t.0, t.1)).map_or(0, |i| ties[i].2 as i32)
}

pub(super) fn norm(a: Pos, b: Pos) -> (Pos, Pos) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

pub(super) const DIRS: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

/// Steps on foot from `from` to `to`, or `None` when no way exists.
pub(super) fn walk_steps(map: &Map, from: Pos, to: Pos) -> Option<u32> {
    let n = map.size();
    if !map.contains(from) || !map.contains(to) {
        return None;
    }
    let at = |p: Pos| (p.y * n + p.x) as usize;
    let mut dist = vec![u32::MAX; (n * n) as usize];
    let mut q = VecDeque::new();
    dist[at(from)] = 0;
    q.push_back(from);
    while let Some(c) = q.pop_front() {
        if c == to {
            return Some(dist[at(c)]);
        }
        for (dx, dy) in DIRS {
            let v = Pos::new(c.x + dx, c.y + dy);
            if map.walkable(v) && dist[at(v)] == u32::MAX {
                dist[at(v)] = dist[at(c)] + 1;
                q.push_back(v);
            }
        }
    }
    None
}

/// The tiles from the first to the last blocking tree on the cheapest way from
/// `from` to `to` over open ground and trees. Empty when no tree is in the way.
pub(super) fn plan_road(terrain: &Terrain, from: Pos, to: Pos) -> Vec<Pos> {
    let map = terrain.map();
    let n = map.size();
    if !map.contains(from) || !map.contains(to) {
        return Vec::new();
    }
    let at = |p: Pos| (p.y * n + p.x) as usize;
    let cost = |p: Pos| match map.get(p) {
        Tile::Tree => Some(4),
        Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Path => Some(1),
        _ => None,
    };
    let mut dist = vec![u32::MAX; (n * n) as usize];
    let mut prev = vec![usize::MAX; (n * n) as usize];
    let mut heap = BinaryHeap::new();
    dist[at(from)] = 0;
    heap.push(Reverse((0u32, at(from))));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        let cur = Pos::new(u as i32 % n, u as i32 / n);
        if cur == to {
            break;
        }
        for (dx, dy) in DIRS {
            let v = Pos::new(cur.x + dx, cur.y + dy);
            if !map.contains(v) {
                continue;
            }
            let Some(c) = cost(v).or(if v == to { Some(1) } else { None }) else { continue };
            let nd = d + c;
            if nd < dist[at(v)] {
                dist[at(v)] = nd;
                prev[at(v)] = u;
                heap.push(Reverse((nd, at(v))));
            }
        }
    }
    if dist[at(to)] == u32::MAX {
        return Vec::new();
    }
    let mut path = vec![to];
    let mut u = at(to);
    while prev[u] != usize::MAX {
        u = prev[u];
        path.push(Pos::new(u as i32 % n, u as i32 / n));
    }
    path.reverse();
    let trees: Vec<usize> = (0..path.len()).filter(|&i| map.get(path[i]) == Tile::Tree).collect();
    match (trees.first(), trees.last()) {
        (Some(&a), Some(&b)) => path[a..=b].to_vec(),
        _ => Vec::new(),
    }
}
