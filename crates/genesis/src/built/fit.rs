//! How one piece of furniture, or one that comes with others, is put into a room: against a wall, in the middle, a
//! table with its seats, a counter with its two sides, a bed for one or two.

use world::built::{units, FixtureKind, Rect, Side, Task, CELL};

use super::draft::{centre, edge, Draft, Wall, Want};
use super::sizes::{self, cells, Make, SEAT_CM};
use crate::rng::Rng;

const ROUND: [bool; 4] = [true; 4];
/// How many places a table with its seats is tried at before the best so far is taken.
const TABLE_TRIES: usize = 48;

fn only(side: Side) -> [bool; 4] {
    let mut out = [false; 4];
    out[side as usize] = true;
    out
}

fn but(side: Side) -> [bool; 4] {
    let mut out = ROUND;
    out[side as usize] = false;
    out
}

/// The point `i` of `n` spread evenly along one side of a box.
fn spread(r: Rect, side: Side, i: i32, n: i32) -> (i32, i32) {
    let (x, y) = edge(r, side);
    if matches!(side, Side::North | Side::South) {
        (r.x0 + r.width() * (2 * i + 1) / (2 * n), y)
    } else {
        (x, r.y0 + r.height() * (2 * i + 1) / (2 * n))
    }
}

/// A level being furnished, with the draws and the means of the house.
pub(crate) struct Fitter<'a> {
    pub d: Draft,
    pub rng: &'a mut Rng,
    /// How large things are made.
    pub make: Make,
    /// 0 poor, 1 like most, 2 rich.
    pub wealth: u8,
    /// What the house cannot do without and does not have, weighted.
    pub missing: u32,
}

