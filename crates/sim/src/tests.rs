use kernel::{GroupId, PersonId, PlaceId, Unit};
use world::built::{Building, Cell, Fixture, FixtureKind, Rect, RoomUse, Side, Station, Task};
use world::*;

use super::way::{Leg, Point};
use super::*;
mod trouble;
mod groups;
use groups::{small_town, trouble_sim, strain_level};
mod towns;
use towns::{level, pct_of, seeded};
mod walks;
mod indoors;
mod shut_doors;

#[test]
fn domain_hash_covers_future_relevant_state_and_world_identity() {
    let mut baseline = Sim::new(twelve());
    baseline.shock(ShockKind::Fright, Pos::new(14, 20), Unit::HALF);
    baseline.walkers[0] = Some(Walker { from: Point::tile(Pos::new(14, 20)), path: [Leg::tile(Pos::new(15, 20))].into(), progress: 5, place: PlaceId(2), face: None });
    let expected = baseline.hash();
    macro_rules! differs {
        ($changed:ident, $edit:expr) => {{
            let mut $changed = baseline.clone();
            $edit;
            assert_ne!(expected, $changed.hash(), stringify!($edit));
        }};
    }
    differs!(s, s.recs[0].strength = Unit::ONE);
    differs!(s, s.recs[0].time += 1);
    differs!(s, s.last_incident_day = None);
    differs!(s, s.hurry[0] = !s.hurry[0]);
    differs!(s, s.at_place[0] = None);
    differs!(s, s.walkers[0].as_mut().unwrap().face = Some(Pos::new(1, 2)));
    differs!(s, s.mean_rest.anxiety = Unit::ONE);
    differs!(s, s.member_of[0].push(99));
    differs!(s, s.groups[0].members.reverse());
    let world = twelve();
    let a = Sim::new(world.clone());
    let mut other = world;
    other.people[0].sheet.practice[0] += 1;
    assert_ne!(a.hash(), Sim::new(other).hash());
}

#[test]
fn draining_output_changes_only_pending_digest_and_preserves_future() {
    let mut a = Sim::new(twelve());
    a.shock(ShockKind::Fright, Pos::new(14, 20), Unit::HALF);
    let mut b = a.clone();
    let pending = a.pending_hash();
    let mut output = Vec::new();
    a.drain_timed(&mut output);
    assert!(!output.is_empty());
    assert_eq!(a.hash(), b.hash());
    assert_ne!(pending, a.pending_hash());
    a.advance(3600);
    b.advance(3600);
    assert_eq!(a.hash(), b.hash());
    b.out.drain(..output.len());
    assert_eq!(a.out, b.out);
    assert_eq!(a.pending_hash(), b.pending_hash());
    let initial = a.pending_hash();
    a.out.reverse();
    assert_ne!(initial, a.pending_hash());
}

#[test]
fn batched_steps_match_original_seconds_across_irregular_splits() {
    let mut fast = Sim::new(twelve());
    set_player(&mut fast, Pos::new(16, 20));
    fast.shock(ShockKind::Fright, Pos::new(16, 20), Unit::HALF);
    let mut reference = fast.clone();
    let splits = [1, 13, 19, 20, 299, 301, 7199, 43201, 60000, 86401];
    for seconds in splits {
        fast.advance(seconds);
        for _ in 0..seconds {
            reference.advance_second();
        }
        assert_eq!(fast.hash(), reference.hash(), "split {seconds}");
        assert_eq!(fast.out, reference.out, "timed output split {seconds}");
        assert_eq!(format!("{fast:?}"), format!("{reference:?}"), "complete state split {seconds}");
        fast.out.clear();
        reference.out.clear();
    }
}

#[test]
fn buffered_routes_match_reference_on_ties_borders_and_disconnected_tiles() {
    let open = Map::new(7, Tile::Grass);
    let mut divided = open.clone();
    let mut detour = open.clone();
    for y in 0..7 {
        divided.set(Pos::new(3, y), Tile::Water);
        if y != 5 {
            detour.set(Pos::new(3, y), Tile::Water);
        }
    }
    for map in [open, divided, detour] {
        let points: Vec<_> = (-1..=7).flat_map(|y| (-1..=7).map(move |x| Pos::new(x, y))).collect();
        let mut router = path::FlatRoutes::new(&map);
        for &from in &points {
            for &to in &points {
                assert_eq!(router.find(from, to), path::bfs(&map, from, to), "from {from:?} to {to:?}");
            }
        }
    }
}

