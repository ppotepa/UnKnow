//! A headless drawing benchmark: `cargo test -p app-game --release draw_bench -- --ignored --nocapture`.
//! It draws the street of seed 1 at 960x540 and prints the mean time of a whole frame.

use crate::game::Game;

#[test]
#[ignore]
fn draw_bench() {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    g.sim.advance(9 * 3600);
    let mut frame = platform::Frame::new(960, 540);
    for round in 0..3 {
        let t = std::time::Instant::now();
        let n = 300;
        for i in 0..n {
            g.anim = round * 1000 + i;
            crate::view::frame(&mut frame, &mut g);
        }
        println!("draw_bench: {} frames, {:.1} us a frame", n, t.elapsed().as_secs_f64() * 1e6 / n as f64);
    }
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
