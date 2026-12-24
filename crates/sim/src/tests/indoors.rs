//! Tests of people inside buildings: the way to a station, who stands where, who is together, and the time it takes.

use world::built::{Building, Cell, Fixture, FixtureKind, Rect, RoomUse, Side, Station, Task, CELL};

use super::*;
use crate::spots::Aim;

fn station(corner: Pos, fixture: usize, task: Task, stand: (i32, i32), facing: Side, rest: (i32, i32)) -> Station {
    let cell = |(x, y): (i32, i32)| Cell::new(corner.x * 4 + x, corner.y * 4 + y);
    Station { fixture: fixture as u16, task, stand: cell(stand), facing, rest: cell(rest).middle() }
}

/// The sample building before a tile, with twelve beds on its storey, a bench by the door, a place to work and one to
/// pray, its front room fit for the kind of place.
fn building_for(place: &Place) -> Building {
    let corner = Pos::new(place.entry.x - 1, place.entry.y - 4);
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

/// A world whose indoor places have buildings.
fn furnished(mut world: World) -> World {
    world.built = world.places.iter().filter(|p| p.indoor).map(building_for).collect();
    for b in &world.built {
        let p = &mut world.places[b.place.index()];
        (p.corner, p.width, p.height) = (Pos::new(b.step.x - 1, b.step.y - 4), 6, 4);
    }
    world
}

fn town(seed: u64, size: u16, people: u16) -> Sim {
    Sim::new(furnished(genesis::generate(&Params { seed, size, people, ..Params::default() })))
}

/// One person outdoors at the square with nothing to do, in a world with buildings.
fn alone() -> Sim {
    let mut sim = Sim::new(furnished(small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Social, 2)], Tension::ZERO, pct(50))])));
    sim.queue.clear();
    sim.hurry[0] = false;
    sim
}

/// Checks where everybody is, and gives how many lie in bed.
fn check(sim: &Sim) -> usize {
    let when = sim.now();
    let mut stands: Vec<(PlaceId, i8, Cell)> = Vec::new();
    let mut beds = Vec::new();
    for (i, b) in sim.bodies().iter().enumerate() {
        let who = PersonId(i as u32);
        let Floor::In { place, level } = b.floor else { continue };
        let plan = sim.world().building(place).unwrap();
        let l = plan.level(level).unwrap();
        let floors = &sim.floors[sim.building_at(place).unwrap()];
        let here = Cell::of(b.x, b.y);
        if let Some(w) = &sim.walkers[i] {
            // a step from cell to cell; the way onto a seat, over the stairs and through the outer door is its own
            let (to, from) = (w.path[0].to, w.from);
            let step = from.floor == to.floor && (from.x - to.x).abs().max((from.y - to.y).abs()) == CELL;
            assert!(!step || floors.free((level, here)), "{who:?} walks through a thing at {when:?}: {b:?}");
            for leg in &w.path {
                if let Floor::In { place, level } = leg.to.floor {
                    let k = sim.building_at(place).unwrap();
                    let rest = sim.world().built[k].level(level).unwrap().stations.iter().any(|s| s.rest == (leg.to.x, leg.to.y));
                    assert!(rest || sim.floors[k].free((level, Cell::of(leg.to.x, leg.to.y))), "{who:?} at {when:?}: {leg:?}");
                }
            }
            continue;
        }
        assert!(!stands.contains(&(place, level, here)), "{who:?} stands in a taken cell at {when:?}: {b:?}");
        stands.push((place, level, here));
        match sim.station_of(who) {
            Some((p, nr, s)) => {
                assert_eq!((p, nr, l.stations[s].rest), (place, level, (b.x, b.y)));
                assert!(floors.free((level, l.stations[s].stand)));
            }
            None => assert!(floors.free((level, here)), "{who:?} stands in a thing at {when:?}: {b:?}"),
        }
        if b.activity == Activity::Sleep {
            let bed = sim.station_of(who).expect("a bed");
            assert_eq!(place, sim.world().person(who).home);
            assert_eq!(l.stations[bed.2].task, Task::Sleep);
            assert!(!beds.contains(&bed), "two in {bed:?}");
            beds.push(bed);
        }
    }
    beds.len()
}

