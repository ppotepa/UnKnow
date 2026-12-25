use super::check::check_world;
use super::*;
use world::built::{OpeningKind, RoomUse, Task};
use world::{Params, Pos, Scenario};

/// The worlds the crate can make: towns of every size, the road, two towns, the prototype.
fn worlds(seeds: std::ops::RangeInclusive<u64>) -> impl Iterator<Item = (String, World)> {
    seeds.flat_map(|seed| {
        let of = |scenario: Scenario, size: u16, people: u16| crate::generate(&Params { seed, size, people, scenario, ..Params::default() });
        [
            (format!("town, seed {seed}"), of(Scenario::Town, 96, 30)),
            (format!("small town, seed {seed}"), of(Scenario::Town, 44, 16)),
            (format!("smallest town, seed {seed}"), of(Scenario::Town, 40, 14)),
            (format!("road, seed {seed}"), of(Scenario::Road, 96, 30)),
            (format!("two towns, seed {seed}"), of(Scenario::Towns, 96, 30)),
            (format!("prototype, seed {seed}"), crate::generate_setting(crate::Setting::Prototype, &crate::prototype_params(seed))),
        ]
    })
}

#[test]
fn every_building_of_every_scenario_is_sound() {
    let mut faults = Vec::new();
    for (name, w) in worlds(1..=40) {
        faults.extend(check_world(&w).into_iter().map(|f| format!("{name}: {f}")));
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults[..faults.len().min(40)].join("\n"));
}

#[test]
fn the_same_seed_builds_the_same_and_another_seed_not() {
    for seed in 1..=8 {
        let make = |seed: u64| crate::generate(&Params { seed, ..Params::default() });
        let (a, b) = (make(seed), make(seed));
        assert_eq!(a.built, b.built);
        assert_eq!(a.hash(), b.hash());
        // on the same ground, for the same people, another seed draws another inside
        let mut other = a.clone();
        other.params.seed += 1000;
        let (old, new) = (raise(&a), raise(&other));
        assert_eq!(old, a.built);
        assert!(old.iter().zip(&new).all(|(x, y)| x != y), "seed {seed}");
        // what is built is in the hash
        other.params.seed = a.params.seed;
        other.built = new;
        assert_ne!(a.hash(), other.hash());
    }
}

/// The default town of seeds 1 to 40, made once for all the tests that only read it.
fn towns() -> &'static [World] {
    static MADE: std::sync::OnceLock<Vec<World>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| (1..=40).map(|seed| crate::generate(&Params { seed, ..Params::default() })).collect())
}

/// How many of the buildings of a kind hold for a rule, over the default town.
fn each(kind: PlaceKind, rule: impl Fn(&World, &Building) -> bool) -> (usize, usize) {
    let mut counts = (0, 0);
    for w in towns() {
        for b in w.built.iter().filter(|b| w.place(b.place).kind == kind) {
            counts.0 += usize::from(rule(w, b));
            counts.1 += 1;
        }
    }
    counts
}

fn has(b: &Building, kind: FixtureKind) -> bool {
    b.levels.iter().any(|l| l.fixtures_of(kind).next().is_some())
}

fn does(b: &Building, task: Task) -> bool {
    b.levels.iter().any(|l| l.stations_of(task).next().is_some())
}

#[test]
fn each_kind_of_place_has_what_it_is_for() {
    let all = |(good, of): (usize, usize)| {
        assert!(of > 0);
        assert_eq!(good, of);
    };
    let tasks = |b: &Building, tasks: &[Task]| tasks.iter().all(|&t| does(b, t));
    all(each(PlaceKind::Home, |_, b| tasks(b, &[Task::Sleep, Task::Cook, Task::Sit]) && has(b, FixtureKind::Hearth) && has(b, FixtureKind::Table)));
    all(each(PlaceKind::Tavern, |_, b| {
        let above = b.level(1).is_some_and(|l| l.stations_of(Task::Sleep).next().is_some());
        above && b.level(-1).is_some() && tasks(b, &[Task::Serve, Task::Buy, Task::Cook, Task::Sit, Task::Fetch])
    }));
    all(each(PlaceKind::Store, |_, b| b.level(-1).is_some() && tasks(b, &[Task::Serve, Task::Buy, Task::Fetch])));
    all(each(PlaceKind::Workshop, |w, b| {
        let smith = w.people.iter().any(|p| p.work == b.place && p.trade == "smith");
        does(b, Task::Work) && (!smith || has(b, FixtureKind::Forge) && has(b, FixtureKind::Anvil))
    }));
    all(each(PlaceKind::Shrine, |_, b| tasks(b, &[Task::Pray, Task::Work]) && has(b, FixtureKind::Altar) && has(b, FixtureKind::Bench)));
}

