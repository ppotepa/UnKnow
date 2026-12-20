//! The seed suite's checks of the brief's list (requirement 27, docs/gameplay.md): faults a seed must
//! not show, found over seeds 1 to 50 of the default town. Each test names its seed and the tile,
//! place or person at fault. Tests only: nothing here changes the generator or the world.
//!
//! The list, and where each item is checked, is in docs/gameplay.md#acceptance-checks. This file holds the items
//! that the genesis crate alone can see: walls and doors, farm fences, objects inside objects,
//! routes of the people, and the reachable side of furniture and wells.

use std::collections::VecDeque;

use genesis::generate;
use world::rooms::{self, Furn};
use world::{Map, Params, PlaceKind, Pos, Tile, World};

const SEEDS: std::ops::RangeInclusive<u64> = 1..=50;

fn town(seed: u64) -> World {
    generate(&Params { seed, ..Params::default() })
}

/// Runs `check` on each seed and fails once, listing the first fault of every seed that has one.
fn over_seeds(check: impl Fn(&World) -> Result<(), String>) {
    let failures: Vec<String> = SEEDS.filter_map(|seed| check(&town(seed)).err().map(|what| format!("seed {seed}: {what}"))).collect();
    assert!(failures.is_empty(), "{} of 50 seeds failed:\n{}", failures.len(), failures.join("\n"));
}

/// The tiles a breadth-first search over `walk` reaches from `start`, the start included.
struct Reached {
    w: i32,
    h: i32,
    cells: Vec<bool>,
}

impl Reached {
    fn from(map: &Map, start: Pos, walk: impl Fn(Pos) -> bool) -> Reached {
        Reached::on_grid(map.size(), map.size(), start, walk)
    }

    /// The same search on a grid of `w` by `h` tiles, for a room.
    fn on_grid(w: i32, h: i32, start: Pos, walk: impl Fn(Pos) -> bool) -> Reached {
        let mut reached = Reached { w, h, cells: vec![false; (w * h) as usize] };
        let index = |p: Pos| (p.y * w + p.x) as usize;
        let inside = |p: Pos| p.x >= 0 && p.y >= 0 && p.x < w && p.y < h;
        let mut queue = VecDeque::new();
        if inside(start) {
            reached.cells[index(start)] = true;
            queue.push_back(start);
        }
        while let Some(p) = queue.pop_front() {
            for q in [Pos::new(p.x + 1, p.y), Pos::new(p.x - 1, p.y), Pos::new(p.x, p.y + 1), Pos::new(p.x, p.y - 1)] {
                if inside(q) && !reached.cells[index(q)] && walk(q) {
                    reached.cells[index(q)] = true;
                    queue.push_back(q);
                }
            }
        }
        reached
    }

    fn has(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.w && p.y < self.h && self.cells[(p.y * self.w + p.x) as usize]
    }
}

fn square(w: &World) -> &world::Place {
    w.places.iter().find(|p| p.kind == PlaceKind::Square).expect("a square")
}

/// The search over the whole map from the square's entry, the start of every walk.
fn from_square(w: &World) -> Reached {
    Reached::from(&w.map, square(w).entry, |p| w.map.walkable(p))
}

fn inside_rect(corner: Pos, width: i32, height: i32, p: Pos) -> bool {
    p.x >= corner.x && p.x < corner.x + width && p.y >= corner.y && p.y < corner.y + height
}

fn neighbours(p: Pos) -> [Pos; 4] {
    [Pos::new(p.x + 1, p.y), Pos::new(p.x - 1, p.y), Pos::new(p.x, p.y + 1), Pos::new(p.x, p.y - 1)]
}

/// Wrong collisions: every tile kind is walkable or solid as the rule says, and every door is the
/// entrance of a building, so no door opens onto open ground.
#[test]
fn walkability_follows_the_rule_of_each_tile() {
    fn rule(t: Tile) -> bool {
        matches!(t, Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Path | Tile::Field | Tile::Door | Tile::Bridge | Tile::GateOpen)
    }
    over_seeds(|w| {
        let n = w.map.size();
        for y in 0..n {
            for x in 0..n {
                let p = Pos::new(x, y);
                let t = w.map.get(p);
                if w.map.walkable(p) != rule(t) {
                    return Err(format!("{t:?} at tile {x},{y} is {} but the rule says {}", if w.map.walkable(p) { "walkable" } else { "solid" }, if rule(t) { "walkable" } else { "solid" }));
                }
                if t == Tile::Door && !w.places.iter().any(|b| b.indoor && b.entry == p) {
                    return Err(format!("door at tile {x},{y} belongs to no building: it opens onto open ground"));
                }
            }
        }
        Ok(())
    });
}

