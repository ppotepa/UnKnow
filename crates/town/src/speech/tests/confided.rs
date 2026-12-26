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

#[test]
fn what_nobody_does_for_the_speaker_is_met_with_sorrow() {
    for line in ["Nobody here talks to me.", "Nobody helps me."] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("sorry"), "{line} -> {said}");
    }
}

#[test]
fn a_kind_word_on_the_talk_is_returned() {
    for line in ["It was nice talking to you.", "It was good talking with you."] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("Thank"), "{line} -> {said}");
    }
}

#[test]
fn the_one_shown_where_they_are_is_not_refused_help_after_it() {
    for line in ["I'm lost, can you help me?", "I am lost. Can you help me?"] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("at") && !said.contains("won't help"), "{line} -> {said}");
    }
}

#[test]
fn the_slips_of_what_is_confided_are_gone() {
    for line in ["I am sad.", "I feel lost.", "I am worried he might know me.", "I am so tired of this town.", "I have a secret.", "Keep this to yourself.",
        "Could you keep it aside, I'll pay you tomorrow?", "I could try to kill it, if it means a meal afterwards.", "Forget I said that, I was rude and tired.",
        "What is a pitchfork made of?", "What day is it today?"] {
        let said = said_to(line);
        println!("SLIP {line} => {said}");
        for never in ["does it happen", "Too bad", "Well, It", "managing", "Someone makes", "promise for"] {
            assert!(!said.contains(never), "{line} -> {said}");
        }
    }
}
