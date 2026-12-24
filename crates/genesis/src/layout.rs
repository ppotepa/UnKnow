//! The land and the settlement: terrain, streets, buildings, farms and their links.
use std::collections::VecDeque;

use kernel::{draw_below, stream, PlaceId};
use world::{Map, Params, Place, PlaceKind, Pos, Tile};

use crate::built::least_size;
use crate::geometry::{self, Building as Item, natural};
use crate::lamps;
use crate::names;
use crate::rng::Rng;

/// The map and the places on it.
pub struct Land {
    /// The generated tiles.
    pub map: Map,
    /// Every place, indexed by id.
    pub places: Vec<Place>,
    /// The home built for each name asked for, in the order of the names, or none where no row had ground left.
    pub homes: Vec<Option<PlaceId>>,
    /// Where the beast lairs, when the town has a walkable wild.
    pub lair: Option<Pos>,
    /// The walkable tiles of the wild, sorted by `(y, x)`.
    pub wild: Vec<Pos>,
}

struct Builder {
    seed: u64,
    workshops: usize,
    map: Map,
    size: i32,
    c: i32,
    w: i32,
    /// Rows between streets: 8 in a large town, 6 in a compact one.
    pitch: i32,
    taken: Vec<bool>,
    places: Vec<Place>,
    homes: Vec<Option<PlaceId>>,
    rng: Rng,
}

/// The tiles a home gets: what was drawn, but no less than `least`. What the row (`deep` tiles) has no depth for is made up
/// in width.
pub(crate) fn fitted(drawn: (i32, i32), least: (i32, i32), deep: i32) -> (i32, i32) {
    let height = drawn.1.max(least.1).min(deep);
    let short = least.0 * least.1;
    (drawn.0.max(least.0).max((short + height - 1) / height), height)
}

fn clearable(t: Tile) -> bool {
    matches!(t, Tile::Grass | Tile::Tuft | Tile::Tree | Tile::Rock)
}

/// The land for households of these sizes, each with the name of its home, and the home of each household. When there
/// is no ground for a home each, the last households move in with the first, and the homes are made for them all.
pub fn settle(params: &Params, size: u16, home_names: &[String], households: &[u8], workshops: usize) -> (Land, Vec<PlaceId>) {
    let mut homes = home_names.len();
    loop {
        let people = |home: usize| households.iter().skip(home).step_by(homes).map(|&n| usize::from(n)).sum();
        let least: Vec<(i32, i32)> = (0..homes).map(|home| least_size(people(home), params.tile_cm)).collect();
        let land = lay_out(params.seed, size, &home_names[..homes], &least, workshops);
        let built: Vec<PlaceId> = land.homes.iter().copied().flatten().collect();
        if built.len() == homes || built.is_empty() {
            let of = (0..households.len()).map(|h| built.get(h % homes.max(1)).copied().unwrap_or(PlaceId(0))).collect();
            return (land, of);
        }
        homes = built.len();
    }
}

/// Lays out one locality: one home per name in `home_names`, each at least as many tiles wide and deep as `least`
/// says, as far as the rows between the streets are deep, and `workshops` workshops, at least one.
fn lay_out(seed: u64, size: u16, home_names: &[String], least: &[(i32, i32)], workshops: usize) -> Land {
    let s = size as i32;
    let mut b = Builder {
        seed,
        workshops: workshops.max(1),
        map: Map::new(size, Tile::Grass),
        size: s,
        c: s / 2,
        w: if s < 64 { s * 3 / 10 } else { s / 4 },
        pitch: if s < 64 { 6 } else { 8 },
        taken: vec![false; size as usize * size as usize],
        places: Vec::new(),
        homes: vec![None; home_names.len()],
        rng: Rng::new(seed, stream::GENESIS, 0),
    };
    b.terrain();
    b.stream_of_water();
    b.square();
    b.spine();
    b.buildings(home_names, least);
    b.farms();
    geometry::connect(&mut b.map, &b.places, |_| true);
    let (lair, wild) = b.wild();
    lamps::lay(&mut b.map, &b.places, &mut b.rng);
    Land { map: b.map, places: b.places, homes: b.homes, lair, wild }
}

