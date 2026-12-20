//! Card A04: the credit for an outcome goes to the person who had the decision, once, and only
//! while the decision is open; a compare run neither learns nor changes the decision. Written
//! without a run: untested.

use super::tests::{net, weighing, BANDIT};
use super::*;

#[test]
fn two_people_one_observation_twice_and_a_finished_or_expired_outcome() {
    let mut m = Minds::new(net(20, Mask::none(), BANDIT, Mode::Net), 5, 4);
    let (_, d0) = m.weigh(&weighing(0), &mut Rules, 1);
    let (_, d1) = m.weigh(&weighing(1), &mut Rules, 1);
    let (_, d3) = m.weigh(&weighing(3), &mut Rules, 1);
    let (d0, d1, d3) = (d0.unwrap(), d1.unwrap(), d3.unwrap());
    assert!(d0 != d1 && d1 != d3, "each weighing is its own decision");
    let id = outcome_id(DONE, PersonId(0), PersonId(1), 1);
    // The other person cannot settle person 0's decision, with this outcome id or another.
    assert!(!m.observe(PersonId(1), d0, id, -Fx::ONE, 1));
    assert_eq!(m.state(PersonId(1)).unwrap().updates(), 0);
    assert!(m.state(PersonId(1)).unwrap().credited().is_empty());
    // The one who had it settles it, once.
    assert!(m.observe(PersonId(0), d0, id, -Fx::ONE, 1));
    let once = m.state(PersonId(0)).unwrap().clone();
    assert_eq!(once.updates(), 1);
    assert_eq!(once.credited(), &[id][..]);
    // The same observation delivered again, and the finished decision under a fresh outcome id: nothing.
    assert!(!m.observe(PersonId(0), d0, id, -Fx::ONE, 1));
    assert!(!m.observe(PersonId(0), d0, id ^ 2, -Fx::ONE, 1));
    assert_eq!(m.state(PersonId(0)).unwrap(), &once);
    // The same outcome id is credited to another person for that person's own decision, once, and
    // person 0 does not move.
    assert!(m.observe(PersonId(1), d1, id, Fx::ONE, 1));
    assert_eq!(m.state(PersonId(1)).unwrap().updates(), 1);
    assert!(!m.observe(PersonId(1), d1, id, Fx::ONE, 1));
    assert_eq!(m.state(PersonId(1)).unwrap().updates(), 1);
    assert_eq!(m.state(PersonId(0)).unwrap(), &once);
    // An outcome that arrives after the decision's days is not credited and is not recorded.
    assert!(!m.observe(PersonId(3), d3, id, Fx::ONE, 1 + OUTCOME_DAYS + 1));
    assert_eq!(m.state(PersonId(3)).unwrap().updates(), 0);
    assert!(m.state(PersonId(3)).unwrap().credited().is_empty());
}

#[test]
fn compare_mode_without_a_learner_decides_as_the_rules_and_learns_nothing() {
    let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Compare), 5, 2);
    let w = weighing(1);
    let (out, d) = m.weigh(&w, &mut Rules, 1);
    assert_eq!(out, Rules.choose(&w));
    let before = m.state(PersonId(1)).unwrap().clone();
    assert!(!m.observe(PersonId(1), d.unwrap(), 9, Fx::ONE, 1));
    assert_eq!(m.state(PersonId(1)).unwrap(), &before);
    assert_eq!(m.state(PersonId(1)).unwrap().updates(), 0);
}