#[test]
fn everybody_inside_has_a_place_of_their_own_for_three_days() {
    for (seed, size, people) in [(1, 44, 14), (2, 44, 30), (5, 96, 60)] {
        let mut sim = town(seed, size, people);
        let mut nights = Vec::new();
        let (mut upstairs, mut indoors) = (0, 0);
        for _ in 0..3 * 144 {
            let in_bed = check(&sim);
            if sim.now().hour() == 3 {
                assert_eq!(in_bed, people as usize, "all are in bed at three, seed {seed}");
                nights.push(sim.bodies().iter().map(|b| (b.x, b.y)).collect::<Vec<_>>());
            }
            upstairs += sim.bodies().iter().filter(|b| b.moving && b.floor.level() == 1).count();
            indoors += sim.bodies().iter().filter(|b| b.moving && b.inside().is_some()).count();
            sim.advance(600);
        }
        assert!(nights.iter().all(|n| n == &nights[0]), "the same bed every night");
        assert!(upstairs > 0 && indoors > upstairs, "{upstairs} {indoors}");
    }
}

/// The seconds a way of points takes at a walk: 20 a tile, 5 a cell, 7 a slanted cell, and what a link says.
fn seconds(sim: &Sim, way: &[(i8, i32, i32)], inside_from: usize) -> u32 {
    let b = &sim.world().built[0];
    let mut sum = 0;
    for (n, w) in way.windows(2).enumerate() {
        let (dx, dy) = ((w[1].1 - w[0].1).abs(), (w[1].2 - w[0].2).abs());
        sum += if w[0].0 != w[1].0 {
            let link = b.links.iter().find(|l| [l.low.0, l.high.0].iter().all(|nr| *nr == w[0].0 || *nr == w[1].0)).unwrap();
            link.steps as u32 * 5
        } else if n + 1 < inside_from {
            assert_eq!(dx + dy, 256);
            20
        } else {
            // in between the length is worked out as the greater part and 27/64 of the smaller
            let long = dx.max(dy) + dx.min(dy) * 27 / 64;
            ((long * 20 + 128) / 256) as u32
        };
    }
    sum
}

#[test]
fn a_walk_upstairs_and_one_to_the_cellar_take_the_time_of_their_length() {
    for (activity, level) in [(Activity::Sleep, 1i8), (Activity::Work, -1)] {
        let mut sim = alone();
        // of the stations to work at only the one in the cellar is left
        for l in &mut sim.world.built[0].levels {
            for s in &mut l.stations {
                s.task = match s.task {
                    Task::Work => Task::Fetch,
                    Task::Fetch if l.nr == -1 => Task::Work,
                    t => t,
                };
            }
        }
        let who = PersonId(0);
        let b = sim.world.built[0].clone();
        sim.bodies[0].activity = activity;
        sim.plan(0, PlaceId(0), Aim::Do { activity, salt: 1 });
        let (place, nr, s) = sim.station_of(who).expect("a station");
        assert_eq!((place, nr), (PlaceId(0), level));
        let goal = b.level(level).unwrap().stations[s];

        let way = sim.route(who);
        let node = |nr: i8, c: Cell| (nr, c.middle().0, c.middle().1);
        let door = way.iter().position(|&p| p == node(0, b.door)).expect("through the door");
        let step = center(b.step);
        assert_eq!(way[door - 1], (0, step.0, step.1));
        let link = b.links.iter().find(|l| l.low.0 == level || l.high.0 == level).unwrap();
        let (near, far) = if link.low.0 == 0 { (link.low, link.high) } else { (link.high, link.low) };
        let stairs = way.iter().position(|&p| p == node(0, near.1)).expect("to the link");
        assert_eq!(way[stairs + 1], node(level, far.1));
        assert_eq!(*way.last().unwrap(), (level, goal.rest.0, goal.rest.1));

        let need = seconds(&sim, &way, door);
        let to_stairs = seconds(&sim, &way[..=stairs], door);
        sim.advance(to_stairs + link.steps as u32 * 5 / 2 - 1);
        assert_eq!(sim.bodies[0].floor, Floor::In { place, level: 0 }, "half way of the link the level changes");
        sim.advance(1);
        assert_eq!(sim.bodies[0].floor, Floor::In { place, level });
        sim.advance(need - to_stairs - link.steps as u32 * 5 / 2 - 1);
        assert!(sim.walkers[0].is_some(), "one second before the end");
        sim.advance(1);
        assert!(sim.walkers[0].is_none(), "there after {need} seconds");
        let body = sim.bodies[0];
        assert_eq!((body.x, body.y, body.moving), (goal.rest.0, goal.rest.1, false));
        assert!(sim.route(who).is_empty());
        // and out again over the same door
        sim.plan(0, PlaceId(2), Aim::Tile(Pos::new(16, 21)));
        assert!(sim.route(who).contains(&node(0, b.door)));
        assert_eq!(sim.station_of(who), None);
        sim.advance(3600);
        assert_eq!((sim.bodies[0].floor, tile_of(sim.bodies[0].x, sim.bodies[0].y)), (Floor::Out, Pos::new(16, 21)));
    }
}

