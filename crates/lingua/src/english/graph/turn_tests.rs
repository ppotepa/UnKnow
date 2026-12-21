//! The turn's one account of work (C5): searches inside `turn` share it, the first stop is kept, and outside a turn
//! each search has the thread's budget as before.

use super::search::{turn, turn_left, turn_stop};
use super::*;
use crate::plan::SearchStop;

const LINE: &str = "I want to buy bread.";
/// A line the chart reads: the account tests that need a reading taken use it ("I want to buy bread." is a row with no
/// meaning of its own, so no reading comes of it).
const READ_LINE: &str = "Do you have bread?";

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

/// Switches the one account per listener turn on for a test and off again after it.
struct Account;
impl Account {
    fn on() -> Account {
        super::search::set_turn_account(true);
        Account
    }
}
impl Drop for Account {
    fn drop(&mut self) {
        super::search::set_turn_account(false);
    }
}

#[test]
fn a_listener_turn_opens_one_account_only_when_the_switch_is_on() {
    let (_, stop) = super::search::listener_turn(|| assert_eq!(turn_left(), None));
    assert_eq!(stop, None, "off: one budget per search, as before");
    let _on = Account::on();
    let (_, stop) = super::search::listener_turn(|| assert!(turn_left().is_some(), "on: the read runs inside one account"));
    assert_eq!(stop, None);
    assert_eq!(turn_left(), None, "the account closes with the read");
}

#[test]
fn a_listener_turn_gives_back_the_first_stop_of_its_account() {
    let _on = Account::on();
    let cut = SearchBudget { insertions: 1, ..SearchBudget::DEFAULT };
    let (_, stop) = with_budget(cut, || {
        super::search::listener_turn(|| {
            let _ = read(LINE, &LanguageContext::everything());
            let _ = read(LINE, &LanguageContext::everything());
        })
    });
    assert_eq!(stop, Some(SearchStop::Insertions));
}

/// The reading taken must not depend on a watch: the readings noted beside the winner are searched as a diagnostic,
/// which spends none of the turn's account (B03D). With the old code the watched run paid for them, and a later read of the
/// same turn found the account empty.
#[test]
fn the_reading_taken_is_the_same_with_the_watch_on_and_off() {
    let (first, _) = measure(READ_LINE).expect("the line is within the word limit");
    let b = SearchBudget { insertions: 2 * first.insertions + 1, ..SearchBudget::DEFAULT };
    let cx = LanguageContext::everything();
    let twice = |watched: bool| {
        let watch = watched.then(Watching::open);
        let out = turn(b, || (read(READ_LINE, &cx), read(READ_LINE, &cx), turn_stop()));
        drop(watch);
        out
    };
    let (quiet, watched) = (twice(false), twice(true));
    assert!(quiet.0.is_some() && quiet.1.is_some(), "the account holds two reads");
    assert_eq!(quiet, watched, "tracing only observes");
}

#[test]
fn a_diagnostic_search_debits_nothing_from_the_turn() {
    let b = SearchBudget::DEFAULT;
    turn(b, || {
        super::search::diagnostic(|| {
            cost();
        });
        assert_eq!(turn_left(), Some(b), "observing is free");
        cost();
        assert_ne!(turn_left(), Some(b), "a semantic search pays");
    });
}