#[test]
fn no_window_is_in_a_cellar_and_every_other_level_has_light() {
    for w in &towns()[..20] {
        let seed = w.params.seed;
        for b in &w.built {
            for l in &b.levels {
                let windows = l.openings.iter().filter(|o| o.kind == OpeningKind::Window).count();
                assert_eq!(windows == 0, l.nr < 0, "seed {seed}, place {}, level {}: {windows} windows", b.place.0, l.nr);
            }
        }
    }
}

#[test]
fn a_house_of_any_size_with_its_door_anywhere_is_sound() {
    // the household of the default town that is largest, on ground of its own
    let mut base = crate::generate(&Params::default());
    let home = base.places.iter().filter(|p| p.kind == PlaceKind::Home).max_by_key(|p| base.people.iter().filter(|q| q.home == p.id).count()).unwrap().id;
    let corner = base.place(home).corner;
    for (x, y) in (-1..=8).flat_map(|x| (-1..=6).map(move |y| (x, y))) {
        base.map.set(Pos::new(corner.x + x, corner.y + y), world::Tile::Grass);
    }
    let mut faults = Vec::new();
    for width in 4..=8 {
        for height in 4..=6 {
            let ring = (0..width).flat_map(|x| [(x, 0), (x, height - 1)]).chain((1..height - 1).flat_map(|y| [(0, y), (width - 1, y)]));
            for (x, y) in ring {
                for kind in [PlaceKind::Home, PlaceKind::Tavern, PlaceKind::Store, PlaceKind::Workshop, PlaceKind::Shrine] {
                    if kind != PlaceKind::Home && width < 5 {
                        continue;
                    }
                    let mut w = base.clone();
                    let p = &mut w.places[home.index()];
                    (p.kind, p.width, p.height) = (kind, width, height);
                    p.entry = Pos::new(p.corner.x + x, p.corner.y + y);
                    w.built = raise(&w);
                    let prefix = format!("(place {})", home.0);
                    // only a home has to have beds for its people
                    faults.extend(check_world(&w).into_iter().filter(|f| f.contains(&prefix) && (kind == PlaceKind::Home || !f.contains("to sleep"))).map(|f| format!("{kind:?} {width} by {height}, door {x},{y}: {f}")));
                }
            }
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults[..faults.len().min(40)].join("\n"));
}

/// Prints what the buildings of the default town and of the small one hold; run with `--nocapture`.
#[test]
fn counts_by_kind_of_place() {
    for (name, size, people) in [("default town", 96, 30), ("small town", 44, 16)] {
        println!("{name}, seeds 1 to 40: per building levels, rooms, fixtures, stations, left out");
        let small: Vec<World> = if size == 96 { Vec::new() } else { (1..=40).map(|seed| crate::generate(&Params { seed, size, people, ..Params::default() })).collect() };
        let worlds = if size == 96 { towns() } else { &small[..] };
        let raised: Vec<_> = worlds.iter().map(|w| (w, raise_counted(w))).collect();
        let mut most: Vec<(FixtureKind, usize)> = Vec::new();
        for kind in [PlaceKind::Home, PlaceKind::Tavern, PlaceKind::Store, PlaceKind::Workshop, PlaceKind::Shrine] {
            let (mut n, mut sums, mut with) = (0, [0usize; 5], [0usize; 3]);
            for (w, raised) in &raised {
                for (b, left) in raised.iter().filter(|(b, _)| w.place(b.place).kind == kind) {
                    n += 1;
                    let count = |f: &dyn Fn(&Level) -> usize| b.levels.iter().map(f).sum::<usize>();
                    let now = [b.levels.len(), count(&|l| l.rooms.len()), count(&|l| l.fixtures.len()), count(&|l| l.stations.len()), left.len()];
                    sums.iter_mut().zip(now).for_each(|(s, x)| *s += x);
                    with[0] += usize::from(b.level(1).is_some());
                    with[1] += usize::from(b.level(-1).is_some());
                    with[2] += usize::from(b.levels.iter().any(|l| l.rooms.iter().any(|r| r.purpose == RoomUse::Bedroom)));
                    for &k in left {
                        match most.iter_mut().find(|m| m.0 == k) {
                            Some(m) => m.1 += 1,
                            None => most.push((k, 1)),
                        }
                    }
                }
            }
            let mean = sums.map(|s| format!("{}.{}", s / n, s * 10 / n % 10));
            println!("{kind:?}: {n} buildings, {}; {} with a storey, {} with a cellar, {} with a bedroom", mean.join(", "), with[0], with[1], with[2]);
        }
        most.sort_by_key(|m| std::cmp::Reverse(m.1));
        println!("left out: {most:?}");
    }
}

/// A level as text, a character a cell: `#` wall, `D` and `A` doorways, `=` windows, `.` cells a body may stand in, a
/// letter for the fixture over the middle of a cell, a digit for how many stations stand in it.
fn drawn(b: &Building, l: &Level, tile_cm: i32) -> String {
    let lattice = l.lattice(tile_cm);
    let mut out = String::new();
    for y in l.cells.y0..l.cells.y1 {
        for x in l.cells.x0..l.cells.x1 {
            let c = Cell::new(x, y);
            let (mx, my) = c.middle();
            let stands = l.stations.iter().filter(|s| s.stand == c).count();
            let hole = l.openings.iter().find(|o| o.cells.holds(x, y));
            let ch = if let Some(f) = l.fixtures.iter().find(|f| f.kind.in_the_way() && f.floor.holds(mx, my)) {
                let name = format!("{:?}", f.kind);
                if matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch) { '%' } else { name[if name.starts_with("Ch") || name.starts_with("S") || name.starts_with("C") { 2..3 } else { 0..1 }].chars().next().unwrap_or('?') }
            } else if b.links_of(l.nr).any(|(here, _, _)| here == c) {
                '*'
            } else if stands > 0 {
                char::from_digit(stands as u32, 10).unwrap_or('+')
            } else if let Some(o) = hole {
                match o.kind {
                    OpeningKind::Door => 'D',
                    OpeningKind::Arch => 'A',
                    OpeningKind::Window => '=',
                }
            } else if !l.floor(c) {
                '#'
            } else if lattice.free(c) {
                '.'
            } else {
                ' '
            };
            out.push(ch);
        }
        out.push('\n');
    }
    out
}