impl Builder {
    fn terrain(&mut self) {
        let (size, c, w) = (self.size, self.c, self.w);
        let half_height = (8 * 4 + 2).min(c - 4);
        for y in 0..size {
            for x in 0..size {
                let draw = |t: u64, n: u32| draw_below(self.seed, stream::TERRAIN, x as u64, y as u64, t, n);
                let edge = x.min(y).min(size - 1 - x).min(size - 1 - y);
                let in_zone = (x - c).abs() <= (w + 6).min(c - 4) && (y - c).abs() <= half_height;
                let tile = if in_zone {
                    if draw(2, 7) == 0 {
                        Tile::Tuft
                    } else {
                        Tile::Grass
                    }
                } else {
                    let tree = match edge {
                        0..=2 => 90,
                        3..=7 => 50,
                        8..=13 => 20,
                        _ => 4,
                    };
                    if draw(1, 100) < tree {
                        Tile::Tree
                    } else if draw(3, 200) < 3 {
                        Tile::Rock
                    } else if draw(2, 7) == 0 {
                        Tile::Tuft
                    } else {
                        Tile::Grass
                    }
                };
                self.map.set(Pos::new(x, y), tile);
            }
        }
    }

    /// A stream two tiles wide that runs north to south west of the settlement.
    fn stream_of_water(&mut self) {
        let x0 = self.c - self.w - 3;
        let mut off = 0i32;
        for y in 0..self.size {
            match draw_below(self.seed, stream::TERRAIN, 9999, y as u64, 0, 4) {
                0 => off -= 1,
                1 => off += 1,
                _ => {}
            }
            off = off.clamp(-1, 1);
            for dx in 0..2 {
                self.map.set(Pos::new(x0 + off + dx, y), Tile::Water);
            }
        }
    }

    fn square(&mut self) {
        let c = self.c;
        for dy in -3..=3 {
            for dx in -3..=3 {
                self.map.set(Pos::new(c + dx, c + dy), Tile::Path);
            }
        }
        let corners = [(-3, -3), (3, -3), (3, 3), (-3, 3)];
        let start = self.rng.below(4) as usize;
        let count = 2 + self.rng.below(2) as usize;
        for k in 0..count {
            let (dx, dy) = corners[(start + k) % 4];
            self.map.set(Pos::new(c + dx, c + dy), Tile::Stall);
        }
        self.map.set(Pos::new(c, c - 1), Tile::Well);
        geometry::add_place(&mut self.places, PlaceKind::Square, "Market Square".to_string(), Pos::new(c - 3, c - 3), 7, 7, Pos::new(c, c + 2), false);
        geometry::add_place(&mut self.places, PlaceKind::Well, "The Well".to_string(), Pos::new(c, c - 1), 1, 1, Pos::new(c, c), false);
    }

    /// The street that runs north and south through the square.
    fn spine(&mut self) {
        let c = self.c;
        let (north, south) = self.band_limits();
        for y in (c - self.pitch * north)..=(c + self.pitch * south) {
            let p = Pos::new(c, y);
            if clearable(self.map.get(p)) {
                self.map.set(p, Tile::Path);
            }
        }
    }

    /// How many streets there are north and south of the middle one.
    fn band_limits(&self) -> (i32, i32) {
        let north = ((self.c - 8) / self.pitch).clamp(0, 4);
        let south = ((self.size - 4 - self.c) / self.pitch).clamp(0, 4);
        (north, south)
    }

