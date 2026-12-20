// Card S06: the legal order of a pending line is Scheduled, due <= now, revalidate, finish. Illegal steps do nothing.
use super::*;
use crate::admit::Intent;
use crate::motive::Motive;

fn cand(kind: CandKind, to: u32) -> Candidate {
    Candidate { id: 1, kind, target: SpeechTarget::Person(PersonId(to)), motive: Motive::Hunger, evidence: None, expected_cost: 5, urgency: 60, relevance: 80, plan: None, intent: Intent::Sincere, alt_of: None }
}

const T0: GameTime = GameTime(1000);

#[test]
fn a_line_is_not_revalidated_before_its_term_but_is_on_the_boundary() {
    let mut s = Scheduler::default();
    let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 60).unwrap();
    let before = s.log().len();
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0.plus(59)), None, "one second early");
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0), None, "when proposed");
    assert_eq!(s.log().len(), before, "an early look leaves no trace");
    assert_eq!(s.active()[0].state, State::Scheduled);
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0.plus(60)), Some(Verdict::Emit), "due == now is the boundary and is allowed");
}

#[test]
fn an_early_look_does_not_cancel_a_line_that_would_be_cancelled_later() {
    let mut s = Scheduler::default();
    let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 60).unwrap();
    let gone = Facts { present: false, ..Facts::unchanged() };
    assert_eq!(s.revalidate(id, &gone, T0.plus(10)), None);
    assert!(s.waiting_for(PersonId(1)), "still waiting");
}

#[test]
fn finish_needs_a_revalidated_line_and_works_once() {
    let mut s = Scheduler::default();
    let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 0).unwrap();
    // Not revalidated yet: finish does nothing, the line stays scheduled.
    s.finish(id, true, T0);
    assert_eq!(s.active().len(), 1);
    assert_eq!(s.history(id), vec![State::Proposed, State::Scheduled]);
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0), Some(Verdict::Emit));
    s.finish(id, true, T0);
    // A second finish, even with the other answer, changes nothing.
    s.finish(id, false, T0);
    assert_eq!(s.history(id), vec![State::Proposed, State::Scheduled, State::Revalidated, State::Emitted]);
    assert_eq!(s.totals(), (1, 0, 0));
}

#[test]
fn a_line_that_could_not_be_made_ends_blocked() {
    let mut s = Scheduler::default();
    let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 0).unwrap();
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0), Some(Verdict::Emit));
    s.finish(id, false, T0);
    assert_eq!(s.history(id).last(), Some(&State::Cancelled(Reason::Blocked)));
}

#[test]
fn a_wrong_id_touches_no_line() {
    let mut s = Scheduler::default();
    let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 0).unwrap();
    let log = s.log().len();
    assert_eq!(s.revalidate(id + 7, &Facts::unchanged(), T0), None);
    s.finish(id + 7, true, T0);
    assert_eq!(s.log().len(), log);
    assert_eq!(s.active().len(), 1);
    // A revalidated line cannot be revalidated again.
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0), Some(Verdict::Emit));
    assert_eq!(s.revalidate(id, &Facts::unchanged(), T0), None);
}

#[test]
fn the_hash_of_the_queue_sees_term_and_order_and_nothing_when_empty() {
    let h = |s: &Scheduler| {
        let mut h = kernel::Hash64::new();
        s.hash_active(&mut h);
        h.finish()
    };
    let empty = kernel::Hash64::new().finish();
    assert_eq!(h(&Scheduler::default()), empty, "an empty queue feeds nothing");
    let (mut a, mut b) = (Scheduler::default(), Scheduler::default());
    a.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 60).unwrap();
    b.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 600).unwrap();
    assert_ne!(h(&a), empty);
    assert_ne!(h(&a), h(&b), "the term");
    let (mut x, mut y) = (Scheduler::default(), Scheduler::default());
    x.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 60).unwrap();
    x.propose(PersonId(2), cand(CandKind::Answer, 9), T0, 60).unwrap();
    y.propose(PersonId(2), cand(CandKind::Answer, 9), T0, 60).unwrap();
    y.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 60).unwrap();
    assert_ne!(h(&x), h(&y), "the order");
}
