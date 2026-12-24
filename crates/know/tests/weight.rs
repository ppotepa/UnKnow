//! How long a claim stays, by its weight (docs/overmind.md, "Numbers").
use know::claim::build::deed;
use know::claim::Claim;
use know::lore::{stays, Stays};
use know::{Held, Minds};
use kernel::{GameTime, PersonId, PlaceId, Unit};
use world::{Evidence, Stuff, Who};

const P: fn(u32) -> PersonId = PersonId;

fn day(d: u64) -> GameTime {
    GameTime(d * GameTime::DAY)
}

fn of(verb: &'static str) -> Claim {
    deed(verb, P(3), Who::Person(P(4)), Stuff::None, PlaceId(2), 0)
}

fn told(c: Claim) -> Held {
    Held { claim: c, confidence: Unit::from_percent(70), evidence: Evidence::Told, teller: Some(P(1)), via: None, hops: 1, acquired: day(0), worn: 0 }
}

#[test]
fn the_table() {
    assert_eq!(stays(0), Stays { fade_from: 2, every: 1, drop_after: Some(4) });
    assert_eq!(stays(20), Stays { fade_from: 4, every: 2, drop_after: Some(12) });
    assert_eq!(stays(60).drop_after, Some(60));
    assert_eq!(stays(70).drop_after, None);
}

#[test]
fn a_theft_is_held_after_fifty_days_with_its_teller() {
    let mut m = Minds::new(6);
    m.learn_held(P(0), told(of("Steal")));
    for d in 1..=50 {
        m.fade(day(d));
    }
    let held = m.held_of(P(0));
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].teller, Some(P(1)));
}

#[test]
fn a_light_matter_is_gone_in_days_even_when_seen() {
    let mut m = Minds::new(6);
    let mut seen = told(of("Buy"));
    seen.evidence = Evidence::Witnessed;
    m.learn_held(P(0), seen);
    m.fade(day(5));
    assert!(m.held_of(P(0)).is_empty());
}

#[test]
fn an_attack_is_never_forgotten_and_still_says_who() {
    let mut m = Minds::new(6);
    m.learn_held(P(0), told(of("Attack")));
    for d in 1..=200 {
        m.fade(day(d));
    }
    let held = m.held_of(P(0));
    assert_eq!(held.len(), 1);
    assert_eq!((held[0].claim.doer(), held[0].claim.done_to()), (Some(P(3)), Some(P(4))));
}
