//! Acceptance tests of wounds that heal (decision 389):
//! a wound shows in the figure and in both cards, leaves a scar where it was, heals in the days the rules give, never
//! kills, and gives back the health it took. Included from `signature.rs` as `mod wounds_tests`.

use super::*;
use crate::game::Game;
use art::people::{Healing, HurtPart};
use overmind::wounds::{Care, Part, Wound};

fn town(seed: u64) -> Game {
    Game::new(&world::Params { seed, size: 64, people: 30, ..world::Params::default() }, 32)
}

fn residents(g: &Game) -> impl Iterator<Item = PersonId> + '_ {
    g.sim.world().people.iter().map(|p| p.id)
}

fn count(px: &[u8], other: &[u8]) -> usize {
    px.iter().zip(other).filter(|(a, b)| a != b).count()
}

/// A cut of the given part and side, of the given depth, not yet healed or dressed.
fn wound(part: Part, right: bool, depth: u8) -> Wound {
    Wound { kind: overmind::wounds::Kind::Cut, part, right, depth, since: kernel::GameTime(0), took: 0, back: 0, healed: 0, dressed: false }
}

/// The figure at 48, and the card in the flat and the solid mode, of a person as the game draws them now.
fn pictures(g: &Game, who: PersonId) -> [Vec<u8>; 3] {
    let p = of(g, who);
    let seed = super::super::seed_of(who);
    let card = |mode| faces::portrait(mode, &p, seed, faces::Shot::Bust, 42, 60, faces::Motion::default());
    [faces::figure(&p, seed, &faces::Stance::at(0, art::people::Action::Idle), 48).cell.px, card(faces::Mode::Flat), card(faces::Mode::Solid)]
}

/// One ordinary day: eight hours resting, eight working, eight neither.
fn ordinary_day(g: &mut Game, who: PersonId) {
    for hour in 0..24 {
        let care = Care { resting: hour < 8, working: (8..16).contains(&hour), hungry: false };
        g.soc.hour_of_healing(who, care);
    }
}

/// Days until the person has no wound open; at most thirty.
fn days_to_close(g: &mut Game, who: PersonId) -> u32 {
    let mut days = 0;
    while !g.soc.wounds[who.index()].open.is_empty() {
        ordinary_day(g, who);
        days += 1;
        assert!(days <= 30, "still open after {days} days: {:?}", g.soc.wounds[who.index()].open);
    }
    days
}

#[test]
fn a_healthy_person_has_no_hurts() {
    for seed in 1..=3 {
        let g = town(seed);
        for who in residents(&g) {
            let hurts = of(&g, who).marks.hurts;
            assert!(hurts.iter().all(|h| h.depth == 0), "town {seed}, person {who:?}: {hurts:?}");
        }
    }
}

#[test]
fn a_wound_shows_in_all_three_pictures() {
    let mut g = town(1);
    for who in residents(&g).collect::<Vec<_>>() {
        for part in [Part::Head, Part::Face] {
            let before = pictures(&g, who);
            g.soc.wounds[who.index()].open.push(wound(part, true, 3));
            let after = pictures(&g, who);
            g.soc.wounds[who.index()].open.clear();
            let figure = count(&before[0], &after[0]);
            assert!(figure >= 1, "{who:?} {part:?}: the figure changes {figure} pixels");
            for (name, i) in [("flat", 1), ("solid", 2)] {
                let n = count(&before[i], &after[i]);
                assert!(n >= 8, "{who:?} {part:?}: the {name} card changes only {n} pixels");
            }
        }
    }
}

#[test]
fn a_scar_sits_where_the_wound_was() {
    for right in [true, false] {
        let mut g = town(1);
        let who = PersonId(0);
        g.soc.wounds[who.index()].open.push(wound(Part::Face, right, 3));
        let mut hours = 0;
        while !g.soc.wounds[who.index()].open.is_empty() {
            g.soc.hour_of_healing(who, Care { resting: true, ..Care::default() });
            hours += 1;
            assert!(hours < 24 * 60, "a heavy wound is still open after {hours} hours");
        }
        let scars = &g.soc.wounds[who.index()].scars;
        assert_eq!((scars.len(), scars.first().map(|s| (s.part, s.right))), (1, Some((Part::Face, right))));
        let left: Vec<_> = of(&g, who).marks.hurts.into_iter().filter(|h| h.depth > 0).collect();
        assert_eq!(left.len(), 1, "{left:?}");
        assert_eq!(left[0].healing, Healing::Scar);
        assert!(matches!(left[0].part, HurtPart::Cheek | HurtPart::Jaw), "{:?}", left[0].part);
        assert_eq!(left[0].right, right);
    }
}

#[test]
fn healing_takes_the_days_it_should() {
    for (depth, days) in [(1, 2..=3), (2, 6..=8), (3, 13..=15)] {
        let mut g = town(1);
        let who = PersonId(0);
        g.soc.wounds[who.index()].open.push(wound(Part::Arm, true, depth));
        let took = days_to_close(&mut g, who);
        assert!(days.contains(&took), "depth {depth} closes in {took} days, not {days:?}");
    }
}

#[test]
fn nobody_dies_of_a_wound() {
    let mut g = town(1);
    let who = PersonId(0);
    g.soc.health[who.index()] = 100;
    for i in 0..10 {
        g.soc.hurt(who, 40, kernel::GameTime(i * 3600), 7 + i);
    }
    let health = g.soc.health[who.index()];
    assert!(health < 100, "ten blows took no health");
    assert!(health >= 1, "ten blows of 40 left {health}");
}

#[test]
fn health_comes_back_with_the_wound() {
    let mut g = town(1);
    let who = PersonId(0);
    let before = g.soc.health[who.index()];
    g.soc.hurt(who, 40, kernel::GameTime(0), 7);
    assert_eq!(g.soc.wounds[who.index()].open.len(), 1, "the blow leaves a wound");
    let hurt = g.soc.health[who.index()];
    assert!(hurt < before, "the blow took no health: {before} then {hurt}");
    days_to_close(&mut g, who);
    assert_eq!(g.soc.health[who.index()], before, "after the wound closed");
}
