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

/// The options a profile gives the headless binary, as pairs of name and value, before any run is compared.
fn headless_flags(name: &str, given: &[&str]) -> Vec<(String, Option<String>)> {
    let given: Vec<String> = given.iter().map(|s| s.to_string()).collect();
    let args = town::profile::expand(&[vec!["--profile".to_string(), name.to_string()], given].concat(), "dev", town::profile::Binary::Headless).expect("a known profile");
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    for a in args {
        if a.starts_with("--") {
            out.push((a, None));
        } else if let Some(last) = out.last_mut() {
            last.1 = Some(a);
        }
    }
    out
}

/// What each profile switches on is asserted first, so that a changed profile is told apart from a parser or speech regression.
#[test]
fn each_profile_gives_the_headless_binary_exactly_its_effective_flags() {
    let full = headless_flags("full", &[]);
    let value = |flags: &[(String, Option<String>)], name: &str| flags.iter().find(|f| f.0 == name).map(|f| f.1.clone());
    for (name, want) in [("--living", "on"), ("--speech", "organic"), ("--affect", "on"), ("--will", "net"), ("--learn", "bandit"), ("--memory", "on"), ("--nested", "on"), ("--leader", "neurotic"), ("--organic", "all")] {
        assert_eq!(value(&full, name), Some(Some(want.to_string())), "full gives {name} {want}");
    }
    assert_eq!(value(&full, "--attention"), None, "--attention is the game's only: the headless run has no player");
    assert!(headless_flags("dev", &[]).is_empty(), "dev adds nothing");
    assert_eq!(value(&headless_flags("dev-talk", &[]), "--speech-metrics"), Some(None), "a switch without a value is given without one");
    // Each profile lists its flags once, whatever the binary: no name twice, and every name is a long option.
    for p in town::profile::PROFILES {
        let flags = headless_flags(p.name, &[]);
        let mut names: Vec<&str> = flags.iter().map(|f| f.0.as_str()).collect();
        let before = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), before, "{} lists an option twice: {flags:?}", p.name);
    }
    // An option given by hand replaces the profile's own and is given once.
    let by_hand = headless_flags("full", &["--will", "rules"]);
    assert_eq!(by_hand.iter().filter(|f| f.0 == "--will").count(), 1);
    assert_eq!(value(&by_hand, "--will"), Some(Some("rules".to_string())));
    assert_eq!(value(&by_hand, "--memory"), Some(Some("on".to_string())), "the rest of the profile stays");
}

#[test]
fn slow_full_is_pinned_deterministic_and_the_books_balance() {
    let mut golden = String::from("--profile full, 10 days, seeds 1 to 3: state hash, lines said (organic), hungry median over the days\n");
    let lists: Vec<Vec<String>> = (1..=3).flat_map(|s| {
        let args = seed_args(s, &["--profile", "full", "--speech-metrics"]);
        [args.clone(), args]
    }).collect();
    let outs = run_all(lists);
    for seed in 1..=3u64 {
        let i = (seed as usize - 1) * 2;
        let out = &outs[i];
        assert_eq!(*out, outs[i + 1], "seed {seed}: the full run is the same twice");
        assert!(out.contains("living: reconcile ok"), "seed {seed}: the ledger reconciles");
        let hunger = hungry_median(&out);
        assert_eq!(hunger, 0, "seed {seed}: median daily hunger");
        let lines = line_value(&out, "speech-metrics residents=").split("lines=").nth(1).expect("lines=").trim();
        golden.push_str(&format!("seed {seed} hash {} lines {lines} hungry-median {hunger}\n", line_value(&out, "state hash ")));
    }
    golden::check("profile-full", &golden);
}

#[test]
fn an_option_given_by_hand_beats_the_profile() {
    let small = |more: &[&str]| [&["--seed", "1", "--size", "44", "--people", "16", "--days", "1", "--profile", "full"], more].concat().iter().map(|a| a.to_string()).collect::<Vec<_>>();
    let [full, hand] = &run_all(vec![small(&[]), small(&["--will", "rules"])])[..] else { panic!("two runs") };
    assert!(full.contains("minds decisions"), "full chooses with the net");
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

#[test]
fn resuming_a_save_keeps_the_ordinary_cli_state_and_ledger_at_the_same_endpoint() {
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("uknown-headless-parity-{}-{nonce}", std::process::id()));
    std::fs::create_dir(&dir).expect("a private save directory");
    for profile in ["dev", "full"] {
        let options = ["--seed", "1", "--size", "44", "--people", "16", "--profile", profile, "--living", "on"];
        let straight = stdout_of(&[&options[..], &["--days", "1"]].concat());
        let save = dir.join(format!("{profile}.save"));
        let path = save.to_str().expect("a UTF-8 test path");
        stdout_of(&[&options[..], &["--save-at", "0:12:00", path]].concat());
        let resumed = stdout_of(&["--resume", path, "--days", "1"]);
        std::fs::remove_file(save).expect("remove the fixture save");
        assert_eq!(line_value(&resumed, "state hash "), line_value(&straight, "state hash "), "{profile}");
        assert_eq!(line_value(&straight, "living: reconcile "), "ok");
        assert_eq!(line_value(&resumed, "living: reconcile "), "ok");
    }
    std::fs::remove_dir(dir).expect("remove the fixture directory");
}
