//! The first playable scenario, *The Road to Somewhere*: a town in the west, a
//! hamlet in the east and a band of dense forest between them. The only way
//! across is a long trail along the top or the bottom edge of the map.
//!
//! This module authors the land and the people and nothing more. It lays no
//! road through the forest, scripts no project and decides no outcome: whether
//! anyone ever cuts a way through the trees is left to the runtime, which
//! measures the need from what the commuters walk between home and work.
use std::collections::VecDeque;

use kernel::{draw_below, stream, PlaceId};
use world::{Map, Params, Place, PlaceKind, Pos, Tile, World};

use crate::rng::Rng;
use crate::{folk, names};

/// Where the forest band lies. It runs from the north edge to the south edge
/// of the map, except for one trail two tiles wide.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Band {
    /// First column of the band.
    pub x0: i32,
    /// One past the last column.
    pub x1: i32,
    /// First row of the trail around the band; it is two rows tall.
    pub gap_y: i32,
}

/// The side of the map of the scenario: 96 unless the parameters ask for 80 or more.
pub fn map_size(params: &Params) -> u16 {
    if params.size >= 80 {
        params.size.min(128)
    } else {
        96
    }
}

/// The band of a world of these parameters.
pub fn band(params: &Params) -> Band {
    let size = map_size(params) as i32;
    let mut rng = Rng::new(params.seed, stream::GENESIS, 6000);
    let x0 = size * 2 / 3;
    let width = rng.range(5, 8);
    let north = rng.below(2) == 0;
    Band {
        x0,
        x1: x0 + width,
        gap_y: if north { 3 } else { size - 5 },
    }
}

#[derive(Clone, Copy)]
enum Item {
    Tavern,
    Store,
    Shrine,
    Workshop(usize),
    Home(usize),
}

struct Builder {
    seed: u64,
    map: Map,
    size: i32,
    band: Band,
    taken: Vec<bool>,
    places: Vec<Place>,
    rng: Rng,
}

fn natural(t: Tile) -> bool {
    matches!(t, Tile::Grass | Tile::Tuft)
}

/// Generates the world of the road scenario. The same parameters always give the same world.
pub fn generate(params: &Params) -> World {
    let seed = params.seed;
    let size = map_size(params);
    let people = params.people.clamp(16, 32);
    let mut sizes = folk::household_sizes(seed, people);
    // The largest households come last, and the last ones live in the hamlet.
    sizes.sort_unstable();

    let name = names::locality(&mut Rng::new(seed, stream::GENESIS, 1));
    let mut rng = Rng::new(seed, stream::GENESIS, 10);
    let mut families: Vec<String> = Vec::new();
    for _ in &sizes {
        let mut family = names::family(&mut rng);
        for _ in 0..30 {
            if !families.contains(&family) {
                break;
            }
            family = names::family(&mut rng);
        }
        families.push(family);
    }
    let home_names: Vec<String> = families.iter().map(|f| format!("{f} house")).collect();
    let households = sizes.len();
    let hamlet_homes = (3 + rng.below(2) as usize)
        .min(households.saturating_sub(3))
        .max(1);

    let params = Params {
        size,
        people,
        ..params.clone()
    };
    let mut b = Builder {
        seed,
        map: Map::new(size, Tile::Grass),
        size: size as i32,
        band: band(&params),
        taken: vec![false; size as usize * size as usize],
        places: Vec::new(),
        rng: Rng::new(seed, stream::GENESIS, 0),
    };
    b.terrain();
    b.trails();
    let first_hamlet = b.town(&home_names, households - hamlet_homes);
    b.hamlet(&home_names, households - hamlet_homes);
    b.connect();

    let mut people = folk::people(seed, &b.places, &sizes, &families);
    commuters(&b.places, &mut people, first_hamlet, seed);
    World {
        params,
        name,
        map: b.map,
        places: b.places,
        people,
        lair: None,
        wild: Vec::new(),
    }
}