/// Prints the buildings of one town as text; run with `--ignored --nocapture`, for a look by eye.
#[test]
#[ignore = "prints pictures, checks nothing"]
fn a_town_as_text() {
    let w = crate::generate(&Params { seed: 5, size: 44, people: 16, ..Params::default() });
    for b in &w.built {
        let p = w.place(b.place);
        println!("{:?} {} ({} by {})", p.kind, p.name, p.width, p.height);
        for l in &b.levels {
            let kinds: Vec<String> = l.fixtures.iter().map(|f| format!("{:?}", f.kind)).collect();
            println!("level {}: {}\n{}", l.nr, kinds.join(" "), drawn(b, l, i32::from(w.params.tile_cm)));
        }
    }
}

/// What is wrong with the links of a building: an end that is not on free floor of a level, or a fixture that is named
/// and is no stairs or hatch.
fn bad_links(b: &Building, tile_cm: i32) -> Vec<String> {
    let mut out = Vec::new();
    for l in &b.links {
        for ((nr, c), fixture) in [(l.low, l.low_fixture), (l.high, l.high_fixture)] {
            let Some(level) = b.level(nr) else {
                out.push(format!("place {}: a link to level {nr}, which is not there", b.place.0));
                continue;
            };
            if !level.lattice(tile_cm).free(c) {
                out.push(format!("place {}: the link's end {c:?} on level {nr} is not free", b.place.0));
            }
            let way = fixture.map(|k| level.fixtures.get(usize::from(k)).map(|f| f.kind));
            if !matches!(way, None | Some(Some(FixtureKind::Stairs | FixtureKind::Hatch))) {
                out.push(format!("place {}, level {nr}: the link names {way:?}", b.place.0));
            }
        }
        if l.low_fixture.is_none() && l.high_fixture.is_none() {
            out.push(format!("place {}: a link with no fixture", b.place.0));
        }
    }
    out
}

#[test]
fn every_link_leads_to_a_way_that_exists() {
    let mut faults = Vec::new();
    for (name, w) in worlds(1..=8) {
        for b in &w.built {
            faults.extend(bad_links(b, i32::from(w.params.tile_cm)).into_iter().map(|f| format!("{name}: {f}")));
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults[..faults.len().min(40)].join("\n"));
}

/// Every try at a building, not only the one kept: a way that was cut is no link.
#[test]
fn no_try_keeps_a_link_to_a_way_that_was_cut() {
    let w = crate::generate(&Params::default());
    let tile = i32::from(w.params.tile_cm);
    for place in w.places.iter().filter(|p| p.indoor) {
        let house = House::of(&w, place);
        for k in 0..TRIES {
            let mut rng = Rng::new(house.seed, stream::GENESIS, SUBJECT | u64::from(place.id.0) << 8 | k);
            let made = house.build(&mut rng, Ask { storey: true, cellar: true, split: k % 3 != 2, small: k % 2 == 0 });
            assert_eq!(bad_links(&made.building, tile), Vec::<String>::new(), "try {k}");
        }
    }
}
