//! A bed for everybody, the same stairs on both levels, and the widths of a tile.

use super::check::{check, check_world, short_of_beds};
use super::*;
use crate::{generate, try_generate, Refused};
use world::{Params, Pos, Scenario, Tempo, TILE_CMS};

fn report(faults: Vec<String>) {
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults[..faults.len().min(40)].join("\n"));
}

#[test]
fn everybody_has_a_bed_in_a_town_of_any_population() {
    let mut faults = Vec::new();
    // the small map has not ground for a home each when it is crowded: households share there
    for (size, most) in [(96, 60), (48, 32)] {
        for people in (8..=most).step_by(4) {
            for seed in 1..=5 {
                let w = generate(&Params { seed, size, people, ..Params::default() });
                faults.extend(check_world(&w).into_iter().map(|f| format!("{people} people on {size} tiles, seed {seed}: {f}")));
            }
        }
    }
    report(faults);
}

#[test]
fn a_tile_of_another_width_gives_sound_buildings() {
    let mut faults = Vec::new();
    for tile_cm in [90, 100, 110, 120, 135, 150, 180, 200, 240] {
        // the rows of the road have to take every home, so it is tried with more seeds
        for (scenario, size, people, seeds) in [(Scenario::Town, 96, 30, 6), (Scenario::Town, 44, 16, 6), (Scenario::Road, 96, 32, 20), (Scenario::Towns, 96, 30, 6)] {
            for seed in 1..=seeds {
                let w = generate(&Params { seed, size, people, scenario, tile_cm, tempo: Tempo::DEFAULT });
                faults.extend(check_world(&w).into_iter().map(|f| format!("{tile_cm} cm, {scenario:?} of {size}, seed {seed}: {f}")));
            }
        }
    }
    report(faults);
}

#[test]
fn an_unsupported_width_of_a_tile_is_refused() {
    for tile_cm in [0, 60, TILE_CMS.start() - 1, TILE_CMS.end() + 1, u16::MAX] {
        for scenario in [Scenario::Town, Scenario::Road, Scenario::Towns] {
            assert_eq!(try_generate(&Params { tile_cm, scenario, ..Params::default() }), Err(Refused::TileWidth(tile_cm)));
        }
    }
    let params = Params::default();
    assert_eq!(try_generate(&params), Ok(generate(&params)));
}

#[test]
fn a_home_without_a_bed_for_somebody_is_an_error() {
    let mut w = generate(&Params::default());
    assert!(short_of_beds(&w).is_empty());
    let home = w.people[0].home;
    for b in w.built.iter_mut().filter(|b| b.place == home) {
        b.levels.iter_mut().for_each(|l| l.stations.retain(|s| s.task != world::built::Task::Sleep));
    }
    let short = short_of_beds(&w);
    assert!(short.len() == 1 && short[0].home == home && short[0].beds == 0);
    assert!(check_world(&w).iter().any(|f| f.contains("0 places to sleep")));
}

#[test]
fn stairs_and_a_hatch_missing_at_one_end_are_faults() {
    let w = generate(&Params::default());
    let tile = i32::from(w.params.tile_cm);
    let faults = |b: &Building| {
        let place = w.place(b.place);
        check(b, place, tile)
    };
    let mut seen = [false; 2];
    for b in &w.built {
        assert!(faults(b).is_empty());
        for (i, kind) in [FixtureKind::Stairs, FixtureKind::Hatch].into_iter().enumerate() {
            for level in 0..b.levels.len() {
                let Some(at) = b.levels[level].fixtures.iter().position(|f| f.kind == kind) else { continue };
                let mut other = b.clone();
                // the same piece of floor under another thing: nothing else changes
                other.levels[level].fixtures[at].kind = FixtureKind::Crate;
                assert!(faults(&other).iter().any(|f| f.contains("nor a hatch")), "{kind:?} on level {}", b.levels[level].nr);
                seen[i] = true;
            }
        }
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn a_flight_of_stairs_without_room_at_its_other_end_is_missed() {
    let w = generate(&Params::default());
    let home = w.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("a tavern").id;
    let up = |b: &Building| b.links.iter().any(|l| l.low.0 == 0);
    let b = w.building(home).filter(|b| up(b)).expect("a tavern with a storey");
    let level = b.level(1).expect("a storey");
    let flight = *level.fixtures_of(FixtureKind::Stairs).next().expect("stairs").1;
    let high = b.links.iter().find(|l| l.low.0 == 0).expect("a link").high.1;
    let way = Way { kind: FixtureKind::Stairs, floor: flight.floor, facing: flight.facing, seed: flight.seed, wall: world::built::Side::North, low: high, high, steps: 1, ground: 0 };
    let bare = Level { fixtures: Vec::new(), stations: Vec::new(), ..level.clone() };
    let mut d = Draft::new(bare.clone(), high, i32::from(w.params.tile_cm));
    assert!(arrive(&mut d, &way).is_some());
    // a doorway opens onto the place of the flight
    let mut blocked = bare;
    let (x, y) = draft::centre(flight.floor);
    let c = Cell::of(x, y);
    blocked.openings.push(world::built::Opening { kind: world::built::OpeningKind::Arch, cells: Rect::new(c.x, c.y, c.x + 1, c.y + 1), out: None });
    let mut d = Draft::new(blocked, high, i32::from(w.params.tile_cm));
    assert!(arrive(&mut d, &way).is_none());
}

#[test]
fn nobody_can_walk_on_a_step_under_water() {
    let mut w = generate(&Params::default());
    let step = w.built[0].step;
    w.map.set(step, world::Tile::Water);
    assert!(check_world(&w).iter().any(|f| f.contains("nobody can walk on the step")));
}

#[test]
#[should_panic(expected = "a building takes 3 by 3")]
fn a_place_too_narrow_for_a_house_is_named() {
    let mut w = generate(&Params::default());
    let at = w.places.iter().position(|p| p.kind == PlaceKind::Home).expect("a home");
    let p = &mut w.places[at];
    (p.width, p.height) = (2, 3);
    p.entry = Pos::new(p.corner.x, p.corner.y + 2);
    raise(&w);
}
