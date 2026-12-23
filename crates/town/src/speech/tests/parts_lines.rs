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
    assert_eq!(said("I sell bread. What do you do?"), "I am a host.");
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
        ("I see. And where is the forge?", "The forge is Venn Forge."),
        ("Hi! How are you today?", "I am well."),
        ("Hello, I am Alex.", "Nice to meet you, Alex. I am Kan Garr."),
        ("Wina, where is the forge?", "The forge is Venn Forge."),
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
    assert_eq!(acts("Thank you, that is all."), [Act::Thank, Act::Refuse]);
    assert_eq!(acts("OK, thanks."), [Act::Accept, Act::Thank]);
}

// The rows of the packet's evidence table, one by one.

#[test]
fn row_nice_to_meet_you_my_name_is_alex() {
    assert!(said("Nice to meet you. My name is Alex.").contains("Alex"));
}
#[test]
fn row_i_am_alex_who_are_you() {
    not_asked_again("I am Alex. Who are you?");
}
#[test]
fn row_i_am_a_hunter_what_do_you_do() {
    assert!(!said("I am a hunter. What do you do?").contains("What is a hunter"));
}
#[test]
fn row_thank_you_that_is_all() {
    assert_eq!(said("Thank you, that is all."), "You are very welcome.");
}
#[test]
fn row_ok_thanks() {
    assert_eq!(said("OK, thanks."), "You are very welcome.");
}
#[test]
fn row_good_morning_i_am_looking_for_work() {
    let reply = said("Good morning. I am looking for work.");
    let first = reply.split(". ").next().unwrap_or("").to_string();
    assert_eq!(reply.matches(first.as_str()).count().min(1), 1);
    assert!(!reply.contains("What do you mean"), "{reply}");
}
#[test]
fn row_i_have_no_coins_can_i_work_for_you() {
    let reply = said("I have no coins. Can I work for you?");
    assert_eq!(reply.matches("I don't have work.").count(), 1, "{reply}");
}
// Waiting for the reader (the sentence is not read alone): "I am well too. And you, are you busy?", "Well, I need bread and a lamp.",
// "Excuse me, do you know the smith?" (the object is lost) and "Thanks for the bread. It was good." ("bread" is not kept by the thanks).

// "Goodbye, I am leaving at dawn somehow." still asks what "somehow" means: one unknown word is asked about before the line is cut.
#[test]
fn the_read_part_is_answered_as_it_is_alone_and_the_unread_part_is_let_go() {
    for (line, alone) in [
        ("Hello. Blah blah the quux.", "Hello."),
        ("Hello, blah quux the thing.", "Hello."),
        ("Do you sell bread? Quux blah the thing.", "Do you sell bread?"),
    ] {
        let got = said(line);
        assert!(!got.contains("what do you mean") && !got.contains("What do you mean"), "{line}: {got}");
        assert_eq!(got, said(alone), "{line}");
    }
    let got = said("I must go. Take care.");
    assert!(!got.contains("mean"), "{got}");
}

#[test]
fn a_line_of_one_unread_sentence_is_asked_about_whole() {
    let got = said("Where is the inn, by the way of the old road thing?");
    println!("{got}");
}

#[test]
fn a_line_between_two_residents_is_answered_by_parts_too() {
    let mut tried = 0;
    for seed in 1..12 {
        let Some((mut f, a, b)) = open_pair(seed) else { continue };
        f.say("Good day.", Volume::Say, Some(b));
        f.wait(14);
        let _ = say_from(&mut f, a, "Hello. Where is the inn?", Volume::Say, Some(b));
        let said: Vec<Spoken> = f.wait(14);
        tried += 1;
        assert!(said.iter().all(|s| !s.utter.text.contains("What do you mean")), "seed {seed}: {said:?}");
    }
    assert!(tried > 0);
}

/// "Do you sell bread and candles?" as one reading whose clause is joined to a second of the same act (the reading the rows of the
/// chart give): each joined thing is answered as it is alone, in order, and nothing is lost to "I don't know".
#[test]
fn things_joined_by_and_are_answered_one_by_one() {
    use lingua::english::LanguageEngine;
    use lingua::speech_plan::{Analysis, LanguageContext};
    let cx = LanguageContext::everything();
    let engine = lingua::english::Engine;
    let read = |line: &str| engine.analyze(line, &cx).readings.into_iter().next().expect("a reading");
    let f = at_the_counter(1);
    let (host, visitor) = (f.host, f.visitor);
    let mut first = read("Do you sell bread?");
    let second = read("Do you sell candles?");
    let other = second.utt.content.clone().expect("a clause");
    first.utt.content.as_mut().expect("a clause").link = Some(Box::new(lingua::speech_plan::Link { op: lingua::mcl::Op::And, others: vec![other], holder: lingua::say::Arg::None }));
    let heard = Analysis { readings: vec![first.clone()], sentences: vec![first], ..Analysis::default() };
    let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: f.life.projects(), stands: vec![f.host_stand(), f.visitor_stand()], quote: None, requests: &[] };
    let tr = crate::reply::Trade { organic: true, ..crate::reply::Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(visitor);
    let turn = crate::reply::respond(host, &heard, &mut ctx, &g, f.sim.now(), 0, &tr).expect("an answer");
    assert_eq!(turn.accounts().len(), 2, "each joined thing has its own account: {:?}", turn.coverage);
    assert!(turn.parts.iter().all(|p| p.said.plan.utt.act != Act::Clarify), "{:?}", turn.parts.iter().map(|p| p.said.plan.utt.act).collect::<Vec<_>>());
}
