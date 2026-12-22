//! A line of several parts is answered as its parts, in order (docs/lingua.md 22.23, packet L), through the whole pipeline.
use super::*;
use lingua::english::LanguageEngine;

fn organic() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    f
}

fn said(text: &str) -> String {
    let mut f = organic();
    tell_host(&mut f, text).into_iter().map(|s| s.utter.text).collect::<Vec<_>>().join(" ")
}

fn not_asked_again(line: &str) -> String {
    let reply = said(line);
    assert!(!reply.contains("what do you mean") && !reply.contains("What do you mean") && !reply.contains("Which one"), "{line}: {reply}");
    reply
}

#[test]
fn a_greeting_and_a_name_are_both_taken() {
    assert_eq!(said("Nice to meet you. My name is Alex."), "Hey, Alex. Nice to meet you. I am Kan Garr.");
}

#[test]
fn a_name_and_a_question_are_both_answered() {
    assert_eq!(said("I am Alex. Who are you?"), "Nice to meet you, Alex. I am Kan Garr. I am a host.");
}

#[test]
fn what_is_told_is_not_asked_about_when_the_question_after_it_is_answered() {
    // The plain "I see." to the first sentence gives way to the answer to the second.
    assert_eq!(said("I am a hunter. What do you do?"), "I am a host.");
}

#[test]
fn a_courtesy_before_words_not_read_is_answered_and_the_rest_is_not_asked_about() {
    assert_eq!(said("Thank you, that is all."), "You are very welcome.");
    assert_eq!(said("OK, thanks."), "You are very welcome.");
}

#[test]
fn two_sentences_of_one_plan_are_answered_once() {
    let twice = said("I am Alex. I am Alex.");
    assert_eq!(twice, said("I am Alex."));
    // "I have no coins." and "Can I work for you?" both end in the host's one answer about work.
    assert_eq!(said("I have no coins. Can I work for you?").matches("I don't have work.").count(), 1);
}

#[test]
fn the_lines_that_were_answered_part_by_part_still_are() {
    let rows = [
        ("Hello. Do you sell bread?", "The bread costs 2 coins."),
        ("Hello, do you sell bread?", "The bread costs 2 coins."),
        ("Thanks. Goodbye.", "You are very welcome. Farewell."),
        ("Sorry, where is the inn?", "The inn is The Ember Plow."),
        ("I see. And where is the forge?", "The forge is Harlley Joinery."),
        ("Hi! How are you today?", "I am well."),
        ("Hello, I am Alex.", "Nice to meet you, Alex. I am Kan Garr."),
        ("Wina, where is the forge?", "The forge is Harlley Joinery."),
        ("Please, tell me your name.", "My name is Kan Garr."),
        ("I am new here. Where can I sleep?", "You can sleep at The Ember Plow."),
    ];
    for (line, expected) in rows {
        let reply = not_asked_again(line);
        assert!(reply.contains(expected), "{line}: {reply}");
    }
}

#[test]
fn a_comma_inside_a_sentence_is_no_cut() {
    for line in ["Bread, please.", "Wina, where is the forge?", "Please, tell me your name."] {
        let a = lingua::english::Engine.analyze(line, &lingua::speech_plan::LanguageContext::everything());
        assert!(a.sentences.len() <= 1, "{line}: {:?}", a.sentences.iter().map(|s| s.utt.act).collect::<Vec<_>>());
    }
    let a = lingua::english::Engine.analyze("I need bread, a lamp and rope.", &lingua::speech_plan::LanguageContext::everything());
    assert!(a.sentences.len() <= 1);
    let a = lingua::english::Engine.analyze("If you can, help me.", &lingua::speech_plan::LanguageContext::everything());
    assert!(a.sentences.len() <= 1);
}

#[test]
fn a_line_of_four_sentences_is_answered_in_at_most_three_parts() {
    let mut f = organic();
    let out = tell_host(&mut f, "Hello. Who are you? Where is the inn? What do you sell?");
    let reply: Vec<String> = out.into_iter().map(|s| s.utter.text).collect();
    assert!(!reply.is_empty());
    assert!(crate::reply::last_turn_parts().expect("a turn") <= 3, "{reply:?}");
}

#[test]
fn a_line_is_cut_in_the_reader_whoever_hears_it() {
    use lingua::acts::{Act, Wh};
    let cx = lingua::speech_plan::LanguageContext::everything();
    let acts = |line: &str| lingua::english::Engine.analyze(line, &cx).sentences.iter().map(|s| s.utt.act).collect::<Vec<_>>();
    assert_eq!(acts("Nice to meet you. My name is Alex."), [Act::Greet, Act::Assert]);
    assert_eq!(acts("I am Alex. Who are you?"), [Act::Assert, Act::AskWh(Wh::Who)]);
    assert_eq!(acts("Thank you, that is all."), [Act::Thank]);
    assert_eq!(acts("OK, thanks."), [Act::Accept, Act::Thank]);
}
