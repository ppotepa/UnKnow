use kernel::{PersonId, PlaceId, Unit};
use world::*;

use super::*;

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
        params: Params { seed: 9, size: 40, people: people.len() as u16 },
        name: "test".into(),
        map,
        places: vec![home, shop, square],
        people,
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
    assert!(tiles.len() >= 8);
    tiles.sort();
    tiles.dedup();
    assert!(tiles.len() >= 4);
}

#[test]
fn alone_tension_returns_to_rest() {
    let p = person(0, 0, 1, vec![slot(0, Activity::Sleep, 0)], rest(20, 30, 10), pct(90));
    let mut sim = Sim::new(small_world(vec![p]));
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
    assert!(later < near && later.0 < pct(20).0);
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
