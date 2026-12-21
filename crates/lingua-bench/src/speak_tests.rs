//! Tests of the speaking check.

use super::*;

fn row(c: &str, verdict: &'static str) -> Verdict {
    Verdict { construction: c.into(), example: "x".into(), verdict, said: String::new(), why: String::new() }
}

#[test]
fn case_final_punctuation_and_spacing_are_commas_and_contractions_are_ignored_and_nothing_else() {
    assert_eq!(normal("Where  are you going?"), normal("where are you going."));
    assert_ne!(normal("Where are you going?"), normal("Where is he going?"));
    assert_eq!(normal("Yes, I will."), normal("Yes I will"));
    assert_eq!(normal("That's too expensive."), normal("That is too expensive."));
    assert_eq!(normal("I can't pay today."), normal("I cannot pay today"));
    assert_ne!(normal("John's bread."), normal("John is bread."));
}

#[test]
fn a_construction_is_marked_only_when_every_example_is_same() {
    let rows = [row("a", "same"), row("a", "same"), row("b", "same"), row("b", "other"), row("c", "no-row")];
    assert_eq!(all_same(&rows), vec!["a".to_string()]);
    assert!(summary(&rows).contains("same\t3\n"));
}

#[test]
fn two_runs_give_the_same_report() {
    let (a, b) = (check(), check());
    assert_eq!(tsv(&a), tsv(&b));
    assert!(!a.is_empty());
}
