//! S3 investigation 1 (R5.1): a claim told along a chain. One root counts once, the immediate
//! teller and the root stay apart, an echo is no witness, a correction reaches only the
//! listener it was made to, and a channel that never opened leaves no memory behind.
use super::*;
use crate::claim::build::deed;
use crate::claim::Claim;
use kernel::PlaceId;
use world::{Stuff, Who};

const fn p(n: u32) -> PersonId {
    PersonId(n)
}
const NOW: GameTime = GameTime(5 * GameTime::DAY);
const A: PersonId = p(0);
const B: PersonId = p(1);
const C: PersonId = p(2);
const D: PersonId = p(3);
const E: PersonId = p(4);

fn theft(who: u32) -> Claim {
    deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
}

fn saw(claim: Claim) -> Held {
    Held { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
}

fn roots(m: &Minds, who: PersonId, claim: &Claim) -> u8 {
    m.witnesses(who, claim, Facet::Agent).expect("the claim is held").independent
}

#[test]
fn a_retelling_keeps_its_immediate_teller_and_its_root_and_counts_the_root_once() {
    // A saw the theft and told B. B told C. The channel A to C never opened.
    let x = theft(4);
    let mut m = Minds::new(6);
    m.learn_held(A, saw(x.clone()));
    assert_eq!(m.tell_held(A, B, &x, NOW).heard, Heard::New);
    assert_eq!(m.tell_held(B, C, &x, NOW).heard, Heard::New);
    let views = m.sources_of(C, &x);
    assert_eq!(views.len(), 1, "{views:?}");
    assert_eq!((views[0].teller, views[0].via, views[0].hops, views[0].evidence), (Some(B), Some(A), 2, Evidence::Hearsay), "{views:?}");
    assert_eq!(roots(&m, C, &x), 1);
    // The absent observer was on no channel: nothing held, nothing counted, no source.
    assert!(m.held(E, &x).is_none() && m.held_of(E).is_empty() && m.sources_of(E, &x).is_empty());
    assert_eq!(m.witnesses(E, &x, Facet::Agent), None);
    // A then tells C itself: a closer source of the same root, so still one witness.
    assert_eq!(m.tell_held(A, C, &x, NOW).heard, Heard::Known);
    let views = m.sources_of(C, &x);
    assert!(views.iter().any(|v| v.teller == Some(A) && v.hops == 1), "{views:?}");
    assert!(views.iter().any(|v| v.teller == Some(B) && v.via == Some(A)), "the relay stays traceable: {views:?}");
    assert_eq!(roots(&m, C, &x), 1, "the same root is not a second witness");
}

#[test]
fn two_listeners_who_both_had_it_from_one_root_are_one_witness_to_a_third() {
    let x = theft(4);
    let mut m = Minds::new(6);
    m.learn_held(A, saw(x.clone()));
    for to in [B, C] {
        assert_eq!(m.tell_held(A, to, &x, NOW).heard, Heard::New);
    }
    assert_eq!(m.tell_held(B, E, &x, NOW).heard, Heard::New);
    let once = m.held(E, &x).unwrap().confidence;
    let trust = m.relation(E, C);
    assert_eq!(m.tell_held(C, E, &x, NOW).heard, Heard::Known);
    assert_eq!(roots(&m, E, &x), 1, "B and C echo A");
    assert_eq!(m.held(E, &x).unwrap().confidence, once, "an echo adds no confidence");
    // The same retelling again: no credit, and nobody is rewarded for it.
    assert_eq!(m.tell_held(B, E, &x, NOW).heard, Heard::Known);
    assert_eq!((roots(&m, E, &x), m.held(E, &x).unwrap().confidence, m.relation(E, C)), (1, once, trust));
}

#[test]
fn a_witness_who_disagrees_refutes_the_root_for_one_listener_and_a_correction_reaches_only_the_one_it_was_made_to() {
    // A tells B and C; B retells C; D saw otherwise and tells C; A then corrects B only.
    let (x, y) = (theft(4), theft(5));
    let mut m = Minds::new(6);
    m.learn_held(A, saw(x.clone()));
    m.learn_held(D, saw(y.clone()));
    for to in [B, C] {
        m.tell_held(A, to, &x, NOW);
    }
    m.tell_held(B, C, &x, NOW);
    assert_eq!(m.tell_held(D, C, &y, NOW).heard, Heard::Refuted { liar: A });
    assert!(m.held(C, &x).is_none(), "what C had on A's word is replaced");
    assert!(m.relation(C, A).trust < 0, "C's trust in A fell: {:?}", m.relation(C, A));
    assert_eq!(roots(&m, C, &y), 1);
    // B has not met D: B still trusts A, holds X, and the correction costs A nothing with B.
    let trust = m.relation(B, A);
    let c_trust = m.relation(C, A);
    let r = m.withdraw_held(B, A, &x, None, NOW);
    assert!(matches!(r, Retraction::Withdrawn { .. }), "{r:?}");
    assert!(m.held(B, &x).is_none());
    let views = m.sources_of(B, &x);
    assert!(views.len() == 1 && views[0].withdrawn && views[0].teller == Some(A), "the old report stays traceable: {views:?}");
    assert_eq!(m.relation(B, A), trust, "a correction is no lie");
    // Nobody else was reached by it.
    assert_eq!(m.relation(C, A), c_trust);
    assert!(m.held(C, &y).is_some());
    assert!(m.held(D, &y).is_some() && m.held(D, &x).is_none());
    assert!(m.held(E, &x).is_none() && m.held(E, &y).is_none());
}

#[test]
fn inconsistent_reports_keep_separate_evidence_in_either_order() {
    let (x, y) = (theft(4), theft(5));
    let baseline = {
        let mut m = Minds::new(6);
        m.tell_held(A, B, &x, NOW);
        m.held(B, &x).unwrap().confidence
    };
    for (first, second) in [((A, &x), (D, &y)), ((D, &y), (A, &x))] {
        let mut m = Minds::new(6);
        assert_eq!(m.tell_held(first.0, B, first.1, NOW).heard, Heard::New);
        assert_eq!(m.tell_held(second.0, B, second.1, NOW).heard, Heard::Doubted);
        for (teller, claim) in [first, second] {
            let held = m.held(B, claim).expect("both accounts stay");
            assert!(held.confidence < baseline, "{:?} against {baseline:?}", held.confidence);
            let views = m.sources_of(B, claim);
            assert!(views.len() == 1 && views[0].teller == Some(teller) && !views[0].withdrawn, "{views:?}");
        }
    }
}

#[test]
fn a_secret_told_to_one_person_is_held_by_nobody_else_until_that_person_tells() {
    let x = theft(4);
    let mut m = Minds::new(6);
    m.tell_held(D, A, &x, NOW);
    assert!(m.held(A, &x).is_some());
    for other in [B, C, D, E] {
        assert!(m.held(other, &x).is_none() && m.sources_of(other, &x).is_empty(), "{other:?}");
    }
    assert_eq!(m.tell_held(A, B, &x, NOW).heard, Heard::New);
    let views = m.sources_of(B, &x);
    assert!(views.len() == 1 && views[0].teller == Some(A), "{views:?}");
    assert!(m.held(C, &x).is_none() && m.held(E, &x).is_none());
}