#[test]
fn buffered_routes_preserve_generated_histories_and_state() {
    let splits = [1, 299, 43201, 13, 599, 301, 86401, 20, 20011, 43201];
    for (seed, size, people) in [(2, 44, 30), (5, 96, 100), (9, 128, 200)] {
        let mut fast = Sim::new(genesis::generate(&Params { seed, size, people, ..Params::default() }));
        let mut reference = fast.clone();
        fast.pathfinder = Pathfinder::Buffered(path::FlatRoutes::new(&fast.world.map));
        reference.pathfinder = Pathfinder::Reference;
        let mut departures = 0;
        for (i, seconds) in splits.into_iter().enumerate() {
            let place = fast.world.places[i].entry;
            for sim in [&mut fast, &mut reference] {
                if i % 2 == 0 {
                    set_player(sim, place);
                    sim.shock(ShockKind::Fright, place, Unit::from_percent(80));
                } else {
                    sim.clear_player();
                }
                sim.advance(seconds);
            }
            assert_eq!(fast.hash(), reference.hash(), "seed {seed}, split {i}");
            assert_eq!(fast.out, reference.out, "seed {seed}, split {i}");
            departures += fast.out.iter().filter(|e| matches!(e.what, Happening::Departed { .. })).count();
            fast.out.clear();
            reference.out.clear();
        }
        assert!(departures > people as usize, "seed {seed} should exercise many routes");
    }
}

#[test]
fn advance_until_happening_ignores_buffered_output_and_finishes_a_second() {
    let mut sim = Sim::new(twelve());
    sim.queue.clear();
    sim.walkers.fill(None);
    sim.now = GameTime(START_DAY * GameTime::DAY + GameTime::DAY - 4);
    sim.emit(Happening::Tidings { rising: true });
    let mut reference = sim.clone();
    assert_eq!(sim.advance_until_happening(0), 0);
    assert_eq!(sim.advance_until_happening(2), 2);
    reference.advance_second();
    reference.advance_second();
    assert_eq!(sim.out, reference.out);
    assert_eq!(sim.advance_until_happening(20), 2);
    reference.advance_second();
    reference.advance_second();
    assert_eq!(format!("{sim:?}"), format!("{reference:?}"));

    // Both arrivals share the next midnight with the calendar event.
    sim.now = GameTime((sim.now.day() + 1) * GameTime::DAY - 1);
    for i in 0..2 {
        sim.at_place[i] = None;
        sim.hurry[i] = false;
        let progress = sim.tile_seconds(i) - 1;
        sim.walkers[i] = Some(Walker {
            from: Point::tile(Pos::new(14, 20)), path: [Leg::tile(Pos::new(15, 20))].into(),
            progress, place: PlaceId(2), face: None,
        });
    }
    let before = sim.out.len();
    let mut reference = sim.clone();
    assert_eq!(sim.advance_until_happening(100), 1);
    reference.advance_second();
    assert_eq!(sim.hash(), reference.hash());
    assert_eq!(sim.out, reference.out);
    let midnight = &sim.out[before..];
    assert!(matches!(midnight.first().map(|t| &t.what), Some(Happening::DayTurned { .. })));
    let arrivals: Vec<_> = midnight.iter().filter_map(|t| match &t.what {
        Happening::Arrived { who, .. } => Some((*who, t.at)),
        _ => None,
    }).collect();
    assert_eq!(arrivals, [(PersonId(0), sim.now()), (PersonId(1), sim.now())]);
}

#[test]
fn a_stretch_of_one_tile_ends_after_exactly_the_seconds_of_the_walkers_age() {
    for (age, need) in [(30, 38), (8, 54), (70, 50)] {
        let mut world = twelve();
        world.people[0].age = age;
        let mut sim = Sim::new(world);
        sim.queue.clear();
        sim.walkers.fill(None);
        sim.hurry[0] = false;
        sim.spots[0] = None;
        sim.at_place[0] = None;
        assert_eq!(sim.tile_seconds(0), need, "{age} years");
        sim.walkers[0] = Some(Walker { from: Point::tile(Pos::new(14, 20)), path: [Leg::tile(Pos::new(15, 20))].into(), progress: 0, place: PlaceId(2), face: None });
        sim.advance(need - 1);
        assert!(sim.walkers[0].is_some(), "one second before the end, {age} years");
        sim.advance(1);
        assert!(sim.walkers[0].is_none(), "there after {need} seconds, {age} years");
    }
}

