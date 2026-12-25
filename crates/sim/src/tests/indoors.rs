//! Tests of people inside buildings: the way to a station, who stands where, who is together, and the time it takes.

use world::built::{Cell, FixtureKind, Task, CELL, UNIT};

use super::*;
use crate::spots::Aim;

/// A generated town, with the buildings the generator made for it.
fn town(seed: u64, size: u16, people: u16) -> Sim {
    Sim::new(genesis::generate(&Params { seed, size, people, ..Params::default() }))
}

/// One person outdoors at the square with nothing to do, in a world with buildings.
fn alone() -> Sim {
    let mut sim = Sim::new(small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Social, 2)], Tension::ZERO, pct(50))]));
    sim.queue.clear();
    sim.hurry[0] = false;
    sim
}

/// The places to sleep in a home.
fn beds(sim: &Sim, home: PlaceId) -> usize {
    sim.world().building(home).unwrap().levels.iter().map(|l| l.stations_of(Task::Sleep).count()).sum()
}

/// Checks where everybody is, and gives how many lie in bed and how many sleep without one.
fn check(sim: &Sim) -> (usize, usize) {
    let seed = sim.world().params.seed;
    let when = sim.now();
    let mut stands: Vec<(PlaceId, i8, Cell)> = Vec::new();
    let mut held = Vec::new();
    let (mut in_bed, mut without) = (0, 0);
    for (i, b) in sim.bodies().iter().enumerate() {
        let who = PersonId(i as u32);
        let at = || format!("seed {seed}, {who:?} at {when:?}: {b:?}");
        if let Some(station) = sim.station_of(who) {
            assert!(!held.contains(&station), "two at {station:?}, {}", at());
            held.push(station);
        }
        let free = |place: PlaceId, level: i8, x: i32, y: i32| sim.floors[sim.building_at(place)].free((level, Cell::of(x, y)));
        if let Some(w) = &sim.walkers[i] {
            for leg in &w.path {
                if let Floor::In { place, level } = leg.to.floor {
                    let l = sim.world().building(place).unwrap().level(level).unwrap();
                    let rest = l.stations.iter().any(|s| s.rest == (leg.to.x, leg.to.y));
                    assert!(rest || free(place, level, leg.to.x, leg.to.y), "a way into a thing, {}: {leg:?}", at());
                }
            }
            // a step from cell to cell; the way onto a seat, over the stairs and through the outer door is its own
            let (to, from) = (w.path[0].to, w.from);
            if let (Floor::In { place, level }, true) = (from.floor, from.floor == to.floor) {
                let ends = [from, to].iter().all(|p| Cell::of(p.x, p.y).middle() == (p.x, p.y) && free(place, level, p.x, p.y));
                assert!(!ends || w.path[0].long >= 2 * CELL || free(place, level, b.x, b.y), "walks through a thing, {}", at());
            }
            continue;
        }
        let Floor::In { place, level } = b.floor else {
            assert!(!sim.world().place(sim.at_place[i].unwrap()).indoor, "stays before the door, {}", at());
            continue;
        };
        let l = sim.world().building(place).unwrap().level(level).unwrap();
        let here = (place, level, Cell::of(b.x, b.y));
        assert!(!stands.contains(&here), "stands in a taken cell, {}", at());
        stands.push(here);
        match sim.station_of(who) {
            Some((p, nr, s)) => {
                let s = l.stations[s];
                assert_eq!((p, nr, s.rest), (place, level, (b.x, b.y)), "{}", at());
                assert!(free(place, level, s.stand.middle().0, s.stand.middle().1), "{}", at());
            }
            None => assert!(free(place, level, b.x, b.y), "stands in a thing, {}", at()),
        }
        if b.activity == Activity::Sleep {
            assert_eq!(place, sim.world().person(who).home, "{}", at());
            match sim.station_of(who) {
                Some((_, _, s)) => {
                    assert_eq!(l.stations[s].task, Task::Sleep, "{}", at());
                    in_bed += 1;
                }
                None => {
                    let residents = sim.world().people.iter().filter(|p| p.home == place).count();
                    assert!(beds(sim, place) < residents, "no bed though the home has enough, {}", at());
                    without += 1;
                }
            }
        }
    }
    (in_bed, without)
}