#[test]
fn the_same_seed_gives_the_same_hash_after_three_days_and_another_seed_another() {
    let run = |seed| {
        let mut sim = town(seed, 44, 30);
        sim.advance(3 * 86400);
        sim.hash()
    };
    assert_eq!(run(4), run(4));
    assert_ne!(run(4), run(5));
}

#[test]
fn spans_match_single_seconds_in_buildings() {
    let mut fast = town(3, 44, 14);
    let mut reference = fast.clone();
    for seconds in [1, 13, 299, 7199, 43201, 40000] {
        fast.advance(seconds);
        for _ in 0..seconds {
            reference.advance_second();
        }
        assert_eq!(fast.hash(), reference.hash(), "split {seconds}");
        assert_eq!(fast.out, reference.out, "split {seconds}");
        assert_eq!(fast.bodies(), reference.bodies(), "split {seconds}");
    }
}

#[test]
fn a_spot_and_a_floor_are_in_the_hash() {
    let a = town(1, 44, 14);
    let mut b = a.clone();
    b.bodies[0].floor = Floor::In { place: PlaceId(0), level: 7 };
    assert_ne!(a.hash(), b.hash());
    let mut b = a.clone();
    b.spots[0].as_mut().unwrap().station = None;
    assert_ne!(a.hash(), b.hash());
    let (mut b, mut c) = (a.clone(), a.clone());
    b.set_player(5, 5, Floor::Out);
    c.set_player(5, 5, Floor::In { place: PlaceId(0), level: 0 });
    assert_ne!(b.hash(), c.hash());
}

#[test]
fn a_store_has_its_keeper_behind_the_counter_and_its_buyer_before_it() {
    let mut world = small_world(vec![
        person(0, 0, 1, vec![slot(0, Activity::Work, 1)], Tension::ZERO, pct(50)),
        person(1, 0, 2, vec![slot(0, Activity::Errand, 1)], Tension::ZERO, pct(50)),
        person(2, 0, 2, vec![slot(0, Activity::Errand, 1)], Tension::ZERO, pct(50)),
        person(3, 0, 2, vec![slot(0, Activity::Errand, 1)], Tension::ZERO, pct(50)),
    ]);
    world.places[1].kind = PlaceKind::Store;
    let sim = Sim::new(furnished(world));
    let level = sim.world().built[1].level(0).unwrap();
    let task = |i: u32| sim.station_of(PersonId(i)).map(|(_, _, s)| level.stations[s].task);
    assert_eq!([task(0), task(1), task(2), task(3)], [Some(Task::Serve), Some(Task::Buy), Some(Task::Buy), None]);
    assert_eq!(sim.bodies()[0].facing, Facing::Down);
    // the third has the free floor of the shop near the counter
    let b = sim.bodies()[3];
    assert_eq!(level.room_at(b.x, b.y), Some(0));
    check(&sim);
}

/// Two people in the building of place 0, each put on a cell of a level counted from its corner.
fn two_at(a: (i8, i32, i32), b: (i8, i32, i32)) -> Sim {
    let people = (0..2).map(|i| person(i, 0, 0, vec![slot(0, Activity::Home, 0)], Tension::ZERO, pct(50))).collect();
    let mut sim = Sim::new(furnished(small_world(people)));
    let corner = sim.world.places[0].corner;
    for (i, (level, x, y)) in [a, b].into_iter().enumerate() {
        (sim.bodies[i].x, sim.bodies[i].y) = Cell::new(corner.x * 4 + x, corner.y * 4 + y).middle();
        sim.bodies[i].floor = Floor::In { place: PlaceId(0), level };
    }
    sim
}

