//! A talk about work and a count of goods, end to end: what the resident says to the lines of a visitor.

use super::*;
use crate::chatlab::session::{Scene, Session};

fn said(events: &[Event]) -> Vec<String> {
    events.iter().filter_map(|e| match e { Event::Say { text, .. } => Some(text.clone()), _ => None }).collect()
}

fn keeper() -> Session {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/cast keeper");
    s
}

#[test]
fn an_offer_is_told_asked_about_and_taken_by_speech() {
    let mut s = keeper();
    s.apply("/offer Bread 2 4");
    let told = said(&s.apply("I need work."));
    assert_eq!(told, ["I need two loaves at Sarner Goods for 4 coins."]);
    assert_eq!(said(&s.apply("Who needs it?")), ["I need two loaves."]);
    assert_eq!(said(&s.apply("Who has work?")).len(), 1);
    let taken = s.apply("I want that job.");
    assert!(said(&taken).iter().all(|t| !t.contains("mean")), "{taken:?}");
    // The one offer is now taken: the engine's own operation (`Life::accept_spoken`) did it, not the talk.
    let ops = s.town.life.opportunities().all();
    assert!(ops.iter().any(|o| matches!(o.status, town::opportunity::OpportunityStatus::Taken(_))), "{ops:?}");
}

#[test]
fn the_visitor_is_told_the_price_of_a_count_across_the_shelf_and_may_name_the_count() {
    let mut s = keeper();
    let two = said(&s.apply("How much for two candles?"));
    assert_eq!(two.len(), 1);
    assert!(two[0].contains("candles") && two[0].contains("coins"), "{two:?}");
    let bought = s.apply("I'll take two.");
    assert_eq!(said(&bought), ["Here you are."]);
}

#[test]
fn work_is_asked_for_in_every_form_and_gets_the_answer_of_the_plain_question() {
    let plain = said(&keeper().apply("Do you have work for me?"));
    assert_eq!(plain.len(), 1);
    for line in ["Can I work here?", "Can I work for you?", "I can work for you."] {
        // The same sentence; a short lead-in ("Well,") may stand before it.
        let got = said(&keeper().apply(line));
        assert!(got.len() == 1 && got[0].ends_with(plain[0].trim_end_matches('.')) || got[0].ends_with(&plain[0]), "{line}: {got:?} against {plain:?}");
    }
    // With an offer of their own they tell it, as to "I need work.".
    let mut s = keeper();
    s.apply("/offer Bread 2 4");
    let told = said(&s.apply("Can I work for you?"));
    assert!(told.len() == 1 && told[0].ends_with("I need two loaves at Sarner Goods for 4 coins."), "{told:?}");
    assert_eq!(said(&s.apply("How do I get this job?")), ["You should ask me at Sarner Goods."]);
}

#[test]
fn a_bare_count_after_a_price_is_priced_and_alone_it_is_asked_about() {
    let mut s = keeper();
    s.apply("How much is a candle?");
    let two = said(&s.apply("Two, please."));
    assert!(two.len() == 1 && two[0].contains("coins") && two[0].contains('2'), "{two:?}");
    assert_eq!(said(&keeper().apply("Two, please.")), ["Sorry, what do you mean?"]);
}

#[test]
fn a_question_of_what_a_ware_is_for_is_no_offer_and_dealing_lines_are_unchanged() {
    let said_of = |line: &str| said(&keeper().apply(line));
    assert_ne!(said_of("What is salt used for?"), ["Do you want the salt?"]);
    assert_eq!(said_of("Do you have salt?"), ["I don't have salt."]);
    assert_eq!(said_of("How much is salt?"), ["I don't have salt."]);
}

#[test]
fn coins_promised_after_a_ware_are_an_offer_for_it_and_alone_they_are_a_gift() {
    let mut s = keeper();
    s.apply("Do you have bread?");
    s.apply("How much is it?");
    assert_eq!(said(&s.apply("I will give you one coin.")), ["I don't have bread."]);
    let mut s = keeper();
    s.apply("Do you have a candle?");
    s.apply("How much is it?");
    let told = said(&s.apply("I will give you one coin."));
    assert!(told.len() == 1 && told[0].contains("coins") && !told[0].contains("thanks"), "{told:?}");
    assert_eq!(said(&keeper().apply("I will give you one coin.")), ["Many thanks."]);
}
