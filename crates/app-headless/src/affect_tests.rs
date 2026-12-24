use super::*;

#[test]
fn nearest_rank_percentiles() {
    assert_eq!(percentile(&[], 50), 0);
    assert_eq!(percentile(&[7], 50), 7);
    assert_eq!(percentile(&[7], 99), 7);
    let ten: Vec<u64> = (1..=10).collect();
    assert_eq!((percentile(&ten, 50), percentile(&ten, 95), percentile(&ten, 99), percentile(&ten, 100)), (5, 10, 10, 10));
    let hundred: Vec<u64> = (1..=100).collect();
    assert_eq!((percentile(&hundred, 50), percentile(&hundred, 95), percentile(&hundred, 99)), (50, 95, 99));
    assert_eq!(percentile(&[1, 2], 50), 1);
}

#[test]
fn samples_stay_bounded_and_keep_exact_totals() {
    let mut s = Samples::default();
    for i in 0..(Samples::CAP as u64 * 2 + 10) { s.push(i % 1000); }
    assert!(s.kept.len() <= Samples::CAP);
    assert_eq!(s.seen, Samples::CAP as u64 * 2 + 10);
    assert_eq!(s.max_us, 999);
    assert!(s.line("x").starts_with("timing unit=x n=400010 "));
}

#[test]
fn timing_does_not_change_the_state_hash() {
    let hash = |timed: bool| {
        let mut town = Town::new(&Params { seed: 2, ..Params::default() }, Journal::off(), None);
        if timed { town.enable_timing(); }
        town.run_days(3);
        if timed {
            let t = town.timing.as_ref().unwrap();
            assert_eq!(t.minutes.seen, 3 * 1440);
            assert_eq!(t.mornings.seen, 3);
        }
        town.hash()
    };
    assert_eq!(hash(false), hash(true));
}

fn run(seed: u64, affect: bool) -> u64 {
    let params = Params { seed, ..Params::default() };
    let mut town = Town::new(&params, Journal::off(), None);
    if affect {
        town.enable_affect();
    }
    town.run_days(3);
    town.hash()
}

#[test]
fn the_option_reads_off_and_on_and_nothing_else() {
    assert!(!affect_flag(None).unwrap() && !affect_flag(Some("off")).unwrap());
    assert!(affect_flag(Some("on")).unwrap());
    assert!(affect_flag(Some("maybe")).is_err());
    // 2S1: the model itself is on unless turned off.
    assert!(affect_model_flag(None).unwrap() && affect_model_flag(Some("on")).unwrap() && !affect_model_flag(Some("off")).unwrap());
}

/// The state hashes the headless run printed for seeds 1 to 3 over three days before the
/// affect model existed, re-recorded by 4L1a (2026-12-15) and 4L1h3 (2026-12-16) when a claim's bytes came to be
/// the message's: the runs were shown equal by `scripts/same_run.ps1`, only the hashes moved. Re-recorded again by
/// fix-traits-needs (2026-12-16): 5S5 puts the eleven traits in the world hash and into weighing, so the run itself
/// differs (not only the hash), as its state note says. Seed 1 re-pinned again by 5S6 (2026-12-16): neuroticism moves a few scores.
/// Re-pinned 2026-12-17 (4S4, 6L1, 6L4, 6L5, 6L8): the own lines, the profiles' slips and the composer move the chat.
/// Re-pinned 2026-12-23: wood and herbs are wares since 2026-12-21, and wounds heal (decision 389).
#[test]
fn affect_off_keeps_the_state_hash_and_on_is_deterministic() {
    let pins = [(1, 0x30598003856081f9u64), (2, 0x001cf94ad6d9fef2), (3, 0x262d5303b712ffec)];
    // every seed is run before any is compared, so one failing run shows all the new values
    let got: Vec<String> = pins.iter().map(|&(seed, _)| format!("({seed}, {:#018x})", run(seed, false))).collect();
    assert_eq!(got, pins.iter().map(|&(seed, g)| format!("({seed}, {g:#018x})")).collect::<Vec<_>>());
    for (seed, golden) in pins {
        let on = run(seed, true);
        assert_eq!(on, run(seed, true), "seed {seed}");
        assert_ne!(on, golden, "seed {seed}: the feelings are in the digest");
    }
}

#[test]
fn the_scenario_option_reads_town_and_road_and_nothing_else() {
    assert_eq!(scenario_flag(None).unwrap(), world::Scenario::Town);
    assert_eq!(scenario_flag(Some("town")).unwrap(), world::Scenario::Town);
    assert_eq!(scenario_flag(Some("road")).unwrap(), world::Scenario::Road);
    assert_eq!(scenario_flag(Some("towns")).unwrap(), world::Scenario::Towns);
    assert!(scenario_flag(Some("sea")).is_err());
}

