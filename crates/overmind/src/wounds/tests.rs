use super::*;
use crate::society::Persona;
use kernel::Unit;
use world::{Sheet, Skill, Temperament};

const WHO: PersonId = PersonId(0);
const NOW: GameTime = GameTime(5000);

fn of_depth(depth: u8) -> Wound {
    let by = [8, 15, 24][depth as usize - 1];
    from_blow(WHO, by, NOW, 1)
}

fn town() -> Society {
    let h = Unit::HALF;
    let temperament = Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h };
    let sheet = Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]);
    Society::new(vec![Persona { sheet, temperament }; 2])
}

/// Hours until the wound closes, each day 8 asleep, 8 at work and 8 awake.
fn days(mut w: Wounds, rest: bool, work: bool, hungry: bool) -> (u32, Wounds) {
    let mut hours = 0;
    while !w.open.is_empty() {
        let at = hours % 24;
        w.hour(Care { resting: rest || at < 8, working: work && (8..16).contains(&at), hungry });
        hours += 1;
    }
    (hours, w)
}

fn one(depth: u8) -> Wounds {
    let mut w = Wounds::default();
    w.add(of_depth(depth));
    w
}

#[test]
fn the_same_seed_gives_the_same_wound() {
    assert_eq!(from_blow(WHO, 17, NOW, 9), from_blow(WHO, 17, NOW, 9));
}

#[test]
fn every_depth_and_part_occurs() {
    let mut depths = [false; 3];
    let mut parts = [0u32; 5];
    for seed in 0..400 {
        let w = from_blow(WHO, 6 + (seed % 20) as u8, NOW, seed);
        depths[w.depth as usize - 1] = true;
        parts[w.part as usize] += 1;
        assert!(w.depth < 3 || w.kind == Kind::Gore);
    }
    assert!(depths.iter().all(|d| *d) && parts.iter().all(|n| *n > 0), "{depths:?} {parts:?}");
}

#[test]
fn a_wound_closes_in_its_days_and_only_a_heavy_one_scars() {
    for (depth, least, most) in [(1, 2, 3), (2, 6, 8), (3, 13, 15)] {
        let mut w = one(depth);
        let took = w.open[0].took;
        let (mut hours, mut given) = (0, 0u8);
        while !w.open.is_empty() {
            let at = hours % 24;
            given += w.hour(Care { resting: at < 8, working: (8..16).contains(&at), hungry: false });
            assert!(given <= took);
            hours += 1;
        }
        assert_eq!(given, took);
        assert!(hours >= least * 24 && hours <= most * 24, "depth {depth}: {hours} hours");
        assert_eq!(w.scars.len(), usize::from(depth == 3));
    }
}

#[test]
fn rest_and_a_dressing_speed_it_work_and_hunger_slow_it() {
    let plain = days(one(2), false, false, false).0;
    let mut dressed = one(2);
    assert!(dressed.dress() && !dressed.dress());
    assert_eq!(dressed.open[0].stage(), Stage::Dressed);
    assert!(days(dressed, false, false, false).0 < plain);
    assert!(days(one(2), true, false, false).0 < plain);
    assert!(days(one(2), false, true, false).0 > plain);
    assert!(days(one(2), false, false, true).0 > plain);
}

#[test]
fn health_stays_between_one_and_a_hundred() {
    let mut s = town();
    for k in 0..9 {
        s.hurt(WHO, 40, GameTime(k), 3);
    }
    assert_eq!(s.health[0], 1);
    assert_eq!(s.wounds[0].open.len(), MAX_OPEN);
    s.health[0] = 98;
    for _ in 0..2000 {
        s.hour_of_healing(WHO, Care::default());
        assert!((98..=100).contains(&s.health[0]));
    }
    assert!(s.wounds[0].open.is_empty() && s.wounds[0].scars.len() <= MAX_SCARS);
}

#[test]
fn a_society_without_wounds_hashes_as_before() {
    let mut s = town();
    let before = s.hash();
    s.hour_of_healing(WHO, Care::default());
    assert_eq!(s.hurt(WHO, 0, NOW, 1), 0);
    assert_eq!(s.hash(), before);
    s.hurt(WHO, 5, NOW, 1);
    s.health[0] = 100;
    assert_ne!(s.hash(), before);
}