/// Broken fences: each farm is a field inside a closed fence with exactly one gap of dirt in the
/// middle of its south side, and every fence tile of the map belongs to such a ring.
#[test]
fn every_farm_fence_is_closed_with_one_gate() {
    over_seeds(|w| {
        if !w.places.iter().any(|p| p.kind == PlaceKind::Farm) {
            return Err("no farm at all, so nothing is checked".to_string());
        }
        let mut ring_tiles = std::collections::HashSet::new();
        for f in w.places.iter().filter(|p| p.kind == PlaceKind::Farm) {
            let mut gaps = Vec::new();
            for y in f.corner.y - 1..=f.corner.y + f.height {
                for x in f.corner.x - 1..=f.corner.x + f.width {
                    let p = Pos::new(x, y);
                    if inside_rect(f.corner, f.width, f.height, p) {
                        if w.map.get(p) != Tile::Field {
                            return Err(format!("{} (place {}): {:?} inside the fenced field at {x},{y}", f.name, f.id.0, w.map.get(p)));
                        }
                        continue;
                    }
                    ring_tiles.insert(p);
                    match w.map.get(p) {
                        Tile::Fence => {}
                        Tile::GateOpen => gaps.push(p),
                        other => return Err(format!("{} (place {}): fence ring broken by {other:?} at {x},{y}", f.name, f.id.0)),
                    }
                }
            }
            let gate = Pos::new(f.corner.x + f.width / 2, f.corner.y + f.height);
            if gaps != [gate] {
                return Err(format!("{} (place {}): gaps at {gaps:?}, expected one at {},{}", f.name, f.id.0, gate.x, gate.y));
            }
        }
        for y in 0..w.map.size() {
            for x in 0..w.map.size() {
                let p = Pos::new(x, y);
                if w.map.get(p) == Tile::Fence && !ring_tiles.contains(&p) {
                    return Err(format!("fence at tile {x},{y} belongs to no farm"));
                }
            }
        }
        Ok(())
    });
}

/// Objects inside objects: no two buildings overlap, a building's footprint holds only its walls,
/// roof and door, no wall, roof or door stands outside a building, and no tree, rock, water,
/// well, stall or fence lies inside a building or a farm's field.
#[test]
fn no_object_is_inside_another() {
    over_seeds(|w| {
        let indoor: Vec<&world::Place> = w.places.iter().filter(|p| p.indoor).collect();
        for (i, a) in indoor.iter().enumerate() {
            for b in &indoor[i + 1..] {
                let overlap = (a.corner.x..a.corner.x + a.width).any(|x| (a.corner.y..a.corner.y + a.height).any(|y| inside_rect(b.corner, b.width, b.height, Pos::new(x, y))));
                if overlap {
                    return Err(format!("{} (place {}) and {} (place {}) overlap", a.name, a.id.0, b.name, b.id.0));
                }
            }
        }
        let n = w.map.size();
        for y in 0..n {
            for x in 0..n {
                let p = Pos::new(x, y);
                let t = w.map.get(p);
                let building = indoor.iter().find(|b| inside_rect(b.corner, b.width, b.height, p));
                let farm = w.places.iter().find(|f| f.kind == PlaceKind::Farm && inside_rect(f.corner, f.width, f.height, p));
                match building {
                    Some(b) if !matches!(t, Tile::Wall | Tile::Roof | Tile::Door) => {
                        return Err(format!("{t:?} inside {} (place {}) at tile {x},{y}", b.name, b.id.0));
                    }
                    None if matches!(t, Tile::Wall | Tile::Roof | Tile::Door) => {
                        return Err(format!("{t:?} outside every building at tile {x},{y}"));
                    }
                    _ => {}
                }
                if (building.is_some() || farm.is_some()) && matches!(t, Tile::Tree | Tile::Rock | Tile::Water | Tile::Well | Tile::Stall | Tile::Fence) {
                    return Err(format!("{t:?} inside a building or field at tile {x},{y}"));
                }
            }
        }
        Ok(())
    });
}

/// People outside reachable ground: every place a person is routed to (home, work and each slot
/// of the routine) has a walkable entry that the square reaches. A route that is cut off is a
/// person who can never arrive, which is the static cause of a stuck walk.
#[test]
fn every_routine_place_is_reachable() {
    over_seeds(|w| {
        let reached = from_square(w);
        for p in &w.people {
            for slot in &p.routine {
                let place = w.place(slot.place);
                if !w.map.walkable(place.entry) {
                    return Err(format!("entry of {} (place {}) is not walkable, routed to by {}", place.name, place.id.0, p.name));
                }
                if !reached.has(place.entry) {
                    return Err(format!("entry of {} (place {}) is cut off from the square, routed to by {}", place.name, place.id.0, p.name));
                }
            }
        }
        Ok(())
    });
}

/// Unreachable interactions: every well has a walkable side the square reaches, and every piece of
/// furniture a person uses (bed, table, bench, hearth, counter, shelf) has a side inside its room that
/// the room's door reaches. Barrels, anvils and altars are not interactions yet (`world::capabilities`
/// has no object for them): a barrel behind the tavern counter is sealed off, the known fault W6.
#[test]
fn every_well_and_piece_of_furniture_has_a_reachable_side() {
    over_seeds(|w| {
        let reached = from_square(w);
        let n = w.map.size();
        for y in 0..n {
            for x in 0..n {
                let p = Pos::new(x, y);
                if w.map.get(p) == Tile::Well && !neighbours(p).iter().any(|&q| w.map.walkable(q) && reached.has(q)) {
                    return Err(format!("well at tile {x},{y} has no side the square reaches"));
                }
            }
        }
        for p in w.places.iter().filter(|p| p.indoor) {
            let room = rooms::lay(w, p.id);
            let door = Pos::new(room.door, room.h - 1);
            let walk = |q: Pos| q == door || (q.x >= 1 && q.y >= 1 && q.x < room.w - 1 && q.y < room.h - 1 && !room.furniture.iter().any(|&(_, f)| f == q));
            let inside_reach = Reached::on_grid(room.w, room.h, door, walk);
            for &(f, at) in &room.furniture {
                if !matches!(f, Furn::Bed | Furn::Table | Furn::Bench | Furn::Hearth | Furn::Counter | Furn::Shelf) {
                    continue;
                }
                let sides = neighbours(at).into_iter().filter(|&q| inside_reach.has(q)).count();
                if sides == 0 {
                    return Err(format!("{f:?} in {} at tile {},{} has no side the room's door reaches", p.name, at.x, at.y));
                }
            }
        }
        Ok(())
    });
}
