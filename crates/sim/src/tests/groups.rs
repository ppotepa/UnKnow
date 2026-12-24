//! Tests of groups, the calendar and the keepers of posts.

use super::*;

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
                od[half] += sim.bodies().iter().filter(|b| b.inside().is_none()).count() as u64;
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

pub(super) fn quiet(sim: &mut Sim) {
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

pub(super) fn outdoors_at_noon(seed: u64, size: u16, people: u16) -> usize {
    let mut sim = Sim::new(genesis::generate(&Params { seed, size, people, ..Params::default() }));
    sim.advance(6 * 3600);
    assert_eq!(sim.now().0, START_DAY * 86400 + 12 * 3600);
    sim.bodies().iter().filter(|b| b.inside().is_none()).count()
}

#[test]
fn a_small_town_is_not_empty_at_noon() {
    let counts: Vec<usize> = (1..=10).map(|seed| outdoors_at_noon(seed, 44, 16)).collect();
    println!("outdoors at noon: {counts:?}");
    for (i, n) in counts.iter().enumerate() {
        assert!(*n >= 6, "seed {}: only {n} outdoors at noon", i + 1);
    }
}

pub(super) fn small_town(seed: u64) -> World {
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
                assert!(b.inside().is_none() && on, "seed {seed} hour {hour}: stall keeper at ({tx},{ty})");
            }
            for &i in &store {
                let at = sim.bodies()[i].inside();
                assert_eq!(at, Some(shop), "seed {seed} hour {hour}: store keeper not in the store");
            }
            sim.advance(3600);
        }
    }
}

pub(super) fn trouble_sim(seed: u64) -> Sim {
    let mut sim = Sim::new(small_town(seed));
    sim.set_strain_events(false);
    sim.set_tidings(false);
    sim
}

pub(super) fn strain_level(sim: &Sim) -> u32 {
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
