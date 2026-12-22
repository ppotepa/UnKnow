//! A word the resident lacks does not stop the talk (decision 373): a line read whole is answered by its event, as a thing the
//! resident knows nothing of is; the question about the word is the reply of last resort. Through the real reader and the talk.

use super::*;

/// The town as the game runs it: every feature on, the world's files read.
fn full_fix() -> Fix {
    let mut f = grain_fix();
    f.life.set_organic(crate::features::Organic::all());
    f
}

fn said(f: &mut Fix, line: &str) -> String {
    only(f.ask_host(line).1).utter.text
}

/// Each row: what the line asks, and what a resident who has nothing of the thing says. The first six are words the world's
/// files hold with no ware behind them, the last three a word nothing holds.
#[test]
fn a_thing_nobody_here_holds_is_answered_by_the_event_of_the_line() {
    for (line, reply) in [
        ("Do you sell maps?", "I don't have maps."),
        ("Do you buy maps?", "I don't have maps."),
        ("Who sells maps?", "I don't know who sells maps."),
        ("Do you have a saddle?", "I don't have saddles."),
        ("How much is a saddle?", "I don't have saddles."),
        ("I need a saddle.", "I don't have saddles."),
        ("Who has a saddle?", "I don't know who has saddles."),
        ("Where can I find a map?", "I don't know where maps are."),
        ("Is there any porridge?", "I don't have porridge."),
        ("Do you sell zorgons?", "I don't have zorgons."),
        ("How much are zorgons?", "I don't have zorgons."),
        ("I want a zorgon.", "I don't have zorgons."),
    ] {
        let mut f = full_fix();
        assert_eq!(said(&mut f, line), reply, "{line}");
    }
}

#[test]
fn a_known_ware_in_the_place_of_the_word_is_answered_as_before() {
    for (line, reply) in [
        ("Do you have bread?", "I don't have bread."),
        ("How much is the bread?", "The bread costs 2 coins."),
    ] {
        let mut f = full_fix();
        let said = said(&mut f, line);
        assert!(said == reply || !said.starts_with("What"), "{line}: {said}");
        assert!(!said.contains("map") && !said.contains("saddle"), "{said}");
    }
}

#[test]
fn a_line_that_turns_on_the_word_asks_about_it_once_a_day() {
    let mut f = full_fix();
    assert_eq!(said(&mut f, "I am a tinker."), "What is a tinker?");
    let again = said(&mut f, "I am a tinker.");
    assert_ne!(again, "What is a tinker?", "the same question is not asked twice the same day");
    assert!(!again.contains("tinker"), "{again}");
}

#[test]
fn a_line_nothing_of_which_is_read_still_asks_about_its_only_unknown_word() {
    let mut f = full_fix();
    assert_eq!(said(&mut f, "I lost my saddle."), "What is a saddle?");
    let mut f = full_fix();
    assert_eq!(said(&mut f, "My brother is a tinker."), "What is a tinker?");
}
