//! A reply that names nobody is left out (`reply/compose.rs`), and nothing else is: checked on the words said.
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