/// Makes sure that at least four people live on one side and work on the other.
/// Only people of the hamlet who work at the hamlet's own farm are moved to a
/// job in the town; nobody else changes.
fn commuters(places: &[Place], people: &mut [world::Person], first_hamlet: usize, seed: u64) {
    let hamlet = |id: PlaceId| id.index() >= first_hamlet;
    let mut cross = people
        .iter()
        .filter(|p| hamlet(p.home) != hamlet(p.work))
        .count();
    let jobs: Vec<&Place> = places
        .iter()
        .filter(|p| {
            !hamlet(p.id)
                && matches!(
                    p.kind,
                    PlaceKind::Workshop | PlaceKind::Farm | PlaceKind::Tavern | PlaceKind::Store
                )
        })
        .collect();
    let mut rng = Rng::new(seed, stream::GENESIS, 6100);
    for p in people.iter_mut() {
        if cross >= 4 || jobs.is_empty() {
            break;
        }
        if !(hamlet(p.home) && hamlet(p.work)) {
            continue;
        }
        let job = jobs[rng.below(jobs.len() as u32) as usize];
        let trade = match job.kind {
            PlaceKind::Farm => "farmer",
            PlaceKind::Tavern => "cook",
            PlaceKind::Store => "clerk",
            _ => {
                let nth = places
                    .iter()
                    .filter(|q| q.kind == PlaceKind::Workshop && q.id <= job.id)
                    .count();
                if nth % 2 == 1 {
                    "smith"
                } else {
                    "carpenter"
                }
            }
        };
        let old = p.work;
        for slot in &mut p.routine {
            if slot.place == old {
                slot.place = job.id;
            }
        }
        p.work = job.id;
        p.trade = trade.to_string();
        cross += 1;
    }
}

