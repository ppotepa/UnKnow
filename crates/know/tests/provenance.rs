//! Evidence rules the living world depends on, checked through the public API
//! of `know` only: independent sources, roles a report leaves out, separate
//! events, feelings, and corrections (FOUNDATION 7.1, 7.4).

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::build::{deed, feels};
use know::claim::Claim;
use know::{contradicts_claims, Heard, Held, Minds, Onlooker, Told};
use world::{Deed, Evidence, Feeling, Pos, Ref, Thing, Verb, When, Where};

const NOW: GameTime = GameTime(5 * GameTime::DAY);
const DAY: u32 = 5;

fn p(n: u32) -> PersonId {
    PersonId(n)
}

/// Person `who` attacks person `victim` at place `place` on `day`.
fn attack(who: u32, victim: u32, place: u32, day: u32) -> Claim {
    deed(Verb::Attack, p(who), Ref::Person(p(victim)), Thing::None, PlaceId(place), day)
}

/// A firsthand belief in a claim, as a person holds what they saw or did.
fn saw(claim: Claim) -> Held {
    Held {
        claim,
        confidence: Unit::from_percent(95),
        evidence: Evidence::Witnessed,
        teller: None,
        via: None,
        hops: 0,
        acquired: NOW,
        worn: 0,
    }
}

/// The deed a witness saw, as the world holds it.
fn deed_of(c: &Claim) -> Deed {
    Deed::new(c.message().clone(), Pos { x: 0, y: 0 })
}

fn onlooker(who: u32, steps: u32) -> Onlooker {
    Onlooker { who: p(who), steps, senses: 0, busy: false }
}

fn tell(m: &mut Minds, teller: u32, listener: u32, c: &Claim) -> Heard {
    m.tell_held(p(teller), p(listener), c, NOW).heard
}

fn tell_reported(m: &mut Minds, teller: u32, listener: u32, c: &Claim) -> Told {
    m.tell_held(p(teller), p(listener), c, NOW)
}

fn confidence(m: &Minds, who: u32, claim: &Claim) -> u16 {
    m.held(p(who), claim).expect("the person holds the claim").confidence.0
}

#[test]
fn one_rumour_repeated_by_five_people_from_one_source_counts_once() {
    // Person 0 saw the deed and told persons 1 to 5 directly. Each of them
    // then tells person 6. All five carry the same original source.
    let mut m = Minds::new(7);
    let c = attack(0, 9, 1, DAY);
    m.learn_held(p(0), saw(c.clone()));
    for listener in 1..=5 {
        assert_eq!(tell(&mut m, 0, listener, &c), Heard::New);
    }
    assert_eq!(tell(&mut m, 1, 6, &c), Heard::New);
    let one_source = confidence(&m, 6, &c);
    for teller in 2..=5 {
        assert_eq!(tell(&mut m, teller, 6, &c), Heard::Known);
        assert_eq!(confidence(&m, 6, &c), one_source, "teller {teller} repeats the same source");
    }
}

#[test]
fn two_firsthand_witnesses_of_one_deed_are_two_independent_sources() {
    let mut m = Minds::new(5);
    let c = attack(0, 1, 1, DAY);
    let d = deed_of(&c);
    let witnessed = m.witness_held(&d, &[onlooker(2, 0), onlooker(3, 0)], false, 1, NOW);
    assert_eq!(witnessed.seen, vec![p(2), p(3)]);
    assert_eq!(tell(&mut m, 2, 4, &c), Heard::New);
    let first_witness = confidence(&m, 4, &c);
    assert_eq!(tell(&mut m, 3, 4, &c), Heard::Known);
    assert!(
        confidence(&m, 4, &c) > first_witness,
        "a second, separate witness raises confidence"
    );
}

#[test]
fn a_report_missing_who_did_it_keeps_the_agent_unknown() {
    // Person 0 saw the full deed, but tells only the victim and the place.
    let mut m = Minds::new(3);
    let full = attack(0, 1, 1, DAY);
    m.learn_held(p(0), saw(full.clone()));
    let partial = Claim::event(Verb::Attack)
        .patient(Ref::Person(p(1)))
        .at(Where::At(PlaceId(1)))
        .on(When::Day(DAY));
    assert_eq!(tell(&mut m, 0, 2, &partial), Heard::New);
    let held = m.held_of(p(2));
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].claim.doer(), None, "nothing fills the missing agent in");
    assert!(m.held(p(2), &full).is_none(), "the listener does not hold the full deed");
}

#[test]
fn two_separate_thefts_on_one_day_at_two_places_both_stay_held() {
    // One thief, two different victims, two places, one day. A rival account
    // needs one exact victim, so these two are separate events.
    let first = deed(Verb::Steal, p(0), Ref::Person(p(1)), Thing::Coins(5), PlaceId(1), DAY);
    let second = deed(Verb::Steal, p(0), Ref::Person(p(2)), Thing::Coins(5), PlaceId(2), DAY);
    assert!(!contradicts_claims(&first, &second));
    assert!(!contradicts_claims(&second, &first));
    let mut m = Minds::new(4);
    m.learn_held(p(3), saw(first.clone()));
    m.learn_held(p(3), saw(second.clone()));
    assert_eq!(m.held_of(p(3)).len(), 2);
    assert!(m.held(p(3), &first).is_some());
    assert!(m.held(p(3), &second).is_some());
}

#[test]
fn two_compatible_feelings_toward_one_person_do_not_contradict() {
    // Liking and trust toward the same person can both be so.
    let liking = feels(p(0), Feeling::Liking, p(1));
    let trust = feels(p(0), Feeling::Trust, p(1));
    assert!(!contradicts_claims(&liking, &trust));
    assert!(!contradicts_claims(&trust, &liking));
}

#[test]
fn a_firsthand_correction_refutes_the_told_fact_and_keeps_its_teller_on_record() {
    // Person 0 told person 2 that the attack happened. Person 3 saw that it
    // did not, and tells person 2 the denial.
    let mut m = Minds::new(4);
    let fact = attack(0, 1, 1, DAY);
    let denial = fact.not();
    m.learn_held(p(3), saw(denial.clone()));
    assert_eq!(tell(&mut m, 0, 2, &fact), Heard::New);

    let told = tell_reported(&mut m, 3, 2, &denial);
    assert_eq!(told.heard, Heard::Refuted { liar: p(0) });
    let earlier = told.contradicted.expect("the earlier belief is named");
    assert_eq!((earlier.claim == fact, earlier.teller), (true, Some(p(0))));

    assert!(m.held(p(2), &fact).is_none(), "the refuted fact is no longer held");
    assert!(m.held(p(2), &denial).is_some(), "the correction is held");
    let lie = Claim::event(Verb::Lie)
        .agent(Ref::Person(p(0)))
        .patient(Ref::Person(p(2)))
        .at(Where::At(PlaceId(1)))
        .on(When::Day(DAY));
    assert!(m.held(p(2), &lie).is_some(), "the teller who was refuted is on record");
    assert!(m.relation(p(2), p(0)).trust < 0);
}
