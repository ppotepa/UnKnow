//! Tests of the 2S6 parts of `affect::Relation`: fear, hostility, dependency, shared events,
//! the last meeting and their decay. The older parts are tested in `affect.rs`.

use crate::affect::{appraise, social_appraisal, Appraisal, Relation, Social, DEPENDENCY_HALF_LIFE, FEAR_HALF_LIFE, HOSTILITY_HALF_LIFE};
use kernel::fx::Unit;
use kernel::hash::Hash64;
use kernel::id::PersonId;
use world::Temperament;

fn temper() -> Temperament {
    let h = Unit::HALF;
    Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h }
}

/// One social event done by person 2 to the holder, dated `at`, applied to `rel`.
fn act(social: Social, at: u32, rel: &Relation) -> Relation {
    let a = Appraisal { at, ..social_appraisal(social, Some(PersonId(2)), Unit::ONE) };
    let (_, d) = appraise(&a, Some(rel), &temper());
    let d = d.unwrap_or_else(|| panic!("{social:?} toward someone gives a relation delta"));
    let mut r = *rel;
    r.apply(&d);
    r
}

/// Two units within rounding.
fn near(a: Unit, b: Unit) -> bool {
    (a.0 as i32 - b.0 as i32).abs() <= 2
}

fn hash_of(r: &Relation) -> u64 {
    let mut h = Hash64::new();
    r.digest(&mut h);
    h.finish()
}

#[test]
fn fear_moves_on_threat_and_fades() {
    let rest = Relation::stranger();
    let threatened = act(Social::Threat, 0, &rest);
    assert!(threatened.fear > Unit::from_percent(20), "a threat raises fear: {}", threatened.fear.0);
    assert!(act(Social::Attack, 0, &rest).fear > threatened.fear, "an attack frightens more than a threat");
    for s in [Social::Insult, Social::Theft, Social::BrokenPromise, Social::Gift, Social::Provision] {
        assert_eq!(act(s, 0, &rest).fear, Unit::ZERO, "{s:?} is not fear");
    }
    // One half-life halves it; a day leaves a sixteenth of it or less; two days, gone.
    let mut r = threatened;
    r.recover(FEAR_HALF_LIFE);
    assert!(near(r.fear, Unit(threatened.fear.0 / 2)), "one half-life halves fear: {} of {}", r.fear.0, threatened.fear.0);
    let mut day = threatened;
    day.recover(24 * 60);
    assert!(day.fear.0 <= threatened.fear.0 / 16, "fear fades within a day: {}", day.fear.0);
    r.recover(2 * 24 * 60);
    assert_eq!(r.fear, Unit::ZERO, "fear is gone in two days");
    assert_eq!(r.hostility, Unit::ZERO);
}

#[test]
fn hostility_moves_on_insult_theft_and_broken_promise() {
    let rest = Relation::stranger();
    for s in [Social::Insult, Social::Theft, Social::BrokenPromise, Social::Attack] {
        assert!(act(s, 0, &rest).hostility > Unit::from_percent(20), "{s:?} raises hostility");
    }
    for s in [Social::Gift, Social::Threat, Social::Praise, Social::KeptPromise, Social::Provision] {
        assert_eq!(act(s, 0, &rest).hostility, Unit::ZERO, "{s:?} is not hostility");
    }
    // Hostility lingers: a day later it is still most of the way there; one half-life halves it.
    let hurt = act(Social::Insult, 0, &rest);
    let mut day = hurt;
    day.recover(24 * 60);
    assert!(u32::from(day.hostility.0) * 10 > u32::from(hurt.hostility.0) * 9, "hostility is still there after a day: {}", day.hostility.0);
    let mut half = hurt;
    half.recover(HOSTILITY_HALF_LIFE);
    assert!(near(half.hostility, Unit(hurt.hostility.0 / 2)), "one half-life halves hostility: {}", half.hostility.0);
    // Hostility grows with repeated wrongs and saturates at the top.
    let twice = act(Social::Theft, 1, &hurt);
    assert!(twice.hostility > hurt.hostility);
    let full = Relation { hostility: Unit::ONE, ..Relation::stranger() };
    assert_eq!(act(Social::Attack, 0, &full).hostility, Unit::ONE);
}

