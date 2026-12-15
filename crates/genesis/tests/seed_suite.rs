//! The seed suite: fifty generated towns, each checked against the invariants of
//! the generator and the rooms. A failure names its seed and the tile or place
//! where the fault is. Tests only: nothing here changes the generator or the world.

use std::collections::VecDeque;

use genesis::generate;
use world::rooms::{self, Furn};
use world::{Map, Params, PlaceKind, Pos, Tile, World};

const SEEDS: std::ops::RangeInclusive<u64> = 1..=50;

fn town(seed: u64) -> World {
    generate(&Params {
        seed,
        ..Params::default()
    })
}

/// The tiles a breadth-first search reached on a grid of `w` by `h` tiles.
struct Reached {
    w: i32,
    h: i32,
    cells: Vec<bool>,
}

impl Reached {
    /// Searches from `start` over the tiles `walk` accepts; the start itself counts as reached.
    fn from(start: Pos, w: i32, h: i32, walk: impl Fn(Pos) -> bool) -> Reached {
        let inside = |p: Pos| p.x >= 0 && p.y >= 0 && p.x < w && p.y < h;
        let index = |p: Pos| (p.y * w + p.x) as usize;
        let mut reached = Reached {
            w,
            h,
            cells: vec![false; (w * h) as usize],
        };
        let mut queue = VecDeque::new();
        if inside(start) {
            reached.cells[index(start)] = true;
            queue.push_back(start);
        }
        while let Some(p) = queue.pop_front() {
            for q in [
                Pos::new(p.x + 1, p.y),
                Pos::new(p.x - 1, p.y),
                Pos::new(p.x, p.y + 1),
                Pos::new(p.x, p.y - 1),
            ] {
                if inside(q) && !reached.cells[index(q)] && walk(q) {
                    reached.cells[index(q)] = true;
                    queue.push_back(q);
                }
            }
        }
        reached
    }

    fn has(&self, p: Pos) -> bool {
        p.x >= 0
            && p.y >= 0
            && p.x < self.w
            && p.y < self.h
            && self.cells[(p.y * self.w + p.x) as usize]
    }
}

/// The search over the map from the square, the start of every walk.
fn from_square(w: &World) -> Reached {
    let square = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Square)
        .expect("a square");
    let map: &Map = &w.map;
    Reached::from(square.entry, map.size(), map.size(), |p| map.walkable(p))
}

