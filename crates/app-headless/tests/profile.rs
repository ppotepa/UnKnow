//! Profiles (`--profile`, docs/profiles.md): `dev` is the behaviour from before profiles, `full` is the
//! complete game and is pinned (`golden/profile-full.txt`), an option given by hand beats the profile,
//! a wrong name says which are valid. The tests run the headless binary, as `shortage.rs` does.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_uknown-headless")).args(args).output().expect("the headless binary runs")
}

fn stdout_of(args: &[&str]) -> String {
    let out = run(args);
    assert!(out.status.success(), "{args:?} exited with {:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout).expect("UTF-8")
}

/// Runs each argument list at once, one thread each, and returns the outputs in order.
fn run_all(lists: Vec<Vec<String>>) -> Vec<String> {
    std::thread::scope(|s| {
        let handles: Vec<_> = lists.iter().map(|l| s.spawn(move || stdout_of(&l.iter().map(String::as_str).collect::<Vec<_>>()))).collect();
        handles.into_iter().map(|h| h.join().expect("a run")).collect()
    })
}

fn seed_args(seed: u64, more: &[&str]) -> Vec<String> {
    ["--seed".to_string(), seed.to_string(), "--days".into(), "10".into()].into_iter().chain(more.iter().map(|s| s.to_string())).collect()
}

fn line_value<'a>(text: &'a str, prefix: &str) -> &'a str {
    text.lines().find_map(|l| l.strip_prefix(prefix)).unwrap_or_else(|| panic!("no line starting {prefix:?}"))
}

fn hungry_median(text: &str) -> u32 {
    let mut v: Vec<u32> = text.lines().filter_map(|l| l.trim_start().strip_prefix("hungry ")).filter_map(|r| r.split_whitespace().next()?.parse().ok()).collect();
    assert!(!v.is_empty(), "the living world prints hungry lines");
    v.sort_unstable();
    v[v.len() / 2]
}

#[test]
fn profile_dev_is_a_run_with_no_option_on_seeds_one_to_three() {
    let lists: Vec<Vec<String>> = (1..=3).flat_map(|s| [seed_args(s, &[]), seed_args(s, &["--profile", "dev"])]).collect();
    let outs = run_all(lists);
    for (i, pair) in outs.chunks(2).enumerate() {
        assert_eq!(pair[0], pair[1], "seed {}: --profile dev changes nothing", i + 1);
    }
}

#[test]
fn full_is_pinned_deterministic_and_the_books_balance() {
    let lists: Vec<Vec<String>> = (1..=3).map(|s| seed_args(s, &["--profile", "full", "--speech-metrics"])).chain([seed_args(1, &["--profile", "full", "--speech-metrics"])]).collect();
    let outs = run_all(lists);
    assert_eq!(outs[0], outs[3], "a full run is the same twice");
    let mut golden = String::from("--profile full, 10 days, seeds 1 to 3: state hash, lines said (organic), hungry median over the days\n");
    for (i, out) in outs.iter().take(3).enumerate() {
        assert!(out.contains("living: reconcile ok"), "seed {}: the ledger reconciles", i + 1);
        let lines = line_value(out, "speech-metrics residents=").split("lines=").nth(1).expect("lines=").trim();
        golden.push_str(&format!("seed {} hash {} lines {} hungry-median {}\n", i + 1, line_value(out, "state hash "), lines, hungry_median(out)));
    }
    golden::check("profile-full", &golden);
}

#[test]
fn an_option_given_by_hand_beats_the_profile() {
    let full = stdout_of(&["--seed", "1", "--days", "2", "--profile", "full"]);
    assert!(full.contains("minds decisions"), "full chooses with the net");
    let hand = stdout_of(&["--seed", "1", "--days", "2", "--profile", "full", "--will", "rules"]);
    assert!(!hand.contains("minds decisions"), "--will rules beats the profile's net");
    assert!(hand.contains("living: reconcile ok"), "the rest of the profile stays");
}

#[test]
fn a_wrong_profile_name_lists_the_valid_ones() {
    let out = run(&["--seed", "1", "--days", "1", "--profile", "fast"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown --profile fast; use full, dev, dev-talk, dev-economy, dev-leader, dev-mind, dev-fast"), "{err}");
}