impl Builder {
    fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.size + x) as usize
    }

    /// Open ground where nothing is scattered: the town and the hamlet with their trails.
    fn open(&self, x: i32, y: i32) -> bool {
        let (c, band) = (self.size / 2, self.band);
        let town = (3..=band.x0 - 8).contains(&x) && (8..self.size - 8).contains(&y);
        let hamlet = (band.x1 + 3..self.size - 4).contains(&x) && (c - 18..=c + 18).contains(&y);
        town || hamlet
    }

    fn terrain(&mut self) {
        let (size, band) = (self.size, self.band);
        for y in 0..size {
            for x in 0..size {
                let draw = |t: u64, n: u32| {
                    draw_below(self.seed, stream::TERRAIN, x as u64, y as u64, t, n)
                };
                let edge = x.min(y).min(size - 1 - x).min(size - 1 - y);
                let tree = if (band.x0..band.x1).contains(&x) {
                    true
                } else if self.open(x, y) {
                    false
                } else {
                    let chance = match edge {
                        0..=1 => 100,
                        2..=4 => 45,
                        _ => 7,
                    };
                    draw(1, 100) < chance
                };
                let tile = if tree {
                    Tile::Tree
                } else if draw(2, 7) == 0 {
                    Tile::Tuft
                } else {
                    Tile::Grass
                };
                self.map.set(Pos::new(x, y), tile);
            }
        }
    }

    /// The long way round: a trail along the edge through the band, and a trail
    /// down each side of it to the town and to the hamlet.
    fn trails(&mut self) {
        let (size, band) = (self.size, self.band);
        let c = size / 2;
        let (west, east) = (band.x0 - 8, band.x1 + 4);
        for y in band.gap_y..band.gap_y + 2 {
            for x in west..=east {
                self.map.set(Pos::new(x, y), Tile::Dirt);
            }
        }
        let (from, to) = if band.gap_y < c {
            (band.gap_y + 2, c)
        } else {
            (c, band.gap_y - 1)
        };
        for y in from..=to {
            self.map.set(Pos::new(west, y), Tile::Dirt);
            self.map.set(Pos::new(east, y), Tile::Dirt);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_place(
        &mut self,
        kind: PlaceKind,
        name: String,
        corner: Pos,
        width: i32,
        height: i32,
        entry: Pos,
        indoor: bool,
    ) {
        let id = PlaceId(self.places.len() as u32);
        self.places.push(Place {
            id,
            kind,
            name,
            corner,
            width,
            height,
            entry,
            indoor,
        });
    }

    fn mark(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y..y + h {
            for xx in x..x + w {
                if xx >= 0 && yy >= 0 && xx < self.size && yy < self.size {
                    let i = self.idx(xx, yy);
                    self.taken[i] = true;
                }
            }
        }
    }

    fn taken_near(&self, x: i32, y: i32, w: i32, h: i32, margin: i32) -> bool {
        for yy in (y - margin)..(y + h + margin) {
            for xx in (x - margin)..(x + w + margin) {
                if xx >= 0
                    && yy >= 0
                    && xx < self.size
                    && yy < self.size
                    && self.taken[self.idx(xx, yy)]
                {
                    return true;
                }
            }
        }
        false
    }

    fn all_tiles(&self, x: i32, y: i32, w: i32, h: i32, ok: fn(Tile) -> bool) -> bool {
        (y..y + h).all(|yy| (x..x + w).all(|xx| ok(self.map.get(Pos::new(xx, yy)))))
    }

    /// A street along row `sy` from `x0` to `x1`.
    fn street(&mut self, sy: i32, x0: i32, x1: i32) {
        for x in x0..=x1 {
            let p = Pos::new(x, sy);
            if matches!(
                self.map.get(p),
                Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Tree
            ) {
                self.map.set(p, Tile::Path);
            }
        }
    }

    /// The square, the streets and every building and farm of the town. Returns
    /// the number of places, which is the id the hamlet's first place will take.
    fn town(&mut self, home_names: &[String], homes: usize) -> usize {
        let (size, band) = (self.size, self.band);
        let c = size / 2;
        let tx1 = band.x0 - 12;
        let cx = tx1 - 6;
        // The square and its well and stalls.
        for dy in -3..=3 {
            for dx in -3..=3 {
                self.map.set(Pos::new(cx + dx, c + dy), Tile::Path);
            }
        }
        let corners = [(-3, -3), (3, -3), (3, 3), (-3, 3)];
        let start = self.rng.below(4) as usize;
        for k in 0..2 + self.rng.below(2) as usize {
            let (dx, dy) = corners[(start + k) % 4];
            self.map.set(Pos::new(cx + dx, c + dy), Tile::Stall);
        }
        self.map.set(Pos::new(cx, c - 1), Tile::Well);
        self.push_place(
            PlaceKind::Square,
            "Market Square".to_string(),
            Pos::new(cx - 3, c - 3),
            7,
            7,
            Pos::new(cx, c + 2),
            false,
        );
        self.push_place(
            PlaceKind::Well,
            "The Well".to_string(),
            Pos::new(cx, c - 1),
            1,
            1,
            Pos::new(cx, c),
            false,
        );
        self.mark(cx - 3, c - 3, 7, 7);
        // The spine, and the street that leads east to the trail.
        for y in 10..size - 10 {
            let p = Pos::new(cx, y);
            if !self.taken[self.idx(cx, y)] {
                self.map.set(p, Tile::Path);
                let i = self.idx(cx, y);
                self.taken[i] = true;
            }
        }
        self.street(c, 8, band.x0 - 8);

        let mut queue = vec![
            Item::Tavern,
            Item::Store,
            Item::Shrine,
            Item::Workshop(0),
            Item::Workshop(1),
        ];
        queue.extend((0..homes).map(Item::Home));
        let streets: Vec<i32> = [0, -1, 1, -2, 2, -3, 3]
            .iter()
            .map(|k| c + 7 * k)
            .filter(|&y| y >= 14 && y <= size - 18)
            .collect();
        self.rows(&queue, home_names, &streets, 8, tx1, 0);

        // Two farms in the south-west of the town.
        for number in 0..2 {
            self.farm(8, tx1 - 8, number, false);
        }
        self.places.len()
    }

    /// The hamlet: a few homes and one farm east of the band.
    fn hamlet(&mut self, home_names: &[String], first_home: usize) {
        let (size, band) = (self.size, self.band);
        let c = size / 2;
        let x0 = band.x1 + 7;
        let queue: Vec<Item> = (first_home..home_names.len()).map(Item::Home).collect();
        let streets = [c + 4, c - 3, c + 11, c - 10];
        for &sy in &streets {
            self.street(sy, band.x1 + 4, size - 6);
        }
        self.rows(&queue, home_names, &streets, x0, size - 6, 100);
        self.farm(x0, size - 7, 9, true);
    }

    /// Places the items in order along the streets, north of each.
    fn rows(
        &mut self,
        queue: &[Item],
        home_names: &[String],
        streets: &[i32],
        x0: i32,
        x1: i32,
        salt: u64,
    ) {
        let dims: Vec<(i32, i32)> = queue
            .iter()
            .map(|item| match item {
                Item::Home(_) => (self.rng.range(3, 5), self.rng.range(3, 4)),
                _ => (self.rng.range(5, 7), self.rng.range(4, 5)),
            })
            .collect();
        let mut next = 0;
        for &sy in streets {
            if x0 > x1 {
                break;
            }
            self.street(sy, x0, x1);
            let mut x = x0;
            while x <= x1 && next < queue.len() {
                let (bw, bh) = dims[next];
                let cy = sy - 1 - bh;
                if x + bw - 1 <= x1
                    && cy >= 2
                    && self.all_tiles(x, cy, bw, bh, natural)
                    && !self.taken_near(x, cy, bw, bh, 1)
                {
                    let door_x = x + self.rng.below(bw as u32) as i32;
                    let (kind, name) = self.building_name(queue[next], home_names, salt);
                    self.build(kind, name, x, cy, bw, bh, door_x);
                    x += bw + 1 + self.rng.below(3) as i32;
                    next += 1;
                } else {
                    x += 1;
                }
            }
        }
        assert!(
            next == queue.len(),
            "the scenario's layout left a building unplaced"
        );
    }

    fn building_name(
        &mut self,
        item: Item,
        home_names: &[String],
        salt: u64,
    ) -> (PlaceKind, String) {
        let mut names_rng = Rng::new(
            self.seed,
            stream::GENESIS,
            500 + salt + self.places.len() as u64,
        );
        match item {
            Item::Tavern => (PlaceKind::Tavern, names::tavern(&mut names_rng)),
            Item::Store => (PlaceKind::Store, names::store(&mut names_rng)),
            Item::Shrine => (PlaceKind::Shrine, names::shrine(&mut names_rng)),
            Item::Workshop(j) => {
                let family = names::family(&mut names_rng);
                let what = if j % 2 == 0 { "Forge" } else { "Joinery" };
                (PlaceKind::Workshop, format!("{family} {what}"))
            }
            Item::Home(j) => (PlaceKind::Home, home_names[j].clone()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn build(
        &mut self,
        kind: PlaceKind,
        name: String,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        door_x: i32,
    ) {
        for dy in 0..h {
            for dx in 0..w {
                let tile = if dy == h - 1 { Tile::Wall } else { Tile::Roof };
                self.map.set(Pos::new(x + dx, y + dy), tile);
            }
        }
        let door = Pos::new(door_x, y + h - 1);
        self.map.set(door, Tile::Door);
        self.map.set(Pos::new(door_x, y + h), Tile::Path);
        self.mark(x, y, w, h);
        self.push_place(kind, name, Pos::new(x, y), w, h, door, true);
    }

    /// A field inside an unbroken fence with one gate of dirt in the middle of the
    /// south side, on the first open ground found scanning the south first.
    fn farm(&mut self, x0: i32, x1: i32, number: usize, small: bool) {
        let (fw, fh) = if small {
            (5, 4)
        } else {
            (self.rng.range(6, 8), self.rng.range(4, 5))
        };
        let mut y = self.size - 12 - fh;
        while y >= 10 {
            for x in x0 + 1..=x1 - fw {
                if self.all_tiles(x - 1, y - 1, fw + 2, fh + 2, natural)
                    && !self.taken_near(x - 1, y - 1, fw + 2, fh + 2, 1)
                {
                    self.fence(x, y, fw, fh, number);
                    return;
                }
            }
            y -= 1;
        }
        panic!("the scenario's layout left a farm unplaced");
    }

    fn fence(&mut self, x: i32, y: i32, w: i32, h: i32, number: usize) {
        for yy in y - 1..=y + h {
            for xx in x - 1..=x + w {
                let inside = xx >= x && xx < x + w && yy >= y && yy < y + h;
                let tile = if inside {
                    Tile::Field
                } else if xx == x + w / 2 && yy == y + h {
                    Tile::Dirt
                } else {
                    Tile::Fence
                };
                self.map.set(Pos::new(xx, yy), tile);
            }
        }
        self.mark(x - 1, y - 1, w + 2, h + 2);
        let mut names_rng = Rng::new(self.seed, stream::GENESIS, 900 + number as u64);
        let name = format!("{} Farm", names::family(&mut names_rng));
        self.push_place(
            PlaceKind::Farm,
            name,
            Pos::new(x, y),
            w,
            h,
            Pos::new(x + w / 2, y + h),
            false,
        );
    }

    /// Every tile reachable on foot from a start tile.
    fn reach(&self, start: Pos) -> Vec<bool> {
        let mut seen = vec![false; self.taken.len()];
        let mut queue = VecDeque::new();
        seen[self.idx(start.x, start.y)] = true;
        queue.push_back(start);
        while let Some(p) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let q = Pos::new(p.x + dx, p.y + dy);
                if self.map.walkable(q) && !seen[self.idx(q.x, q.y)] {
                    seen[self.idx(q.x, q.y)] = true;
                    queue.push_back(q);
                }
            }
        }
        seen
    }

    /// Lays dirt from every entry that cannot be reached to the nearest tile that can,
    /// never through the band.
    fn connect(&mut self) {
        let origin = self.places[0].entry;
        let mut reached = self.reach(origin);
        for i in 0..self.places.len() {
            let entry = self.places[i].entry;
            if reached[self.idx(entry.x, entry.y)] {
                continue;
            }
            let n = self.taken.len();
            let mut prev = vec![usize::MAX; n];
            let mut seen = vec![false; n];
            let mut queue = VecDeque::new();
            seen[self.idx(entry.x, entry.y)] = true;
            queue.push_back(entry);
            while let Some(p) = queue.pop_front() {
                let pi = self.idx(p.x, p.y);
                if reached[pi] {
                    let mut at = pi;
                    while at != usize::MAX {
                        let t = Pos::new(
                            (at % self.size as usize) as i32,
                            (at / self.size as usize) as i32,
                        );
                        if !self.map.get(t).walkable() {
                            self.map.set(t, Tile::Dirt);
                        }
                        at = prev[at];
                    }
                    break;
                }
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let q = Pos::new(p.x + dx, p.y + dy);
                    if !self.map.contains(q) || (self.band.x0..self.band.x1).contains(&q.x) {
                        continue;
                    }
                    let t = self.map.get(q);
                    let qi = self.idx(q.x, q.y);
                    if (t.walkable() || matches!(t, Tile::Tree | Tile::Rock)) && !seen[qi] {
                        seen[qi] = true;
                        prev[qi] = pi;
                        queue.push_back(q);
                    }
                }
            }
            reached = self.reach(origin);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use world::Scenario;

    use super::*;

    fn params(seed: u64) -> Params {
        Params {
            seed,
            scenario: Scenario::Road,
            ..Params::default()
        }
    }

    /// Steps on foot between two tiles, or `None`.
    fn walk(w: &World, a: Pos, b: Pos) -> Option<u32> {
        let n = w.map.size();
        let mut dist = vec![u32::MAX; (n * n) as usize];
        let mut q = VecDeque::new();
        dist[(a.y * n + a.x) as usize] = 0;
        q.push_back(a);
        while let Some(p) = q.pop_front() {
            if p == b {
                return Some(dist[(p.y * n + p.x) as usize]);
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let v = Pos::new(p.x + dx, p.y + dy);
                if w.map.walkable(v) && dist[(v.y * n + v.x) as usize] == u32::MAX {
                    dist[(v.y * n + v.x) as usize] = dist[(p.y * n + p.x) as usize] + 1;
                    q.push_back(v);
                }
            }
        }
        None
    }

    fn east(w: &World, id: PlaceId) -> bool {
        w.place(id).entry.x >= band(&w.params).x1
    }

    #[test]
    fn the_same_parameters_give_the_same_world() {
        for seed in 1..=8 {
            assert_eq!(generate(&params(seed)), generate(&params(seed)));
            assert_eq!(
                crate::generate(&params(seed)).hash(),
                generate(&params(seed)).hash()
            );
        }
        assert_ne!(generate(&params(1)).hash(), generate(&params(2)).hash());
    }

    #[test]
    fn the_size_and_the_population_follow_the_parameters() {
        let w = generate(&params(1));
        assert_eq!(w.map.size(), 96);
        assert!((16..=32).contains(&w.people.len()));
        let big = generate(&Params {
            size: 112,
            people: 24,
            ..params(3)
        });
        assert_eq!((big.map.size(), big.people.len()), (112, 24));
        let small = generate(&Params {
            size: 44,
            people: 40,
            ..params(3)
        });
        assert_eq!((small.map.size(), small.people.len()), (96, 32));
    }

    #[test]
    fn the_band_is_solid_forest_but_for_the_trail() {
        for seed in 1..=16 {
            let w = generate(&params(seed));
            let b = band(&w.params);
            assert!((5..=8).contains(&(b.x1 - b.x0)));
            for y in 0..w.map.size() {
                for x in b.x0..b.x1 {
                    let gap = (b.gap_y..b.gap_y + 2).contains(&y);
                    assert_eq!(
                        w.map.get(Pos::new(x, y)) == Tile::Tree,
                        !gap,
                        "seed {seed} at {x},{y}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_band_separates_the_hamlet_from_the_town_except_by_a_long_trail() {
        for seed in 1..=16 {
            let mut w = generate(&params(seed));
            let b = band(&w.params);
            let square = w.places[0].entry;
            let home = w
                .places
                .iter()
                .filter(|p| p.kind == PlaceKind::Home && p.entry.x >= b.x1)
                .map(|p| p.entry)
                .next()
                .expect("a home in the hamlet");
            let around =
                walk(&w, home, square).unwrap_or_else(|| panic!("seed {seed}: no way round"));
            let straight = home.steps_to(square);
            assert!(
                around >= 3 * straight,
                "seed {seed}: walk {around} straight {straight}"
            );
            // With the trail shut there is no way at all.
            for y in b.gap_y..b.gap_y + 2 {
                for x in b.x0..b.x1 {
                    w.map.set(Pos::new(x, y), Tile::Tree);
                }
            }
            assert_eq!(walk(&w, home, square), None, "seed {seed}");
        }
    }

    #[test]
    fn the_hamlet_is_small_and_has_a_farm() {
        for seed in 1..=16 {
            let w = generate(&params(seed));
            let hamlet: Vec<&Place> = w.places.iter().filter(|p| east(&w, p.id)).collect();
            let homes = hamlet.iter().filter(|p| p.kind == PlaceKind::Home).count();
            assert!((2..=4).contains(&homes), "seed {seed}: {homes} homes");
            assert_eq!(
                hamlet.iter().filter(|p| p.kind == PlaceKind::Farm).count(),
                1
            );
            assert_eq!(hamlet.len(), homes + 1);
        }
    }

    #[test]
    fn at_least_three_people_cross_the_band_every_day() {
        for seed in 1..=16 {
            let w = generate(&params(seed));
            let cross = w
                .people
                .iter()
                .filter(|p| east(&w, p.home) != east(&w, p.work))
                .count();
            assert!(cross >= 3, "seed {seed}: {cross} commuters");
            let hamlet = w.people.iter().filter(|p| east(&w, p.home)).count();
            assert!(hamlet >= 3, "seed {seed}: {hamlet} in the hamlet");
        }
    }

    #[test]
    fn everyone_can_reach_home_and_work_and_the_town_has_its_tools() {
        for seed in 1..=16 {
            let w = generate(&params(seed));
            let square = w.places[0].entry;
            for p in &w.people {
                for id in [p.home, p.work] {
                    assert!(
                        walk(&w, square, w.place(id).entry).is_some(),
                        "seed {seed}: {} cannot reach {}",
                        p.name,
                        w.place(id).name
                    );
                }
                for s in &p.routine {
                    assert!(walk(&w, square, w.place(s.place).entry).is_some());
                }
            }
            assert!(
                w.people
                    .iter()
                    .any(|p| p.trade == "warden" || p.trade == "farmer"),
                "seed {seed}: no axe holder"
            );
            assert!(
                w.people.iter().any(|p| p.trade == "farmer"),
                "seed {seed}: no farmer"
            );
            assert!(w
                .places
                .iter()
                .any(|p| p.kind == PlaceKind::Tavern && !east(&w, p.id)));
            for p in &w.people {
                assert_eq!(w.place(p.home).kind, PlaceKind::Home);
            }
        }
    }

    #[test]
    fn the_land_holds_mature_forest_and_no_road_through_it() {
        let w = generate(&params(1));
        let b = band(&w.params);
        let trees = (0..w.map.size())
            .flat_map(|y| (b.x0..b.x1).map(move |x| Pos::new(x, y)))
            .filter(|&p| w.map.get(p) == Tile::Tree)
            .count();
        assert!(trees as i32 >= (b.x1 - b.x0) * (w.map.size() - 2));
        assert!(w.lair.is_none() && w.wild.is_empty());
    }
}