#[test]
fn who_is_anxious_hurries_and_who_is_calm_does_not() {
    let mut sim = Sim::new(twelve());
    for (anxiety, hurries) in [(90, true), (0, false)] {
        sim.set_tension(PersonId(0), Tension { anxiety: pct(anxiety), ..Tension::ZERO });
        sim.settle_all();
        assert_eq!(sim.hurries(PersonId(0)), hurries, "anxiety {anxiety}");
    }
}

#[test]
fn event_aware_advance_matches_first_emitting_original_second() {
    let mut fast = Sim::new(twelve());
    let mut reference = fast.clone();
    for limit in [1, 13, 301, 86401, 59, 20000].into_iter().cycle().take(100) {
        let before = reference.out.len();
        let mut elapsed = 0;
        while elapsed < limit {
            reference.advance_second();
            elapsed += 1;
            if reference.out.len() != before { break; }
        }
        assert_eq!(fast.advance_until_happening(limit), elapsed);
        assert_eq!(format!("{fast:?}"), format!("{reference:?}"));
    }
}

#[test]
fn incident_ids_survive_shocks_and_gossip() {
    let mut sim = Sim::new(twelve());
    sim.out.clear();
    sim.shock(ShockKind::Fright, Pos::new(11, 16), Unit::HALF);
    sim.shock(ShockKind::Fright, Pos::new(11, 16), Unit::HALF);
    let ids: Vec<_> = sim.out.iter().filter_map(|t| match t.what {
        Happening::Shock { incident, .. } => Some(incident),
        _ => None,
    }).collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    sim.known[0] = ids.iter().map(|&id| (id, sim.now.0)).collect();
    sim.known[1].clear();
    sim.out.clear();
    for offset in 0..100 {
        sim.gossip(0, 1, sim.now.0 + offset);
        if sim.known[1].len() == 2 { break; }
    }
    let told: Vec<_> = sim.out.iter().filter_map(|t| match t.what {
        Happening::News { incident, .. } => Some(incident),
        _ => None,
    }).collect();
    assert_eq!(told, [ids[1], ids[0]]);
    set_player(&mut sim, Pos::new(1, 1));
    sim.clear_player();
    assert_eq!(sim.player, None);
}

/// The player stands in the middle of a tile out of doors.
fn set_player(sim: &mut Sim, at: Pos) {
    let (x, y) = center(at);
    sim.set_player(x, y, Floor::Out);
}

fn pct(p: u8) -> Unit {
    Unit::from_percent(p)
}

/// A place for a sample building: its walls on the map and its door in the south side.
fn building(map: &mut Map, id: u32, kind: PlaceKind, corner: Pos) -> Place {
    for y in 0..4 {
        for x in 0..6 {
            map.set(Pos::new(corner.x + x, corner.y + y), Tile::Wall);
        }
    }
    let entry = Pos::new(corner.x + 1, corner.y + 3);
    map.set(entry, Tile::Door);
    Place { id: PlaceId(id), kind, name: format!("b{id}"), corner, width: 6, height: 4, entry, indoor: true }
}

fn station(corner: Pos, fixture: usize, task: Task, stand: (i32, i32), facing: Side, rest: (i32, i32)) -> Station {
    let cell = |(x, y): (i32, i32)| Cell::new(corner.x * 4 + x, corner.y * 4 + y);
    Station { fixture: fixture as u16, task, stand: cell(stand), facing, rest: cell(rest).middle() }
}

/// The sample building on a place, with twelve beds on its storey, a bench by the door, a place to work and one to
/// pray, its front room fit for the kind of place.
fn building_for(place: &Place) -> Building {
    let corner = place.corner;
    let floor = |x0: i32, y0: i32, x1: i32, y1: i32| {
        let r = Rect::new(corner.x * 4 + x0, corner.y * 4 + y0, corner.x * 4 + x1, corner.y * 4 + y1);
        r.in_units()
    };
    let mut b = Building::sample(place.id, corner);
    let ground = &mut b.levels[1];
    ground.rooms[0].purpose = match place.kind {
        PlaceKind::Tavern => RoomUse::Taproom,
        PlaceKind::Store => RoomUse::Shop,
        PlaceKind::Shrine => RoomUse::Shrine,
        PlaceKind::Home => RoomUse::Living,
        _ => RoomUse::Workshop,
    };
    let bench = ground.fixtures.len();
    ground.fixtures.push(Fixture { kind: FixtureKind::Bench, floor: floor(9, 13, 13, 15), facing: Side::North, seed: 9 });
    ground.stations.push(station(corner, 1, Task::Work, (12, 3), Side::North, (12, 3)));
    ground.stations.push(station(corner, 1, Task::Pray, (3, 9), Side::North, (3, 9)));
    ground.stations.push(station(corner, bench, Task::Sit, (9, 11), Side::North, (9, 13)));
    ground.stations.push(station(corner, bench, Task::Sit, (11, 11), Side::North, (11, 13)));
    ground.stations.sort_by_key(|s| (s.fixture, s.task as u8));
    let storey = &mut b.levels[2];
    storey.fixtures.retain(|f| f.kind == FixtureKind::Stairs);
    storey.stations.clear();
    for x in [1, 3, 5, 7, 9, 11] {
        for (y0, y1, stand, facing) in [(1, 6, 7, Side::South), (10, 15, 8, Side::North)] {
            let bed = storey.fixtures.len();
            storey.fixtures.push(Fixture { kind: FixtureKind::Bed, floor: floor(x, y0, x + 2, y1), facing, seed: 0 });
            storey.stations.push(station(corner, bed, Task::Sleep, (x + 1, stand), facing, (x + 1, (y0 + y1) / 2)));
        }
    }
    b
}

