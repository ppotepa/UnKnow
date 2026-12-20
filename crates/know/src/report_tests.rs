use super::*;
use crate::claim::build::deed;
use crate::claim::Claim;
use kernel::PlaceId;
use world::{Pos, Who, Stuff};

const fn p(n: u32) -> PersonId {
    PersonId(n)
}
const NOW: GameTime = GameTime(5 * GameTime::DAY);

fn theft(who: u32) -> Claim {
    deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
}

#[test]
fn tell_reports_new_and_known() {
    let mut m = Minds::new(3);
    let t = m.tell_held(p(0), p(1), &theft(0), NOW);
    assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::New, true, None));
    let t = m.tell_held(p(2), p(1), &theft(0), NOW);
    assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::Known, false, None));
}

#[test]
fn a_refutation_names_the_belief_that_clashed() {
    let mut m = Minds::new(3);
    let truth = theft(2);
    let seen = Held { claim: truth.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 };
    assert_eq!(m.learn_held(p(1), seen.clone()), Learnt::New);
    let t = m.tell_held(p(0), p(1), &theft(0), NOW);
    assert_eq!(t.heard, Heard::Refuted { liar: p(0) });
    assert!(!t.new_belief);
    assert_eq!(t.contradicted.map(|b| b.claim), Some(truth.clone()));
    assert!(matches!(m.learn_held(p(1), seen), Learnt::Replaced { old } if old.claim == truth));
}

#[test]
fn a_doubt_names_the_clashing_belief_too() {
    let mut m = Minds::new(4);
    m.tell_held(p(0), p(3), &theft(1), NOW);
    let t = m.tell_held(p(2), p(3), &theft(2), NOW);
    assert_eq!(t.heard, Heard::Doubted);
    assert!(t.new_belief);
    assert_eq!(t.contradicted.map(|b| b.claim), Some(theft(1)));
}

#[test]
fn witnessing_reports_who_gained_a_belief() {
    let mut m = Minds::new(5);
    let c = deed("Attack", p(0), Who::Person(p(1)), Stuff::None, PlaceId(1), 5);
    let d = Deed::new(c.message().clone(), Pos { x: 0, y: 0 });
    let on = |who, steps| Onlooker { who: p(who), steps, senses: 0, busy: false };
    m.learn_held(p(3), Held { claim: c, confidence: Unit::ONE, evidence: Evidence::Told, teller: Some(p(0)), via: None, hops: 1, acquired: NOW, worn: 0 });
    let w = m.witness_held(&d, &[on(2, 1), on(3, 1), on(4, 30)], false, 7, NOW);
    assert_eq!(w.seen, vec![p(2), p(3)]);
    assert_eq!(w.newly, vec![p(2)]);
}