#[test]
fn dependency_moves_on_meals_wages_and_loans() {
    let rest = Relation::stranger();
    // A meal bought, a wage and a loan are all Provision.
    let supplied = act(Social::Provision, 0, &rest);
    assert!(supplied.dependency > Unit::from_percent(20), "a provision raises dependency: {}", supplied.dependency.0);
    let gift = act(Social::Gift, 0, &rest);
    assert!(gift.dependency > Unit::ZERO && gift.dependency < supplied.dependency, "a gift raises it a little less");
    for s in [Social::Insult, Social::Theft, Social::Threat, Social::Attack, Social::BrokenPromise] {
        assert_eq!(act(s, 0, &rest).dependency, Unit::ZERO, "{s:?} is not reliance");
    }
    // Reliance fades at the pace of the need: about half in one half-life.
    let mut w = supplied;
    w.recover(DEPENDENCY_HALF_LIFE);
    assert!(near(w.dependency, Unit(supplied.dependency.0 / 2)), "one day halves dependency: {}", w.dependency.0);
}

#[test]
fn shared_counts_events_lived_together() {
    let mut r = Relation::stranger();
    for (i, s) in [Social::Gift, Social::Insult, Social::Provision].into_iter().enumerate() {
        r = act(s, 10 * i as u32, &r);
    }
    assert_eq!(r.shared, 3);
    // Nobody else, or no social meaning: nothing is lived together.
    let a = social_appraisal(Social::Insult, Some(PersonId(2)), Unit::ONE);
    assert_eq!(appraise(&a, None, &temper()).1, None);
    let none = Appraisal { social: Social::None, ..a };
    assert_eq!(appraise(&none, Some(&r), &temper()).1, None);
    // Decay does not touch the count; the count saturates.
    r.recover(1_000_000);
    assert_eq!(r.shared, 3);
    let full = Relation { shared: u16::MAX, ..Relation::stranger() };
    assert_eq!(act(Social::Gift, 0, &full).shared, u16::MAX);
}

#[test]
fn last_met_is_set_on_meeting() {
    let rest = Relation::stranger();
    assert_eq!(rest.last_met, 0, "never met");
    let a = Appraisal { at: 500, ..social_appraisal(Social::Gift, Some(PersonId(2)), Unit::ONE) };
    let (_, d) = appraise(&a, Some(&rest), &temper());
    assert_eq!(d.and_then(|d| d.last_met), Some(500));
    let mut r = act(Social::Gift, 500, &rest);
    assert_eq!(r.last_met, 500);
    // An earlier meeting does not move the last one back; a later one does.
    r = act(Social::Insult, 300, &r);
    assert_eq!(r.last_met, 500);
    r = act(Social::Insult, 900, &r);
    assert_eq!(r.last_met, 900);
    // A time does not decay, and an undated event (minute 0) keeps the last meeting.
    r.recover(1_000_000);
    assert_eq!(r.last_met, 900);
    assert_eq!(act(Social::Gift, 0, &r).last_met, 900);
}

#[test]
fn new_parts_are_in_the_digest() {
    let rest = Relation::stranger();
    let met = act(Social::Attack, 700, &act(Social::Provision, 100, &rest));
    assert!(met.fear > Unit::ZERO && met.dependency > Unit::ZERO && met.shared == 2 && met.last_met == 700);
    // Since 2S2 the digest holds every part, the 2S6 ones included (re-recorded for 2S2/2S3: relations shape speech).
    let old_only = Relation { fear: Unit::ZERO, hostility: Unit::ZERO, dependency: Unit::ZERO, shared: 0, last_met: 0, ..met };
    assert_ne!(met, old_only);
    assert_ne!(hash_of(&met), hash_of(&old_only), "the 2S6 parts are in the digest");
    // The older parts of a delta do not depend on the minute of the event.
    let a = social_appraisal(Social::Insult, Some(PersonId(2)), Unit::ONE);
    let (da, ra) = appraise(&a, Some(&rest), &temper());
    let (db, rb) = appraise(&Appraisal { at: 9999, ..a }, Some(&rest), &temper());
    assert_eq!(da, db, "the affect delta is the same");
    let (ra, rb) = (ra.unwrap(), rb.unwrap());
    assert_eq!(
        (ra.familiarity, ra.trust, ra.liking, ra.respect, ra.resentment, ra.obligation, ra.reliability),
        (rb.familiarity, rb.trust, rb.liking, rb.respect, rb.resentment, rb.obligation, rb.reliability)
    );
}
