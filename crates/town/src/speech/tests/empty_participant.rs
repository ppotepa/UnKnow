//! What is said of nobody, of what a thing is for and to an order to hold one's tongue: checked on the words said (`reply/compose.rs`).
use super::*;

fn said_to(line: &str) -> String {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    asked(&mut f, line)
}

#[test]
fn a_courtesy_a_feeling_a_warning_and_a_nobody_stay() {
    for (line, words) in [
        ("I am truly sorry, I was being a fool.", "No harm done."),
        ("I am truly sorry, I was being a fool.", "sorry to hear that"),
        ("Thanks, I like learning how things work here.", "I am glad."),
        ("Who told you first?", "Nobody told me."),
        ("I could try to kill it, if you lend me a good blade.", "dangerous"),
    ] {
        let said = said_to(line);
        assert!(said.contains(words), "{line} -> {said}");
    }
}

#[test]
fn a_reply_about_nobody_or_nothing_is_not_said() {
    for (line, never) in [
        ("Is something the matter? You seem nervous.", "thing"),
        ("Did you find out who broke the door?", "something is"),
        ("Who taught you to use a shield?", "Someone"),
        ("Did you ever kill an animal that attacked your sheep?", "Somebody"),
    ] {
        let said = said_to(line);
        assert!(!said.is_empty() && !said.contains(never), "{line} -> {said}");
    }
}

#[test]
fn what_a_thing_is_for_is_said_of_the_thing() {
    for line in ["What is a sickle used for?", "What is a hammer used for?", "What do you use a sickle for?"] {
        let said = said_to(line);
        assert!(said.contains("is used to "), "{line} -> {said}");
        assert!(!said.contains("for to") && !said.contains("Someone"), "{line} -> {said}");
    }
}

#[test]
fn an_order_to_hold_ones_tongue_is_never_met_with_a_yes() {
    for line in ["shut up", "be quiet", "Please be quiet."] {
        let said = said_to(line);
        assert!(!said.is_empty() && said != "Yes.", "{line} -> {said}");
    }
}

#[test]
fn words_said_as_a_name_are_a_reply() {
    for (line, words) in [("What day is it today?", "day of"), ("What day is it?", "day of"), ("What time is it?", "")] {
        let said = said_to(line);
        println!("NAME {line} => {said}");
        assert!(said.contains(words) && !said.is_empty() && !said.ends_with("I see.") && said != "I don't know.", "{line} -> {said}");
    }
}
