//! `Minds::hear_held` checked through the public API of `know` only (lingua.md 13.7, step
//! 3S8a): a telling by a teller who holds the claim is the telling of a resident; a teller
//! outside the town's folk may tell; a lie is found out; hearsay stays hearsay.

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::build::deed;
use know::claim::Claim;
use know::{Heard, Held, Minds};
use world::{Evidence, Ref, Thing, Verb};

const NOW: GameTime = GameTime(5 * GameTime::DAY);
const DAY: u32 = 5;

fn p(n: u32) -> PersonId {
    PersonId(n)
}

fn attack(who: u32, victim: u32) -> Claim {
    deed(Verb::Attack, p(who), Ref::Person(p(victim)), Thing::None, PlaceId(1), DAY)
}

/// A belief the holder came by seeing the deed.
fn witnessed(claim: Claim) -> Held {
    Held { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
}

/// A reading of a line that was said: 70 percent, as the town's rule gives a first-hand telling.
fn told(claim: &Claim, teller: u32, evidence: Evidence, via: Option<u32>, hops: u8) -> Held {
    Held { claim: claim.clone(), confidence: Unit::from_percent(70), evidence, teller: Some(p(teller)), via: via.map(p), hops, acquired: NOW, worn: 0 }
}

#[test]
fn hear_equals_tell_when_the_teller_holds_it() {
    let c = attack(0, 9);
    let (mut by_tell, mut by_hear) = (Minds::new(4), Minds::new(4));
    by_tell.learn_held(p(0), witnessed(c.clone()));
    by_hear.learn_held(p(0), witnessed(c.clone()));
    // The teller saw it, so the telling is first-hand, one hop, from the teller.
    assert_eq!(by_tell.tell_held(p(0), p(1), &c, NOW).heard, Heard::New);
    assert_eq!(by_hear.hear_held(p(1), told(&c, 0, Evidence::Told, None, 1), NOW), Heard::New);
    assert_eq!(by_tell.held(p(1), &c), by_hear.held(p(1), &c));
    assert_eq!(by_tell.held_of(p(1)), by_hear.held_of(p(1)));
    // The same telling again is known to the listener, by either path.
    assert_eq!(by_tell.tell_held(p(0), p(1), &c, NOW).heard, Heard::Known);
    assert_eq!(by_hear.hear_held(p(1), told(&c, 0, Evidence::Told, None, 1), NOW), Heard::Known);
}

#[test]
fn an_outsider_may_tell() {
    // Six folk; the player is person 50, who has no memory in this town.
    let mut m = Minds::new(6);
    let c = attack(0, 9);
    assert_eq!(m.hear_held(p(1), told(&c, 50, Evidence::Told, None, 1), NOW), Heard::New);
    let b = m.held(p(1), &c).expect("the listener holds the claim");
    assert_eq!(b.teller, Some(p(50)));
    assert_eq!(b.evidence, Evidence::Told);
    assert!(m.held_of(p(50)).is_empty(), "the outsider's memory is not made here");
}

#[test]
fn a_lie_is_found_out_by_hear() {
    let mut m = Minds::new(6);
    // The listener saw person 0 attack person 9 that day; the outsider says person 2 did.
    m.learn_held(p(1), witnessed(attack(0, 9)));
    let lie = attack(2, 9);
    assert_eq!(m.hear_held(p(1), told(&lie, 50, Evidence::Told, None, 1), NOW), Heard::Refuted { liar: p(50) });
    assert!(m.relation(p(1), p(50)).trust < 0, "the listener trusts the liar less");
}

#[test]
fn hearsay_is_hearsay() {
    let mut m = Minds::new(6);
    let c = attack(0, 9);
    // Person 3 says that person 2 told it: two hops, the source is person 2.
    assert_eq!(m.hear_held(p(1), told(&c, 3, Evidence::Hearsay, Some(2), 2), NOW), Heard::New);
    let b = m.held(p(1), &c).expect("the listener holds the claim");
    assert_eq!(b.evidence, Evidence::Hearsay);
    assert_eq!(b.via, Some(p(2)));
    assert_eq!(b.hops, 2);
    assert_eq!(b.teller, Some(p(3)));
}
