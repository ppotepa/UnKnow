//! Geometry shared by the town and road generators.

use std::collections::VecDeque;

use kernel::{stream, PlaceId};
use world::{Map, Place, PlaceKind, Pos, Tile};

use crate::{names, rng::Rng};

#[derive(Clone, Copy)]
pub(crate) enum Building {
    Tavern,
    Store,
    Shrine,
    Workshop(usize),
    Home(usize),
}

pub(crate) fn natural(tile: Tile) -> bool {
    matches!(tile, Tile::Grass | Tile::Tuft)
}

pub(crate) fn building_name(seed: u64, salt: u64, count: usize, item: Building, homes: &[String]) -> (PlaceKind, String) {
    let mut rng = Rng::new(seed, stream::GENESIS, 500 + salt + count as u64);
    match item {
        Building::Tavern => (PlaceKind::Tavern, names::tavern(&mut rng)),
        Building::Store => (PlaceKind::Store, names::store(&mut rng)),
        Building::Shrine => (PlaceKind::Shrine, names::shrine(&mut rng)),
        Building::Workshop(index) => {
            let family = names::family(&mut rng);
            let trade = if index % 2 == 0 { "Forge" } else { "Joinery" };
            (PlaceKind::Workshop, format!("{family} {trade}"))
        }
        Building::Home(index) => (PlaceKind::Home, homes[index].clone()),
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn add_place(places: &mut Vec<Place>, kind: PlaceKind, name: String, corner: Pos, width: i32, height: i32, entry: Pos, indoor: bool) {
    let id = PlaceId(places.len() as u32);
    places.push(Place { id, kind, name, corner, width, height, entry, indoor });
}

pub(crate) fn building_tiles(map: &mut Map, corner: Pos, width: i32, height: i32, door_x: i32) -> Pos {
    for dy in 0..height {
        for dx in 0..width {
            let tile = if dy == height - 1 { Tile::Wall } else { Tile::Roof };
            map.set(Pos::new(corner.x + dx, corner.y + dy), tile);
        }
    }
    let door = Pos::new(door_x, corner.y + height - 1);
    map.set(door, Tile::Door);
    map.set(Pos::new(door_x, corner.y + height), Tile::Path);
    door
}

pub(crate) fn taken_near(taken: &[bool], size: i32, x: i32, y: i32, w: i32, h: i32, margin: i32) -> bool {
    let xs = (x - margin).max(0)..(x + w + margin).min(size);
    let ys = (y - margin).max(0)..(y + h + margin).min(size);
    ys.into_iter().any(|row| xs.clone().any(|column| taken[(row * size + column) as usize]))
}

pub(crate) fn all_tiles(map: &Map, x: i32, y: i32, w: i32, h: i32, ok: fn(Tile) -> bool) -> bool {
    (y..y + h).all(|row| (x..x + w).all(|column| ok(map.get(Pos::new(column, row)))))
}

fn neighbours(pos: Pos) -> impl Iterator<Item = Pos> {
    [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(move |(x, y)| Pos::new(pos.x + x, pos.y + y))
}

fn index(size: i32, pos: Pos) -> usize {
    (pos.y * size + pos.x) as usize
}

fn reach(map: &Map, start: Pos) -> Vec<bool> {
    let size = map.size();
    let mut seen = vec![false; (size * size) as usize];
    let mut queue = VecDeque::from([start]);
    seen[index(size, start)] = true;
    while let Some(pos) = queue.pop_front() {
        for next in neighbours(pos).filter(|&next| map.walkable(next)) {
            let slot = &mut seen[index(size, next)];
            if !*slot {
                *slot = true;
                queue.push_back(next);
            }
        }
    }
    seen
}

fn carve(map: &mut Map, entry: Pos, reached: &[bool], may_cut: &impl Fn(Pos) -> bool) {
    let size = map.size();
    let start = index(size, entry);
    let mut previous = vec![usize::MAX; reached.len()];
    let mut queue = VecDeque::from([entry]);
    previous[start] = start;
    while let Some(pos) = queue.pop_front() {
        if reached[index(size, pos)] {
            let mut at = index(size, pos);
            loop {
                let tile = Pos::new((at % size as usize) as i32, (at / size as usize) as i32);
                if !map.get(tile).walkable() {
                    map.set(tile, Tile::Dirt);
                }
                if at == start {
                    return;
                }
                at = previous[at];
            }
        }
        for next in neighbours(pos).filter(|&next| map.contains(next) && may_cut(next)) {
            let slot = &mut previous[index(size, next)];
            let tile = map.get(next);
            if *slot == usize::MAX && (tile.walkable() || matches!(tile, Tile::Tree | Tile::Rock)) {
                *slot = index(size, pos);
                queue.push_back(next);
            }
        }
    }
}

/// Connect disconnected entries in place order, retaining the original search tie order.
pub(crate) fn connect(map: &mut Map, places: &[Place], may_cut: impl Fn(Pos) -> bool) {
    let Some(origin) = places.first().map(|place| place.entry) else { return };
    let mut reached = reach(map, origin);
    for place in places {
        if !reached[index(map.size(), place.entry)] {
            carve(map, place.entry, &reached, &may_cut);
            reached = reach(map, origin);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tied_cut_keeps_the_old_direction_order_and_respects_protected_tiles() {
        let origin = Pos::new(3, 3);
        let entry = Pos::new(2, 2);
        let east = Pos::new(3, 2);
        let south = Pos::new(2, 3);
        let mut places = Vec::new();
        for tile in [origin, entry] {
            add_place(&mut places, PlaceKind::Square, String::new(), tile, 1, 1, tile, false);
        }
        for protected in [None, Some(east)] {
            let mut map = Map::new(5, Tile::Wall);
            for tile in [origin, entry] {
                map.set(tile, Tile::Path);
            }
            for tile in [east, south] {
                map.set(tile, Tile::Tree);
            }
            connect(&mut map, &places, |tile| Some(tile) != protected);
            let (cut, kept) = if protected.is_none() { (east, south) } else { (south, east) };
            assert_eq!(map.get(cut), Tile::Dirt);
            assert_eq!(map.get(kept), Tile::Tree);
            assert!(reach(&map, origin)[index(map.size(), entry)]);
        }
    }
}
