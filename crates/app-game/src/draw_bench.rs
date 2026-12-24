//! Headless benchmarks: `cargo test -p app-game --release draw_bench -- --ignored --nocapture`. `draw_bench` draws
//! the world at a tile of 64 for a screen of 1920x1080 (an interface of 960x540, the world twice as fine) and prints
//! the median time of a frame and of its parts.

use std::time::Instant;

use crate::game::Game;
use crate::room::Room;
use crate::screen::{Screen, TABLE};

/// Frames drawn before the timing, so that the pictures of the scene are kept; and frames timed.
const WARM: u64 = 60;
const FRAMES: u64 = 80;
const HOUR: u32 = 3600;

/// A town at `hour` o'clock of its first day.
fn town(hour: u32) -> Game {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 64);
    let now = (g.sim.now().0 % kernel::GameTime::DAY) as u32;
    g.sim.advance((hour * HOUR + kernel::GameTime::DAY as u32 - now) % kernel::GameTime::DAY as u32);
    g.screen = Screen::from_table_at(TABLE, 960, 540).expect("the table").finer(2);
    g
}

/// A town in the first rain by day, hour after hour from its first noon.
fn rain() -> Game {
    let mut g = town(12);
    for _ in 0..2000 {
        if g.sim.weather() == sim::weather::Weather::Rain && (8..18).contains(&g.sim.now().hour()) {
            return g;
        }
        g.sim.advance(HOUR);
    }
    panic!("no rain by day in 2000 hours");
}

/// The tavern's room at 20:00, the player one step in from its door.
fn tavern() -> Game {
    let mut g = town(20);
    let id = g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id).expect("a tavern");
    let room = Room::lay(g.sim.world(), id);
    (g.x, g.y) = (room.door * g.tile + g.tile / 2, (room.h - 2) * g.tile + g.tile * 3 / 4);
    g.room = Some(room);
    g
}

/// The median of some times, in milliseconds.
fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

/// Draws the frames of a scene and prints the median of the whole frame and of its parts: the scene (with its shadows
/// and cover), the light (the light map and the light laid on the world), the interface and the finish.
fn time(name: &str, mut g: Game) {
    let mut frame = platform::Frame::new(960, 540);
    for k in 0..WARM {
        g.anim = k;
        crate::view::frame(&mut frame, &mut g);
    }
    let mut parts: [Vec<f64>; 5] = Default::default();
    for k in 0..FRAMES {
        g.anim = WARM + k;
        let start = Instant::now();
        crate::view::frame(&mut frame, &mut g);
        let whole = start.elapsed();
        let [map_in, map_out, light_in, light_out, finish_in, finish_out] = crate::view::sources::frame_marks();
        let map = map_out - map_in;
        let times = [whole, light_in - start - map, map + (light_out - light_in), finish_in - light_out, finish_out - finish_in];
        for (list, time) in parts.iter_mut().zip(times) {
            list.push(time.as_secs_f64() * 1e3);
        }
    }
    let [whole, scene, light, interface, finish] = parts.map(median);
    println!("draw_bench {name}: frame {whole:.2} ms (scene {scene:.2}, light {light:.2}, interface {interface:.2}, finish {finish:.2})");
}

#[test]
#[ignore]
fn draw_bench() {
    time("noon", town(12));
    time("22:00", town(22));
    time("rain", rain());
    time("tavern", tavern());
}

/// One game step, timed with the game as it was (`dev`) and with the full profile's options
/// (`cargo test -p app-game --release step_bench -- --ignored --nocapture`).
#[test]
#[ignore]
fn step_bench() {
    use crate::{parse_options, session_with};
    let words = |l: &[&str]| l.iter().map(|a| a.to_string()).collect::<Vec<_>>();
    for (name, list) in [("dev", words(&[])), ("full", crate::launch_args(&words(&["--profile", "full"])).unwrap()), ("dev", words(&[])), ("full", crate::launch_args(&words(&["--profile", "full"])).unwrap())] {
        let o = parse_options(&list);
        let mut g = session_with(&o, false, Some(town::organic::SpeechMode::Organic));
        // The session reads the process's arguments for the research options: apply the profile's by hand.
        if name == "full" {
            crate::research_options(&list).unwrap().apply(&mut g, 1);
            g.life.set_nested(true);
            g.soc.minds.enable_lore();
            g.enable_attention();
        }
        for _ in 0..3000 { g.step(); }
        let mut times = Vec::new();
        let n = 20_000;
        for _ in 0..n {
            let s = std::time::Instant::now();
            g.step();
            times.push(s.elapsed().as_micros());
        }
        let mean = times.iter().sum::<u128>() as f64 / n as f64;
        times.sort_unstable();
        println!("step_bench {name}: {n} steps, mean {mean:.1} us, median {} us, p99 {} us, worst {} us", times[n / 2], times[n * 99 / 100], times[n - 1]);
    }
}
