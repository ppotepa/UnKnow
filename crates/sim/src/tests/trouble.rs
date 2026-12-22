//! Tests of the trouble, the stores and what the reports carry.

use super::*;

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
    let mut all = Vec::new();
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
        all.push(days);
    }
    // Most days over the seeds, and no seed far below: one seed's chance of a quiet week is no rule broken.
    assert!(all.iter().sum::<i32>() >= 6 * all.len() as i32, "days of 10 per seed: {all:?}");
    assert!(all.iter().all(|&d| d >= 3), "days of 10 per seed: {all:?}");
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

pub(super) fn timed_run(seed: u64, days: u64) -> Vec<Timed> {
    let mut sim = Sim::new(small_town(seed));
    sim.advance((days * 86400) as u32);
    let mut out = Vec::new();
    sim.drain_timed(&mut out);
    out
}

pub(super) fn count(out: &[Timed], f: impl Fn(&Happening) -> bool) -> usize {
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
