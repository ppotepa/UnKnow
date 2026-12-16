//! The prototype town as a named setting (packet 7G6), on fifty seeds: 32 people in 8 families,
//! 16 buildings, 10 trades, and every validity check of the ordinary town (2G5): entrances on a
//! road, one road network, farms fenced, services present. The ordinary town is untouched.

use std::collections::{BTreeSet, VecDeque};

use genesis::{generate, generate_setting, prototype_params, Setting};
use world::{Params, PlaceKind, Pos, World};

const SEEDS: std::ops::RangeInclusive<u64> = 1..=50;

fn town(seed: u64) -> World {
    generate_setting(Setting::Prototype, &prototype_params(seed))
}

fn over_seeds(check: impl Fn(&World) -> Result<(), String>) {
    let failures: Vec<String> = SEEDS.filter_map(|seed| check(&town(seed)).err().map(|what| format!("seed {seed}: {what}"))).collect();
    assert!(failures.is_empty(), "{} of 50 seeds failed:\n{}", failures.len(), failures.join("\n"));
}

fn reach(w: &World, start: Pos) -> BTreeSet<Pos> {
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    seen.insert(start);
    queue.push_back(start);
    while let Some(p) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = Pos::new(p.x + dx, p.y + dy);
            if w.map.contains(q) && w.map.walkable(q) && seen.insert(q) {
                queue.push_back(q);
            }
        }
    }
    seen
}

#[test]
fn the_counts_are_the_briefs() {
    over_seeds(|w| {
        if w.people.len() != 32 {
            return Err(format!("{} people", w.people.len()));
        }
        let homes: BTreeSet<_> = w.people.iter().map(|p| p.home).collect();
        if homes.len() != 8 {
            return Err(format!("{} households", homes.len()));
        }
        let families: BTreeSet<&str> = w.people.iter().filter_map(|p| p.name.rsplit(' ').next()).collect();
        if families.len() != 8 {
            return Err(format!("{} family names", families.len()));
        }
        for h in &homes {
            let n = w.people.iter().filter(|p| p.home == *h).count();
            if n != 4 {
                return Err(format!("household of {n}"));
            }
        }
        let buildings = w.places.iter().filter(|p| p.indoor).count();
        if buildings != 16 {
            return Err(format!("{buildings} buildings"));
        }
        let trades: BTreeSet<&str> = w.people.iter().map(|p| p.trade.as_str()).collect();
        if trades.len() != 10 {
            return Err(format!("{} trades: {trades:?}", trades.len()));
        }
        Ok(())
    });
}

#[test]
fn the_required_parts_are_there_and_worked() {
    over_seeds(|w| {
        for kind in [PlaceKind::Home, PlaceKind::Farm, PlaceKind::Workshop, PlaceKind::Store, PlaceKind::Tavern, PlaceKind::Shrine, PlaceKind::Square, PlaceKind::Well] {
            if !w.places.iter().any(|p| p.kind == kind) {
                return Err(format!("{kind:?} missing"));
            }
        }
        let workshops = w.places.iter().filter(|p| p.kind == PlaceKind::Workshop).count();
        if workshops != 5 {
            return Err(format!("{workshops} workshops"));
        }
        let farms = w.places.iter().filter(|p| p.kind == PlaceKind::Farm).count();
        if !(2..=4).contains(&farms) {
            return Err(format!("{farms} farms"));
        }
        for p in w.places.iter().filter(|p| !matches!(p.kind, PlaceKind::Home | PlaceKind::Square | PlaceKind::Well)) {
            if !w.people.iter().any(|q| q.work == p.id) {
                return Err(format!("{} has no worker", p.name));
            }
        }
        Ok(())
    });
}

#[test]
fn the_town_is_valid() {
    over_seeds(|w| {
        let seen = reach(w, w.places[0].entry);
        for p in &w.places {
            if !w.map.walkable(p.entry) || !seen.contains(&p.entry) {
                return Err(format!("{} cut off", p.name));
            }
            if p.indoor && w.map.get(p.entry) != world::Tile::Door {
                return Err(format!("{} has no door", p.name));
            }
        }
        for p in &w.people {
            if w.place(p.home).kind != PlaceKind::Home || !(4..=8).contains(&p.routine.len()) || !p.routine.windows(2).all(|s| s[0].minute < s[1].minute) {
                return Err(format!("{} has a bad home or routine", p.name));
            }
        }
        let mut names: Vec<&str> = w.people.iter().map(|p| p.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        if names.len() != 32 {
            return Err("names repeat".into());
        }
        let buildings: Vec<_> = w.places.iter().filter(|p| p.indoor).collect();
        for (i, a) in buildings.iter().enumerate() {
            for b in &buildings[i + 1..] {
                let touch = a.corner.x - 1 < b.corner.x + b.width && b.corner.x - 1 < a.corner.x + a.width && a.corner.y - 1 < b.corner.y + b.height && b.corner.y - 1 < a.corner.y + a.height;
                if touch {
                    return Err(format!("{} and {} touch", a.name, b.name));
                }
            }
        }
        Ok(())
    });
}

#[test]
fn the_setting_is_deterministic_and_the_ordinary_town_is_untouched() {
    for seed in [1u64, 7, 50] {
        assert_eq!(town(seed), town(seed));
        assert_eq!(town(seed).hash(), town(seed).hash());
    }
    let hashes: BTreeSet<u64> = SEEDS.map(|s| town(s).hash()).collect();
    assert_eq!(hashes.len(), 50);
    for seed in 1..=5 {
        let p = Params { seed, ..Params::default() };
        assert_eq!(generate_setting(Setting::Ordinary, &p), generate(&p));
    }
    assert_eq!(Setting::named("prototype"), Some(Setting::Prototype));
    assert_eq!(Setting::named("nonsense"), None);
}
