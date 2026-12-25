//! The developer's speeds (speeds.rs): the defaults are today's behaviour, the keys work only with
//! `--dev`, each rate is its own setting, and the simulation at zero stops the world but not drawing.

use crate::figures::action_of;
use crate::game::Game;
use crate::speeds::Rate;
use art::people::Action;
use kernel::{PersonId, Unit};
use platform::Key;
use world::{Params, Pos, Tempo, Tension};

/// The default run with the current world and speech rules. The historical
/// digest and its controlled replay are recorded in the architecture plan.
const BASE_HASH: u64 = 0xeb97_6b92_5f0a_ed78;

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

/// A new game of the demo town whose clock runs at `time_scale`.
fn scaled(time_scale: u16) -> Game {
    Game::new(&Params { seed: 1, size: 44, people: 16, tempo: Tempo { time_scale, ..Tempo::DEFAULT }, ..Params::default() })
}

/// The game seconds that `steps` steps hand the town.
fn lived(g: &mut Game, steps: u32) -> u64 {
    let start = g.sim.now();
    for _ in 0..steps {
        g.step();
    }
    g.sim.now().0 - start.0
}

#[test]
fn the_town_gets_the_time_scale_in_game_seconds_each_second() {
    let mut even = scaled(60);
    for step in 0..120 {
        assert_eq!(lived(&mut even, 1), 1, "step {step}");
    }
    assert_eq!(lived(&mut scaled(24), 60), 24);
    assert_eq!(lived(&mut scaled(90), 60), 90);
    let mut fast = scaled(24);
    fast.pace = 60;
    assert_eq!(lived(&mut fast, 60), 24 * 60);
}

#[test]
fn a_step_with_no_whole_second_still_counts_the_frame_and_ends_what_ran_out() {
    let mut g = scaled(24);
    let (now, age) = (g.sim.now(), g.age);
    g.bubbles.push(crate::game::Bubble { who: g.player, text: "gone".to_string(), until: age + 1 });
    g.step();
    assert_eq!(g.sim.now(), now, "24 sixtieths are no second yet");
    assert_eq!(g.clock_owed, 24);
    assert_eq!(g.age, age + 1);
    assert!(g.bubbles.iter().all(|b| b.text != "gone"));
}

#[test]
fn the_time_scale_is_read_from_the_command_line_and_kept_in_range() {
    let of = |words: &[&str]| crate::options::time_scale_of(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>());
    assert_eq!(of(&[]), Tempo::DEFAULT.time_scale);
    assert_eq!(of(&["--time-scale", "24"]), 24);
    assert_eq!(of(&["--time-scale", "0"]), 1);
    assert_eq!(of(&["--time-scale", "100000"]), 3600);
}

/// The north-west tile of free ground five tiles wide and three deep.
fn open_ground(g: &Game) -> Pos {
    let n = g.sim.world().map.size();
    (0..n - 3)
        .flat_map(|y| (0..n - 5).map(move |x| Pos::new(x, y)))
        .find(|p| (0..3).all(|dy| (0..5).all(|dx| g.standable(Pos::new(p.x + dx, p.y + dy)))))
        .expect("open ground")
}

/// The units passed along each axis in 60 steps from open ground with `keys` held.
fn covered(keys: &[Key], run: bool) -> (i32, i32) {
    let mut g = scaled(60);
    let at = open_ground(&g);
    g.stand_on(at);
    g.set_running(run);
    let (x, y) = (g.x, g.y);
    for &key in keys {
        g.key(key, true);
    }
    for _ in 0..60 {
        g.step();
    }
    (g.x - x, g.y - y)
}

#[test]
fn a_second_of_walking_or_running_passes_the_tempos_way_and_two_keys_are_no_faster() {
    assert_eq!(covered(&[Key::WalkRight], false), (480, 0));
    assert_eq!(covered(&[Key::WalkRight], true), (960, 0));
    let (dx, dy) = covered(&[Key::WalkRight, Key::WalkDown], false);
    let way = dx * dx + dy * dy;
    // Within 8 percent of 480 units, compared by squares.
    assert!((442 * 442..=518 * 518).contains(&way), "{dx} {dy}");
}

#[test]
fn a_villager_who_hurries_is_shown_running() {
    let mut g = scaled(60);
    let fear = Unit(u16::MAX);
    g.sim.set_mood(Tension { anxiety: fear, irritability: fear, suspicion: fear });
    g.sim.advance(3600);
    let who = (0..g.sim.bodies().len() as u32)
        .map(PersonId)
        .find(|&p| g.sim.hurries(p))
        .expect("someone hurries in a frightened town");
    assert_eq!(action_of(&g, who, true), Action::Run);
}