/// Runs `check` on each seed and fails once, listing the first fault of every seed that has one.
fn over_seeds(seeds: impl Iterator<Item = u64>, check: impl Fn(u64) -> Result<(), String>) {
    let failures: Vec<String> = seeds
        .filter_map(|seed| check(seed).err().map(|what| format!("seed {seed}: {what}")))
        .collect();
    assert!(
        failures.is_empty(),
        "{} seed(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn every_door_is_reachable_from_the_square() {
    over_seeds(SEEDS, |seed| {
        let w = town(seed);
        let reached = from_square(&w);
        for p in &w.places {
            if p.indoor {
                if w.map.get(p.entry) != Tile::Door {
                    return Err(format!(
                        "door of {} is {:?}, at place {}",
                        p.name,
                        w.map.get(p.entry),
                        p.id.0
                    ));
                }
                let front = Pos::new(p.entry.x, p.entry.y + 1);
                if !w.map.walkable(front) {
                    return Err(format!(
                        "front of the door of {} is not walkable, at place {}",
                        p.name, p.id.0
                    ));
                }
                if !reached.has(front) {
                    return Err(format!(
                        "front of the door of {} is cut off, at place {}",
                        p.name, p.id.0
                    ));
                }
            } else if !w.map.walkable(p.entry) || !reached.has(p.entry) {
                return Err(format!(
                    "entry of {} is not walkable from the square, at place {}",
                    p.name, p.id.0
                ));
            }
        }
        Ok(())
    });
}

/// The terrain clearing of the generator at the default size: 30 columns and 34 rows either
/// side of the square. Natural ground (grass, tuft) inside it is the town's and must be joined.
/// Natural ground outside it is the forest ring, which the generator leaves unjoined by design:
/// it only joins places, streets and the wild glades of small towns.
const CLEARING_HALF_WIDTH: i32 = 30;
const CLEARING_HALF_HEIGHT: i32 = 34;

#[test]
fn no_walkable_tile_is_cut_off() {
    over_seeds(SEEDS, |seed| {
        let w = town(seed);
        let reached = from_square(&w);
        let n = w.map.size();
        let c = n / 2;
        for y in 0..n {
            for x in 0..n {
                let p = Pos::new(x, y);
                if !w.map.walkable(p) || reached.has(p) {
                    continue;
                }
                let natural = matches!(w.map.get(p), Tile::Grass | Tile::Tuft);
                let in_clearing =
                    (x - c).abs() <= CLEARING_HALF_WIDTH && (y - c).abs() <= CLEARING_HALF_HEIGHT;
                if !natural || in_clearing {
                    return Err(format!(
                        "walkable {:?} cut off, at tile {x},{y}",
                        w.map.get(p)
                    ));
                }
            }
        }
        for p in &w.wild {
            if !reached.has(*p) {
                return Err(format!("wild tile cut off, at tile {},{}", p.x, p.y));
            }
        }
        Ok(())
    });
}

#[test]
fn furniture_stays_inside_its_room_and_off_the_doorstep() {
    over_seeds(SEEDS, |seed| {
        let w = town(seed);
        for p in w.places.iter().filter(|p| p.indoor) {
            let room = rooms::lay(&w, p.id);
            let doorstep = Pos::new(room.door, room.h - 2);
            for (i, &(f, at)) in room.furniture.iter().enumerate() {
                let inside = at.x >= 1 && at.y >= 1 && at.x <= room.w - 2 && at.y <= room.h - 2;
                if !inside {
                    return Err(format!(
                        "{f:?} outside the room of {}, at tile {},{}",
                        p.name, at.x, at.y
                    ));
                }
                if at == doorstep {
                    return Err(format!(
                        "{f:?} on the doorstep of {}, at tile {},{}",
                        p.name, at.x, at.y
                    ));
                }
                if room.furniture[..i].iter().any(|&(_, q)| q == at) {
                    return Err(format!(
                        "two pieces on one tile in {}, at tile {},{}",
                        p.name, at.x, at.y
                    ));
                }
            }
        }
        Ok(())
    });
}

#[test]
fn every_room_spot_is_reachable() {
    over_seeds(SEEDS, |seed| {
        let w = town(seed);
        for p in w.places.iter().filter(|p| p.indoor) {
            let room = rooms::lay(&w, p.id);
            let door = Pos::new(room.door, room.h - 1);
            let walk = |q: Pos| {
                q == door
                    || (q.x >= 1
                        && q.y >= 1
                        && q.x < room.w - 1
                        && q.y < room.h - 1
                        && !room.furniture.iter().any(|&(_, f)| f == q))
            };
            let reached = Reached::from(door, room.w, room.h, walk);
            for (i, &spot) in room.spots.iter().enumerate() {
                if p.kind == PlaceKind::Tavern && i == 0 {
                    // The keeper's spot is sealed (audit W6): the keeper is reached across the counter instead.
                    let counter = Pos::new(spot.x, spot.y + 1);
                    if !room.furniture.contains(&(Furn::Counter, counter)) {
                        return Err(format!(
                            "no counter below the keeper's spot of {}, at tile {},{}",
                            p.name, spot.x, spot.y
                        ));
                    }
                    let across = Pos::new(spot.x, spot.y + 2);
                    if !reached.has(across) {
                        return Err(format!("the tile across the counter from the keeper of {} is cut off, at tile {},{}", p.name, across.x, across.y));
                    }
                } else if !reached.has(spot) {
                    return Err(format!(
                        "spot {i} of {} cannot be reached, at tile {},{}",
                        p.name, spot.x, spot.y
                    ));
                }
            }
        }
        Ok(())
    });
}

#[test]
fn every_person_has_a_home_and_work_that_exist() {
    over_seeds(SEEDS, |seed| {
        let w = town(seed);
        for p in &w.people {
            let exists = |id: kernel::PlaceId| w.places.get(id.index()).filter(|q| q.id == id);
            let Some(home) = exists(p.home) else {
                return Err(format!(
                    "home of {} is not a place, at place {}",
                    p.name, p.home.0
                ));
            };
            if home.kind != PlaceKind::Home {
                return Err(format!(
                    "home of {} is a {:?}, at place {}",
                    p.name, home.kind, p.home.0
                ));
            }
            if exists(p.work).is_none() {
                return Err(format!(
                    "work of {} is not a place, at place {}",
                    p.name, p.work.0
                ));
            }
        }
        Ok(())
    });
}

#[test]
fn generation_is_deterministic() {
    over_seeds(1..=10, |seed| {
        let (a, b) = (town(seed), town(seed));
        if a != b || a.hash() != b.hash() {
            return Err(format!(
                "two generations differ, at the whole world (hash {:x} and {:x})",
                a.hash(),
                b.hash()
            ));
        }
        Ok(())
    });
}
