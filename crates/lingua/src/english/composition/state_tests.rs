//! The state each child of a composition was read in, and the questions past the third.

use super::*;

const TWO: &str = "Where is the inn and who works at the inn?";
const THREE: &str = "Where is the inn and who works at the inn and is the mill open?";
const FOUR: &str = "Where is the inn and who works at the inn and is the mill open and where is the mill?";

fn best(text: &str) -> Turn {
    parses(text).into_iter().find(|t| !t.is_incomplete()).unwrap_or_else(|| panic!("a complete composition of {text}"))
}

#[test]
fn two_children_come_in_the_order_said_each_with_its_state() {
    let turn = best(TWO);
    assert_eq!(turn.questions.len(), 2);
    assert!(turn.questions[0].span.1 <= turn.questions[1].span.0);
    assert!(turn.questions.iter().all(|q| q.state() != ChildState::Unresolved));
    assert_eq!(turn.count(ChildState::Projected) + turn.count(ChildState::Compatibility), 2);
}

#[test]
fn three_children_come_in_the_order_said() {
    let turn = best(THREE);
    assert_eq!(turn.questions.len(), 3);
    let spans: Vec<_> = turn.questions.iter().map(|q| q.span).collect();
    assert!(spans.windows(2).all(|w| w[0].1 <= w[1].0), "{spans:?}");
    assert_eq!(turn.count(ChildState::Unresolved), 0);
}

#[test]
fn a_child_nobody_reads_is_unresolved_and_makes_the_turn_incomplete() {
    let turn = Turn { questions: vec![Question { span: (0, 3), child: QuestionChild::Unresolved, form: None }], ..best(TWO) };
    assert_eq!(turn.questions[0].state(), ChildState::Unresolved);
    assert_eq!(turn.count(ChildState::Unresolved), 1);
    assert!(turn.is_incomplete());
    assert_eq!(turn.questions[0].reading(), None);
}

#[test]
fn a_child_read_by_the_shape_of_its_words_is_compatibility_and_still_has_its_reading() {
    let reading = super::super::speech::late_query();
    let shaped = Question { span: (0, 3), child: QuestionChild::Shaped(Box::new(reading.clone()), None), form: None };
    assert_eq!(shaped.state(), ChildState::Compatibility);
    assert_eq!(shaped.reading(), Some(&reading));
    let projected = Question { span: (0, 3), child: QuestionChild::Projected(Box::new(reading), None), form: None };
    assert_eq!(projected.state(), ChildState::Projected);
}

#[test]
fn a_fourth_question_is_found_and_never_dropped_in_silence() {
    assert!(parses(FOUR).iter().all(|t| t.questions.len() < 4), "the composition holds three");
    let (from, to) = overflow(FOUR).expect("the question past the third is named");
    assert_eq!(&FOUR[from..to], "where is the mill");
    assert_eq!(overflow(THREE), None, "three are held");
    assert_eq!(overflow(TWO), None);
}
