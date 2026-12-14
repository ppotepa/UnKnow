//! Generation of one locality: land, settlement and people, all from a seed.
#![forbid(unsafe_code)]

mod folk;
pub use folk::{STALL_KEEPER, STORE_KEEPER};
mod layout;
mod names;
mod rng;
pub mod road;

use kernel::stream;
use world::{Params, Scenario, World};

use rng::Rng;

/// Generates a locality. The same parameters always give the same world.
pub fn generate(params: &Params) -> World {
    match params.scenario {
        Scenario::Town => town(params),
        Scenario::Road => road::generate(params),
    }
}

fn town(params: &Params) -> World {
    let seed = params.seed;
    let size = params.size.max(40);
    let sizes = folk::household_sizes(seed, params.people);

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

    let land = layout::lay_out(seed, size, &home_names);
    let people = folk::people(seed, &land.places, &sizes, &families);
    World { params: params.clone(), name, map: land.map, places: land.places, people, lair: land.lair, wild: land.wild }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use world::{Place, PlaceKind, Pos};

    use super::*;

    fn params(seed: u64, size: u16) -> Params {
        Params { seed, size, people: 30, ..Params::default() }
    }

    fn all_worlds() -> Vec<World> {
        let mut worlds = Vec::new();
        for seed in 1..=20 {
            worlds.push(generate(&Params { seed, ..Params::default() }));
        }
        for size in [64, 128] {
            for seed in 1..=20 {
                worlds.push(generate(&params(seed, size)));
            }
        }
        worlds
    }

    fn reachable(w: &World, start: Pos) -> Vec<Vec<bool>> {
        let n = w.map.size() as usize;
        let mut seen = vec![vec![false; n]; n];
        let mut queue = VecDeque::new();
        seen[start.y as usize][start.x as usize] = true;
        queue.push_back(start);
        while let Some(p) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let q = Pos::new(p.x + dx, p.y + dy);
                if w.map.walkable(q) && !seen[q.y as usize][q.x as usize] {
                    seen[q.y as usize][q.x as usize] = true;
                    queue.push_back(q);
                }
            }
        }
        seen
    }

    fn touches(a: &Place, b: &Place) -> bool {
        a.corner.x - 1 < b.corner.x + b.width
            && b.corner.x - 1 < a.corner.x + a.width
            && a.corner.y - 1 < b.corner.y + b.height
            && b.corner.y - 1 < a.corner.y + a.height
    }

    #[test]
    fn the_same_parameters_give_the_same_world() {
        assert_eq!(generate(&Params::default()).hash(), generate(&Params::default()).hash());
        assert_eq!(generate(&Params::default()), generate(&Params::default()));
    }

    #[test]
    fn different_seeds_give_different_worlds() {
        let mut hashes: Vec<u64> = (1..=10).map(|seed| generate(&Params { seed, ..Params::default() }).hash()).collect();
        hashes.sort_unstable();
        hashes.dedup();
        assert_eq!(hashes.len(), 10);
    }

    #[test]
    fn people_and_ids_are_exact() {
        for w in all_worlds() {
            assert_eq!(w.people.len(), 30);
            for (i, p) in w.people.iter().enumerate() {
                assert_eq!(p.id.index(), i);
                assert!(p.age >= 16 && p.age <= 80);
            }
            for (i, p) in w.places.iter().enumerate() {
                assert_eq!(p.id.index(), i);
            }
        }
    }

    #[test]
    fn every_entry_is_walkable_and_reachable_from_the_square() {
        for w in all_worlds() {
            let seen = reachable(&w, w.places[0].entry);
            for p in &w.places {
                assert!(w.map.walkable(p.entry), "{} seed {} not walkable", p.name, w.params.seed);
                assert!(seen[p.entry.y as usize][p.entry.x as usize], "{} cut off, seed {}", p.name, w.params.seed);
            }
        }
    }

    #[test]
    fn doors_open_onto_walkable_tiles() {
        for w in all_worlds() {
            for p in w.places.iter().filter(|p| p.indoor) {
                assert_eq!(w.map.get(p.entry), world::Tile::Door);
                assert!(w.map.walkable(Pos::new(p.entry.x, p.entry.y + 1)));
            }
        }
    }

    #[test]
    fn buildings_never_overlap_or_touch() {
        for w in all_worlds() {
            let buildings: Vec<&Place> = w.places.iter().filter(|p| p.indoor).collect();
            for (i, a) in buildings.iter().enumerate() {
                for b in &buildings[i + 1..] {
                    assert!(!touches(a, b), "{} and {} touch, seed {}", a.name, b.name, w.params.seed);
                }
            }
        }
    }

    #[test]
    fn routines_are_sorted_and_refer_to_places() {
        for w in all_worlds() {
            for p in &w.people {
                assert!((4..=8).contains(&p.routine.len()));
                assert!(p.routine.windows(2).all(|s| s[0].minute < s[1].minute));
                assert!(p.routine[0].minute < 1440);
                assert!(p.routine.iter().all(|s| s.place.index() < w.places.len()));
                assert_eq!(w.place(p.home).kind, PlaceKind::Home);
                assert!(w.place(p.work).id.index() < w.places.len());
            }
        }
    }

    #[test]
    fn the_required_places_exist_and_have_workers() {
        for w in all_worlds() {
            for kind in [
                PlaceKind::Home,
                PlaceKind::Farm,
                PlaceKind::Workshop,
                PlaceKind::Store,
                PlaceKind::Tavern,
                PlaceKind::Shrine,
                PlaceKind::Square,
                PlaceKind::Well,
            ] {
                assert!(w.places.iter().any(|p| p.kind == kind), "{kind:?} missing, seed {}", w.params.seed);
            }
            let farms = w.places.iter().filter(|p| p.kind == PlaceKind::Farm).count();
            assert!((2..=4).contains(&farms));
            for p in w.places.iter().filter(|p| !matches!(p.kind, PlaceKind::Home | PlaceKind::Square | PlaceKind::Well)) {
                assert!(w.people.iter().any(|q| q.work == p.id), "{} has no worker, seed {}", p.name, w.params.seed);
            }
        }
    }

    #[test]
    fn names_are_filled_and_people_are_unique() {
        for w in all_worlds() {
            assert!(!w.name.is_empty());
            assert!(w.places.iter().all(|p| !p.name.is_empty()));
            let mut names: Vec<&str> = w.people.iter().map(|p| p.name.as_str()).collect();
            assert!(names.iter().all(|n| !n.is_empty()));
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), w.people.len());
        }
    }

    #[test]
    fn rest_tension_stays_in_range() {
        let w = generate(&Params::default());
        let (lo, hi) = (kernel::Unit::from_percent(5).0, kernel::Unit::from_percent(35).0);
        for p in &w.people {
            for part in [p.rest.anxiety, p.rest.irritability, p.rest.suspicion] {
                assert!(part.0 >= lo && part.0 <= hi);
            }
        }
    }

    #[test]
    fn a_stream_with_a_bridge_exists() {
        let w = generate(&Params::default());
        let n = w.map.size();
        let mut water = false;
        let mut bridge = false;
        for y in 0..n {
            for x in 0..n {
                match w.map.get(Pos::new(x, y)) {
                    world::Tile::Water => water = true,
                    world::Tile::Bridge => bridge = true,
                    _ => {}
                }
            }
        }
        assert!(water && bridge);
    }

    #[test]
    fn small_towns_are_valid() {
        for size in [40u16, 44, 48] {
            for people in [12u16, 14, 16] {
                for seed in 1..=20 {
                    let w = generate(&Params { seed, size, people, ..Params::default() });
                    assert_eq!(w.map.size(), size as i32);
                    assert_eq!(w.people.len(), people as usize);
                    let tag = format!("size {size} people {people} seed {seed}");
                    for kind in [PlaceKind::Square, PlaceKind::Well, PlaceKind::Tavern] {
                        assert!(w.places.iter().any(|p| p.kind == kind), "{kind:?} missing, {tag}");
                    }
                    assert!(w.places.iter().any(|p| matches!(p.kind, PlaceKind::Store)), "no store, {tag}");
                    let homes = w.places.iter().filter(|p| p.kind == PlaceKind::Home).count();
                    assert!(homes >= 1, "{tag}");
                    for p in &w.people {
                        let same = w.people.iter().filter(|q| q.home == p.home).count();
                        let family = p.name.rsplit(' ').next();
                        assert!(w.people.iter().filter(|q| q.home == p.home).all(|q| q.name.rsplit(' ').next() == family) && same <= 4, "households share a home, {tag}");
                    }
                    let seen = reachable(&w, w.places[0].entry);
                    for place in &w.places {
                        assert!(seen[place.entry.y as usize][place.entry.x as usize], "{} cut off, {tag}", place.name);
                    }
                    for p in &w.people {
                        assert_eq!(w.place(p.home).kind, PlaceKind::Home);
                        for id in [p.home, p.work] {
                            let e = w.place(id).entry;
                            assert!(seen[e.y as usize][e.x as usize], "{} cannot reach {id:?}, {tag}", p.name);
                        }
                    }
                    // Forest rings the town: the outer three rows of tiles are mostly trees.
                    let n = size as i32;
                    let (mut ring, mut trees) = (0, 0);
                    for y in 0..n {
                        for x in 0..n {
                            if x.min(y).min(n - 1 - x).min(n - 1 - y) <= 2 {
                                ring += 1;
                                if w.map.get(Pos::new(x, y)) == world::Tile::Tree {
                                    trees += 1;
                                }
                            }
                        }
                    }
                    assert!(trees * 100 >= ring * 75, "forest too thin: {trees}/{ring}, {tag}");
                }
            }
        }
    }

    #[test]
    fn a_small_town_has_a_walkable_wild_with_a_lair() {
        for size in [40, 44, 48] {
            for seed in 1..=20 {
                let w = generate(&Params { seed, size, people: 14, ..Params::default() });
                let lair = w.lair.unwrap_or_else(|| panic!("no lair, seed {seed} size {size}"));
                let sq = w.places[0].entry;
                assert!(lair.x.abs_diff(w.map.size() / 2).max(lair.y.abs_diff(w.map.size() / 2)) >= 12);
                assert!(w.wild.len() >= 40, "seed {seed} size {size}: {} wild tiles", w.wild.len());
                assert!(w.in_wild(lair));
                let seen = reachable(&w, sq);
                for p in &w.wild {
                    assert!(w.map.walkable(*p));
                    assert!(seen[p.y as usize][p.x as usize], "wild tile cut off, seed {seed}");
                    for pl in w.places.iter().filter(|q| q.indoor || q.kind == PlaceKind::Farm) {
                        let inside = p.x >= pl.corner.x && p.x < pl.corner.x + pl.width && p.y >= pl.corner.y && p.y < pl.corner.y + pl.height;
                        assert!(!inside, "wild tile inside {}, seed {seed}", pl.name);
                    }
                }
                let sorted = w.wild.windows(2).all(|a| (a[0].y, a[0].x) < (a[1].y, a[1].x));
                assert!(sorted);
            }
        }
        assert!(generate(&params(1, 96)).lair.is_none());
    }

    /// Tiles a town can be walked across without leaving it: streets, fields, bridges, doors.
    fn is_part_of_the_town(t: world::Tile) -> bool {
        use world::Tile::*;
        matches!(t, Path | Field | Bridge | Door)
    }

    #[test]
    fn walking_from_the_square_never_enters_a_wall_and_nothing_is_cut_off() {
        for size in [40u16, 44, 48, 64] {
            for seed in 1..=30 {
                let people = if size == 64 { 30 } else { 14 };
                let w = generate(&Params { seed, size, people, ..Params::default() });
                let tag = format!("size {size} seed {seed}");
                let seen = reachable(&w, w.places[0].entry);
                let at = |p: Pos| seen[p.y as usize][p.x as usize];
                for place in w.places.iter().filter(|p| p.indoor) {
                    for dy in 0..place.height {
                        for dx in 0..place.width {
                            let p = Pos::new(place.corner.x + dx, place.corner.y + dy);
                            assert!(!at(p) || p == place.entry, "{} entered at {p:?}, {tag}", place.name);
                        }
                    }
                    assert_eq!(w.map.get(place.entry), world::Tile::Door, "{}, {tag}", place.name);
                    assert!(at(place.entry), "door of {} not reached, {tag}", place.name);
                }
                for y in 0..size as i32 {
                    for x in 0..size as i32 {
                        let p = Pos::new(x, y);
                        if is_part_of_the_town(w.map.get(p)) {
                            assert!(at(p), "{:?} at {p:?} cut off, {tag}", w.map.get(p));
                        }
                    }
                }
                for p in &w.wild {
                    assert!(at(*p), "wild tile {p:?} cut off, {tag}");
                }
            }
        }
    }

    #[test]
    fn every_field_is_fenced_all_the_way_round_with_a_gate() {
        for size in [40u16, 44, 48, 64] {
            for seed in 1..=30 {
                let w = generate(&Params { seed, size, people: 14, ..Params::default() });
                for f in w.places.iter().filter(|p| p.kind == PlaceKind::Farm) {
                    let (mut gates, mut fences) = (0, 0);
                    for y in f.corner.y - 1..=f.corner.y + f.height {
                        for x in f.corner.x - 1..=f.corner.x + f.width {
                            let edge = x < f.corner.x || x >= f.corner.x + f.width || y < f.corner.y || y >= f.corner.y + f.height;
                            if !edge {
                                continue;
                            }
                            match w.map.get(Pos::new(x, y)) {
                                world::Tile::Fence => fences += 1,
                                t if t.walkable() => gates += 1,
                                t => panic!("{t:?} in the fence of {}, seed {seed} size {size}", f.name),
                            }
                        }
                    }
                    assert_eq!(gates, 1, "{} has {gates} gates, seed {seed} size {size}", f.name);
                    assert_eq!(fences, 2 * (f.width + f.height) + 4 - 1, "{} fence broken, seed {seed}", f.name);
                }
            }
        }
    }
}

