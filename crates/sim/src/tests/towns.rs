//! Tests of whole generated towns: bounds, strain and what spreads.

use super::*;

pub(super) fn level(sim: &Sim) -> u32 {
    sim.mood().level().0 as u32
}

pub(super) fn pct_of(v: u32) -> u32 {
    v * 100 / 65535
}

pub(super) fn seeded(seed: u64) -> World {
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

pub(super) fn evening_world() -> World {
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
                total += sim.bodies().iter().filter(|b| b.inside().is_none()).count();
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
        sim.bodies[i].floor = Floor::Out;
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
        assert!(b.inside().is_none() && !b.moving);
        let me = tile_of(b.x, b.y);
        set_player(&mut sim, Pos::new(me.x + 1, me.y));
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

pub(super) fn hourly_levels(sim: &mut Sim, from_day: u64, to_day: u64) -> (u64, u64, Vec<Happening>) {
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

pub(super) fn quiet_evening_world() -> World {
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
            total += sim.bodies().iter().filter(|b| b.inside().is_none()).count();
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
