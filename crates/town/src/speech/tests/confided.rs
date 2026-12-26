//! What the visitor confides or tells, checked on the words said (`answers/statement/confided.rs`).
use super::*;

fn said_to(line: &str) -> String {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    asked(&mut f, line)
}

fn never_bare(lines: &[&str]) {
    for line in lines {
        let said = said_to(line);
        println!("CONF {line} => {said}");
    }
    for line in lines {
        let said = said_to(line);
        assert!(!said.is_empty() && !said.ends_with("I see.") && !said.contains("do you mean"), "{line} -> {said}");
    }
}

#[test]
fn a_feeling_is_not_taken_for_a_fact() {
    never_bare(&["I have been sad since my brother left.", "I feel lost since the storm broke my cart.", "I am so tired."]);
}

#[test]
fn a_wrong_regretted_is_answered() {
    never_bare(&["I should not have taken the bread.", "I am not proud of my temper.", "I should not have hit my brother."]);
}

#[test]
fn a_wish_or_an_offer_on_a_condition_is_answered_as_itself() {
    never_bare(&["I'd like to buy a pot if you have one.", "I'd like two, if they're not too dear.", "I want some bread if you have it."]);
}
