//! Time-scoped beliefs (wave O01, fixtures T01-T05), through the public API.

use kernel::{GameTime, PersonId, Unit};
use know::state::{Stability, StateKey, StateLearnt, MAX_ACCOUNTS, MAX_HISTORY, MAX_STATES};
use know::Minds;

const STOCK: StateKey = StateKey { kind: 1, subject: 7 };
const DOOR: StateKey = StateKey { kind: 2, subject: 3 };

fn p(n: u32) -> PersonId { PersonId(n) }
fn day(n: u64) -> GameTime { GameTime(n * GameTime::DAY) }

#[test]
fn t01_stale_belief_is_honest() {
    let mut m = Minds::new(4);
    m.observe_state(p(0), STOCK, 10, day(1), day(1), Stability::Mutable);
    // Ten loaves are sold at day 2 and the merchant does not see it.
    let v = m.state(p(0), STOCK, day(3)).unwrap();
    assert_eq!(v.value, Some(10));
    assert_eq!((v.held_at, v.learnt_at, v.age), (day(1), day(1), 2 * GameTime::DAY));
    assert!(!v.conflict);
    assert!(v.confidence < v.support, "a mutable belief ages");
    let age = m.evidence_age(p(0), STOCK, day(3)).unwrap();
    assert_eq!((age.since_held, age.since_learnt), (2 * GameTime::DAY, 2 * GameTime::DAY));
    // The belief is still there, not replaced or marked.
    assert_eq!(m.state(p(0), STOCK, day(3)).unwrap().value, Some(10));
}

#[test]
fn t02_new_observation_updates_with_times() {
    let mut m = Minds::new(2);
    m.observe_state(p(0), STOCK, 10, day(1), day(1), Stability::Mutable);
    let out = m.observe_state(p(0), STOCK, 3, day(4), day(4), Stability::Mutable);
    assert_eq!(out, StateLearnt::Replaced { old: Some(10) });
    let v = m.state(p(0), STOCK, day(4)).unwrap();
    assert_eq!((v.value, v.held_at, v.learnt_at), (Some(3), day(4), day(4)));
    assert_eq!(v.confidence, v.support, "fresh evidence has not aged");
    assert!(!v.conflict);
    // What was believed to hold earlier is still known.
    let then = m.state_at(p(0), STOCK, day(2)).unwrap();
    assert_eq!((then.value, then.held_at, then.learnt_at), (Some(10), day(1), day(1)));
    assert_eq!(m.state_at(p(0), STOCK, day(5)).unwrap().value, Some(3));
    assert_eq!(m.state_at(p(0), STOCK, day(0)), None);
    assert_eq!(m.observe_state(p(0), STOCK, 3, day(5), day(5), Stability::Mutable), StateLearnt::Refreshed);
}

#[test]
fn t03_retellings_of_one_witness_are_not_independent() {
    let mut m = Minds::new(5);
    m.observe_state(p(0), STOCK, 10, day(1), day(1), Stability::Mutable);
    for l in [1, 2] { assert_eq!(m.tell_state(p(0), p(l), STOCK, true, day(1)), Some(StateLearnt::New)); }
    assert_eq!(m.tell_state(p(1), p(3), STOCK, true, day(1)), Some(StateLearnt::New));
    let one = m.state(p(3), STOCK, day(1)).unwrap().support;
    assert_eq!(m.tell_state(p(2), p(3), STOCK, true, day(1)), Some(StateLearnt::NoCredit));
    assert_eq!(m.tell_state(p(0), p(3), STOCK, true, day(1)), Some(StateLearnt::NoCredit));
    assert_eq!(m.state(p(3), STOCK, day(1)).unwrap().support, one);
}

#[test]
fn t04_second_witness_adds_support_missing_roles_stay_unknown() {
    let mut m = Minds::new(6);
    m.observe_state(p(0), STOCK, 10, day(1), day(1), Stability::Mutable);
    m.observe_state(p(1), STOCK, 10, day(1), day(1), Stability::Mutable);
    m.tell_state(p(0), p(2), STOCK, true, day(1));
    let one = m.state(p(2), STOCK, day(1)).unwrap().support;
    assert_eq!(m.tell_state(p(1), p(2), STOCK, true, day(1)), Some(StateLearnt::Support { partial: false }));
    assert!(m.state(p(2), STOCK, day(1)).unwrap().support > one);
    // A retelling that leaves the amount out leaves it unknown to the listener,
    // although the teller, and the root witness, know it.
    assert_eq!(m.tell_state(p(0), p(3), STOCK, false, day(1)), Some(StateLearnt::New));
    assert_eq!(m.state(p(3), STOCK, day(1)).unwrap().value, None);
    assert_eq!(m.tell_state(p(3), p(4), STOCK, true, day(1)), Some(StateLearnt::New));
    assert_eq!(m.state(p(4), STOCK, day(1)).unwrap().value, None);
    // Someone who does not know the root gives partial credit, once.
    let before = m.state(p(2), STOCK, day(1)).unwrap().support;
    assert_eq!(m.hear_state(p(2), None, STOCK, Some(10), day(1), day(1), Stability::Mutable), StateLearnt::Support { partial: true });
    let after = m.state(p(2), STOCK, day(1)).unwrap().support;
    assert!(after > before);
    assert_eq!(m.hear_state(p(2), None, STOCK, Some(10), day(1), day(1), Stability::Mutable), StateLearnt::NoCredit);
    assert_eq!(m.state(p(2), STOCK, day(1)).unwrap().support, after);
}

