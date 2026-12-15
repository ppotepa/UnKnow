//! Evidence rules the living world depends on, checked through the public API
//! of `know` only: independent sources, roles a report leaves out, separate
//! events, feelings, and corrections (FOUNDATION 7.1, 7.4).

use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::{contradicts, Heard, Minds, Onlooker};
use world::social::{deed, feels, Feeling};
use know::fx::{Belief, FrameForms};
use world::{Deed, Evidence, Frame, Mode, Pos, Ref, Thing, Verb, When, Where};

const NOW: GameTime = GameTime(5 * GameTime::DAY);
const DAY: u32 = 5;

fn p(n: u32) -> PersonId {
    PersonId(n)
}

/// Person `who` attacks person `victim` at place `place` on `day`.
fn attack(who: u32, victim: u32, place: u32, day: u32) -> Frame {
    deed(Verb::Attack, p(who), Ref::Person(p(victim)), Thing::None, PlaceId(place), day)
}

/// A firsthand belief in a frame, as a person holds what they saw or did.
fn saw(claim: Frame) -> Belief {
    Belief {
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

fn onlooker(who: u32, steps: u32) -> Onlooker {
    Onlooker { who: p(who), steps, senses: 0, busy: false }
}

fn confidence(m: &Minds, who: u32, claim: &Frame) -> u16 {
    m.holds(p(who), claim).expect("the person holds the frame").confidence.0
}

#[test]
fn one_rumour_repeated_by_five_people_from_one_source_counts_once() {
    // Person 0 saw the deed and told persons 1 to 5 directly. Each of them
    // then tells person 6. All five carry the same original source.
    let mut m = Minds::new(7);
    let c = attack(0, 9, 1, DAY);
    m.learn(p(0), saw(c));
    for listener in 1..=5 {
        assert_eq!(m.tell(p(0), p(listener), c, NOW), Heard::New);
    }
    assert_eq!(m.tell(p(1), p(6), c, NOW), Heard::New);
    let one_source = confidence(&m, 6, &c);
    for teller in 2..=5 {
        assert_eq!(m.tell(p(teller), p(6), c, NOW), Heard::Known);
        assert_eq!(confidence(&m, 6, &c), one_source, "teller {teller} repeats the same source");
    }
}

#[test]
fn two_firsthand_witnesses_of_one_deed_are_two_independent_sources() {
    let mut m = Minds::new(5);
    let d = Deed::new(lingua::mcl::frame_conv::from_frame(&attack(0, 1, 1, DAY)), Pos { x: 0, y: 0 });
    let witnessed = m.witness_reported(&d, &[onlooker(2, 0), onlooker(3, 0)], false, 1, NOW);
    assert_eq!(witnessed.seen, vec![p(2), p(3)]);
    let c = d.view().unwrap();
    assert_eq!(m.tell(p(2), p(4), c, NOW), Heard::New);
    let first_witness = confidence(&m, 4, &c);
    assert_eq!(m.tell(p(3), p(4), c, NOW), Heard::Known);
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
    m.learn(p(0), saw(full));
    let partial = Frame::new(Verb::Attack)
        .patient(Ref::Person(p(1)))
        .at(Where::At(PlaceId(1)))
        .on(When::Day(DAY));
    assert_eq!(m.tell(p(0), p(2), partial, NOW), Heard::New);
    let held = m.beliefs(p(2));
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].claim.agent, Ref::Unknown, "nothing fills the missing agent in");
    assert!(m.holds(p(2), &full).is_none(), "the listener does not hold the full deed");
}

#[test]
fn two_separate_thefts_on_one_day_at_two_places_both_stay_held() {
    // One thief, two different victims, two places, one day. A rival account
    // needs one exact victim, so these two are separate events.
    let first = deed(Verb::Steal, p(0), Ref::Person(p(1)), Thing::Coins(5), PlaceId(1), DAY);
    let second = deed(Verb::Steal, p(0), Ref::Person(p(2)), Thing::Coins(5), PlaceId(2), DAY);
    assert!(!contradicts(&first, &second));
    assert!(!contradicts(&second, &first));
    let mut m = Minds::new(4);
    m.learn(p(3), saw(first));
    m.learn(p(3), saw(second));
    assert_eq!(m.beliefs(p(3)).len(), 2);
    assert!(m.holds(p(3), &first).is_some());
    assert!(m.holds(p(3), &second).is_some());
}

#[test]
fn two_compatible_feelings_toward_one_person_do_not_contradict() {
    // Liking and trust toward the same person can both be so.
    let liking = feels(p(0), Feeling::Liking, p(1));
    let trust = feels(p(0), Feeling::Trust, p(1));
    assert!(!contradicts(&liking, &trust));
    assert!(!contradicts(&trust, &liking));
}

#[test]
fn a_firsthand_correction_refutes_the_told_fact_and_keeps_its_teller_on_record() {
    // Person 0 told person 2 that the attack happened. Person 3 saw that it
    // did not, and tells person 2 the denial.
    let mut m = Minds::new(4);
    let fact = attack(0, 1, 1, DAY);
    let denial = fact.mode(Mode::Not);
    m.learn(p(3), saw(denial));
    assert_eq!(m.tell(p(0), p(2), fact, NOW), Heard::New);

    let told = m.tell_reported(p(3), p(2), denial, NOW);
    assert_eq!(told.heard, Heard::Refuted { liar: p(0) });
    let earlier = told.contradicted.expect("the earlier belief is named");
    assert_eq!((*earlier.claim.view(), earlier.teller), (fact, Some(p(0))));

    assert!(m.holds(p(2), &fact).is_none(), "the refuted fact is no longer held");
    assert!(m.holds(p(2), &denial).is_some(), "the correction is held");
    let lie = Frame::new(Verb::Lie)
        .agent(Ref::Person(p(0)))
        .patient(Ref::Person(p(2)))
        .at(Where::At(PlaceId(1)))
        .on(When::Day(DAY));
    assert!(m.holds(p(2), &lie).is_some(), "the teller who was refuted is on record");
    assert!(m.relation(p(2), p(0)).trust < 0);
}
