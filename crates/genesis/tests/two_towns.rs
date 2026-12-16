//! Packet 8G5: two towns generate with a road between.
use std::collections::{HashSet, VecDeque};

use genesis::towns::{second_town_from, split_people, town_of, MAP_SIZE};
use genesis::generate;
use world::{Params, PlaceKind, Pos, Scenario, World};

fn two(seed: u64) -> World {
    generate(&Params { seed, scenario: Scenario::Towns, ..Params::default() })
}

fn reach(w: &World, start: Pos) -> HashSet<Pos> {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([start]);
    seen.insert(start);
    while let Some(p) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = Pos::new(p.x + dx, p.y + dy);
            if w.map.walkable(q) && seen.insert(q) {
                queue.push_back(q);
            }
        }
    }
    seen
}

#[test]
fn two_towns_generate_with_a_road_between() {
    for seed in 1..=30 {
        let w = two(seed);
        let b = second_town_from(&w);
        assert!(b > 1 && b < w.places.len(), "seed {seed}");
        assert_eq!(w.map.size(), MAP_SIZE as i32);
        assert_eq!(w.params.scenario, Scenario::Towns);
        // The squares are joined by walking, and so is every entry of both towns.
        let seen = reach(&w, w.places[0].entry);
        assert!(seen.contains(&w.places[b].entry), "seed {seed}: no road between the squares");
        for p in &w.places {
            assert!(w.map.walkable(p.entry), "seed {seed}: {} entry", p.name);
            assert!(seen.contains(&p.entry), "seed {seed}: {} cut off", p.name);
        }
        // The towns are apart: the road is long.
        assert!(w.places[0].entry.steps_to(w.places[b].entry) >= 40, "seed {seed}");
    }
}

#[test]
fn each_town_keeps_its_parts_and_its_people() {
    for seed in 1..=30 {
        let w = two(seed);
        let (na, nb) = split_people(Params::default().people);
        assert_eq!(w.people.len(), (na + nb) as usize);
        for t in 0..2 {
            let here = |k: PlaceKind| w.places.iter().any(|p| p.kind == k && town_of(&w, p.id) == t);
            for k in [PlaceKind::Home, PlaceKind::Farm, PlaceKind::Workshop, PlaceKind::Store, PlaceKind::Tavern, PlaceKind::Shrine, PlaceKind::Square, PlaceKind::Well] {
                assert!(here(k), "seed {seed}: town {t} has no {k:?}");
            }
        }
        for (i, p) in w.places.iter().enumerate() {
            assert_eq!(p.id.index(), i);
        }
        let mut count = [0usize; 2];
        for (i, p) in w.people.iter().enumerate() {
            assert_eq!(p.id.index(), i);
            // A person lives and works in one town, and the routine stays in it.
            assert_eq!(town_of(&w, p.home), town_of(&w, p.work), "seed {seed}: {}", p.name);
            for s in &p.routine {
                assert_eq!(town_of(&w, s.place), town_of(&w, p.home), "seed {seed}: {}", p.name);
            }
            assert_eq!(w.place(p.home).kind, PlaceKind::Home);
            count[town_of(&w, p.home)] += 1;
        }
        assert_eq!(count, [na as usize, nb as usize], "seed {seed}");
    }
}

#[test]
fn names_are_unique_across_both_towns() {
    for seed in 1..=30 {
        let w = two(seed);
        // A name may repeat inside one town (two farms of one family); never across the two.
        let b = second_town_from(&w);
        let first: HashSet<&str> = w.places[..b].iter().map(|p| p.name.as_str()).collect();
        assert!(w.places[b..].iter().all(|p| !first.contains(p.name.as_str())), "seed {seed}: a place name in both towns");
        let people: HashSet<&str> = w.people.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(people.len(), w.people.len(), "seed {seed}: person names");
    }
}

#[test]
fn buildings_stay_inside_the_map_and_do_not_touch() {
    for seed in 1..=30 {
        let w = two(seed);
        let n = w.map.size();
        let buildings: Vec<_> = w.places.iter().filter(|p| p.indoor).collect();
        for p in &buildings {
            assert!(p.corner.x >= 0 && p.corner.y >= 0 && p.corner.x + p.width <= n && p.corner.y + p.height <= n);
            assert_eq!(w.map.get(p.entry), world::Tile::Door, "seed {seed}: {}", p.name);
        }
        for (i, a) in buildings.iter().enumerate() {
            for b in &buildings[i + 1..] {
                let apart = a.corner.x + a.width < b.corner.x || b.corner.x + b.width < a.corner.x || a.corner.y + a.height < b.corner.y || b.corner.y + b.height < a.corner.y;
                assert!(apart, "seed {seed}: {} and {}", a.name, b.name);
            }
        }
    }
}

#[test]
fn deterministic_distinct_and_not_the_ordinary_town() {
    assert_eq!(two(5), two(5));
    let mut hashes: Vec<u64> = (1..=20).map(|s| two(s).hash()).collect();
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), 20);
    assert_ne!(two(5).hash(), generate(&Params { seed: 5, ..Params::default() }).hash());
}

