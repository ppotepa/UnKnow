//! Generation of one locality: land, settlement and people, all from a seed.
#![forbid(unsafe_code)]

pub mod built;
mod folk;
mod geometry;
pub use folk::{STALL_KEEPER, STORE_KEEPER};
pub mod canon;
mod lamps;
mod layout;
mod names;
mod rng;
pub mod districts;
pub mod road;
pub mod towns;

use kernel::stream;
use world::{Params, Scenario, World, TILE_CMS};

use rng::Rng;

/// A named setting of the generator. Setting::Ordinary is what generate makes from the
/// parameters alone; the others fix the counts that the parameters leave free.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Setting {
    #[default]
    Ordinary,
    /// The prototype town of the brief (packet 7G6): 32 people in 8 families of 4, 16 buildings
    /// (8 homes, a tavern, a store, a shrine and 5 workshops), 10 trades.
    Prototype,
}

impl Setting {
    /// The setting called "name" (ordinary, prototype), or none.
    pub fn named(name: &str) -> Option<Setting> {
        match name {
            "ordinary" | "default" => Some(Setting::Ordinary),
            "prototype" => Some(Setting::Prototype),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Setting::Ordinary => "ordinary",
            Setting::Prototype => "prototype",
        }
    }
}

/// People, families, buildings and trades of the prototype town.
pub const PROTOTYPE_PEOPLE: u16 = 32;
pub const PROTOTYPE_FAMILIES: usize = 8;
pub const PROTOTYPE_BUILDINGS: usize = 16;
pub const PROTOTYPE_TRADES: usize = 10;
const PROTOTYPE_WORKSHOPS: usize = 5;

/// The parameters of the prototype town on seed (a large town of 96 tiles, 32 people).
pub fn prototype_params(seed: u64) -> Params {
    Params { seed, people: PROTOTYPE_PEOPLE, ..Params::default() }
}

/// Generates a locality in a named setting. The same seed always gives the same world;
/// Setting::Ordinary is exactly generate.
pub fn generate_setting(setting: Setting, params: &Params) -> World {
    match setting {
        Setting::Ordinary => generate(params),
        Setting::Prototype => prototype(&Params { people: PROTOTYPE_PEOPLE, size: params.size.max(96), scenario: Scenario::Town, seed: params.seed, tile_cm: params.tile_cm, tempo: params.tempo }),
    }
}

/// Stops at a width of a tile nothing can be built for.
fn assert_width(params: &Params) {
    assert!(TILE_CMS.contains(&params.tile_cm), "{}", Refused::TileWidth(params.tile_cm));
}

fn prototype(params: &Params) -> World {
    assert_width(params);
    let seed = params.seed;
    let sizes = vec![(PROTOTYPE_PEOPLE as usize / PROTOTYPE_FAMILIES) as u8; PROTOTYPE_FAMILIES];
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
    let (land, homes) = layout::settle(params, params.size, &home_names, &sizes, PROTOTYPE_WORKSHOPS);
    let people = folk::people_in(seed, &land.places, &homes, &sizes, &families, true);
    let bios = folk::bios(seed, &people);
    let mut world = World { params: params.clone(), name, map: land.map, places: land.places, people, bios, lair: land.lair, wild: land.wild, built: Vec::new(), canon: Default::default() };
    world.built = built::raise(&world);
    world.canon = canon::generate(params, &world);
    world
}

/// Why no sound world comes of some parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The width of a tile in centimetres is not one of `world::TILE_CMS`.
    TileWidth(u16),
    /// These homes have fewer places to sleep than people.
    Beds(Vec<built::check::Short>),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refused::TileWidth(cm) => write!(f, "a tile of {cm} cm: from {} to {} cm are supported", TILE_CMS.start(), TILE_CMS.end()),
            Refused::Beds(homes) => write!(f, "{} homes have not a bed for everybody", homes.len()),
        }
    }
}

/// As `generate`, for parameters that are not known to be good: an unsupported width of a tile is refused before
/// anything is made, and a world where somebody has no bed after it.
pub fn try_generate(params: &Params) -> Result<World, Refused> {
    if !TILE_CMS.contains(&params.tile_cm) {
        return Err(Refused::TileWidth(params.tile_cm));
    }
    let world = generate(params);
    let short = built::check::short_of_beds(&world);
    if short.is_empty() { Ok(world) } else { Err(Refused::Beds(short)) }
}

/// Generates a locality. The same parameters always give the same world. Parameters from outside the program go through
/// `try_generate`: a width of a tile that is not one of `world::TILE_CMS` is a mistake of the caller here.
pub fn generate(params: &Params) -> World {
    let mut world = match params.scenario {
        Scenario::Town => {
            let mut world = town(params);
            world.built = built::raise(&world);
            world
        }
        Scenario::Road => road::generate(params),
        Scenario::Towns => towns::generate(params),
    };
    world.canon = canon::generate(params, &world);
    world
}

/// A town with its land and people and no building raised yet (`towns` first sets two of them side by side).
pub(crate) fn town(params: &Params) -> World {
    assert_width(params);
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

    let (land, homes) = layout::settle(params, size, &home_names, &sizes, if home_names.len() >= 5 { 2 } else { 1 });
    let people = folk::people(seed, &land.places, &homes, &sizes, &families);
    let bios = folk::bios(seed, &people);
    World { params: params.clone(), name, map: land.map, places: land.places, people, bios, lair: land.lair, wild: land.wild, built: Vec::new(), canon: Default::default() }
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

    // The hashes are in golden/genesis-large.txt and golden/genesis-small.txt (UPDATE_GOLDEN=1 re-records).

    #[test]
    fn the_town_scenario_keeps_its_world_hashes() {
        let (mut large, mut small) = (String::new(), String::new());
        for seed in 1..=32u64 {
            let h = generate(&Params { seed, ..Params::default() }).hash();
            large.push_str(&format!("seed {seed}: {h:#018x}\n"));
            let h = generate(&Params { seed, size: 44, people: 16, ..Params::default() }).hash();
            small.push_str(&format!("seed {seed}: {h:#018x}\n"));
        }
        golden::check("genesis-large", &large);
        golden::check("genesis-small", &small);
    }
}