#[test]
fn t05_conflict_is_kept_and_reported() {
    let mut m = Minds::new(6);
    m.observe_state(p(0), STOCK, 10, day(1), day(1), Stability::Mutable);
    m.observe_state(p(1), STOCK, 7, day(2), day(2), Stability::Mutable);
    m.tell_state(p(0), p(2), STOCK, true, day(2));
    assert!(m.conflicts_since(p(2), day(0), day(2)).is_empty());
    assert_eq!(m.tell_state(p(1), p(2), STOCK, true, day(3)), Some(StateLearnt::Rival));
    let v = m.state(p(2), STOCK, day(3)).unwrap();
    assert!(v.conflict);
    assert_eq!(m.state_accounts(p(2), STOCK, day(3)).len(), 2);
    let found = m.conflicts_since(p(2), day(3), day(3));
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].key, found[0].leading.value, found[0].rival.value), (STOCK, v.value, found[0].rival.value));
    assert_ne!(found[0].leading.value, found[0].rival.value);
    assert!(m.conflicts_since(p(2), day(4), day(4)).is_empty(), "the conflict began before");
    // An independent third witness of the older value makes it the stronger.
    m.observe_state(p(3), STOCK, 10, day(1), day(1), Stability::Mutable);
    m.tell_state(p(3), p(2), STOCK, true, day(3));
    assert_eq!(m.state(p(2), STOCK, day(3)).unwrap().value, Some(10));
    // An older report that disagrees is history, not a conflict.
    assert_eq!(m.hear_state(p(4), Some(p(5)), STOCK, Some(2), day(2), day(3), Stability::Mutable), StateLearnt::New);
    assert_eq!(m.hear_state(p(4), Some(p(5)), STOCK, Some(9), day(1), day(3), Stability::Mutable), StateLearnt::Older);
    assert!(!m.state(p(4), STOCK, day(3)).unwrap().conflict);
}

#[test]
fn decay_is_deterministic_stable_states_do_not_decay_and_the_floor_holds() {
    let mut m = Minds::new(1);
    m.observe_state(p(0), STOCK, 10, day(0), day(0), Stability::Mutable);
    m.observe_state(p(0), DOOR, 4, day(0), day(0), Stability::Stable);
    let support = m.state(p(0), STOCK, day(0)).unwrap().support;
    let c = |d| m.state(p(0), STOCK, day(d)).unwrap().confidence.0;
    assert_eq!(c(0), support.0);
    assert_eq!(c(10) as u64, u64::from(support.0) * 700 / 1000);
    assert_eq!(c(10), c(10));
    assert!(c(1) > c(2) && c(2) > c(3));
    assert_eq!(c(100) as u64, u64::from(support.0) * 250 / 1000);
    assert_eq!(m.state(p(0), DOOR, day(100)).unwrap().confidence, Unit::from_percent(95));
    let mut copy = m.clone();
    assert_eq!(copy.hash(), m.hash());
    copy.observe_state(p(0), STOCK, 1, day(1), day(1), Stability::Mutable);
    assert_ne!(copy.hash(), m.hash());
    assert_eq!(Minds::new(1).hash(), Minds::new(1).hash());
}

#[test]
fn the_bounds_hold() {
    let mut m = Minds::new(2);
    for i in 0..20 { m.observe_state(p(0), STOCK, i, day(i as u64), day(i as u64), Stability::Mutable); }
    assert!(m.state_at(p(0), STOCK, day(0)).is_none() || m.state_at(p(0), STOCK, day(0)).unwrap().value.is_some());
    assert_eq!(m.state_at(p(0), STOCK, day(19)).unwrap().value, Some(19));
    assert_eq!(m.state_at(p(0), STOCK, day(15)).unwrap().value, Some(15));
    assert!(m.state_at(p(0), STOCK, day(5)).is_none(), "history is bounded to {MAX_HISTORY}");
    for v in 0..10 { m.hear_state(p(1), Some(p(v as u32 + 2)), DOOR, Some(v), day(1), day(1), Stability::Mutable); }
    assert_eq!(m.state_accounts(p(1), DOOR, day(1)).len(), MAX_ACCOUNTS);
    for k in 0..(MAX_STATES as u32 + 20) {
        m.observe_state(p(1), StateKey { kind: 9, subject: k }, 1, day(1), GameTime(k as u64), Stability::Stable);
    }
    let kept = (0..(MAX_STATES as u32 + 20)).filter(|&k| m.state(p(1), StateKey { kind: 9, subject: k }, day(2)).is_some()).count();
    assert!(kept <= MAX_STATES);
}
