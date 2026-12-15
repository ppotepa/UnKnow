//! Packet 2S8 (a shortage is felt), the paired control: with `--without food` the town's talk,
//! mood and requests differ from the plain run, in the documented direction and by at least the
//! margins below. The test runs the headless binary, as `scripts/measure-2S9.ps1` does, and reads
//! the daily rows, the `hungry` lines and the `request` share of the speech metrics.
//!
//! Slow: the two seeds of both arms take about 16 minutes in release, since the shortage arm
//! speaks far more often than the control, so the test is ignored by default. Run it in release:
//!     cargo test --release -p app-headless --test shortage -- --ignored

use std::process::Command;

const DAYS: u32 = 30;
const SEEDS: [u64; 2] = [1, 2];

// Measured on main e5220ad, 30 days, seeds 1 to 5 (docs/measures/2S9.md, section 2S8). Per seed the
// shortage arm talks 1.8 to 4.4 a day less, its mood is 0.7 to 1.6 points higher, and its request
// share is 258 to 310 per mille higher. The margins sit under the smallest of those differences.
const TALK_MARGIN: f64 = 1.0;
const MOOD_MARGIN: f64 = 0.5;
const REQUEST_MARGIN: u32 = 150;

#[derive(Debug)]
struct Measures {
    /// Mean of the daily talk count (not heated talks).
    talks: f64,
    /// Mean of the daily mood level, in percent.
    mood: f64,
    /// The `request` class of organic lines, per mille.
    requests: u32,
    /// Days on which at least one person is hungry at the end of the day.
    hungry_days: usize,
}

fn run(seed: u64, without_food: bool) -> Measures {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_uknown-headless"));
    cmd.args(["--seed", &seed.to_string(), "--days", &DAYS.to_string(), "--living", "on", "--speech", "organic", "--speech-metrics"]);
    if without_food {
        cmd.args(["--without", "food"]);
    }
    let out = cmd.output().expect("the headless binary runs");
    assert!(out.status.success(), "seed {seed} (without food: {without_food}) exited with {:?}", out.status);
    parse(&String::from_utf8(out.stdout).expect("the output is UTF-8"), seed, without_food, DAYS)
}

/// Reads one run's output. A daily row has twelve fields: the day, four percentages (the fourth is the
/// level), the talks, quarrels, incidents, tellings, attacks and two counts of people outdoors.
fn parse(text: &str, seed: u64, without_food: bool, days: u32) -> Measures {
    let arm = if without_food { "without food" } else { "control" };
    let (mut talks, mut levels, mut hungry) = (Vec::new(), Vec::new(), Vec::new());
    let mut requests = None;
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() == 12 && f[0].parse::<u32>().is_ok() && f[4].ends_with('%') {
            talks.push(f[5].parse::<f64>().expect("talks is a number"));
            levels.push(f[4].trim_end_matches('%').parse::<f64>().expect("level is a percentage"));
        } else if let Some(rest) = line.trim_start().strip_prefix("hungry ") {
            hungry.push(rest.split_whitespace().next().and_then(|n| n.parse::<u32>().ok()).expect("hungry count"));
        } else if let Some(list) = line.strip_prefix("speech-metrics kind_share_pm=") {
            requests = list.split(',').find_map(|k| k.strip_prefix("request:")).and_then(|v| v.parse::<u32>().ok());
        }
    }
    assert_eq!(talks.len(), days as usize, "seed {seed} {arm}: one daily row per day");
    assert_eq!(hungry.len(), days as usize, "seed {seed} {arm}: one hungry line per day");
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    Measures {
        talks: mean(&talks),
        mood: mean(&levels),
        requests: requests.unwrap_or_else(|| panic!("seed {seed} {arm}: no request share")),
        hungry_days: hungry.iter().filter(|&&n| n > 0).count(),
    }
}

#[test]
#[ignore = "slow: about 16 minutes in release for seeds 1 and 2; run with cargo test --release -p app-headless --test shortage -- --ignored"]
fn without_food_differs_from_the_control_slow() {
    for seed in SEEDS {
        let (control, short) = std::thread::scope(|s| {
            let c = s.spawn(move || run(seed, false));
            let f = s.spawn(move || run(seed, true));
            (c.join().expect("control run"), f.join().expect("shortage run"))
        });
        assert_eq!(control.hungry_days, 0, "seed {seed}: the control has nobody hungry: {control:?}");
        assert!(short.hungry_days >= 20, "seed {seed}: the shortage arm starves the town: {short:?}");
        assert!(short.talks + TALK_MARGIN <= control.talks, "seed {seed}: talk lower by {TALK_MARGIN} a day: {control:?} against {short:?}");
        assert!(short.mood >= control.mood + MOOD_MARGIN, "seed {seed}: mood higher by {MOOD_MARGIN} points: {control:?} against {short:?}");
        assert!(short.requests >= control.requests + REQUEST_MARGIN, "seed {seed}: requests higher by {REQUEST_MARGIN} per mille: {control:?} against {short:?}");
    }
}

#[test]
fn the_reader_takes_the_three_measures_from_the_output() {
    let text = "day  anxiety irritab suspicion  level  talks quarrels incidents tellings attacks  out-noon out-19:30\n\
                  1  10% 20% 30%  40%  12 3 0 1 0  5 6\n\
                       stores 3 strain 1% trouble false\n\
                       hungry 0 of 30\n\
                  2  10% 20% 30%  50%  10 4 0 1 0  5 6\n\
                       hungry 17 of 30\n\
                speech-metrics kind_share_pm=greeting:297,request:345,offer:0\n";
    let m = parse(text, 1, true, 2);
    assert_eq!((m.talks, m.mood, m.requests, m.hungry_days), (11.0, 45.0, 345, 1));
}