impl Fitter<'_> {
    fn seed(&mut self) -> u16 {
        self.rng.below(1 << 16) as u16
    }

    /// The makes to try, the largest first.
    fn makes(&self) -> Vec<Make> {
        [Make::Good, Make::Plain, Make::Small].into_iter().filter(|&m| m <= self.make).collect()
    }

    /// Notes a thing that found no room; `weight` is how badly it is missed, 0 for not at all.
    pub fn lack(&mut self, kind: FixtureKind, weight: u32) -> bool {
        self.d.left.push(kind);
        self.missing += weight;
        false
    }

    /// Puts a thing with its back to a wall that `pick` allows, used from its front by `n` bodies (none for `n` 0;
    /// the first is a must).
    pub fn against(&mut self, room: usize, kind: FixtureKind, task: Task, n: i32, pick: impl Fn(&Draft, Side) -> bool) -> bool {
        let corners = matches!(kind, FixtureKind::Barrel | FixtureKind::Sack | FixtureKind::Crate | FixtureKind::Chest | FixtureKind::Cupboard);
        let seed = self.seed();
        for make in self.makes() {
            let size = sizes::floor(kind, make, self.d.tile);
            for (floor, facing) in self.d.along_walls(self.rng, room, size, corners, |s| pick(&self.d, s)) {
                let wants: Vec<Want> = (0..n).map(|i| Want { task, sides: but(facing.back()), toward: spread(floor, facing, i, n), on: None, must: i == 0 }).collect();
                if self.d.put(room, kind, floor, facing, seed, &wants) {
                    return true;
                }
            }
        }
        false
    }

    /// As `against`, at any wall, noting it when there is no room.
    pub fn stand(&mut self, room: usize, kind: FixtureKind, task: Task, n: i32) -> bool {
        self.against(room, kind, task, n, |_, _| true) || self.lack(kind, 0)
    }

    /// A fire: hearth, oven or forge, against an outer wall for its chimney.
    pub fn fire(&mut self, room: usize, kind: FixtureKind, task: Task, n: i32) -> bool {
        self.against(room, kind, task, n, |d, s| d.outer(room, s))
    }

    /// Puts a thing free in the room, near a position or anywhere, used from any side by `n` bodies.
    pub fn free(&mut self, room: usize, kind: FixtureKind, task: Task, n: i32, near: Option<(i32, i32)>) -> bool {
        let seed = self.seed();
        for make in self.makes() {
            let (w, h) = sizes::floor(kind, make, self.d.tile);
            let ways = if seed & 1 == 0 { [(w, h, Side::South), (h, w, Side::East)] } else { [(h, w, Side::West), (w, h, Side::North)] };
            for (w, h, facing) in ways {
                for floor in self.d.all_over(self.rng, room, (w, h), near) {
                    // the first at its front, the next at its back
                    let wants: Vec<Want> = (0..n).map(|i| Want { task, sides: ROUND, toward: spread(floor, if i % 2 == 0 { facing } else { facing.back() }, i / 2, (n + 1) / 2), on: None, must: i == 0 }).collect();
                    if self.d.put(room, kind, floor, facing, seed, &wants) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// A bed with its head to a wall, for one or for two.
    pub fn bed(&mut self, room: usize, two: bool) -> bool {
        let seed = self.seed();
        for make in self.makes() {
            let size = if two { sizes::bed_for_two(make, self.d.tile) } else { sizes::floor(FixtureKind::Bed, make, self.d.tile) };
            for (floor, facing) in self.d.along_walls(self.rng, room, size, true, |_| true) {
                let n = if two { 2 } else { 1 };
                let wants: Vec<Want> = (0..n)
                    .map(|i| {
                        let (at, mid) = (spread(floor, facing, i, n), centre(floor));
                        let rest = if matches!(facing, Side::North | Side::South) { (at.0, mid.1) } else { (mid.0, at.1) };
                        Want { task: Task::Sleep, sides: but(facing.back()), toward: rest, on: Some((rest, facing)), must: true }
                    })
                    .collect();
                if self.d.put(room, FixtureKind::Bed, floor, facing, seed, &wants) {
                    return true;
                }
            }
        }
        false
    }

    /// A cradle beside a wall.
    pub fn cradle(&mut self, room: usize) -> bool {
        let seed = self.seed();
        let size = sizes::floor(FixtureKind::Cradle, self.make, self.d.tile);
        self.d.along_walls(self.rng, room, size, true, |_| true).into_iter().any(|(floor, facing)| {
            let want = Want { task: Task::Sleep, sides: but(facing.back()), toward: centre(floor), on: Some((centre(floor), facing)), must: true };
            self.d.put(room, FixtureKind::Cradle, floor, facing, seed, &[want])
        })
    }

    /// A seat on a box of floor: as many places as it is long.
    fn seat(&mut self, room: usize, kind: FixtureKind, floor: Rect, facing: Side, seed: u16, task: Task) -> usize {
        let long = floor.width().max(floor.height());
        let n = if kind == FixtureKind::Bench { (long / units(SEAT_CM, self.d.tile)).max(1) } else { 1 };
        let wants: Vec<Want> = (0..n)
            .map(|i| {
                let (at, mid) = (spread(floor, facing, i, n), centre(floor));
                let rest = if matches!(facing, Side::North | Side::South) { (at.0, mid.1) } else { (mid.0, at.1) };
                Want { task, sides: ROUND, toward: rest, on: Some((rest, facing)), must: i == 0 }
            })
            .collect();
        let before = self.d.level.stations.len();
        self.d.put(room, kind, floor, facing, seed, &wants);
        self.d.level.stations.len() - before
    }

    /// A seat against a wall, looking into the room.
    pub fn wall_seat(&mut self, room: usize, kind: FixtureKind) -> bool {
        let seed = self.seed();
        for make in self.makes() {
            let size = sizes::floor(kind, make, self.d.tile);
            for (floor, facing) in self.d.along_walls(self.rng, room, size, false, |_| true) {
                if self.seat(room, kind, floor, facing, seed, Task::Sit) > 0 {
                    return true;
                }
            }
        }
        self.lack(kind, 0)
    }

    /// Seats round a table until `wanted` bodies can sit; gives how many can.
    fn seats(&mut self, room: usize, table: Rect, make: Make, wanted: usize, (kind, benches): (FixtureKind, bool), seed: u16) -> usize {
        let (sw, sd) = sizes::floor(kind, make, self.d.tile);
        let (bw, bd) = sizes::floor(FixtureKind::Bench, make, self.d.tile);
        let mut spots: Vec<(Rect, Side, FixtureKind)> = Vec::new();
        for (side, long) in [(Side::North, table.width()), (Side::South, table.width()), (Side::West, table.height()), (Side::East, table.height())] {
            let beyond = |a0: i32, a1: i32, deep: i32| match side {
                Side::North => Rect::new(table.x0 + a0, table.y0 - deep, table.x0 + a1, table.y0),
                Side::South => Rect::new(table.x0 + a0, table.y1, table.x0 + a1, table.y1 + deep),
                Side::West => Rect::new(table.x0 - deep, table.y0 + a0, table.x0, table.y0 + a1),
                Side::East => Rect::new(table.x1, table.y0 + a0, table.x1 + deep, table.y0 + a1),
            };
            if benches && long >= table.width().max(table.height()) {
                let b = bw.min(long);
                spots.push((beyond((long - b) / 2, (long + b) / 2, bd), side.back(), FixtureKind::Bench));
            } else if long >= 2 * sw + units(15, self.d.tile) {
                for at in [long / 4, long - long / 4] {
                    spots.push((beyond(at - sw / 2, at - sw / 2 + sw, sd), side.back(), kind));
                }
            } else {
                spots.push((beyond((long - sw) / 2, (long - sw) / 2 + sw, sd), side.back(), kind));
            }
        }
        let n = spots.len();
        let mut count = 0;
        for (i, &(floor, facing, kind)) in spots[..].iter().cycle().skip(usize::from(seed) % n).take(n).enumerate() {
            if count >= wanted {
                break;
            }
            count += self.seat(room, kind, floor, facing, seed.wrapping_add(i as u16), Task::Sit);
        }
        count
    }

    /// A table with seats for `wanted`, at least for `least`, against a wall or free in the room. Gives how many can
    /// sit there; 0 when it found no room.
    pub fn table(&mut self, room: usize, wanted: usize, least: usize, seat: (FixtureKind, bool), free: bool) -> usize {
        let seed = self.seed();
        for make in self.makes() {
            let (w, h) = sizes::floor(FixtureKind::Table, make, self.d.tile);
            let mut walls: Vec<(Rect, Side)> = self.d.along_walls(self.rng, room, (w, h), false, |_| true);
            walls.extend(self.d.along_walls(self.rng, room, (h, w), false, |_| true));
            let mut open: Vec<(Rect, Side)> = self.d.all_over(self.rng, room, (w, h), None).into_iter().map(|r| (r, Side::South)).collect();
            open.extend(self.d.all_over(self.rng, room, (h, w), None).into_iter().map(|r| (r, Side::East)));
            let fits = |r: &&(Rect, Side)| self.d.fits(room, r.0);
            // by turns from both, the first kind asked for in front
            let (a, b) = if free { (&open, &walls) } else { (&walls, &open) };
            let mut tries: Vec<(Rect, Side)> = a.iter().filter(fits).take(TABLE_TRIES).copied().collect();
            tries.extend(b.iter().filter(fits).take(TABLE_TRIES).copied());
            let mut best: Option<(usize, Rect, Side)> = None;
            let before = self.d.mark();
            for &(floor, facing) in &tries {
                if !self.d.put(room, FixtureKind::Table, floor, facing, seed, &[]) {
                    continue;
                }
                let n = self.seats(room, floor, make, wanted, seat, seed);
                self.d.back(&before);
                if best.is_none_or(|(m, _, _)| n > m) {
                    best = Some((n, floor, facing));
                }
                if n >= wanted {
                    break;
                }
            }
            if let Some((n, floor, facing)) = best.filter(|b| b.0 >= least) {
                self.d.put(room, FixtureKind::Table, floor, facing, seed, &[]);
                self.seats(room, floor, make, wanted, seat, seed);
                return n;
            }
        }
        0
    }

    /// A counter across a room with the keeper's side toward the wall `back`, open at an end for the keeper to pass,
    /// and shelves behind it.
    pub fn counter(&mut self, room: usize, back: Side) -> bool {
        let seed = self.seed();
        let wall: Wall = self.d.wall(room, back);
        let half = CELL / 2;
        let gap = CELL + half + self.d.reach;
        let shelf = sizes::floor(FixtureKind::Shelf, Make::Plain, self.d.tile).1;
        for make in self.makes() {
            let (long, deep) = sizes::floor(FixtureKind::Counter, make, self.d.tile);
            // the lane of the keeper is the first row of cells clear of the shelves
            let lane = (1..4).map(|k| k * CELL + half).find(|m| *m >= shelf + self.d.reach).unwrap_or(CELL + half);
            for lane in [lane, CELL + half] {
                let d0 = lane + self.d.reach;
                let room_for = wall.length() - gap - long;
                if room_for < 0 || d0 + deep + gap > wall.depth() {
                    continue;
                }
                let mut starts: Vec<i32> = [0, room_for, gap, wall.length() - long].into_iter().chain((gap..=room_for).step_by(half as usize)).collect();
                let n = starts.len();
                starts.rotate_left(self.rng.below(n as u32) as usize);
                for a in starts {
                    if a < 0 || a + long > wall.length() {
                        continue;
                    }
                    let floor = wall.rect(a, a + long, d0, d0 + deep);
                    let front = back.back();
                    let want = |task: Task, side: Side, i: i32| Want { task, sides: only(side), toward: spread(floor, side, i, 2), on: None, must: i == 0 };
                    let wants = [want(Task::Serve, back, 0), want(Task::Serve, back, 1), want(Task::Buy, front, 0), want(Task::Buy, front, 1)];
                    if self.d.put(room, FixtureKind::Counter, floor, front, seed, &wants) {
                        for _ in 0..1 + usize::from(self.wealth) {
                            if !self.against(room, FixtureKind::Shelf, Task::Fetch, 1, |_, s| s == back) {
                                self.lack(FixtureKind::Shelf, 0);
                            }
                        }
                        return true;
                    }
                }
            }
        }
        false
    }

    /// A rug on what floor is left.
    pub fn rug(&mut self, room: usize) -> bool {
        let seed = self.seed();
        for make in self.makes() {
            let (w, h) = sizes::floor(FixtureKind::Rug, make, self.d.tile);
            let (w, h, facing) = if seed & 1 == 0 { (w, h, Side::South) } else { (h, w, Side::East) };
            let middle = centre(self.d.wall(room, Side::North).room);
            for floor in self.d.all_over(self.rng, room, (w, h), Some(middle)) {
                if self.d.put(room, FixtureKind::Rug, floor, facing, seed, &[]) {
                    return true;
                }
            }
        }
        false
    }

    /// The altar, the lane before it and the pews in rows with an aisle between them, along the wall `back`.
    pub fn altar_and_pews(&mut self, room: usize, back: Side) -> bool {
        let seed = self.seed();
        let wall = self.d.wall(room, back);
        let (half, reach) = (CELL / 2, self.d.reach);
        let (long, deep) = sizes::floor(FixtureKind::Altar, self.make, self.d.tile);
        // the aisle is a column of cells, the altar stands across its end
        if long > wall.length() {
            return false;
        }
        let columns = wall.length() / CELL;
        let aisle = (columns / 2 - self.rng.below(2) as i32) * CELL + half;
        let a = (aisle - long / 2).clamp(0, wall.length() - long);
        let lane = CELL + half;
        let front = back.back();
        // with a lane behind it for who serves there, or straight against the wall
        let put = [lane + reach, 0].into_iter().find(|&d0| {
            let floor = wall.rect(a, a + long, d0, d0 + deep);
            let mut wants: Vec<Want> = (0..3).map(|i| Want { task: Task::Pray, sides: only(front), toward: spread(floor, front, [1, 0, 2][i as usize], 3), on: None, must: i == 0 }).collect();
            wants.push(Want { task: Task::Work, sides: if d0 > 0 { only(back) } else { but(back) }, toward: edge(floor, if d0 > 0 { back } else { front }), on: None, must: true });
            wall.depth() >= d0 + deep + cells(150, self.d.tile) * CELL && self.d.put(room, FixtureKind::Altar, floor, front, seed, &wants)
        });
        let Some(d0) = put else { return false };
        // who prays stands in the first row of cells clear of the altar; the pews begin behind them
        let pray = (0..).map(|k| k * CELL + half).find(|m| *m >= d0 + deep + reach).unwrap_or(0);
        let (_, thick) = sizes::floor(FixtureKind::Bench, Make::Plain, self.d.tile);
        let most = units(4 * SEAT_CM + 10, self.d.tile);
        let sides = [(0, aisle - CELL), (aisle + CELL, wall.length())];
        let mut row = pray + CELL + (CELL - thick) / 2;
        while row + thick <= wall.depth() {
            for (i, &(a0, a1)) in sides.iter().enumerate() {
                // a pew reaches from the aisle outward, no longer than four places; shorter where it does not fit
                let mut size = (a1 - a0).min(most);
                while size >= units(SEAT_CM, self.d.tile) {
                    let from = if i == 0 { a1 - size } else { a0 };
                    if self.seat(room, FixtureKind::Bench, wall.rect(from, from + size, row, row + thick), back, seed.wrapping_add(row as u16), Task::Pray) > 0 {
                        break;
                    }
                    size -= CELL;
                }
                if size < units(SEAT_CM, self.d.tile) {
                    self.lack(FixtureKind::Bench, 0);
                }
            }
            row += cells(90, self.d.tile) * CELL;
        }
        true
    }
}