/// Fails for a walk that lasts longer than its way takes; `due` holds the end of each walk and when it must be over.
fn check_arrivals(sim: &Sim, due: &mut [Option<(Point, u64)>]) {
    for (i, walker) in sim.walkers.iter().enumerate() {
        let Some(w) = walker else {
            due[i] = None;
            continue;
        };
        let end = w.path.back().unwrap().to;
        match due[i] {
            Some((to, by)) if to == end => assert!(sim.now().0 <= by, "seed {}, person {i} is still under way to {end:?}", sim.world().params.seed),
            _ => {
                // without hurry: who stops hurrying on the way still has to be in time
                let params = &sim.world().params;
                let step = params.tempo.tile_seconds(params.tile_cm, sim.world().people[i].age, false);
                let left: u32 = w.path.iter().map(|leg| leg.seconds(step)).sum();
                due[i] = Some((end, sim.now().0 + left as u64 + 60));
            }
        }
    }
}

#[test]
fn everybody_in_ten_towns_has_a_place_of_their_own_for_three_days() {
    for seed in 1..=10 {
        let world = genesis::generate(&Params { seed, ..Params::default() });
        assert_eq!(genesis::built::check::check_world(&world), Vec::<String>::new(), "seed {seed}");
        let people = world.people.len();
        let mut sim = Sim::new(world);
        let mut due = vec![None; people];
        let mut nights = Vec::new();
        let (mut bedless, mut under_way) = (0, 0);
        for _ in 0..3 * 144 {
            let (in_bed, without) = check(&sim);
            check_arrivals(&sim, &mut due);
            if sim.now().second_of_day() == 3 * 3600 {
                assert_eq!(in_bed + without, people, "all sleep at three, seed {seed}");
                bedless = without;
                nights.push(sim.bodies().iter().map(|b| (b.x, b.y, b.floor)).collect::<Vec<_>>());
            }
            under_way += sim.bodies().iter().filter(|b| b.moving && b.inside().is_some()).count();
            sim.advance(600);
        }
        assert!(nights.len() == 3 && nights.iter().all(|n| n == &nights[0]), "the same bed every night, seed {seed}");
        assert!(under_way > 0);

        // a couple shares a bed, and only the smallest lie in a cradle
        let w = sim.world();
        let bed = |p: PersonId| {
            let (level, i) = sim.beds[p.index()]?;
            let l = w.building(w.person(p).home).unwrap().level(level).unwrap();
            let fixture = l.stations[i].fixture as usize;
            Some((level, fixture, l.fixtures[fixture].kind))
        };
        let mut couples = 0;
        for p in &w.people {
            let spouse = w.bio(p.id).and_then(|b| b.kin.iter().find(|k| k.1 == Kin::Spouse && w.person(k.0).home == p.home));
            if let Some(&(q, _)) = spouse.filter(|k| p.id < k.0) {
                couples += 1;
                assert_eq!(bed(p.id), bed(q), "seed {seed}: {:?} and {q:?} are married", p.id);
            }
            assert!(p.age < 3 || bed(p.id).is_none_or(|b| b.2 != FixtureKind::Cradle), "seed {seed}: {:?} in a cradle", p.id);
        }
        println!("seed {seed}: {people} people, {bedless} without a bed, {couples} couples in one bed each");
    }
}

/// The seconds the first person takes over a stretch `long` units long: a tile's share of their seconds, rounded.
fn over(sim: &Sim, long: i32) -> u32 {
    ((long as u32 * sim.tile_seconds(0) + UNIT as u32 / 2) / UNIT as u32).max(1)
}

