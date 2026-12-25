//! The runs of whole towns over more than a day (decision 309).

use super::*;

#[test]
fn organic_net_with_learning_is_deterministic_and_learns_from_observed_outcomes() {
    let cfg = || Config::with(Mode::Net, true);
    // Two independent runs in parallel; each builds its own town on its own thread.
    let mut both = golden::par(vec![0, 1], |_| organic(201, cfg(), 4)).into_iter();
    let (h1, s1, l1) = both.next().unwrap();
    let (h2, s2, _) = both.next().unwrap();
    assert_eq!(h1, h2);
    assert_eq!(s1, s2);
    eprintln!("opened {} success {} failure {} censored {} cancelled {} duplicates {} trained {} residents learned {l1}", s1.opened, s1.success, s1.failure, s1.censored, s1.cancelled, s1.duplicates, s1.trained);
    assert!(s1.opened > 0, "lines were said with predictions");
    // Nothing trains that was not observed, and an outcome trains once.
    assert!(s1.trained <= s1.success + s1.failure - s1.duplicates);
    assert!(s1.trained > 0 && l1 > 0, "something was observed and learned");
}

#[test]
fn organic_compare_records_predictions_and_learns_nothing() {
    // Two independent runs in parallel; each builds its own town on its own thread.
    let runs = golden::par(vec![Config::with(Mode::Compare, true), Config::with(Mode::Net, false)], |cfg| organic(201, cfg, 4));
    // The second case: Net with no learner records too and does not learn.
    for (_, s, learned) in runs {
        assert!(s.opened > 0);
        assert_eq!((s.trained, learned), (0, 0));
    }
}

#[test]
fn rules_config_changes_nothing() {
    check_rules_config_changes_nothing(3);
}

#[test]
fn zero_net_equals_rules_and_compare_never_changes() {
    check_zero_net_equals_rules_and_compare_never_changes(3);
}

#[test]
fn net_changes_some_choices_and_the_executive_mask_changes_the_share() {
    check_net_changes_some_choices_and_the_executive_mask_changes_the_share(3);
}

#[test]
fn learning_runs_in_a_town_and_is_deterministic() {
    check_learning_runs_in_a_town_and_is_deterministic(3);
}

#[test]
fn affect_off_is_the_code_before_the_change() {
    let mut seen = String::new();
    for seed in 1..=3u64 {
        let (h, r, life) = go(seed, None, 3);
        assert!(!life.affect_on());
        let records = records_hash(&r);
        seen.push_str(&format!("seed {seed} domain {h:#018x} records {records:#018x} decisions {}\n", r.len()));
        // The same with the option set off explicitly, and with a rules config.
        let (h2, r2, _, _) = run_town(seed, Some(Config::rules()), 3, Feel::Off, false);
        assert_eq!((h2, records_hash(&r2)), (h, records), "seed {seed}");
    }
    golden::check("town-minds", &seen);
}

#[test]
fn affect_on_is_deterministic_and_changes_the_digest() {
    check_affect_on_is_deterministic_and_changes_the_digest(3);
}

#[test]
fn a_frightened_town_starts_fewer_conversations_than_the_paired_run() {
    check_a_frightened_town_starts_fewer_conversations_than_the_paired_run(2);
}

#[test]
fn affect_on_starts_a_few_fewer_conversations_than_off_since_quarrels_count() {
    check_affect_on_starts_a_few_fewer_conversations_than_off_since_quarrels_count(2);
}
