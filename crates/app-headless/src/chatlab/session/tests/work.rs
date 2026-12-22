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
