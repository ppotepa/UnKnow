//! The world's step apart from the interface, and what the session's hash holds.

use super::*;

#[test]
fn the_worlds_step_runs_whatever_the_interface_is_doing() {
    let mut g = Game::new(&Params::default());
    g.key(Key::Page(2), true);
    g.key(Key::Page(2), false);
    let now = g.sim.now();
    assert!(matches!(g.step_world(60, false), Stepped::Ran));
    assert_eq!(g.sim.now(), now.plus(60));
    assert!(matches!(g.step_world(0, false), Stepped::Stood));
    assert_eq!(g.sim.now(), now.plus(60));
}

#[test]
fn the_hash_sees_the_climb_the_tasks_taken_and_the_chain() {
    let mut g = Game::new(&Params::default());
    let mut before = g.hash();
    let mut moved = |g: &Game, what: &str| {
        let now = g.hash();
        assert_ne!(now, before, "{what}");
        before = now;
    };
    g.climbed = true;
    moved(&g, "climbed");
    g.took.push(crate::tasks::Took { task: 1, wage: 2, gave_back: false });
    moved(&g, "a task taken");
    g.took[0].gave_back = true;
    moved(&g, "a task given back");
    g.chain = town::chain::Chain::new(&g.soc, Default::default());
    assert!(g.chain.is_some(), "a town with a leader");
    moved(&g, "the chain");
}
