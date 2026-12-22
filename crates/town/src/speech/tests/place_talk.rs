//! A place is one however it is spoken of: by its kind, by a word that points back at it, or (where the reader takes it) by its name.
use super::*;

/// What the host answers to each line of one talk, from a fresh counter.
fn talk(lines: &[&str]) -> Vec<String> {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    lines.iter().map(|line| asked(&mut f, line)).collect()
}

fn answered(reply: &str) -> bool {
    !reply.is_empty() && !reply.contains('?') && !reply.contains("don't know") && !reply.contains("Which")
}

/// The way, the hours, who runs it and what one can do there are the same by the kind and by "it" or "there" after the place was asked.
#[test]
fn the_pronoun_and_the_kind_answer_alike() {
    let by_kind = talk(&["How do I get to the inn?", "Who runs the inn?", "Is the inn open now?", "What can I do at the inn?"]);
    let by_pronoun = talk(&["Where is the inn?", "How do I get there?", "Who runs it?", "Is it open now?", "What can I do there?"]);
    println!("kind {by_kind:?}\npronoun {by_pronoun:?}");
    for (kind, pronoun) in by_kind.iter().zip(&by_pronoun[1..]) {
        assert!(answered(kind), "kind: {kind}");
        assert_eq!(kind, pronoun);
    }
}

/// "It" after a ware is the ware; "there" with no place named asks which place.
#[test]
fn it_follows_the_newest_thing_and_there_needs_a_place() {
    let after_ware = talk(&["How much is a loaf of bread?", "Is it far?"]);
    assert!(!after_ware[1].contains("The Ember Plow"), "{after_ware:?}");
    let alone = talk(&["How do I get there?"]);
    assert!(alone[0].contains("Which place"), "{alone:?}");
}
