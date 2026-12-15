//! The developer's speeds (speeds.rs): the defaults are today's behaviour, the keys work only with
//! `--dev`, each rate is its own setting, and the simulation at zero stops the world but not drawing.

use crate::game::Game;
use crate::speeds::Rate;

/// The state hash of the default run in `defaults_are_todays_behaviour`, taken on the commit before the speeds existed (96a434b).
const BASE_HASH: u64 = 37_072_667_121_853_423;

fn session(extra: &[&str]) -> Game {
    let mut args = vec!["--seed".to_string(), "1".to_string()];
    args.extend(extra.iter().map(|s| s.to_string()));
    crate::session(&crate::parse_options(&args), false)
}

/// The walk and the wait of the default run: the same keys and frames on every run.
const SCRIPT: &str = "D:40,S:20,Wait:300,A:30,Shift+D:30,Wait:200";

#[test]
fn defaults_are_todays_behaviour() {
    let mut g = session(&[]);
    crate::feed(&mut g, SCRIPT);
    for _ in 0..600 {
        g.step();
    }
    assert_eq!(g.hash(), BASE_HASH, "the default run's state hash moved (actual {:#x})", g.hash());
}

#[test]
fn simulation_speed_zero_stops_the_world_but_not_drawing() {
    let mut g = session(&["--dev"]);
    let now = g.sim.now();
    let people: Vec<_> = g.sim.bodies().iter().map(|b| (b.x, b.y)).collect();
    g.set_speed(Rate::Simulation, 0);
    for _ in 0..300 {
        g.step();
    }
    assert_eq!(g.sim.now(), now, "the clock stands at zero");
    let after: Vec<_> = g.sim.bodies().iter().map(|b| (b.x, b.y)).collect();
    assert_eq!(people, after, "nobody moves while the simulation is at zero");
    // The frame still draws, and the player still walks.
    let mut frame = platform::Frame::new(960, 540);
    crate::view::frame(&mut frame, &mut g);
    let start = (g.x, g.y);
    crate::feed(&mut g, "D:20");
    assert_ne!((g.x, g.y), start, "the player walks with the world stopped");
}

#[test]
fn developer_keys_do_nothing_without_the_flag() {
    let mut g = session(&[]);
    let before = g.speeds();
    for c in ['5', '6', '7', '8', '0'] {
        assert!(!g.developer_key(c), "key {c} is taken without --dev");
    }
    assert_eq!(g.speeds(), before);
    assert!(!g.developer_view());
    assert!(!g.dev());
}

#[test]
fn each_rate_is_separate() {
    let mut g = session(&["--dev"]);
    assert!(g.dev());
    let start = g.speeds();
    for rate in Rate::ALL {
        let mut other = session(&["--dev"]);
        other.cycle_speed(rate);
        assert_ne!(other.speeds(), start, "{rate:?} did not change");
        for changed in Rate::ALL {
            if changed != rate {
                assert_eq!(other.speed_of(changed), start.of(changed), "{rate:?} also changed {changed:?}");
            }
        }
    }
    // The keys each change their own rate.
    g.developer_key('8');
    assert_ne!(g.speed_of(Rate::Simulation), start.of(Rate::Simulation));
    assert_eq!(g.speed_of(Rate::Player), start.of(Rate::Player));
    assert_eq!(g.speed_of(Rate::Animation), start.of(Rate::Animation));
    assert_eq!(g.speed_of(Rate::Drawing), start.of(Rate::Drawing));
}