    /// A street along row `sy`. The middle one crosses the stream on a bridge.
    fn street(&mut self, sy: i32, main: bool) {
        let (c, w) = (self.c, self.w);
        let x0 = if main { (c - w - 6).max(4) } else { c - w };
        for x in x0..=(c + w) {
            let p = Pos::new(x, sy);
            match self.map.get(p) {
                Tile::Water => self.map.set(p, Tile::Bridge),
                Tile::Wall | Tile::Roof | Tile::Door | Tile::Well | Tile::Stall | Tile::Field | Tile::Fence | Tile::Bridge => {}
                _ => self.map.set(p, Tile::Path),
            }
        }
    }

    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.size + x) as usize
    }

    fn mark(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y..y + h {
            for xx in x..x + w {
                let i = self.idx(xx, yy);
                self.taken[i] = true;
            }
        }
    }

    fn buildings(&mut self, home_names: &[String], least: &[(i32, i32)]) {
        let mut queue = vec![Item::Tavern, Item::Store, Item::Shrine, Item::Workshop(0)];
        queue.extend((1..self.workshops).map(Item::Workshop));
        queue.extend((0..home_names.len()).map(Item::Home));
        let dims: Vec<(i32, i32)> = queue
            .iter()
            .map(|item| match item {
                Item::Home(i) => {
                    let drawn = (self.rng.range(3, if self.pitch < 8 { 4 } else { 5 }), self.rng.range(3, if self.pitch < 8 { 3 } else { 4 }));
                    // a row between two streets has two rows less for houses
                    fitted(drawn, least[*i], self.pitch - 2)
                }
                _ => (self.rng.range(5, 7), self.rng.range(4, if self.pitch < 8 { 4 } else { 5 })),
            })
            .collect();

        let (c, w, size) = (self.c, self.w, self.size);
        let (north, south) = self.band_limits();
        let order = [0, -1, 1, -2, 2, -3, 3, -4, 4];
        let mut done = vec![false; queue.len()];
        let mut left = queue.len();
        for k in order {
            if left == 0 {
                break;
            }
            if k < -north || k > south {
                continue;
            }
            let sy = c + self.pitch * k;
            self.street(sy, k == 0);
            let xend = c + w - 1;
            let mut x = c - w + 1;
            while x <= xend && left > 0 {
                // A large town places items strictly in order; a compact one lets a
                // later, smaller item take a gap that the next one does not fit.
                let first = done.iter().position(|d| !d).expect("something is left");
                let last = if self.pitch < 8 { queue.len() - 1 } else { first };
                let mut placed = false;
                for qi in first..=last {
                    if done[qi] {
                        continue;
                    }
                    let (bw, bh) = dims[qi];
                    if x + bw - 1 > xend {
                        continue;
                    }
                    let cy = sy - 1 - bh;
                    let inside = cy >= 2 && sy - 1 <= size - 3;
                    let fits = inside
                        && geometry::all_tiles(&self.map, x, cy, bw, bh, natural)
                        && !geometry::taken_near(&self.taken, self.size, x, cy, bw, bh, 1);
                    if fits {
                        let door_x = x + self.rng.below(bw as u32) as i32;
                        let (kind, name) = geometry::building_name(self.seed, 0, self.places.len(), queue[qi], home_names);
                        if let Item::Home(i) = queue[qi] {
                            self.homes[i] = Some(PlaceId(self.places.len() as u32));
                        }
                        self.build(kind, name, x, cy, bw, bh, door_x);
                        x += bw + 1 + self.rng.below(3) as i32;
                        done[qi] = true;
                        left -= 1;
                        placed = true;
                        break;
                    }
                }
                if !placed {
                    x += 1;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(&mut self, kind: PlaceKind, name: String, x: i32, y: i32, w: i32, h: i32, door_x: i32) {
        let door = geometry::building_tiles(&mut self.map, Pos::new(x, y), w, h, door_x);
        self.mark(x, y, w, h);
        geometry::add_place(&mut self.places, kind, name, Pos::new(x, y), w, h, door, true);
    }

    fn farms(&mut self) {
        let wanted = 2 + self.rng.below(3) as usize;
        let (c, w, size) = (self.c, self.w, self.size);
        let mut placed = 0;
        for _ in 0..wanted {
            for attempt in 0..900 {
                let small = attempt >= 450;
                let (fw, fh) = if small {
                    (self.rng.range(4, 5), self.rng.range(3, 4))
                } else {
                    (self.rng.range(6, 8), self.rng.range(4, 6))
                };
                let x = self.rng.range(3, size - fw - 4);
                let y = self.rng.range(3, size - fh - 4);
                let far = if attempt < 200 {
                    w + 3
                } else if attempt < 450 {
                    w - 2
                } else {
                    8
                };
                let (mx, my) = (x + fw / 2 - c, y + fh / 2 - c);
                if mx.abs().max(my.abs()) < far {
                    continue;
                }
                if !geometry::all_tiles(&self.map, x - 1, y - 1, fw + 2, fh + 2, clearable) || geometry::taken_near(&self.taken, self.size, x - 1, y - 1, fw + 2, fh + 2, 1) {
                    continue;
                }
                self.farm(x, y, fw, fh, placed);
                placed += 1;
                break;
            }
        }
    }

    /// A field of crops inside an unbroken fence, with one open gate in the middle of the south side.
    fn farm(&mut self, x: i32, y: i32, w: i32, h: i32, number: usize) {
        for yy in y - 1..=y + h {
            for xx in x - 1..=x + w {
                let inside = xx >= x && xx < x + w && yy >= y && yy < y + h;
                let tile = if inside {
                    Tile::Field
                } else if xx == x + w / 2 && yy == y + h {
                    // The way into the field is a gate in the fence, open.
                    Tile::GateOpen
                } else {
                    Tile::Fence
                };
                self.map.set(Pos::new(xx, yy), tile);
            }
        }
        self.mark(x - 1, y - 1, w + 2, h + 2);
        let mut names_rng = Rng::new(self.seed, stream::GENESIS, 900 + number as u64);
        let name = format!("{} Farm", names::family(&mut names_rng));
        geometry::add_place(&mut self.places, PlaceKind::Farm, name, Pos::new(x, y), w, h, Pos::new(x + w / 2, y + h), false);
    }

    /// Paths and clearings in the forest ring of a small town, and a lair in one
    /// of them. Returns the lair and the sorted walkable tiles of the wild.
    fn wild(&mut self) -> (Option<Pos>, Vec<Pos>) {
        if !(40..=48).contains(&self.size) {
            return (None, Vec::new());
        }
        let n = self.taken.len();
        let mut mask = vec![false; n];
        let mut tiles: Vec<Pos> = Vec::new();
        let mut rng = Rng::new(self.seed, stream::GENESIS, 7000);
        let c = self.c;
        let far = |p: Pos| (p.x - c).abs().max((p.y - c).abs());
        let mut lair = None;
        for glade in 0..5 {
            let min_far = if glade == 0 { 12 } else { 9 };
            if glade > 0 && tiles.len() >= 48 {
                break;
            }
            let mut spots: Vec<Pos> = (0..300).map(|_| Pos::new(rng.range(3, self.size - 4), rng.range(3, self.size - 4))).collect();
            let offset = rng.below(n as u32) as usize;
            spots.extend((0..n).map(|k| (k + offset) % n).map(|i| Pos::new((i % self.size as usize) as i32, (i / self.size as usize) as i32)));
            for g in spots {
                if far(g) < min_far || g.x < 3 || g.y < 3 || g.x > self.size - 4 || g.y > self.size - 4 {
                    continue;
                }
                if !self.glade_fits(g) {
                    continue;
                }
                let rot = rng.below(4) as usize;
                let Some(trail) = self.trail(g, &mask, rot) else { continue };
                for dy in -2..=2i32 {
                    for dx in -2..=2i32 {
                        let p = Pos::new(g.x + dx, g.y + dy);
                        let tile = if rng.below(6) == 0 { Tile::Tuft } else { Tile::Grass };
                        self.map.set(p, tile);
                        let i = self.idx(p.x, p.y);
                        self.taken[i] = true;
                        mask[i] = true;
                        tiles.push(p);
                    }
                }
                for p in trail {
                    self.map.set(p, Tile::Dirt);
                    if far(p) >= 8 {
                        let i = self.idx(p.x, p.y);
                        self.taken[i] = true;
                        mask[i] = true;
                        tiles.push(p);
                    }
                }
                if glade == 0 {
                    lair = Some(g);
                }
                break;
            }
            if glade == 0 && lair.is_none() {
                return (None, Vec::new());
            }
        }
        tiles.sort_by_key(|p| (p.y, p.x));
        tiles.dedup();
        (lair, tiles)
    }

    /// True when a 5 by 5 clearing around `g` fits in untouched land.
    fn glade_fits(&self, g: Pos) -> bool {
        geometry::all_tiles(&self.map, g.x - 2, g.y - 2, 5, 5, |t| matches!(t, Tile::Grass | Tile::Tuft | Tile::Tree | Tile::Rock))
            && !geometry::taken_near(&self.taken, self.size, g.x - 2, g.y - 2, 5, 5, 1)
    }

    /// The shortest way from a clearing to a street or to the wild already made,
    /// through untouched land. The tiles found are the new trail, clearing excluded.
    fn trail(&self, from: Pos, mask: &[bool], rot: usize) -> Option<Vec<Pos>> {
        const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        let nn = self.taken.len();
        let mut prev = vec![usize::MAX; nn];
        let mut seen = vec![false; nn];
        let mut queue = VecDeque::new();
        let start = self.idx(from.x, from.y);
        seen[start] = true;
        queue.push_back(from);
        while let Some(p) = queue.pop_front() {
            let pi = self.idx(p.x, p.y);
            let t = self.map.get(p);
            if pi != start && (matches!(t, Tile::Path | Tile::Bridge) || mask[pi]) {
                let mut out = Vec::new();
                let mut at = prev[pi];
                while at != start && at != usize::MAX {
                    out.push(Pos::new((at % self.size as usize) as i32, (at / self.size as usize) as i32));
                    at = prev[at];
                }
                return Some(out);
            }
            for k in 0..4 {
                let (dx, dy) = DIRS[(k + rot) % 4];
                let q = Pos::new(p.x + dx, p.y + dy);
                if q.x < 1 || q.y < 1 || q.x >= self.size - 1 || q.y >= self.size - 1 {
                    continue;
                }
                let qi = self.idx(q.x, q.y);
                let tq = self.map.get(q);
                let open = (matches!(tq, Tile::Grass | Tile::Tuft | Tile::Tree | Tile::Rock) && !self.taken[qi])
                    || matches!(tq, Tile::Path | Tile::Bridge)
                    || mask[qi];
                if open && !seen[qi] {
                    seen[qi] = true;
                    prev[qi] = pi;
                    queue.push_back(q);
                }
            }
        }
        None
    }
}
