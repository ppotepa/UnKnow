use kernel::{GroupId, PersonId, PlaceId, Unit};
use world::*;

use super::*;

#[test]
fn domain_hash_covers_future_relevant_state_and_world_identity() {
    let mut baseline = Sim::new(twelve());
    baseline.shock(ShockKind::Fright, Pos::new(14, 20), Unit::HALF);
    baseline.walkers[0] = Some(Walker { from: Pos::new(14, 20), path: [Pos::new(15, 20)].into(), progress: 5, place: PlaceId(2), face: None });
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
    fast.set_player(Pos::new(16, 20));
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
                    sim.set_player(place);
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
        sim.walkers[i] = Some(Walker {
            from: Pos::new(14, 20), path: [Pos::new(15, 20)].into(),
            progress: STEP_SECONDS - 1, place: PlaceId(2), face: None,
        });
        sim.hurry[i] = false;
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
    sim.set_player(Pos::new(1, 1));
    sim.clear_player();
    assert_eq!(sim.player, None);
}

fn pct(p: u8) -> Unit {
    Unit::from_percent(p)
}

/// A grass map with a wall ring around each building and a door in the middle of the south side.
fn building(map: &mut Map, id: u32, kind: PlaceKind, corner: Pos) -> Place {
    for y in 0..3 {
        for x in 0..3 {
            map.set(Pos::new(corner.x + x, corner.y + y), Tile::Wall);
        }
    }
    let entry = Pos::new(corner.x + 1, corner.y + 2);
    map.set(entry, Tile::Door);
    Place { id: PlaceId(id), kind, name: format!("b{id}"), corner, width: 3, height: 3, entry, indoor: true }
}