#[cfg(test)]
mod pinned {
    use super::*;

    /// World hashes of the town scenario taken before scenarios existed, seeds 1 to 32.
    const LARGE: [u64; 32] = [
        0xe1de0e285041d94d,
        0x62b4b64bf11a8210,
        0xc8c704333527011e,
        0xe3d3b184f2a0b4c9,
        0xfc0b420abc5f21ff,
        0xa907fbbccfcdc5e3,
        0xee9e7bae53e11a81,
        0x9d05f5f22636a34a,
        0x815eb5b3e6c73a5d,
        0xb44793ce2d3fc28a,
        0x5465650697f0f5fb,
        0xf5bd75e7c0c7e4fc,
        0xf889aaacb5623f36,
        0xa3bb964eebd7f351,
        0x6538e20f9566753b,
        0x5c99ef23086c8454,
        0x6773d96bf2c5894c,
        0xdf7a90dac853c478,
        0xc42bd820f0632f6c,
        0xc6a3f1f593e2b6df,
        0xe40e8b3749a5dfbf,
        0x4bab2e893113cb2a,
        0x9a90032cafcc271a,
        0x7947e1a96ce85b72,
        0x1f53e3404248c961,
        0x775e0964eec06502,
        0xf537ae9f24d416e8,
        0x1450520aff0b48a0,
        0x78f9b707b44ee8cf,
        0xbd56ae35ba6fcf8e,
        0x458ad3c6cd1158ee,
        0x826759eae6cbfe4c,
    ];
    const SMALL: [u64; 32] = [
        0xead7af8cc9a394cb,
        0xc8b0eb9cf8e8c467,
        0xf045c17bdde155fd,
        0x52d2ea15f515c0e3,
        0xa4eb56ce3b3c5a1f,
        0xb0f1a8a927d2a0d4,
        0x1853edff08e919a4,
        0x3679ddc12a96ef53,
        0xa8435345cff8c89c,
        0x1660847c61f4efd8,
        0xc67d3cc5a0f6f3d5,
        0x02cf3f0eec29657c,
        0x60eec1ffea0e8b8c,
        0x90ff206095385333,
        0x3ed66a5f945a4784,
        0xddbc825625c6a997,
        0xbc3c6b4c3c415e4e,
        0xe131ded8fe7d77df,
        0x3f005eef4b0a1aed,
        0xb4e600ee904ce2b7,
        0x6544e3ade368689c,
        0x3747ea94ed3fe89b,
        0xb6e3b3a745a2d083,
        0x89c6586be8faf057,
        0x6295379998acf9f6,
        0x6d8c5c81f1aebb60,
        0xdba378cb0deae4ac,
        0x954a0cbab57d0e87,
        0xd256f9c5d2b3849a,
        0x2d91ad14ac08d611,
        0x50a9fc790e9418fb,
        0x9b7d69f20dc3fcc9,
    ];

    #[test]
    fn the_town_scenario_keeps_its_world_hashes() {
        for seed in 1..=32u64 {
            let i = seed as usize - 1;
            assert_eq!(generate(&Params { seed, ..Params::default() }).hash(), LARGE[i], "seed {seed}");
            assert_eq!(generate(&Params { seed, size: 44, people: 16, ..Params::default() }).hash(), SMALL[i], "seed {seed} small");
        }
    }
}