fn person(id: u32, home: u32, work: u32, routine: Vec<Slot>, rest: Tension, temper: Unit) -> Person {
    Person {
        id: PersonId(id),
        name: format!("p{id}"),
        trade: "farmer".into(),
        age: 30,
        sex: world::Sex::Man,
        look: Look::default(),
        temperament: Temperament {
            openness: temper,
            discipline: temper,
            sociability: temper,
            warmth: temper,
            neuroticism: temper,
        },
        home: PlaceId(home),
        work: PlaceId(work),
        routine,
        rest,
        sheet: world::Sheet::new([5; 7], [world::Skill::Read, world::Skill::Speak, world::Skill::Charm]),
        character: world::Character::MID,
    }
}

fn slot(minute: u16, activity: Activity, place: u32) -> Slot {
    Slot { minute, activity, place: PlaceId(place) }
}

fn rest(a: u8, i: u8, s: u8) -> Tension {
    Tension { anxiety: pct(a), irritability: pct(i), suspicion: pct(s) }
}

/// Places: 0 home, 1 workshop (both buildings), 2 square (outdoor).
fn small_world(people: Vec<Person>) -> World {
    let mut map = Map::new(40, Tile::Grass);
    let home = building(&mut map, 0, PlaceKind::Home, Pos::new(10, 14));
    let shop = building(&mut map, 1, PlaceKind::Workshop, Pos::new(22, 14));
    let square = Place {
        id: PlaceId(2),
        kind: PlaceKind::Square,
        name: "square".into(),
        corner: Pos::new(15, 20),
        width: 4,
        height: 4,
        entry: Pos::new(14, 20),
        indoor: false,
    };
    let built = vec![building_for(&home), building_for(&shop)];
    World {
        params: Params { seed: 9, size: 40, people: people.len() as u16, ..Params::default() },
        name: "test".into(),
        map,
        places: vec![home, shop, square],
        people,
        bios: Vec::new(),
        lair: None,
        wild: Vec::new(),
        built,
        canon: Default::default(),
    }
}

fn routine() -> Vec<Slot> {
    vec![
        slot(0, Activity::Sleep, 0),
        slot(480, Activity::Work, 1),
        slot(720, Activity::Social, 2),
        slot(1020, Activity::Home, 0),
    ]
}

fn routine_for(i: u32) -> Vec<Slot> {
    match i % 3 {
        0 => routine(),
        1 => vec![slot(0, Activity::Sleep, 0), slot(540, Activity::Work, 2), slot(1080, Activity::Home, 0)],
        _ => vec![slot(0, Activity::Sleep, 0), slot(420, Activity::Work, 1), slot(900, Activity::Home, 0)],
    }
}

fn twelve() -> World {
    let people = (0..12)
        .map(|i| {
            let t = pct(10 + (i as u8) * 7);
            let r = rest(15 + (i as u8 * 3) % 25, 10 + (i as u8 * 5) % 30, 12 + (i as u8 * 7) % 20);
            person(i, 0, 1, routine_for(i), r, t)
        })
        .collect();
    small_world(people)
}

fn scripted(sim: &mut Sim) {
    set_player(sim, Pos::new(16, 21));
    sim.advance(3600);
    sim.shock(ShockKind::Theft, Pos::new(16, 21), pct(60));
    sim.advance(5 * 3600 + 17);
    sim.shock(ShockKind::Insult, Pos::new(26, 8), pct(80));
}

// ----- reports for the chronicle -----

