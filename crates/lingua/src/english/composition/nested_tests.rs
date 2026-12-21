//! Compositions inside compositions, in the limits (R3). Written by reading the source; not compiled or run.

use super::*;

const TWO: &str = "Where is the inn and who works at the inn?";
const THREE: &str = "Where is the inn and who works at the inn and is the mill open?";

fn best(text: &str) -> Turn {
    parses(text).into_iter().find(|t| !t.is_incomplete()).unwrap_or_else(|| panic!("a complete composition of {text}"))
}

fn composed(inner: Turn) -> Question {
    Question { span: (0, 3), child: QuestionChild::Composed(Box::new(inner)), form: None }
}

#[test]
fn a_child_that_is_a_composition_is_read_inside_the_turn_with_its_spans_in_the_line() {
    let line = format!("Is the mill open? {TWO}");
    let at = (18, line.len() - 1);
    match nest(grammar(), &line, at) {
        Nest::Inside(turn) => {
            assert_eq!(turn.questions.len(), 2);
            let said: Vec<String> = turn.questions.iter().map(|q| line[q.span.0..q.span.1].to_lowercase()).collect();
            assert_eq!(said, ["where is the inn", "who works at the inn"]);
        }
        Nest::Beyond => panic!("one level in is within the limit"),
        Nest::No => panic!("the child is a composition of two questions"),
    }
}

#[test]
fn a_composition_one_level_past_the_limit_is_beyond_and_two_past_it_is_not_read() {
    let line = format!("Is the mill open? {TWO}");
    let at = (18, line.len() - 1);
    let _outer = Level::enter();
    assert!(matches!(nest(grammar(), &line, at), Nest::Inside(_)), "the turn is level one, its child level two");
    let _inner = Level::enter();
    assert!(matches!(nest(grammar(), &line, at), Nest::Beyond), "the child of a child is past MAX_NESTING");
    let _deeper = Level::enter();
    assert!(matches!(nest(grammar(), &line, at), Nest::No), "nothing deeper is read at all");
}

#[test]
fn a_child_that_is_no_composition_or_is_the_whole_line_is_not_nested() {
    assert!(matches!(nest(grammar(), "Is the mill open?", (0, 16)), Nest::No));
    assert!(matches!(nest(grammar(), TWO, (0, TWO.len() - 1)), Nest::No), "the whole line is the composition itself");
}

#[test]
fn nesting_has_a_depth_and_its_leaves_come_in_the_order_said() {
    let plain = best(TWO);
    assert_eq!(plain.depth(), 1);
    let leaf = plain.questions[1].clone();
    let outer = Turn { questions: vec![composed(best(TWO)), leaf], ..best(TWO) };
    assert_eq!(outer.depth(), 2);
    assert_eq!(outer.leaves().len(), 3);
    let worst = outer.questions[0].inner().unwrap().questions.iter().map(Question::state).max().unwrap();
    assert_eq!(outer.questions[0].state(), worst, "a composition is as well read as its worst child");
    let again = Turn { questions: vec![composed(outer.clone())], ..best(TWO) };
    assert_eq!(again.depth(), 3, "the depth of a hand-built turn is counted, the limit is kept by `nest`");
}

#[test]
fn a_child_beyond_the_limit_makes_the_turn_incomplete_and_names_its_bytes() {
    let beyond = Question { span: (5, 9), child: QuestionChild::Beyond, form: None };
    let turn = Turn { questions: vec![beyond], ..best(TWO) };
    assert_eq!(turn.questions[0].state(), ChildState::Unresolved);
    assert!(turn.is_incomplete());
    assert_eq!(turn.beyond_limit(), Some((5, 9)));
    let outer = Turn { questions: vec![composed(turn)], ..best(TWO) };
    assert_eq!(outer.beyond_limit(), Some((5, 9)), "found through the child that holds it");
    assert_eq!(best(TWO).beyond_limit(), None);
}

#[test]
fn questions_past_the_move_limit_of_the_whole_turn_name_their_bytes() {
    // three children of three questions each: nine moves in one turn
    let mut nine = Turn { questions: vec![composed(best(THREE)), composed(best(THREE)), composed(best(THREE))], ..best(TWO) };
    assert_eq!(nine.leaves().len(), 9);
    limit(&mut nine);
    assert!(nine.is_incomplete());
    let leaves: Vec<(usize, usize)> = nine.leaves().iter().map(|q| q.span).collect();
    assert_eq!(nine.beyond_limit(), Some((leaves[MAX_MOVES].0, leaves[8].1)));
    let mut eight = Turn { questions: vec![composed(best(THREE)), composed(best(THREE)), composed(best(TWO))], ..best(TWO) };
    assert_eq!(eight.leaves().len(), 8);
    limit(&mut eight);
    assert_eq!(eight.beyond_limit(), None);
    assert!(!eight.is_incomplete());
}