/// The seconds a way of points takes at the first person's walk: by the length of each stretch, a link by its steps.
fn seconds(sim: &Sim, way: &[(i8, i32, i32)], inside_from: usize) -> u32 {
    let b = &sim.world().built[0];
    let mut sum = 0;
    for (n, w) in way.windows(2).enumerate() {
        let (dx, dy) = ((w[1].1 - w[0].1).abs(), (w[1].2 - w[0].2).abs());
        sum += if w[0].0 != w[1].0 {
            let link = b.links.iter().find(|l| [l.low.0, l.high.0].iter().all(|nr| *nr == w[0].0 || *nr == w[1].0)).unwrap();
            over(sim, link.steps as i32 * CELL)
        } else if n + 1 < inside_from {
            assert_eq!(dx + dy, UNIT);
            over(sim, UNIT)
        } else {
            // in between the length is worked out as the greater part and 27/64 of the smaller
            over(sim, dx.max(dy) + dx.min(dy) * 27 / 64)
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
        let half = over(&sim, link.steps as i32 * CELL).div_ceil(2);
        sim.advance(to_stairs + half - 1);
        assert_eq!(sim.bodies[0].floor, Floor::In { place, level: 0 }, "half way of the link the level changes");
        sim.advance(1);
        assert_eq!(sim.bodies[0].floor, Floor::In { place, level });
        sim.advance(need - to_stairs - half - 1);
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
    world.built[1] = building_for(&world.places[1]);
    let sim = Sim::new(world);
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
    let mut sim = Sim::new(small_world(people));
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
    let mut sim = Sim::new(small_world(people));
    sim.queue.clear();
    sim.send(PersonId(0), Goal::Person(PersonId(1)), sim.now().plus(7200));
    sim.advance(3600);
    assert_eq!(sim.bodies()[0].floor, sim.bodies()[1].floor);
    assert!(sim.close(PersonId(0), PersonId(1)));
    check(&sim);
}

#[test]
fn who_is_kept_from_leaving_finds_a_spot_in_the_house() {
    let mut sim = Sim::new(small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Sleep, 0)], Tension::ZERO, pct(50))]));
    sim.queue.clear();
    sim.bodies[0].activity = Activity::Work;
    let aim = sim.aim(0, PlaceId(1), Activity::Work, 1);
    sim.plan(0, PlaceId(1), aim);
    sim.advance(60);
    assert!(sim.walkers[0].is_some() && sim.bodies[0].inside() == Some(PlaceId(0)));
    let mut terrain = sim.terrain.clone();
    terrain.apply(world::terrain::Edit::Block(sim.world.built[1].step), 0).unwrap();
    sim.set_terrain(&terrain);
    sim.advance(1800);
    assert!(sim.walkers[0].is_none());
    assert_eq!(sim.bodies[0].inside(), Some(PlaceId(0)));
    check(&sim);
}

#[test]
fn a_building_without_a_free_cell_is_not_entered() {
    let mut world = small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Sleep, 0)], Tension::ZERO, pct(50))]);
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
    for people in [30, 100] {
        let mut sim = town(1, 96, people);
        let start = std::time::Instant::now();
        sim.advance(60 * 86400);
        let kept: usize = sim.floors.iter().map(|f| f.bytes()).sum();
        println!("60 days, {people} people: {:?}; distances kept: {} KB", start.elapsed(), kept / 1024);
    }
}

#[test]
fn an_hour_at_a_counter_leaves_the_keeper_as_they_were() {
    let run = |player: bool| {
        let mut world = small_world(vec![person(0, 0, 1, vec![slot(0, Activity::Work, 1)], Tension::ZERO, pct(50))]);
        world.places[1].kind = PlaceKind::Store;
        world.built[1] = building_for(&world.places[1]);
        let mut sim = Sim::new(world);
        sim.set_mood(rest(60, 60, 60));
        if player {
            let level = sim.world().built[1].level(0).unwrap();
            let buys = level.stations.iter().find(|s| s.task == Task::Buy).unwrap().stand.middle();
            sim.set_player(buys.0, buys.1, Floor::In { place: PlaceId(1), level: 0 });
            assert!(sim.by_the_player(PersonId(0), 3 * 256), "the keeper has the player before them");
        }
        sim.advance(3600);
        sim.tension(PersonId(0))
    };
    assert_eq!(run(true), run(false));
}

#[test]
fn who_finds_no_station_stands_in_the_main_room_and_not_in_the_doorway() {
    // one place to serve and none to sit: the second at work has the open floor
    let mut world = small_world((0..2).map(|i| person(i, 0, 1, vec![slot(0, Activity::Work, 1)], Tension::ZERO, pct(50))).collect());
    for l in &mut world.built[1].levels {
        l.stations.clear();
    }
    let sim = Sim::new(world);
    let b = &sim.world().built[1];
    let level = b.level(0).unwrap();
    for body in sim.bodies() {
        let c = Cell::of(body.x, body.y);
        assert_eq!((body.floor, level.room_at(body.x, body.y)), (Floor::In { place: PlaceId(1), level: 0 }, Some(0)));
        assert!((c.x - b.door.x).abs().max((c.y - b.door.y).abs()) > 1, "{c:?} is in the way at the door {:?}", b.door);
    }
}