#[test]
fn two_towns_run_for_days_living_and_are_deterministic() {
    let run = |seed| {
        let params = Params { seed, scenario: world::Scenario::Towns, ..Params::default() };
        let mut town = Town::new(&params, Journal::off(), None);
        town.enable_living();
        town.run_days(3);
        assert_eq!(town.life.living().expect("living is on").reconcile(), Ok(()));
        town.hash()
    };
    assert_eq!(run(1), run(1));
    assert_ne!(run(1), run(2));
}

#[test]
fn the_road_scenario_runs_with_the_living_world_and_is_deterministic() {
    let run = |seed| {
        let params = Params { seed, scenario: world::Scenario::Road, ..Params::default() };
        let mut town = Town::new(&params, Journal::off(), None);
        town.enable_living();
        town.run_days(3);
        assert_eq!(town.life.living().expect("living is on").reconcile(), Ok(()));
        town.hash()
    };
    assert_eq!(run(1), run(1));
    assert_ne!(run(1), run(2));
}

fn road(seed: u64, without: &[town::living::Without], days: u32) -> (bool, Result<(), String>) {
    let params = Params { seed, scenario: world::Scenario::Road, ..Params::default() };
    let mut town = Town::new(&params, Journal::off(), None);
    town.enable_living();
    town.set_without(without);
    town.run_days(days);
    let done = town.life.projects().list().iter().any(|p| p.state == town::project::State::Done);
    (done, town.life.living().expect("living is on").reconcile())
}

#[test]
fn the_paired_control_never_builds_the_road_the_unmodified_run_builds() {
    use town::living::Without;
    for seed in 1..=4 {
        let (base, ok) = road(seed, &[], 30);
        assert!(base && ok.is_ok(), "seed {seed}: the unmodified run must build the road");
        for w in [Without::Axe, Without::Spade] {
            let (done, ok) = road(seed, &[w], 30);
            assert!(!done, "seed {seed} without {}: no phantom road", w.name());
            assert_eq!(ok, Ok(()), "seed {seed} without {}", w.name());
        }
    }
}

#[test]
fn the_without_option_reads_a_comma_list_and_nothing_else() {
    use town::living::Without;
    assert_eq!(without_flag(None).unwrap(), vec![]);
    assert_eq!(without_flag(Some("axe,spade")).unwrap(), vec![Without::Axe, Without::Spade]);
    assert!(without_flag(Some("axe,sword")).is_err());
}

fn flour_town(seed: u64, far: bool, minds: Option<town::minds::Config>, journal: Journal) -> Town {
    Town::from_flour(town::fixtures::flour_with(false, seed, far), seed, journal, None, minds, None, true)
}

#[test]
fn the_flour_fixture_takes_the_seed_and_each_seed_is_deterministic() {
    let run = |seed| { let mut t = flour_town(seed, false, None, Journal::off()); t.run_days(1); t.hash() };
    assert_eq!(run(201), run(201));
    let all: Vec<u64> = (201..=204).map(run).collect();
    for a in 0..all.len() { for b in a + 1..all.len() { assert_ne!(all[a], all[b], "seeds {} and {}", 201 + a, 201 + b); } }
}

#[test]
fn the_flour_fixture_attaches_minds_when_asked() {
    let net = Some(minds_config(Some("net"), None).unwrap().expect("net is a mind config"));
    let mut t = flour_town(201, false, net, Journal::off());
    t.run_days(1);
    assert!(!t.take_captured_choices().is_empty() || !t.life.take_records().is_empty(), "a decision record exists");
    let mut rules = flour_town(201, false, None, Journal::off());
    rules.run_days(1);
    assert_ne!(t.hash(), rules.hash(), "--will net takes effect");
}

#[test]
fn the_flour_journal_has_run_and_transfer_lines() {
    let mut t = flour_town(201, false, None, Journal::on("fixture "));
    t.ledger_seen = 0;
    t.run_days(1);
    let lines = t.journal.lines_from(0).to_vec();
    assert!(lines.iter().any(|l| l.contains(" RUN ") || l.contains("RUN")), "a RUN line");
    assert!(lines.iter().any(|l| l.contains("TRADE") && l.contains("flour") && l.contains("qty:6") && l.contains("price:12")), "a transfer line: {lines:?}");
}

#[test]
fn the_far_farmer_does_not_hear_the_keeper() {
    let near = town::fixtures::flour_with(false, 201, false);
    let far = town::fixtures::flour_with(false, 201, true);
    let place = |f: &town::fixtures::Flour| town::speech::resident_stands(&f.sim)[town::fixtures::FARMER.index()].place;
    assert_eq!(place(&near), Some(near.at.inn));
    assert_ne!(place(&far), Some(far.at.inn));
    let at = |f: &town::fixtures::Flour, w: kernel::PersonId| town::speech::resident_stands(&f.sim)[w.index()].tile();
    let (k, p) = (at(&far, town::fixtures::KEEPER), at(&far, town::fixtures::FARMER));
    assert!((k.x - p.x).abs().max((k.y - p.y).abs()) > 12, "the farmer is far from the keeper: {k:?} {p:?}");
}
