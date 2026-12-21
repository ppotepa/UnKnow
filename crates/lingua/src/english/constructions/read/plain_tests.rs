//! What a line loses when it is read without its fillers ([`plain_read`]): a filler goes silently; a focus, a time or a
//! place that goes, or a "there" changed to "here", is in the loss list.

use super::*;

#[test]
fn only_is_a_reported_focus_and_the_text_drops_it() {
    let p = plain_read("I only have two coins.");
    assert_eq!(p.text, "I have two coins.");
    assert_eq!(p.losses, vec![Loss { word: "only".to_string(), sort: Sort::Focus }]);
}

#[test]
fn a_line_without_a_focus_word_has_no_loss() {
    let p = plain_read("I have two coins.");
    assert_eq!(p.text, "I have two coins.");
    assert!(p.losses.is_empty());
}

#[test]
fn there_after_the_first_word_stays_a_place_and_the_change_is_reported() {
    let p = plain_read("The bread is there.");
    assert_eq!(p.text, "The bread is here.");
    assert_eq!(p.losses, vec![Loss { word: "there".to_string(), sort: Sort::Place }]);
}

#[test]
fn really_comes_off_silently() {
    let p = plain_read("Really, I need bread.");
    assert_eq!(p.text, "I need bread.");
    assert!(p.losses.is_empty());
}

#[test]
fn still_is_a_reported_time_word() {
    let p = plain_read("I still owe you");
    assert_eq!(p.text, "I owe you");
    assert_eq!(p.losses, vec![Loss { word: "still".to_string(), sort: Sort::Time }]);
}

#[test]
fn for_a_living_is_a_reported_focus_phrase() {
    let p = plain_read("What do you do for a living?");
    assert_eq!(p.text, "What do you do?");
    assert_eq!(p.losses, vec![Loss { word: "for a living".to_string(), sort: Sort::Focus }]);
}

#[test]
fn right_now_is_said_as_now_and_is_no_loss() {
    let p = plain_read("Are you busy right now?");
    assert_eq!(p.text, "Are you busy now?");
    assert!(p.losses.is_empty());
}

#[test]
fn plain_keeps_its_text_for_the_callers_that_read_only_the_text() {
    assert_eq!(plain("I only have two coins."), "I have two coins.");
}
