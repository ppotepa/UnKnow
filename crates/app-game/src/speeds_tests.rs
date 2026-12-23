//! The developer's speeds (speeds.rs): the defaults are today's behaviour, the keys work only with
//! `--dev`, each rate is its own setting, and the simulation at zero stops the world but not drawing.

use crate::game::Game;
use crate::speeds::Rate;

/// The default run with the current world and speech rules. The historical
/// digest and its controlled replay are recorded in the architecture plan.
const BASE_HASH: u64 = 0xd7cd_7f6d_b6fc_f8b7;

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

#[test]
fn fast_time_speeds_the_world_and_leaves_the_walk_at_once() {
    // The same walk to the right at the ordinary rate and at fast time (F4): the player's steps are
    // the same, and the world's time runs far faster.
    let walk = |pace: u32| {
        let mut g = session(&[]);
        g.pace = pace;
        let (x0, y0, t0) = (g.x, g.y, g.sim.now());
        g.key(platform::Key::WalkRight, true);
        for _ in 0..20 {
            g.step();
        }
        g.key(platform::Key::WalkRight, false);
        ((g.x - x0, g.y - y0), g.sim.now().0 - t0.0)
    };
    let (slow, fast) = (walk(1), walk(60));
    assert!(slow.0 .0 != 0, "the walk must move the player to mean anything");
    assert_eq!(slow.0, fast.0, "fast time (F4) must not change the player's walk");
    assert!(fast.1 > slow.1 * 10, "fast time must speed the world: {} against {}", fast.1, slow.1);
}

#[test]
fn the_town_overlay_is_for_the_developer_only() {
    // F2 turns the overlay on and off under `--dev`; without it the key does nothing.
    let mut plain = session(&[]);
    assert!(!plain.overlay);
    plain.key(platform::Key::Dev2, true);
    plain.key(platform::Key::Dev2, false);
    assert!(!plain.overlay, "F2 must do nothing without --dev");
    let mut dev = session(&["--dev"]);
    assert!(dev.overlay);
    dev.key(platform::Key::Dev2, true);
    dev.key(platform::Key::Dev2, false);
    assert!(!dev.overlay, "F2 turns the overlay off under --dev");
}
