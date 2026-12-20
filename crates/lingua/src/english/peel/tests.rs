use super::*;

fn core(line: &str) -> String {
    peel(line, &["Alta", "Reed"]).map_or_else(|| line.to_string(), |p| p.core)
}

fn kinds(line: &str) -> Vec<Kind> {
    peel(line, &["Alta", "Reed"]).map_or_else(Vec::new, |p| p.marks.iter().map(|m| m.kind).collect())
}

#[test]
fn the_words_of_talk_come_off_in_any_number() {
    for line in [
        "So what do you do?", "Well, what do you do?", "Tell me, what do you do?", "Alta, what do you do?", "What do you do, friend?", "What do you do mate?",
        "What do you do then?", "What do you do, eh?", "What do you do exactly?", "What exactly do you do?", "What do you actually do?",
        "What the heck do you do?", "So, Alta, what do you do then?", "By the way, what do you do, if I may ask?", "Hey friend, what do you do exactly?",
        "Hey! What do you do?", "What do you do? Tell me.", "And what do you do, Alta Reed?", "What do you do, like I said"
    ] {
        if line.ends_with("said") {
            assert_eq!(core(line), line, "words the file does not have stay");
        } else {
            assert_eq!(core(line), "What do you do?", "{line}");
        }
    }
    assert_eq!(core("so what do you do"), "what do you do", "the case and the missing mark stay");
}

#[test]
fn each_thing_taken_off_is_kept_as_a_mark_with_its_place() {
    let line = "Hey, Alta, what do you usually do then?";
    let p = peel(line, &["Alta"]).expect("peeled");
    assert_eq!(p.core, "What do you do?");
    let got: Vec<(Kind, &str)> = p.marks.iter().map(|m| (m.kind, m.text.as_str())).collect();
    assert_eq!(got, [(Kind::Greet, "Hey"), (Kind::Address, "Alta"), (Kind::Often, "usually"), (Kind::Tail, "then")]);
    for m in &p.marks {
        assert_eq!(&line[m.span.0..m.span.1], m.text);
    }
    assert_eq!(p.marks[2].grade, Some(80));
    assert!(p.has(Kind::Often) && !p.has(Kind::Tag));
}

#[test]
fn a_word_that_means_something_stays() {
    for line in [
        "So what?", "Hello, Alta.", "Hello, my friend.", "So long, stranger!", "Well done, Alta!", "What happened then?", "Where did you go then?", "How often do you bake?",
        "Say that again.", "When will you come again?", "Who is the boss?", "Is he your friend?", "Where is Alta?", "So do I.", "Tell me about yourself.", "Yes, I do.",
        "I have a question about the mill.", "Is that right?", "It is not really mine.", "What do you do?", "And you?", "Hello", "", "?!",
    ] {
        let stays = core(line);
        // an address after a comma may go, the rest of the line stays
        let bare = line.replace(", stranger", "").replace(", Alta!", "!");
        assert!(stays == line || stays == bare, "{line} -> {stays}");
    }
    assert_eq!(core("What does \"then\" mean, friend?"), "What does \"then\" mean, friend?", "a quotation is left alone");
    assert_eq!(core("I am Tom. Who are you then?"), "I am Tom. Who are you then?", "two sentences are not one");
}

#[test]
fn a_word_of_talk_that_is_part_of_the_line_stays() {
    // a question that is told is not a question with a word before it
    assert_eq!(core("Tell me where the inn is."), "Tell me where the inn is.");
    assert_eq!(core("Can I ask where the inn is?"), "Can I ask where the inn is?");
    assert_eq!(core("Tell me where is the inn?"), "Where is the inn?");
    // a word to the one spoken to is not the noun it describes
    for line in ["Tom is my only friend.", "He is a close friend.", "Tom is Alta's friend.", "Who is Tom\u{2019}s mate?"] {
        assert_eq!(core(line), line, "{line}");
    }
    // the words of one wording stand together
    assert_eq!(core("Hello, there is bread."), "There is bread.");
    assert_eq!(kinds("Hello, there is bread."), [Kind::Greet]);
    assert_eq!(core("Hello there, Alta."), "Hello there.");
    assert_eq!(core("Hello again, Alta."), "Hello again.");
    assert_eq!(core("Hello there, what do you do?"), "What do you do?");
    // a tag asks
    assert_eq!(core("Go left, right."), "Go left, right.");
    assert_eq!(core("I need bread, yes."), "I need bread, yes.");
    assert_eq!(core("You work here, no?"), "You work here.");
    // "generally" is a frequency, but not in "generally speaking"
    assert_eq!(core("Generally speaking, what do you do?"), "Generally speaking, what do you do?");
    assert_eq!(core("What do you generally do?"), "What do you do?");
}