fn person(id: u32, home: u32, work: u32, routine: Vec<Slot>, rest: Tension, temper: Unit) -> Person {
    Person {
        id: PersonId(id),
        name: format!("p{id}"),
        trade: "farmer".into(),
        age: 30,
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
    World {
        params: Params { seed: 9, size: 40, people: people.len() as u16, ..Params::default() },
        name: "test".into(),
        map,
        places: vec![home, shop, square],
        people,
        bios: Vec::new(),
        lair: None,
        wild: Vec::new(),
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
    sim.set_player(Pos::new(16, 21));
    sim.advance(3600);
    sim.shock(ShockKind::Theft, Pos::new(16, 21), pct(60));
    sim.advance(5 * 3600 + 17);
    sim.shock(ShockKind::Insult, Pos::new(26, 8), pct(80));
}

#[test]
fn same_calls_same_hash_after_three_days() {
    let run = || {
        let mut sim = Sim::new(twelve());
        scripted(&mut sim);
        sim.advance(3 * 86400);
        sim.hash()
    };
    assert_eq!(run(), run());
}

#[test]
fn one_long_advance_equals_many_short_ones() {
    let mut a = Sim::new(twelve());
    let mut b = Sim::new(twelve());
    a.advance(2 * 86400);
    for _ in 0..2 * 86400 {
        b.advance(1);
    }
    assert_eq!(a.hash(), b.hash());
    assert_eq!(a.bodies(), b.bodies());
}

#[test]
fn a_person_reaches_the_next_slot_place() {
    let p = person(0, 0, 1, routine(), rest(20, 20, 20), pct(50));
    let mut sim = Sim::new(small_world(vec![p]));
    sim.set_mood(Tension::ZERO); // the social slot is kept whatever the day's draw
    assert_eq!(sim.bodies()[0].inside, Some(PlaceId(0)));
    sim.advance(90 * 60); // 07:30, before any shifted start
    assert_eq!(sim.bodies()[0].inside, Some(PlaceId(0)));
    sim.advance(90 * 60); // 09:00
    assert_eq!(sim.bodies()[0].inside, Some(PlaceId(1)));
    assert!(!sim.bodies()[0].moving);
    assert_eq!(sim.bodies()[0].activity, Activity::Work);
    sim.advance(4 * 3600); // 13:00, at the square
    let b = sim.bodies()[0];
    assert_eq!(b.inside, None);
    assert_eq!(b.activity, Activity::Social);
    let t = tile_of(b.x, b.y);
    assert!(t.x >= 14 && t.x <= 19 && t.y >= 19 && t.y <= 24);
}

#[test]
fn nobody_stands_on_a_blocked_tile() {
    let mut sim = Sim::new(twelve());
    for _ in 0..2 * 86400 / 7 {
        sim.advance(7);
        for b in sim.bodies() {
            assert!(sim.world().map.walkable(tile_of(b.x, b.y)));
        }
    }
}

#[test]
fn outdoor_people_spread_over_tiles() {
    let mut sim = Sim::new(twelve());
    sim.advance(7 * 3600); // 13:00
    let mut tiles: Vec<Pos> = sim.bodies().iter().filter(|b| b.inside.is_none()).map(|b| tile_of(b.x, b.y)).collect();
    assert!(tiles.len() >= 5); // was 8 before staying in became gradual
    tiles.sort();
    tiles.dedup();
    assert!(tiles.len() >= 4);
}

#[test]
fn alone_tension_returns_to_rest() {
    let p = person(0, 0, 1, vec![slot(0, Activity::Sleep, 0)], rest(20, 30, 10), pct(90));
    let mut sim = Sim::new(small_world(vec![p]));
    sim.set_mood(rest(20, 30, 10));
    sim.tension[0] = rest(95, 95, 95);
    sim.advance(3 * 86400);
    let t = sim.tension(PersonId(0));
    for (v, r) in [(t.anxiety, 20u8), (t.irritability, 30), (t.suspicion, 10)] {
        assert!(v.0.abs_diff(pct(r).0) < pct(6).0, "{v:?} vs {r}");
    }
}

#[test]
fn a_tense_and_a_calm_person_together_move_toward_each_other() {
    let low = Temperament { openness: pct(50), discipline: pct(50), sociability: pct(100), warmth: pct(50), neuroticism: pct(0) };
    let mk = |id| {
        let mut p = person(id, 0, 0, vec![slot(0, Activity::Home, 0)], rest(30, 5, 5), pct(50));
        p.temperament = low;
        p
    };
    let mut sim = Sim::new(small_world(vec![mk(0), mk(1)]));
    sim.tension[0].anxiety = pct(90);
    sim.tension[1].anxiety = pct(10);
    sim.advance(1800);
    let (a, b) = (sim.tension(PersonId(0)).anxiety, sim.tension(PersonId(1)).anxiety);
    assert!(a < pct(90) && b > pct(10));
    assert!(a.0.abs_diff(b.0) < pct(80).0 - pct(20).0);
}

#[test]
fn a_shock_hits_near_more_than_far_and_fades() {
    let mut people = Vec::new();
    for i in 0..2 {
        people.push(person(i, 2, 2, vec![slot(0, Activity::Social, 2)], rest(10, 10, 10), pct(50)));
    }
    let mut sim = Sim::new(small_world(people));
    sim.set_mood(rest(10, 10, 10));
    sim.set_incidents(false);
    // Put the people by hand: one at the shock, one 10 tiles away.
    let (x0, y0) = center(Pos::new(17, 21));
    let (x1, y1) = center(Pos::new(27, 21));
    sim.bodies[0].x = x0;
    sim.bodies[0].y = y0;
    sim.bodies[1].x = x1;
    sim.bodies[1].y = y1;
    sim.shock(ShockKind::Fright, Pos::new(17, 21), pct(80));
    let near = sim.tension(PersonId(0)).anxiety;
    let far = sim.tension(PersonId(1)).anxiety;
    assert!(near > far && far > pct(10), "{near:?} {far:?}");
    let mut out = Vec::new();
    sim.drain(&mut out);
    assert!(out.contains(&Happening::Startle { who: PersonId(0) }));
    sim.advance(24 * 3600);
    let later = sim.tension(PersonId(0)).anxiety;
    assert!(later < near && later.0 < pct(25).0, "{later:?} {near:?}");
}

#[test]
fn the_mood_stays_inside_bounds_for_28_days() {
    let mut sim = Sim::new(twelve());
    for day in 0..28 {
        sim.set_player(Pos::new(16 + day % 3, 21));
        sim.shock(ShockKind::Fright, Pos::new(16, 21), pct(70));
        sim.shock(ShockKind::Insult, Pos::new(16, 22), pct(70));
        for _ in 0..24 {
            sim.advance(3600);
            let m = sim.mood();
            for v in [m.anxiety, m.irritability, m.suspicion] {
                assert!(v > pct(2) && v < pct(90), "day {day}: {m:?}");
            }
        }
    }
}

#[test]
fn drain_empties_the_list() {
    let mut sim = Sim::new(twelve());
    sim.shock(ShockKind::Fright, Pos::new(16, 21), pct(100));
    let mut out = Vec::new();
    sim.drain(&mut out);
    sim.drain(&mut out); // a second call adds nothing
    let n = out.len();
    sim.drain(&mut out);
    assert_eq!(out.len(), n);
    let mut again = Vec::new();
    sim.drain(&mut again);
    assert!(again.is_empty());
}

#[test]
fn talks_are_reported_once_per_hour_per_pair() {
    let mut sim = Sim::new(small_world(vec![
        person(0, 0, 0, vec![slot(0, Activity::Home, 0)], rest(30, 60, 20), pct(90)),
        person(1, 0, 0, vec![slot(0, Activity::Home, 0)], rest(30, 60, 20), pct(90)),
    ]));
    let mut out = Vec::new();
    sim.advance(3600);
    sim.drain(&mut out);
    assert!(out.len() <= 1, "{out:?}");
}

#[test]
fn twelve_people_over_28_days_have_rare_quarrels_and_a_moving_mood() {
    let run = || {
        let mut sim = Sim::new(twelve());
        let (mut quarrels, mut noon) = (0u32, Vec::new());
        let mut out = Vec::new();
        for _ in 0..28 {
            sim.advance(6 * 3600);
            noon.push(sim.mood().anxiety.0);
            sim.advance(18 * 3600);
            let m = sim.mood();
            for v in [m.anxiety, m.irritability, m.suspicion] {
                assert!(v > pct(2) && v < pct(90), "{m:?}");
            }
            sim.drain(&mut out);
            quarrels += out.iter().filter(|h| matches!(h, Happening::Talk { heated: true, .. })).count() as u32;
            out.clear();
        }
        (quarrels, noon, sim.hash())
    };
    let (q, noon, hash) = run();
    let per_day = q * 10 / 28; // tenths per day
    assert!((5..=120).contains(&per_day), "{per_day}");
    let mut distinct: Vec<u16> = noon.iter().map(|v| v / 1311).collect();
    distinct.sort();
    distinct.dedup();
    assert!(distinct.len() >= 5, "{distinct:?} {noon:?}");
    assert!(noon.iter().max().unwrap() - noon.iter().min().unwrap() >= pct(3).0);
    assert_eq!(run().2, hash);
}

fn level(sim: &Sim) -> u32 {
    sim.mood().level().0 as u32
}

fn pct_of(v: u32) -> u32 {
    v * 100 / 65535
}

fn seeded(seed: u64) -> World {
    let mut w = twelve();
    w.params.seed = seed;
    w
}

#[test]
fn bounds_and_movement_over_28_days_in_six_seeds() {
    let mut moving = 0;
    for seed in 1..=6 {
        let mut sim = Sim::new(seeded(seed));
        let mut noon = Vec::new();
        for _ in 0..28 {
            sim.advance(6 * 3600);
            noon.push(level(&sim));
            for _ in 0..18 {
                sim.advance(3600);
                let m = sim.mood();
                for v in [m.anxiety, m.irritability, m.suspicion] {
                    assert!(v > pct(3) && v < pct(88), "seed {seed}: {m:?}");
                }
            }
        }
        let span = noon.iter().max().unwrap() - noon.iter().min().unwrap();
        if span >= pct(6).0 as u32 {
            moving += 1;
        }
    }
    assert!(moving >= 4, "{moving}");
}

#[test]
fn towns_differ_on_day_three() {
    let mut lv = Vec::new();
    for seed in 1..=12 {
        let mut sim = Sim::new(seeded(seed));
        sim.advance(3 * 86400 + 6 * 3600);
        lv.push(pct_of(level(&sim)));
    }
    let span = lv.iter().max().unwrap() - lv.iter().min().unwrap();
    assert!(span >= 15, "{lv:?}");
}

#[test]
fn a_troubled_start_calms_down_without_incidents() {
    let mut sim = Sim::new(twelve());
    sim.set_incidents(false);
    sim.set_strain_events(false);
    sim.set_strain(Tension::ZERO);
    sim.set_mood(rest(70, 60, 60));
    let start = level(&sim);
    sim.advance(14 * 86400);
    assert!(level(&sim) + pct(10).0 as u32 <= start, "{start} -> {}", level(&sim));
}

fn evening_world() -> World {
    let people = (0..14)
        .map(|i| {
            let r = rest(30 + (i as u8 * 3) % 25, 25 + (i as u8 * 5) % 25, 30 + (i as u8 * 7) % 25);
            let routine = vec![slot(0, Activity::Sleep, 0), slot(480, Activity::Work, 1), slot(1140, Activity::Social, 2), slot(1260, Activity::Home, 0)];
            person(i, 0, 1, routine, r, pct(10 + (i as u8) * 6))
        })
        .collect();
    small_world(people)
}

#[test]
fn a_troubled_town_is_emptier_in_the_evening() {
    let outdoors = |mood: Tension| {
        let mut sim = Sim::new(evening_world());
        sim.set_incidents(false);
        sim.set_strain_events(false);
        sim.set_mood(mood);
        let mut total = 0;
        let mut at = sim.now().0;
        for day in 1..=6u64 {
            let target = (START_DAY + day) * 86400 + 19 * 3600 + 30 * 60;
            if target > at {
                sim.advance((target - at) as u32);
                at = target;
            }
            if day >= 2 {
                total += sim.bodies().iter().filter(|b| b.inside.is_none()).count();
            }
        }
        total
    };
    let calm = outdoors(rest(30, 30, 30));
    let troubled = outdoors(rest(65, 55, 60));
    assert!(troubled < calm, "{troubled} vs {calm}");
}

#[test]
fn news_spreads_in_a_day_and_is_forgotten_in_three() {
    let people = (0..12).map(|i| person(i, 2, 2, vec![slot(0, Activity::Social, 2)], rest(20, 20, 20), pct(80))).collect();
    let mut sim = Sim::new(small_world(people));
    sim.set_incidents(false);
    sim.set_mood(rest(20, 20, 20));
    sim.advance(3600);
    // Put everybody at the square; half stand at the shock, half 8 tiles away.
    for i in 0..12 {
        let at = if i < 6 { Pos::new(17, 21) } else { Pos::new(25, 21) };
        let (x, y) = center(Pos::new(at.x + (i as i32 % 3), at.y + (i as i32 / 6)));
        sim.bodies[i].x = x;
        sim.bodies[i].y = y;
        sim.bodies[i].inside = None;
        sim.walkers[i] = None;
        sim.bodies[i].moving = false;
    }
    // A shock whose radius covers only the near half.
    sim.shock(ShockKind::Insult, Pos::new(17, 21), pct(60));
    let knowing = |s: &Sim| s.known.iter().filter(|k| !k.is_empty()).count();
    let first = knowing(&sim);
    assert!((5..=12).contains(&first), "{first}");
    // Mix everyone together for a day.
    for i in 0..12 {
        let (x, y) = center(Pos::new(20 + (i as i32 % 4), 21 + (i as i32 / 4)));
        sim.bodies[i].x = x;
        sim.bodies[i].y = y;
    }
    let before = sim.known.iter().map(|k| k.len()).sum::<usize>();
    sim.advance(20 * 3600);
    let _ = before;
    let after = knowing(&sim);
    assert!(after >= 10, "{after}");
    let mut out = Vec::new();
    sim.drain(&mut out);
    assert!(out.iter().any(|h| matches!(h, Happening::News { .. })) || first >= 10);
    sim.advance(3 * 86400);
    assert_eq!(knowing(&sim), 0);
}

#[test]
fn a_suspicious_person_steps_away_from_the_player() {
    let run = |suspicion: u8| {
        let p = person(0, 2, 2, vec![slot(0, Activity::Social, 2)], rest(10, 10, suspicion), pct(50));
        let mut sim = Sim::new(small_world(vec![p]));
        sim.set_incidents(false);
        sim.set_mood(rest(10, 10, suspicion));
        sim.advance(3600);
        let b = sim.bodies()[0];
        assert!(b.inside.is_none() && !b.moving);
        let me = tile_of(b.x, b.y);
        sim.set_player(Pos::new(me.x + 1, me.y));
        let wary = sim.wary_of_stranger(PersonId(0));
        sim.advance(1800);
        let now = tile_of(sim.bodies()[0].x, sim.bodies()[0].y);
        (wary, me.steps_to(now))
    };
    let (w, moved) = run(90);
    assert!(w && moved >= 2, "{moved}");
    let (w, moved) = run(5);
    assert!(!w && moved == 0, "{moved}");
}

fn hourly_levels(sim: &mut Sim, from_day: u64, to_day: u64) -> (u64, u64, Vec<Happening>) {
    let (mut sum, mut n) = (0u64, 0u64);
    let mut out = Vec::new();
    let end = (START_DAY + to_day) * 86400;
    while sim.now().0 < end {
        sim.advance(3600);
        if sim.now().0 > (START_DAY + from_day) * 86400 {
            sum += level(sim) as u64;
            n += 1;
        }
        let m = sim.mood();
        for v in [m.anxiety, m.irritability, m.suspicion] {
            assert!(v > pct(3) && v < pct(88), "{m:?}");
        }
    }
    sim.drain(&mut out);
    (sum, n, out)
}

#[test]
fn same_calls_same_hash_after_56_days() {
    let run = || {
        let mut sim = Sim::new(twelve());
        scripted(&mut sim);
        sim.advance(56 * 86400);
        sim.hash()
    };
    assert_eq!(run(), run());
}

#[test]
fn strain_makes_lasting_differences_between_towns() {
    let mut means = Vec::new();
    for seed in 1..=12 {
        let mut sim = Sim::new(seeded(seed));
        let (sum, n, _) = hourly_levels(&mut sim, 28, 56);
        means.push(pct_of((sum / n) as u32));
    }
    let span = means.iter().max().unwrap() - means.iter().min().unwrap();
    assert!(span >= 10, "{means:?}");
}

fn quiet_evening_world() -> World {
    let people = (0..14)
        .map(|i| {
            let routine = vec![slot(0, Activity::Sleep, 0), slot(480, Activity::Work, 1), slot(1140, Activity::Social, 2), slot(1260, Activity::Home, 0)];
            person(i, 0, 1, routine, rest(14 + (i as u8 % 4), 12, 14 + (i as u8 % 3)), pct(10 + (i as u8) * 3))
        })
        .collect();
    small_world(people)
}

#[test]
fn a_lasting_strain_empties_the_evening() {
    let outdoors = |strain: Tension| {
        let mut sim = Sim::new(quiet_evening_world());
        sim.set_incidents(false);
        sim.set_strain_events(false);
        sim.set_strain(strain);
        let mut total = 0;
        for day in 8..=21u64 {
            let target = (START_DAY + day) * 86400 + 19 * 3600 + 30 * 60;
            sim.advance((target - sim.now().0) as u32);
            total += sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        }
        total
    };
    let calm = outdoors(Tension::ZERO);
    let troubled = outdoors(rest(30, 0, 30));
    assert!(troubled * 10 <= calm * 8, "{troubled} vs {calm}");
}

#[test]
fn strain_events_are_rare_but_happen() {
    let mut good = 0;
    for seed in 1..=12 {
        let mut sim = Sim::new(seeded(seed));
        sim.advance(56 * 86400);
        let mut out = Vec::new();
        sim.drain(&mut out);
        let k = out.iter().filter(|h| matches!(h, Happening::Strain { .. })).count();
        if (3..=12).contains(&k) {
            good += 1;
        }
    }
    assert!(good >= 8, "{good}");
}

#[test]
#[ignore]
fn report_generated_towns() {
    for seed in 1..=6u64 {
        let params = Params { seed, ..Params::default() };
        let mut sim = Sim::new(genesis::generate(&params));
        let (mut lv, mut ln, mut od, mut on) = ([0u64; 2], [0u64; 2], [0u64; 2], [0u64; 2]);
        let (mut q, mut inc, mut news, mut strains) = (0, 0, 0, 0);
        let mut out = Vec::new();
        while sim.now().0 < (START_DAY + 56) * 86400 {
            sim.advance(1800);
            let half = ((sim.now().0 / 86400 - START_DAY) / 28).min(1) as usize;
            lv[half] += pct_of(level(&sim)) as u64;
            ln[half] += 1;
            if sim.now().0 % 86400 == 19 * 3600 + 30 * 60 {
                od[half] += sim.bodies().iter().filter(|b| b.inside.is_none()).count() as u64;
                on[half] += 1;
            }
            sim.drain(&mut out);
            for h in out.drain(..) {
                match h {
                    Happening::Talk { heated: true, .. } => q += 1,
                    Happening::Incident { .. } => inc += 1,
                    Happening::News { .. } => news += 1,
                    Happening::Strain { .. } => strains += 1,
                    _ => {}
                }
            }
        }
        println!(
            "seed {seed}: level {:.1}% / {:.1}%  outdoors 19:30 {:.1} / {:.1}  quarrels/day {:.2} incidents/day {:.2} news/day {:.2} strain events {strains}",
            lv[0] as f64 / ln[0] as f64, lv[1] as f64 / ln[1] as f64, od[0] as f64 / on[0] as f64, od[1] as f64 / on[1] as f64,
            q as f64 / 56.0, inc as f64 / 56.0, news as f64 / 56.0
        );
    }
}

fn quiet(sim: &mut Sim) {
    sim.set_incidents(false);
    sim.set_strain_events(false);
    sim.set_tidings(false);
}

#[test]
fn groups_are_derived_from_homes_and_workplaces() {
    let sim = Sim::new(twelve());
    let g = sim.groups();
    assert_eq!(g.len(), 2);
    assert_eq!(g[0].kind, GroupKind::Household);
    assert_eq!(g[1].kind, GroupKind::Crew);
    assert_eq!(g[0].members.len(), 12);
    assert_eq!(sim.groups_of(PersonId(3)), vec![g[0].id, g[1].id]);
}

#[test]
fn same_calls_same_hash_after_28_days_with_groups_and_world() {
    let run = || {
        let mut sim = Sim::new(twelve());
        scripted(&mut sim);
        sim.advance(28 * 86400);
        sim.hash()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_group_pulls_its_members_even_without_contact() {
    // People 0..3 share home 0 and work 0; person 3 is alone at the square.
    let calm = rest(10, 10, 10);
    let all = |p: u32| slot(0, Activity::Home, p);
    let people = vec![
        person(0, 0, 0, vec![all(0)], calm, pct(50)),
        person(1, 0, 0, vec![all(0)], calm, pct(50)),
        person(2, 0, 0, vec![all(0)], calm, pct(50)),
        person(3, 2, 2, vec![all(2)], calm, pct(50)),
    ];
    let mut sim = Sim::new(small_world(people));
    quiet(&mut sim);
    sim.set_contact(false);
    assert_eq!(sim.groups_of(PersonId(3)).len(), 0);
    for _ in 0..48 {
        for k in [1, 2] {
            sim.set_tension(PersonId(k), rest(80, 80, 80));
        }
        sim.advance(3600);
    }
    let in_group = sim.tension(PersonId(0)).level();
    let alone = sim.tension(PersonId(3)).level();
    assert!(in_group > alone, "{in_group:?} {alone:?}");
}

#[test]
fn a_tense_world_lifts_the_town() {
    let at = |world_pct: u8| {
        let mut sim = Sim::new(twelve());
        quiet(&mut sim);
        sim.set_world_mood(rest(world_pct, world_pct, world_pct));
        sim.advance(14 * 86400);
        sim.mood().level().0 as i32
    };
    let (high, low) = (at(70), at(10));
    assert!(high - low >= pct(3).0 as i32, "{high} {low}");
}

#[test]
fn every_mood_stays_in_bounds_over_56_days() {
    for seed in 1..=6 {
        let mut sim = Sim::new(seeded(seed));
        for _ in 0..56 * 4 {
            sim.advance(6 * 3600);
            let m = sim.mood();
            for v in [m.anxiety, m.irritability, m.suspicion] {
                assert!(v > pct(3) && v < pct(88), "seed {seed}: {m:?}");
            }
            for t in [sim.world_mood(), sim.group_mood(GroupId(0)), sim.group_mood(GroupId(1)), sim.tension(PersonId(0))] {
                for v in [t.anxiety, t.irritability, t.suspicion] {
                    assert!(v.0 <= MOOD_CAP, "seed {seed}: {t:?}");
                }
            }
            let w = sim.world_mood();
            for v in [w.anxiety, w.irritability, w.suspicion] {
                assert!(v >= pct(3) || v.0 > 0, "seed {seed}: {w:?}");
            }
        }
    }
}

#[test]
fn tidings_arrive_and_are_reported() {
    let mut sim = Sim::new(twelve());
    sim.advance(120 * 86400);
    let mut out = Vec::new();
    sim.drain(&mut out);
    assert!(out.iter().any(|h| matches!(h, Happening::Tidings { .. })));
}

fn outdoors_at_noon(seed: u64, size: u16, people: u16) -> usize {
    let mut sim = Sim::new(genesis::generate(&Params { seed, size, people, ..Params::default() }));
    sim.advance(6 * 3600);
    assert_eq!(sim.now().0, START_DAY * 86400 + 12 * 3600);
    sim.bodies().iter().filter(|b| b.inside.is_none()).count()
}

#[test]
fn a_small_town_is_not_empty_at_noon() {
    let counts: Vec<usize> = (1..=10).map(|seed| outdoors_at_noon(seed, 44, 16)).collect();
    println!("outdoors at noon: {counts:?}");
    for (i, n) in counts.iter().enumerate() {
        assert!(*n >= 6, "seed {}: only {n} outdoors at noon", i + 1);
    }
}

fn small_town(seed: u64) -> World {
    genesis::generate(&Params { seed, size: 44, people: 14, ..Params::default() })
}

#[test]
fn the_calendar_starts_on_day_60_at_six() {
    let sim = Sim::new(small_town(1));
    assert_eq!(sim.now().day(), START_DAY);
    assert_eq!(sim.now().0 % GameTime::DAY, 6 * GameTime::HOUR);
}

#[test]
fn keepers_keep_their_posts_in_seeds_1_to_20() {
    for seed in 1..=20u64 {
        let world = small_town(seed);
        let stall: Vec<usize> =
            world.people.iter().filter(|p| p.trade == genesis::STALL_KEEPER).map(|p| p.id.index()).collect();
        let store: Vec<usize> = world
            .people
            .iter()
            .filter(|p| p.trade == genesis::STORE_KEEPER && world.place(p.work).kind == PlaceKind::Store)
            .map(|p| p.id.index())
            .collect();
        assert!(!stall.is_empty(), "seed {seed}: no stall keeper");
        assert!(!store.is_empty(), "seed {seed}: no store keeper");
        let square = world.places.iter().find(|p| p.kind == PlaceKind::Square).expect("square").clone();
        let shop = world.places.iter().find(|p| p.kind == PlaceKind::Store).expect("store").id;
        let mut sim = Sim::new(world);
        sim.advance(3 * 3600 + 30 * 60); // 09:30
        for hour in 0..7 {
            for &i in &stall {
                let b = &sim.bodies()[i];
                let (tx, ty) = (b.x.div_euclid(256), b.y.div_euclid(256));
                // People stand on the square or on the ring of tiles around it.
                let on = tx >= square.corner.x - 1
                    && tx <= square.corner.x + square.width
                    && ty >= square.corner.y - 1
                    && ty <= square.corner.y + square.height;
                assert!(b.inside.is_none() && on, "seed {seed} hour {hour}: stall keeper at ({tx},{ty})");
            }
            for &i in &store {
                let at = sim.bodies()[i].inside;
                assert_eq!(at, Some(shop), "seed {seed} hour {hour}: store keeper not in the store");
            }
            sim.advance(3600);
        }
    }
}

fn trouble_sim(seed: u64) -> Sim {
    let mut sim = Sim::new(small_town(seed));
    sim.set_strain_events(false);
    sim.set_tidings(false);
    sim
}

fn strain_level(sim: &Sim) -> u32 {
    sim.strain().level().0 as u32
}

#[test]
fn the_trouble_exists_at_the_start_and_lairs_far_away() {
    for seed in 1..=20 {
        let sim = Sim::new(small_town(seed));
        let t = sim.trouble().expect("a trouble");
        assert_eq!(t.kind, TroubleKind::Boar);
        assert_eq!(t.since, START_DAY);
        assert!((1..=3).contains(&t.severity));
        assert_eq!(Some(t.lair), sim.world().lair);
        let c = sim.world().map.size() / 2;
        assert!((t.lair.x - c).abs().max((t.lair.y - c).abs()) >= 12);
        assert!((STORES_START..STORES_START + 41).contains(&sim.stores()));
    }
}

#[test]
fn strain_with_the_trouble_is_higher_after_seven_days_than_without() {
    for seed in 1..=20 {
        let mut with = trouble_sim(seed);
        let mut without = trouble_sim(seed);
        without.end_trouble();
        with.advance(7 * 86400);
        without.advance(7 * 86400);
        assert!(strain_level(&with) > strain_level(&without), "seed {seed}: {:?} vs {:?}", with.strain(), without.strain());
    }
}

#[test]
fn ending_the_trouble_lowers_strain_within_three_days() {
    for seed in 1..=20 {
        let mut sim = trouble_sim(seed);
        sim.advance(7 * 86400);
        let before = strain_level(&sim);
        sim.end_trouble();
        assert!(sim.trouble().is_none());
        sim.advance(3 * 86400);
        assert!(strain_level(&sim) < before, "seed {seed}: {before} -> {}", strain_level(&sim));
    }
}

#[test]
fn stores_shrink_with_the_trouble_and_grow_without() {
    for seed in 1..=20 {
        let mut sim = trouble_sim(seed);
        let t = sim.trouble().expect("trouble");
        let start = sim.stores();
        sim.advance(86400);
        assert_eq!(sim.stores(), start - (2 + t.severity as u16), "seed {seed}");
        sim.advance(6 * 86400);
        assert_eq!(sim.stores(), start - 7 * (2 + t.severity as u16), "seed {seed}");
        sim.end_trouble();
        let low = sim.stores();
        sim.advance(3 * 86400);
        assert_eq!(sim.stores(), (low + 6).min(STORES_NORMAL), "seed {seed}");
        sim.add_stores(500);
        assert_eq!(sim.stores(), STORES_MAX);
        sim.add_stores(1);
        assert_eq!(sim.stores(), STORES_MAX);
    }
}

#[test]
fn low_stores_raise_strain_and_full_stores_ease_it() {
    for seed in 1..=20 {
        let mut calm = trouble_sim(seed);
        calm.end_trouble();
        let start = strain_level(&calm);
        let mut hungry = trouble_sim(seed);
        hungry.advance(60 * 86400);
        assert!(hungry.stores() < STORES_LOW, "seed {seed}: {}", hungry.stores());
        assert!(strain_level(&hungry) > start, "seed {seed}");
        // Once the beast is gone the same hungry town recovers; with full stores it recovers faster.
        let mut fed = hungry.clone();
        hungry.end_trouble();
        fed.end_trouble();
        fed.add_stores(STORES_MAX);
        hungry.advance(5 * 86400);
        fed.advance(5 * 86400);
        assert!(strain_level(&fed) < strain_level(&hungry), "seed {seed}");
    }
}

#[test]
fn the_fields_see_an_incident_on_most_days() {
    for seed in 1..=20 {
        let mut sim = trouble_sim(seed);
        let mut days = 0;
        let mut out = Vec::new();
        for _ in 0..10 {
            sim.advance(86400);
            sim.drain(&mut out);
            let on_field = |at: &Pos| sim.world().places.iter().any(|p| {
                p.kind == PlaceKind::Farm && at.x >= p.corner.x && at.x < p.corner.x + p.width && at.y >= p.corner.y && at.y < p.corner.y + p.height
            });
            if out.iter().any(|h| matches!(h, Happening::Incident { kind: ShockKind::Fright, at } if on_field(at))) {
                days += 1;
            }
            out.clear();
        }
        assert!(days >= 5, "seed {seed}: {days} days of 10");
    }
}

#[test]
fn the_trouble_runs_the_same_every_time() {
    let run = || {
        let mut sim = Sim::new(small_town(3));
        sim.advance(5 * 86400);
        sim.end_trouble();
        sim.advance(3 * 86400);
        sim.hash()
    };
    assert_eq!(run(), run());
    let mut a = Sim::new(small_town(3));
    let b = Sim::new(small_town(3));
    a.end_trouble();
    assert_ne!(a.hash(), b.hash());
}

// ----- reports for the chronicle -----

fn timed_run(seed: u64, days: u64) -> Vec<Timed> {
    let mut sim = Sim::new(small_town(seed));
    sim.advance((days * 86400) as u32);
    let mut out = Vec::new();
    sim.drain_timed(&mut out);
    out
}

fn count(out: &[Timed], f: impl Fn(&Happening) -> bool) -> usize {
    out.iter().filter(|t| f(&t.what)).count()
}

#[test]
fn reports_carry_the_game_time_and_rise_in_order() {
    for seed in 1..=3u64 {
        let out = timed_run(seed, 3);
        assert!(!out.is_empty());
        assert!(out.windows(2).all(|w| w[0].at <= w[1].at), "seed {seed}");
    }
}

#[test]
fn walks_and_days_are_reported() {
    for seed in 1..=3u64 {
        let out = timed_run(seed, 3);
        assert!(count(&out, |h| matches!(h, Happening::Departed { .. })) > 10, "seed {seed}");
        assert!(count(&out, |h| matches!(h, Happening::Arrived { .. })) > 10, "seed {seed}");
        let days: Vec<u64> = out.iter().filter_map(|t| if let Happening::DayTurned { day } = t.what { Some(day) } else { None }).collect();
        assert_eq!(days, vec![START_DAY + 1, START_DAY + 2, START_DAY + 3], "seed {seed}");
    }
}

#[test]
fn a_shock_reports_itself_and_those_it_hit() {
    let mut sim = Sim::new(small_town(1));
    sim.advance(6 * 3600);
    let mut scratch = Vec::new();
    sim.drain_timed(&mut scratch);
    sim.shock(ShockKind::Fright, Pos::new(22, 22), pct(80));
    let mut out = Vec::new();
    sim.drain_timed(&mut out);
    assert!(matches!(out[0].what, Happening::Shock { kind: ShockKind::Fright, .. }));
    assert_eq!(out[0].at, sim.now());
    assert!(count(&out, |h| matches!(h, Happening::Hit { kind: ShockKind::Fright, .. })) > 0);
}

#[test]
fn the_trouble_begins_and_ends_with_a_report() {
    let mut sim = Sim::new(small_town(1));
    let mut out = Vec::new();
    sim.drain_timed(&mut out);
    let Some(t) = sim.trouble() else { panic!("seed 1 has a trouble") };
    assert!(out.iter().any(|x| x.what == Happening::TroubleBegan { kind: t.kind, lair: t.lair, severity: t.severity }));
    sim.end_trouble();
    out.clear();
    sim.drain_timed(&mut out);
    assert!(out.iter().any(|x| x.what == Happening::TroubleEnded { kind: t.kind }));
    assert!(out.iter().any(|x| x.what == Happening::Strain { rising: false }));
}

#[test]
fn stores_move_with_a_reason() {
    let mut sim = Sim::new(small_town(1));
    assert!(sim.trouble().is_some());
    sim.advance(3 * 86400);
    let mut out = Vec::new();
    sim.drain_timed(&mut out);
    let trouble = count(&out, |h| matches!(h, Happening::Stores { why: StoresWhy::Trouble, before, after } if after < before));
    assert!(trouble >= 2, "{trouble}");
    sim.end_trouble();
    sim.advance(2 * 86400);
    sim.drain_timed(&mut out);
    assert!(count(&out, |h| matches!(h, Happening::Stores { why: StoresWhy::Regrowth, before, after } if after > before)) >= 1);
    let before = sim.stores();
    sim.add_stores(3);
    out.clear();
    sim.drain_timed(&mut out);
    assert_eq!(out.last().map(|t| t.what), Some(Happening::Stores { before, after: before + 3, why: StoresWhy::Gift }));
}

#[test]
fn incidents_and_reliefs_name_who_was_affected() {
    let mut incidents = 0;
    let mut reliefs = 0;
    let mut eased = 0;
    for seed in 1..=3u64 {
        let out = timed_run(seed, 6);
        incidents += count(&out, |h| matches!(h, Happening::Incident { .. }));
        let hits = count(&out, |h| matches!(h, Happening::Hit { .. }));
        assert!(hits > 0, "seed {seed}");
        reliefs += count(&out, |h| matches!(h, Happening::Relief { .. }));
        eased += count(&out, |h| matches!(h, Happening::Eased { .. }));
    }
    assert!(incidents > 0 && reliefs > 0 && eased >= reliefs, "{incidents} {reliefs} {eased}");
}

#[test]
fn drain_and_drain_timed_agree() {
    let mut a = Sim::new(small_town(2));
    let mut b = a.clone();
    a.advance(4 * 3600);
    b.advance(4 * 3600);
    let (mut plain, mut timed) = (Vec::new(), Vec::new());
    a.drain(&mut plain);
    b.drain_timed(&mut timed);
    assert_eq!(plain, timed.iter().map(|t| t.what).collect::<Vec<_>>());
    assert_eq!(a.hash(), b.hash());
}
