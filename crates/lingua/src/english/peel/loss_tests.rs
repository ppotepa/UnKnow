//! The losses of the words of talk: a focus, a time or a place taken off a line is reported; a filler or a hedge is not.

use super::*;

fn taken(line: &str) -> Vec<(Sort, String)> {
    peel(line, &["Alta", "Reed"]).map_or_else(Vec::new, |p| p.marks.iter().map(|m| (m.sort, m.text.clone())).collect())
}

fn lost(line: &str) -> Vec<String> {
    peel(line, &["Alta", "Reed"]).map_or_else(Vec::new, |p| p.losses().iter().map(|m| m.text.clone()).collect())
}

#[test]
fn a_focus_taken_off_the_end_is_a_reported_loss() {
    // "exactly" is a focus row of the tail: "What do you do exactly?" asks what she does, and how exactly.
    assert_eq!(taken("What do you do exactly?"), vec![(Sort::Focus, "exactly".to_string())]);
    assert_eq!(lost("What do you do exactly?"), vec!["exactly".to_string()]);
}

#[test]
fn a_time_taken_off_inside_the_line_is_a_reported_loss() {
    assert_eq!(taken("What do you usually do?"), vec![(Sort::Time, "usually".to_string())]);
    assert_eq!(lost("What do you usually do?"), vec!["usually".to_string()]);
}

#[test]
fn a_place_taken_off_the_start_is_a_reported_loss() {
    assert_eq!(lost("Over here, what do you do?"), vec!["Over here".to_string()]);
}

#[test]
fn a_filler_taken_off_is_not_a_loss() {
    assert_eq!(taken("So what do you do?"), vec![(Sort::Filler, "So".to_string())]);
    assert_eq!(lost("So what do you do?"), Vec::<String>::new());
}

#[test]
fn a_hedge_taken_off_is_not_a_loss() {
    assert_eq!(taken("Excuse me, what do you do?"), vec![(Sort::Hedge, "Excuse me".to_string())]);
    assert_eq!(lost("Excuse me, what do you do?"), Vec::<String>::new());
}

#[test]
fn a_line_with_nothing_taken_off_has_no_loss() {
    assert_eq!(lost("What do you do?"), Vec::<String>::new());
}
