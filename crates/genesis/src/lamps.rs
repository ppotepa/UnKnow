//! Where the lamps of a settlement stand. A lamp goes on open ground beside a path:
//! two by the tavern door, two by the shrine door, one at each corner of the square
//! and one at each end of each bridge. What a lamp is and when it burns is decided
//! by `world::lamps`; this module only places them.

use world::{Map, Place, PlaceKind, Pos, Tile};

use crate::rng::Rng;

/// Lamps beside each door of the tavern and of the shrine.
const PER_DOOR: usize = 2;
/// How far from a door a lamp may stand, in tiles (Chebyshev distance).
const NEAR_DOOR: i32 = 2;

/// Places the lamps of a settlement on `map`, in a fixed order: the tavern, the shrine,
/// the corners of the square, then the bridges. Every choice among the candidates of
/// one lamp is one draw from `rng`.
pub(crate) fn lay(map: &mut Map, places: &[Place], rng: &mut Rng) {
    let steps = doorsteps(map, places);
    let mut lamps: Vec<Pos> = Vec::new();
    for kind in [PlaceKind::Tavern, PlaceKind::Shrine] {
        for place in places.iter().filter(|p| p.kind == kind) {
            let e = place.entry;
            for _ in 0..PER_DOOR {
                let (lo, hi) = (Pos::new(e.x - NEAR_DOOR, e.y - NEAR_DOOR), Pos::new(e.x + NEAR_DOOR, e.y + NEAR_DOOR));
                put(map, &steps, &mut lamps, rng, lo, hi);
            }
        }
    }
    for square in places.iter().filter(|p| p.kind == PlaceKind::Square) {
        let c = Pos::new(square.corner.x + square.width / 2, square.corner.y + square.height / 2);
        // One lamp in the quadrant just outside each corner of the square, in turn
        // north-west, north-east, south-east, south-west.
        for (sx, sy) in [(-1, -1), (1, -1), (1, 1), (-1, 1)] {
            let (x0, x1) = if sx < 0 { (c.x - 5, c.x - 3) } else { (c.x + 3, c.x + 5) };
            let (y0, y1) = if sy < 0 { (c.y - 5, c.y - 3) } else { (c.y + 3, c.y + 5) };
            put(map, &steps, &mut lamps, rng, Pos::new(x0, y0), Pos::new(x1, y1));
        }
    }
    for end in bridge_ends(map) {
        let (lo, hi) = (Pos::new(end.x - NEAR_DOOR, end.y - NEAR_DOOR), Pos::new(end.x + NEAR_DOOR, end.y + NEAR_DOOR));
        put(map, &steps, &mut lamps, rng, lo, hi);
    }
}

/// Puts one lamp on a candidate in the box from `lo` to `hi`, if there is one, and
/// records it. Candidates are scanned row by row, from the north.
fn put(map: &mut Map, steps: &[Pos], lamps: &mut Vec<Pos>, rng: &mut Rng, lo: Pos, hi: Pos) {
    let spots: Vec<Pos> = (lo.y..=hi.y)
        .flat_map(|y| (lo.x..=hi.x).map(move |x| Pos::new(x, y)))
        .filter(|&p| map.contains(p) && matches!(map.get(p), Tile::Grass | Tile::Tuft))
        .filter(|&p| beside_path(map, p) && !steps.contains(&p) && !lamps.iter().any(|&l| chebyshev(l, p) <= 1))
        .collect();
    if spots.is_empty() {
        return;
    }
    let p = spots[rng.below(spots.len() as u32) as usize];
    map.set(p, Tile::Lamp);
    lamps.push(p);
}

/// Every door and every place's entry, with the tiles beside each: where no lamp may stand.
fn doorsteps(map: &Map, places: &[Place]) -> Vec<Pos> {
    let mut doors: Vec<Pos> = places.iter().map(|p| p.entry).collect();
    for y in 0..map.size() {
        for x in 0..map.size() {
            let p = Pos::new(x, y);
            if map.get(p) == Tile::Door {
                doors.push(p);
            }
        }
    }
    doors.iter().flat_map(|&d| std::iter::once(d).chain(neighbours(d))).collect()
}

/// The two ends of each run of bridge tiles along a row, in scan order (row, then column).
fn bridge_ends(map: &Map) -> Vec<Pos> {
    let mut ends = Vec::new();
    for y in 0..map.size() {
        let mut run: Option<i32> = None;
        for x in 0..=map.size() {
            let on_bridge = x < map.size() && map.get(Pos::new(x, y)) == Tile::Bridge;
            match (on_bridge, run) {
                (true, None) => run = Some(x),
                (false, Some(start)) => {
                    ends.push(Pos::new(start, y));
                    if x - 1 != start {
                        ends.push(Pos::new(x - 1, y));
                    }
                    run = None;
                }
                _ => {}
            }
        }
    }
    ends
}

fn beside_path(map: &Map, p: Pos) -> bool {
    neighbours(p).any(|n| map.get(n) == Tile::Path)
}

fn neighbours(p: Pos) -> impl Iterator<Item = Pos> {
    [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(move |(dx, dy)| Pos::new(p.x + dx, p.y + dy))
}

fn chebyshev(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

#[cfg(test)]
mod tests {
    use crate::generate;
    use world::{Params, Scenario, World};

    use super::*;

    fn lamps_of(world: &World) -> Vec<Pos> {
        let map = &world.map;
        (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y))).filter(|&p| map.get(p) == Tile::Lamp).collect()
    }

    #[test]
    fn the_same_seed_lays_the_same_lamps() {
        for seed in [1, 2, 3] {
            let params = Params { seed, size: 44, ..Params::default() };
            let a = lamps_of(&generate(&params));
            let b = lamps_of(&generate(&params));
            assert!(!a.is_empty(), "a town has lamps (seed {seed})");
            assert_eq!(a, b, "seed {seed}");
        }
        let road = Params { seed: 1, scenario: Scenario::Road, ..Params::default() };
        assert_eq!(lamps_of(&crate::road::generate(&road)), lamps_of(&crate::road::generate(&road)));
    }

    #[test]
    fn a_lamp_never_stands_on_a_path_or_a_doorstep() {
        let mut worlds = vec![generate(&Params { seed: 1, size: 96, ..Params::default() })];
        worlds.extend((1..=4).map(|seed| generate(&Params { seed, size: 44, ..Params::default() })));
        worlds.push(crate::road::generate(&Params { seed: 2, scenario: Scenario::Road, ..Params::default() }));
        for world in &worlds {
            let map = &world.map;
            let steps = doorsteps(map, &world.places);
            for p in lamps_of(world) {
                assert_ne!(map.get(p), Tile::Path, "a lamp on a path at {p:?}");
                assert!(!steps.contains(&p), "a lamp on a doorstep at {p:?}");
                assert!(!neighbours(p).any(|n| map.get(n) == Tile::Door), "a lamp beside a door at {p:?}");
            }
        }
    }
}
