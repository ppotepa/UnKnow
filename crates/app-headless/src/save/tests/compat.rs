//! The option lines of the shared replay header.

use town::features::Organic;

use super::*;
use crate::leader_run;
use crate::save::{option_key, Features};

#[test]
fn feature_options_round_trip_from_the_shared_replay_header() {
    let mut options = opts("net", "bandit", true, false);
    options.features = Features {
        memory: true, nested: true, organic: Organic::parse("grammar,intent,memory").unwrap(),
        leader: Some(leader_run::Kind::Neurotic), leader_change: Some(2), council: Some(4),
        state: true, collective: true, attention: true, person_reward: true, no_talk: true,
    };
    let lines = options.lines(Scenario::Town, &[]);
    let pairs = lines.iter().map(|line| line.split_once('=').unwrap()).collect();
    assert!(lines.iter().all(|line| option_key(line.split_once('=').unwrap().0)));
    assert!(!option_key("state"), "the final state digest has its own field");
    assert_eq!(Options::from_pairs(&pairs).unwrap().0, options);
}
