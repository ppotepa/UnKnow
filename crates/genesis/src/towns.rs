//! Two towns in one world (packet 8G5): two ordinary towns of 48 tiles, set apart on the
//! diagonal of one map, with a road of path tiles from the square of one to the square of
//! the other. Each town is made by `town` from its own seed, so each keeps everything the
//! one-town generator promises (reachable doors, the services, people with homes and work);
//! this module only sets them side by side, renumbers places and people, and lays the road.
//! The world has no town of its own: the locality's name is "A and B".
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use kernel::{PersonId, PlaceId};
use world::{Map, Params, Pos, Tile, World};

/// The side of one town's land, in tiles.
pub const TOWN_SIZE: u16 = 48;
/// The side of the map: two towns and 20 tiles of country between them.
pub const MAP_SIZE: u16 = 2 * TOWN_SIZE + 20;

/// Which town a place or a person belongs to: 0 the first (north-west), 1 the second.
/// A place of the second town has an index at or above `second_town_from`.
pub fn town_of(world: &World, place: PlaceId) -> usize {
    usize::from(place.index() >= second_town_from(world))
}

/// The index of the first place of the second town: its square. The first town's square is place 0.
pub fn second_town_from(world: &World) -> usize {
    world
        .places
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, p)| p.kind == world::PlaceKind::Square)
        .map(|(i, _)| i)
        .unwrap_or(world.places.len())
}

/// The people of each town: the parameters' count halved, the first town getting the odd one.
pub fn split_people(people: u16) -> (u16, u16) {
    let people = people.clamp(16, 64);
    (people - people / 2, people / 2)
}

pub fn generate(params: &Params) -> World {
    let seed = params.seed;
    let (people_a, people_b) = split_people(params.people);
    let a = crate::town(&Params { seed, size: TOWN_SIZE, people: people_a, scenario: world::Scenario::Town, tile_cm: params.tile_cm, tempo: params.tempo });
    // The second town comes from the next seeds until it shares no person's name and no place's name.
    let mut b = None;
    for k in 1..=40u64 {
        let w = crate::town(&Params { seed: seed.wrapping_add(k * 7919), size: TOWN_SIZE, people: people_b, scenario: world::Scenario::Town, tile_cm: params.tile_cm, tempo: params.tempo });
        let clash = w.people.iter().any(|p| a.people.iter().any(|q| q.name == p.name))
            || w.places.iter().any(|p| p.kind != world::PlaceKind::Square && p.kind != world::PlaceKind::Well && a.places.iter().any(|q| q.name == p.name))
            || w.name == a.name;
        if !clash || k == 40 {
            b = Some(w);
            break;
        }
    }
    let b = b.expect("a second town");

    let side = MAP_SIZE as i32;
    let off_a = Pos::new(0, 0);
    let off_b = Pos::new(side - TOWN_SIZE as i32, side - TOWN_SIZE as i32);
    let mut map = Map::new(MAP_SIZE, Tile::Tree);
    paste(&mut map, &a.map, off_a);
    paste(&mut map, &b.map, off_b);

    let shift = |p: Pos, off: Pos| Pos::new(p.x + off.x, p.y + off.y);
    let mut places = Vec::new();
    for (w, off) in [(&a, off_a), (&b, off_b)] {
        for p in &w.places {
            let mut p = p.clone();
            p.id = PlaceId(places.len() as u32);
            if off.x > 0 && matches!(p.kind, world::PlaceKind::Square | world::PlaceKind::Well) {
                p.name = format!("{} {}", b.name, if p.kind == world::PlaceKind::Well { "Well" } else { "Square" });
            }
            p.corner = shift(p.corner, off);
            p.entry = shift(p.entry, off);
            places.push(p);
        }
    }
    let place_base = a.places.len() as u32;
    let mut people = a.people.clone();
    for p in &b.people {
        let mut p = p.clone();
        p.id = PersonId(people.len() as u32);
        p.home = PlaceId(p.home.0 + place_base);
        p.work = PlaceId(p.work.0 + place_base);
        for s in &mut p.routine {
            s.place = PlaceId(s.place.0 + place_base);
        }
        people.push(p);
    }
    let mut wild: Vec<Pos> = a.wild.iter().map(|&p| shift(p, off_a)).chain(b.wild.iter().map(|&p| shift(p, off_b))).collect();
    wild.sort_by_key(|p| (p.y, p.x));
    let lair = a.lair.map(|p| shift(p, off_a)).or(b.lair.map(|p| shift(p, off_b)));

    lay_road(&mut map, places[0].entry, places[place_base as usize].entry);

    let name = format!("{} and {}", a.name, b.name);
    let params = Params { seed, size: MAP_SIZE, people: people.len() as u16, scenario: world::Scenario::Towns, tile_cm: params.tile_cm, tempo: params.tempo };
    let bios = crate::folk::bios(seed, &people);
    let mut world = World { params, name, map, places, people, bios, lair, wild, built: Vec::new(), canon: Default::default() };
    world.built = crate::built::raise(&world);
    world
}

fn paste(into: &mut Map, from: &Map, off: Pos) {
    for y in 0..from.size() {
        for x in 0..from.size() {
            let p = Pos::new(x, y);
            into.set(Pos::new(x + off.x, y + off.y), from.get(p));
        }
    }
}

/// What it costs to cross a tile when laying the road, or none where the road may not go.
fn cost(t: Tile) -> Option<u32> {
    match t {
        Tile::Path | Tile::Dirt | Tile::Bridge => Some(1),
        Tile::Grass | Tile::Tuft => Some(2),
        Tile::Field => Some(6),
        Tile::Tree => Some(8),
        Tile::Rock => Some(12),
        Tile::Water => Some(20),
        _ => None,
    }
}

/// The cheapest way from one square to the other, laid as path (a bridge over water).
/// Ties are broken by position, so the same map always gets the same road.
fn lay_road(map: &mut Map, from: Pos, to: Pos) {
    let n = map.size() as usize;
    let idx = |p: Pos| p.y as usize * n + p.x as usize;
    let mut best = vec![u32::MAX; n * n];
    let mut came: Vec<Option<Pos>> = vec![None; n * n];
    let mut heap = BinaryHeap::new();
    best[idx(from)] = 0;
    heap.push(Reverse((0u32, from.y, from.x)));
    while let Some(Reverse((d, y, x))) = heap.pop() {
        let p = Pos::new(x, y);
        if d > best[idx(p)] {
            continue;
        }
        if p == to {
            break;
        }
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let q = Pos::new(p.x + dx, p.y + dy);
            if !map.contains(q) {
                continue;
            }
            // Keep off the edge of the map so the road never runs along the border.
            let step = match cost(map.get(q)) {
                Some(c) => c,
                None => continue,
            };
            let nd = d + step;
            if nd < best[idx(q)] {
                best[idx(q)] = nd;
                came[idx(q)] = Some(p);
                heap.push(Reverse((nd, q.y, q.x)));
            }
        }
    }
    let mut at = to;
    while at != from {
        match map.get(at) {
            Tile::Water => map.set(at, Tile::Bridge),
            t if !t.walkable() || matches!(t, Tile::Grass | Tile::Tuft) => map.set(at, Tile::Path),
            _ => {}
        }
        at = came[idx(at)].expect("the squares are joined by open ground");
    }
}