#[test]
fn courtesy_comes_off_and_a_told_question_keeps_it() {
    assert_eq!(core("Could you tell me, what do you do?"), "What do you do?");
    assert_eq!(kinds("Could you please tell me what is your name?"), [Kind::Soft]);
    assert_eq!(core("What do you do, thanks?"), "What do you do?");
    assert_eq!(core("Who says thanks?"), "Who says thanks?");
    assert_eq!(core("Could you tell me where the inn is?"), "Could you tell me where the inn is?");
    assert_eq!(courtesies().len(), 49);
    assert!(courtesies().iter().any(|c| c.words == "please" && c.place == Place::Any && !c.before_wh));
}

#[test]
fn each_sentence_of_a_line_loses_its_own_noise() {
    let each = |line: &str| peel_each(line, &["Alta", "Reed"]);
    let p = each("I am Tom. So what do you do, mate?").expect("noise came off");
    assert_eq!(p.core, "I am Tom. What do you do?");
    for m in &p.marks {
        assert_eq!(&"I am Tom. So what do you do, mate?"[m.span.0..m.span.1], m.text);
    }
    assert_eq!(each("So what do you do, mate?"), None, "one sentence is the other reader's");
    assert_eq!(each("I am Tom. What do you do?"), None, "nothing came off");
    // how often speaks of its own sentence, so that sentence stays
    assert_eq!(each("So, I am Tom. Do you usually work here?").map(|p| p.core), Some("I am Tom. Do you usually work here?".to_string()));
    // the point in a number ends nothing
    assert_eq!(each("It costs 3.50. Well, who are you?").map(|p| p.core), Some("It costs 3.50. Who are you?".to_string()));
}

#[test]
fn an_address_is_told_from_a_part_of_the_sentence() {
    assert!(addresses("mate", "do", false) && addresses("stranger", "bread", true));
    assert!(!addresses("stranger", "do", false) && !addresses("lad", "the", false) && !addresses("friend", "alta's", false));
    assert!(!addresses("bread", "some", true));
}

#[test]
fn again_and_a_tag_are_social() {
    assert_eq!((core("What was your name again?").as_str(), kinds("What was your name again?")), ("What was your name?", vec![Kind::Again]));
    assert_eq!((core("You are the baker, right?").as_str(), kinds("You are the baker, right?")), ("You are the baker.", vec![Kind::Tag]));
    assert_eq!(core("What do you do, right?"), "What do you do?");
    assert_eq!(core("You're the baker, aren't you?"), "You're the baker.");
}

#[test]
fn how_often_comes_off_from_anywhere() {
    for (line, want) in [
        ("What do you usually do?", "What do you do?"), ("Usually, what do you do?", "What do you do?"), ("Do you feed the hens every day?", "Do you feed the hens?"),
        ("Do you go to the mill most days?", "Do you go to the mill?"), ("Do you often bake bread?", "Do you bake bread?"),
    ] {
        assert_eq!(core(line), want);
        assert_eq!(kinds(line), [Kind::Often], "{line}");
    }
}

#[test]
fn the_file_is_read_and_every_section_has_rows() {
    for k in [Kind::Open, Kind::Greet, Kind::Address, Kind::Tail, Kind::Again, Kind::Tag, Kind::Middle, Kind::Often] {
        assert!(rows().iter().any(|r| r.kind == k), "{k:?}");
    }
    for r in rows() {
        assert!(r.words.iter().all(|w| w.chars().all(|c| c.is_lowercase() || c.is_ascii_digit())), "lower case, no apostrophes: {:?}", r.words);
    }
    assert!(lists("tell me") && !lists("the mill"));
}
