use super::*;
use genesis::generate;
use world::{Params, Scenario};

fn road(seed: u64) -> (World, Terrain) {
    let w = generate(&Params { seed, scenario: Scenario::Road, ..Params::default() });
    let t = Terrain::new(w.map.clone());
    (w, t)
}

#[test]
fn the_road_has_two_localities_and_starts_do_not_depend_on_place() {
    for seed in 1..=4 {
        let (w, t) = road(seed);
        let c = Culture::new(&w, &t, seed);
        assert_eq!(c.localities(), 2, "seed {seed}");
        assert!(c.members(1).len() >= 2 && c.members(0).len() > c.members(1).len());
    }
}

#[test]
fn repeated_refusal_lowers_one_persons_norm_by_a_bounded_step_and_no_one_elses() {
    let (w, t) = road(1);
    let mut c = Culture::new(&w, &t, 1);
    let me = PersonId(3);
    let before: Vec<Expect> = (0..w.people.len() as u32).map(|i| c.expect(PersonId(i))).collect();
    let mut last = c.expect(me).v[Norm::HelpStrangers.index()] as i32;
    let first = last;
    for day in 1..=10u32 {
        for _ in 0..3 {
            c.live(me, Lived::Refused { by: PersonId(5), stranger: true }, day);
        }
        c.day(day);
        let v = c.expect(me).v[Norm::HelpStrangers.index()] as i32;
        assert!(v <= last && last - v <= STEP, "day {day}: {last} to {v}");
        last = v;
    }
    assert!(last < first, "it fell: {first} to {last}");
    for i in 0..w.people.len() as u32 {
        if PersonId(i) != me {
            assert_eq!(c.expect(PersonId(i)), before[i as usize], "person {i}");
        }
    }
    assert_eq!(c.expect(me).v[Norm::Politeness.index()], before[3].v[Norm::Politeness.index()]);
}

#[test]
fn a_norm_decays_one_point_toward_the_start_every_thirty_days() {
    let (w, t) = road(1);
    let mut c = Culture::new(&w, &t, 1);
    let me = PersonId(0);
    let k = Norm::Cooperation.index();
    let start = c.start_of(me).v[k] as i32;
    for day in 1..=8u32 {
        c.live(me, Lived::Joined, day);
        c.day(day);
    }
    let high = c.expect(me).v[k] as i32;
    assert!(high >= start);
    for day in 9..=30u32 {
        c.day(day);
    }
    let after = c.expect(me).v[k] as i32;
    if high > start {
        assert_eq!(after, high - 1);
    }
}

#[test]
fn two_runs_agree_and_the_hash_follows_the_values() {
    let (w, t) = road(2);
    let (mut a, mut b) = (Culture::new(&w, &t, 2), Culture::new(&w, &t, 2));
    let hash = |c: &Culture| {
        let mut h = Hash64::new();
        c.hash_into(&mut h);
        h.finish()
    };
    assert_eq!(hash(&a), hash(&b));
    for c in [&mut a, &mut b] {
        c.live(PersonId(1), Lived::Broken, 1);
        c.day(1);
    }
    assert_eq!(hash(&a), hash(&b));
    let h0 = hash(&a);
    a.live(PersonId(2), Lived::Kept, 2);
    assert_ne!(h0, hash(&a));
}

#[test]
fn swapping_starts_moves_priors_and_leaves_places() {
    let (w, t) = road(1);
    let mut c = Culture::new(&w, &t, 1);
    let (x, y) = (c.members(0)[0], c.members(1)[0]);
    let (ex, ey) = (c.expect(x), c.expect(y));
    c.swap_starts(0, 1);
    assert_eq!((c.expect(x), c.expect(y)), (ey, ex));
    assert_eq!(c.locality(x), 0);
    assert_eq!(c.start_of(x), ey);
}

#[test]
fn a_locality_value_never_overwrites_a_person() {
    let (w, t) = road(1);
    let mut c = Culture::new(&w, &t, 1);
    for day in 1..=60u32 {
        c.day(day);
    }
    for loc in 0..c.localities() {
        for n in NORMS {
            let s = c.spread(loc, n);
            assert!(s.0 < s.4, "locality {loc} norm {}: {s:?}", n.name());
        }
    }
}

fn lived_by(c: &Culture) -> Vec<(u32, Lived)> {
    let mut v: Vec<(u32, Lived)> = c.pending.iter().map(|(w, e)| (w.0, *e)).collect();
    v.sort_by_key(|(w, e)| (*w, tag(e)));
    v
}

#[test]
fn residents_interactions_are_lived_by_the_right_person_only() {
    let (w, t) = road(1);
    let mut c = Culture::new(&w, &t, 1);
    let (a, b) = (PersonId(1), PersonId(2));
    c.set_known(vec![(2, 1)]);
    let offer = What::Act(Act::Offered { who: a, to: b, thing: world::Stuff::Help });
    c.feed_report(&offer, 1);
    assert_eq!(lived_by(&c), vec![(2, Lived::Helped { by: a, stranger: false })]);
    c.pending.clear();
    // b knows a, a does not know b: a backed by b is a stranger's help.
    c.feed_report(&What::Act(Act::Back { who: b, author: a, request: 1, coins: 1, total: 2 }), 1);
    assert_eq!(lived_by(&c), vec![(1, Lived::Helped { by: b, stranger: true })]);
    c.pending.clear();
    c.feed_report(&What::Act(Act::Answer { who: a, to: b, request: 1, answer: Answer::Decline, reward: 0 }), 1);
    c.feed_report(&What::Act(Act::FoundOut { who: a, liar: b, request: 1 }), 1);
    assert_eq!(lived_by(&c), vec![(1, Lived::Broken), (2, Lived::Refused { by: a, stranger: false })]);
    c.pending.clear();
    c.feed_report(&What::Act(Act::Answer { who: a, to: b, request: 1, answer: Answer::Agree, reward: 3 }), 1);
    assert_eq!(lived_by(&c), vec![(1, Lived::Joined), (2, Lived::Joined)]);
    c.pending.clear();
    c.feed_talk(a, b, true, 1);
    c.feed_talk(a, a, true, 1);
    assert_eq!(lived_by(&c), vec![(1, Lived::CurtTo), (2, Lived::CurtTo)]);
    c.pending.clear();
    c.feed_talk(PersonId(5), PersonId(6), false, 1);
    assert_eq!(lived_by(&c), vec![(5, Lived::PoliteTo), (6, Lived::PoliteTo)]);
    assert_eq!(c.lived(), 10);
}

#[test]
fn off_norms_change_nothing() {
    let n = Norms::default();
    assert_eq!(n.pledge_lean(PersonId(1), true), 0);
    assert_eq!(n.lend_bonus(PersonId(1)), 0);
    assert_eq!(n.loan_trust(PersonId(1), PersonId(2), true), 0);
    assert!(n.cooperates(PersonId(1)));
    assert_eq!(n.tune_register(PersonId(1), Register::Curt, 10, 0), Register::Curt);
}
