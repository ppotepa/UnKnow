//! The looks after a line: `/why`, `/heard`, `/trouble` and `/request`.

use super::*;
use crate::chatlab::session::{Scene, Session};

#[test]
fn why_lists_every_move_of_a_two_move_line() {
    // Lingua's test `theft_negation_and_reporting_keep_order_scope_and_steal_identity` reads this line as two moves with
    // the full vocabulary. Whether the town's listener reads it the same way is not checked here: no run this round.
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("He took it, but he didn't steal it.");
    let why = s.apply("/why");
    let moves = why_value(&why, "observer_moves").expect("an observer_moves key");
    assert_eq!(moves.split(" || ").count(), 2, "{moves}");
    let chosen = why_value(&why, "chosen_moves").expect("a chosen_moves key");
    assert!(chosen == "none" || chosen == moves, "chosen_moves is the observer's moves only when it chose: {chosen}");
    assert!(why_value(&why, "chosen").is_some(), "chosen is kept");
}

#[test]
fn why_says_no_limit_for_a_short_line() {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("Hello.");
    let why = s.apply("/why");
    assert_eq!(why_value(&why, "limit").as_deref(), Some("none"));
}

#[test]
fn heard_lists_the_listeners_or_says_it_cannot() {
    let mut s = Session::new(Scene::default()).unwrap();
    assert!(s.apply("/heard").iter().any(is_err), "nothing said yet is an error");
    s.apply("Hello.");
    let events = s.apply("/heard");
    assert!(!events.iter().any(is_err), "{events:?}");
    let lines: Vec<String> = events.iter().filter_map(|e| match e {
        Event::Info(t) => Some(t.clone()),
        _ => None,
    }).collect();
    assert!(!lines.is_empty(), "{events:?}");
    assert!(lines.iter().all(|t| t.starts_with("heard ")) || lines == ["heard: nobody"], "{lines:?}");
}

#[test]
fn trouble_and_request_say_that_the_town_does_not_expose_them() {
    let mut s = Session::new(Scene::default()).unwrap();
    for line in ["/trouble boar", "/request kill-boar Anna"] {
        let events = s.apply(line);
        assert!(events.iter().any(|e| matches!(e, Event::Info(t) if t.contains("not exposed by town"))), "{line}: {events:?}");
    }
    assert!(s.apply("/trouble wolf").iter().any(is_err));
    assert!(s.apply("/request kill-boar").iter().any(is_err));
}
