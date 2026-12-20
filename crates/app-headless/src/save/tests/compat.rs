//! The option lines of the shared replay header, and a save of the engine before the current one.

use town::features::Organic;

use super::*;
use crate::leader_run;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::{option_key, Features, ENGINE};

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

#[test]
fn pre_steal_checkpoint_replays_and_upgrades_without_relaxing_current_checks() {
    // Captured on e9795c0, seed 1, full profile, visitor in the inn.
    let old = Save::decode(r#"UKNOWN-SAVE-1
engine=headless-2
minds=town-net-2/P64/bandit/max20/hash5f0d4652
world=c4ec30862ba436f0
seed=1
size=96
people=30
scenario=town
will=net
learn=bandit
affect=on
living=on
group=off
visitor=on
speech=organic
memory=on
nested=on
organic=overhear,episodes,turns,native-vocab,idiolect,ladder,repair,deceit,presume,infer,wide-memory,focus,listening,synonyms,memory,grammar,intent,canon,norms,learning,basis,worldgraph,peel
leader=neurotic
at=5227440
state=d15f3e9459a8e218
ledger=8ae1b0edd9fa3a10
terrain=f6b6ab59a44b02f4
events=78:01b3d46211a7234b
inputs=3
in	5227200	goto	inn
in	5227260	say		How much is bread?
in	5227320	say		I'll take the bread.
end 06d34979f316b89c
"#).unwrap();
    let upgraded = resume(&old, false).unwrap().save();
    assert_eq!(upgraded.engine, ENGINE);
    assert_ne!(upgraded.state, old.state);
    // 3082f3d already spoke Steal while still writing headless-2. Both states re-derived on 2026-12-20,
    // when the replies to these lines changed (decision 307); the layouts are the same.
    let mut transitional = old.clone();
    transitional.state = 0xee8e2ea8e3aa310b;
    assert_eq!(resume(&transitional, false).unwrap().save().encode(), upgraded.encode());
    assert_eq!(upgraded.ledger, old.ledger);
    assert_eq!(upgraded.events, old.events);
    let decoded = Save::decode(&upgraded.encode()).unwrap();
    assert_eq!(resume(&decoded, false).unwrap().save().encode(), upgraded.encode());
    let mut bad = old.clone();
    bad.state ^= 1;
    assert!(matches!(resume(&bad, false), Err(e) if e.contains("state hash mismatch")));
    bad = old.clone();
    bad.engine = ENGINE.to_string();
    assert!(matches!(resume(&bad, false), Err(e) if e.contains("state hash mismatch")));
    bad = old;
    bad.ledger ^= 1;
    assert!(matches!(resume(&bad, false), Err(e) if e.contains("ledger digest mismatch")));
}