#[test]
fn people_inside_are_together_when_near_on_one_level_and_in_sight() {
    let close = |a, b| two_at(a, b).close(PersonId(0), PersonId(1));
    assert!(close((0, 5, 8), (0, 12, 8)), "one room, seven cells");
    assert!(!close((0, 2, 8), (0, 12, 8)), "one room, further than two tiles");
    assert!(!close((0, 12, 7), (0, 17, 7)), "a shut door between them");
    assert!(close((0, 14, 7), (0, 17, 7)), "in the doorway");
    assert!(close((1, 12, 7), (1, 17, 7)), "an arch");
    assert!(!close((0, 5, 8), (1, 5, 8)) && !close((0, 5, 12), (-1, 5, 12)), "one above the other");
    // the player holds the door open, and is with those who see them
    let mut sim = two_at((0, 12, 7), (0, 17, 7));
    let corner = sim.world.places[0].corner;
    let (x, y) = Cell::new(corner.x * 4 + 14, corner.y * 4 + 7).middle();
    sim.set_player(x, y, Floor::In { place: PlaceId(0), level: 0 });
    assert!(sim.close(PersonId(0), PersonId(1)) && sim.by_the_player(PersonId(0), 256));
    sim.set_player(x, y, Floor::In { place: PlaceId(0), level: 1 });
    assert!(!sim.close(PersonId(0), PersonId(1)) && !sim.by_the_player(PersonId(0), 256));
}

#[test]
fn an_errand_to_somebody_ends_beside_them() {
    let people = vec![
        person(0, 0, 1, vec![slot(0, Activity::Social, 2)], Tension::ZERO, pct(50)),
        person(1, 0, 0, vec![slot(0, Activity::Sleep, 0)], Tension::ZERO, pct(50)),
    ];
    let mut sim = Sim::new(furnished(small_world(people)));
    sim.queue.clear();
    sim.send(PersonId(0), Goal::Person(PersonId(1)), sim.now().plus(7200));
    sim.advance(3600);
    assert_eq!(sim.bodies()[0].floor, sim.bodies()[1].floor);
    assert!(sim.close(PersonId(0), PersonId(1)));
    check(&sim);
}

#[test]
fn who_is_kept_from_leaving_finds_a_spot_in_the_house() {
    let mut sim = Sim::new(furnished(small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Sleep, 0)], Tension::ZERO, pct(50))])));
    sim.queue.clear();
    sim.bodies[0].activity = Activity::Work;
    let aim = sim.aim(0, PlaceId(1), Activity::Work, 1);
    sim.plan(0, PlaceId(1), aim);
    sim.advance(60);
    assert!(sim.walkers[0].is_some() && sim.bodies[0].inside() == Some(PlaceId(0)));
    let mut terrain = sim.terrain.clone();
    // the workshop's door tile has walls beside it
    let step = sim.world.built[1].step;
    terrain.apply(world::terrain::Edit::Block(Pos::new(step.x, step.y + 1)), 0).unwrap();
    sim.set_terrain(&terrain);
    sim.advance(1800);
    assert!(sim.walkers[0].is_none());
    assert_eq!(sim.bodies[0].inside(), Some(PlaceId(0)));
    check(&sim);
}

#[test]
fn a_building_without_a_free_cell_is_not_entered() {
    let mut world = furnished(small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Sleep, 0)], Tension::ZERO, pct(50))]));
    for l in &mut world.built[0].levels {
        l.rooms.clear();
    }
    let mut sim = Sim::new(world);
    let step = center(sim.world.built[0].step);
    let before_the_door = |sim: &Sim| (sim.bodies[0].floor, (sim.bodies[0].x, sim.bodies[0].y)) == (Floor::Out, step);
    assert!(before_the_door(&sim));
    sim.queue.clear();
    sim.plan(0, PlaceId(1), Aim::Do { activity: Activity::Work, salt: 1 });
    sim.advance(3600);
    assert_eq!(sim.bodies[0].inside(), Some(PlaceId(1)));
    sim.plan(0, PlaceId(0), Aim::Do { activity: Activity::Home, salt: 1 });
    sim.advance(3600);
    assert!(before_the_door(&sim) && sim.walkers[0].is_none());
}

#[test]
#[ignore]
fn days60() {
    for (people, plans) in [(30, false), (30, true), (100, false), (100, true)] {
        let world = genesis::generate(&Params { people, ..Params::default() });
        let mut sim = Sim::new(if plans { furnished(world) } else { world });
        let start = std::time::Instant::now();
        sim.advance(60 * 86400);
        println!("60 days, {people} people, buildings with plans: {plans}: {:?}", start.elapsed());
    }
}
