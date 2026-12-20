//! Tests of standing: the town's ranking, vouching, and what a high standing changes.

use super::*;

#[test]
fn the_past_lies_before_today() {
    let today = GameTime(60 * GameTime::DAY + 6 * GameTime::HOUR);
    let mut minds = know::Minds::new(12);
    let deeds = past(&roots(12), &mut minds, 3, today);
    assert!(!deeds.is_empty());
    assert!(deeds.iter().all(|d| d.day() < 60 && d.day() >= 15), "{deeds:?}");
}

pub(super) fn town(seed: u64) -> Society {
    let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
    Society::from_world(&world, persona(50), GameTime(40 * GameTime::DAY + 12 * GameTime::HOUR))
}

pub(super) fn tally(items: Vec<String>) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = Vec::new();
    for t in items {
        match v.iter_mut().find(|(k, _)| *k == t) {
            Some(e) => e.1 += 1,
            None => v.push((t, 1)),
        }
    }
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

#[test]
fn the_top_standing_is_not_one_trade_and_the_office_is_not_the_top() {
    let (mut tops, mut apart) = (Vec::new(), 0);
    for seed in 1..=30 {
        let soc = town(seed);
        let top = soc.ranked()[0];
        tops.push(soc.trades[top.index()].clone());
        apart += (soc.office().unwrap() != top) as usize;
    }
    let counts = tally(tops);
    eprintln!("top trades {counts:?}, office not on top {apart} of 30");
    assert!(counts.len() >= 5, "{counts:?}");
    assert!(counts.iter().all(|(_, n)| *n * 10 <= 30 * 4), "{counts:?}");
    assert!(apart * 4 >= 30, "{apart}");
}

#[test]
fn the_same_seed_gives_the_same_ranking() {
    for seed in [1, 9, 22] {
        assert_eq!(town(seed).ranked(), town(seed).ranked());
        assert!(town(seed).ranked().iter().all(|&p| town(seed).standing_of(p) <= 100));
    }
    assert_ne!(town(1).ranked(), town(2).ranked());
}

#[test]
fn a_lie_found_out_lowers_the_liars_standing() {
    let mut soc = town(4);
    let liar = soc.ranked()[0];
    let seen = incident(1, PlaceId(0), 5);
    let lie = incident(2, PlaceId(0), 5);
    let before = soc.standing_of(liar);
    for i in 0..soc.people.len() as u32 {
        let p = PersonId(i);
        if p != liar {
            soc.minds.learn_held(p, saw(&seen));
            soc.minds.tell_held(liar, p, &lie, NOW);
        }
    }
    let after = soc.standing_of(liar);
    assert!(after < before, "{before} {after}");
}

/// Five people; everyone trusts `idol` (or nobody does).
pub(super) fn trusted_by_all(idol: Option<PersonId>) -> Society {
    let mut soc = society(5);
    for i in 0..5u32 {
        for j in 0..5u32 {
            if i != j {
                let t = if Some(PersonId(j)) == idol { 60 } else { 0 };
                soc.minds.adjust(PersonId(i), PersonId(j), if j == 3 { 0 } else { 40 }, 0, t);
            }
        }
    }
    soc.minds.adjust(PersonId(4), PersonId(3), 0, 0, 20);
    soc
}

#[test]
fn a_vouch_raises_trust_in_the_stranger_by_the_vouchers_standing() {
    let said = deed("Give", PersonId(3), Who::Person(TOM), Stuff::Item(7), PlaceId(1), 0);
    let after = |idol| {
        let mut soc = trusted_by_all(idol);
        soc.minds.adjust(EDDA, YOU, 0, 0, 20);
        let m = mv(Act::Vouch, Tone::Plain, Some(said.clone()));
        run(&mut soc, EDDA, m, Outcome::Yields, &mut calm(5));
        soc.minds.relation(EDDA, PersonId(3)).trust
    };
    let (high, low) = (after(Some(YOU)), after(Some(TOM)));
    assert!(high > low && low > 0, "{high} {low}");
}

#[test]
fn a_high_standing_teller_is_believed_more() {
    let claim = theft(TOM);
    let believed = |idol| {
        let mut soc = trusted_by_all(idol);
        run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(claim.clone())), Outcome::Yields, &mut calm(5));
        soc.minds.held(EDDA, &claim).unwrap().confidence
    };
    assert!(believed(Some(YOU)) > believed(Some(TOM)));
}

#[test]
fn a_high_standing_teller_is_repeated_more() {
    let claim = theft(TOM);
    let said = |idol| {
        let mut soc = trusted_by_all(idol);
        run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(claim.clone())), Outcome::Yields, &mut calm(5));
        soc.town.strength_of(&claim)
    };
    assert!(said(Some(YOU)) > said(Some(TOM)));
}

#[test]
fn the_tension_of_the_high_weighs_more_in_the_towns_mood() {
    let soc = trusted_by_all(Some(YOU));
    let mut t = calm(5);
    t[0] = tense(80);
    let high = soc.mood(&t).level();
    t[0] = Tension::ZERO;
    t[3] = tense(80);
    assert!(high > soc.mood(&t).level());
}

#[test]
fn a_deed_the_town_comes_to_know_moves_trust() {
    let mut soc = trusted_by_all(None);
    run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(theft(TOM))), Outcome::Yields, &mut calm(5));
    assert!(soc.minds.relation(EDDA, TOM).trust < 0);
}
