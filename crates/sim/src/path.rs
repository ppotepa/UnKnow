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
