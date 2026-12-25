//! The frame bench (decision 347): with `--shot FILE --bench OUT`, before the picture is written the game plays
//! `--bench-frames` frames (600 by default) as it does at 30 frames a second, two steps and one drawing each, and
//! writes the median and the 95th percentile of the steps, the drawing and the whole frame, in microseconds, to OUT.
//! After those come the parts of the drawing (`view::span`), slowest first: `part NAME mean_us N calls_per_frame X`,
//! the time a part takes in a frame on the mean. A part holds the parts called inside it (`paint`, `over_world`).
//! A measure only: it reads the wall clock in the game binary, never in the simulation, and changes no state but the
//! frames played.

use crate::game::Game;
use platform::Frame;
use std::time::Instant;

/// The value after `name` on the command line.
fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

/// Plays the frames and writes the figures when `--bench` names a file; false when writing failed.
pub(crate) fn run(args: &[String], game: &mut Game, frame: &mut Frame) -> bool {
    let Some(out) = arg(args, "--bench") else { return true };
    let n: usize = arg(args, "--bench-frames").and_then(|v| v.parse().ok()).unwrap_or(600).max(1);
    let (mut steps, mut draws, mut whole) = (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n));
    // With UKNOWN_BENCH_FRAMES set to a file, every frame is also written there: its index, the game minute
    // it shows, and the time of its drawing and of its two steps, in microseconds.
    let dump = std::env::var_os("UKNOWN_BENCH_FRAMES");
    let mut trace = String::new();
    crate::view::time_parts(true);
    for i in 0..n {
        let from = Instant::now();
        game.step();
        game.step();
        let stepped = Instant::now();
        crate::draw_frame(frame, game);
        let drawn = Instant::now();
        steps.push(((stepped - from).as_micros() / 2) as u64);
        draws.push((drawn - stepped).as_micros() as u64);
        whole.push((drawn - from).as_micros() as u64);
        if dump.is_some() {
            let now = game.sim.now();
            let minute = now.hour() * 60 + now.minute();
            trace.push_str(&format!("{i} {minute} {} {}\n", (drawn - stepped).as_micros(), (stepped - from).as_micros() / 2));
        }
    }
    crate::view::time_parts(false);
    if let Some(path) = dump {
        let _ = std::fs::write(path, trace);
    }
    let line = |name: &str, v: &mut Vec<u64>| {
        v.sort_unstable();
        format!("{name} median {} p95 {} max {}\n", v[v.len() / 2], v[(v.len() * 95 / 100).min(v.len() - 1)], v[v.len() - 1])
    };
    let mut text = format!("frames {n} at 30 fps (two steps, one drawing)\n{}{}{}", line("step_us", &mut steps), line("draw_us", &mut draws), line("frame_us", &mut whole));
    let mut parts = crate::view::parts();
    parts.sort_by_key(|&(_, us, _)| std::cmp::Reverse(us));
    for (name, us, calls) in parts {
        text.push_str(&format!("part {name} mean_us {} calls_per_frame {:.2}\n", us / n as u64, calls as f64 / n as f64));
    }
    std::fs::write(out, text).is_ok()
}
