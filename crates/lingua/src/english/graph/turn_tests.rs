//! The turn's one account of work (C5): searches inside `turn` share it, the first stop is kept, and outside a turn
//! each search has the thread's budget as before.

use super::search::{turn, turn_left, turn_stop};
use super::*;
use crate::plan::SearchStop;

const LINE: &str = "I want to buy bread.";

fn cost() -> (SearchWork, SearchWork) {
    measure(LINE).expect("the line is within the word limit")
}

#[test]
fn two_searches_in_one_turn_share_the_account() {
    let (first, all) = cost();
    let spent = |a: u64, b: u64| 2 * (a + b);
    let b = SearchBudget::DEFAULT;
    let left = turn(b, || {
        assert_eq!(turn_left(), Some(b));
        cost();
        cost();
        turn_left().expect("the turn is open")
    });
    assert_eq!(left.insertions, b.insertions - spent(first.insertions, all.insertions));
    assert_eq!(left.edge_visits, b.edge_visits - spent(first.edge_visits, all.edge_visits));
    assert_eq!(left.derivations, b.derivations - spent(first.derivations, all.derivations));
    assert_eq!(left.peak_items, b.peak_items, "a high-water mark is not debited");
}

#[test]
fn a_later_search_gets_only_what_is_left_and_sees_the_first_exhaustion() {
    let b = SearchBudget { insertions: 1, ..SearchBudget::DEFAULT };
    let watch = Watching::open();
    turn(b, || {
        let _ = read(LINE, &LanguageContext::everything());
        assert_eq!(turn_stop(), Some(SearchStop::Insertions));
        assert_eq!(turn_left().map(|l| l.insertions), Some(0));
        let _ = read(LINE, &LanguageContext::everything());
        assert_eq!(turn_stop(), Some(SearchStop::Insertions), "the first stop is kept");
    });
    let cut = watch.notes().iter().filter(|n| matches!(n, Note::Incomplete { cause: Exhausted::Insertions, .. })).count();
    assert!(cut >= 1, "a cut search is noted");
}

#[test]
fn outside_a_turn_every_search_has_the_whole_budget() {
    assert_eq!(turn_left(), None);
    assert_eq!(turn_stop(), None);
    let once = cost();
    let twice = cost();
    assert_eq!(once, twice, "nothing is debited between searches");
    turn(SearchBudget::DEFAULT, || {
        cost();
    });
    assert_eq!(turn_left(), None, "the account closes with the turn");
    assert_eq!(cost(), once);
}

#[test]
fn a_replacement_grammar_with_an_invalid_recipe_keeps_the_previous_grammar() {
    let before = with_grammar(|g| g.constructions().len()).expect("English compiles");
    let bad = "classes N\nconstruction c\n  seq N\n  meaning NoSuchAct NoSuchEvent\n  example x\n";
    assert!(Grammar::compile(bad).is_ok(), "the grammar crate keeps recipe lines as text");
    assert!(load(bad).is_err(), "bind::check refuses the recipe");
    assert_eq!(with_grammar(|g| g.constructions().len()), Some(before));
    let ok = "classes N\nconstruction c\n  seq N\n  means none\n";
    assert_eq!(load(ok), Ok(1));
    assert_eq!(with_grammar(|g| g.constructions().len()), Some(1));
}
