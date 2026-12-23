//! More sentence shapes of plain talk (`languages/en/constructions/chart-0b.ron`, packet A2 of the talk wave, worker b): each
//! line reads as the act its form has, with the event and the roles its words fill, or as the line it paraphrases.

use super::*;
use crate::mcl::{legend, Node};

/// The act, the root event and its roles, in the order of the message, of the best reading of a line.
fn read_as(line: &str) -> Option<(String, String, Vec<String>)> {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(line, &cx);
    let m = speech::heard(a.readings.first()?).0;
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    let roles = roles.iter().map(|(r, _)| format!("{r:?}")).collect();
    Some((m.act.name().to_string(), legend::name_of(*concept).to_string(), roles))
}

/// The act of the best reading of a line.
fn act_of(line: &str) -> Option<String> {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(line, &cx);
    Some(speech::heard(a.readings.first()?).0.act.name().to_string())
}

/// Whether every form of a line reads as the act and event, with these roles among those it fills.
fn reads(forms: &[&str], act: &str, event: &str, roles: &[&str]) {
    for line in forms {
        let Some((a, e, r)) = read_as(line) else { panic!("{line:?} is not read") };
        assert_eq!((a.as_str(), e.as_str()), (act, event), "{line:?}");
        for role in roles {
            assert!(r.iter().any(|x| x == role), "{line:?} fills {r:?}, not {role}");
        }
    }
}

#[test]
fn where_can_i_find_asks_where_the_person_is() {
    reads(&["Where can I find the smith?", "where do i find the smith"], "AskWh", "Be", &["Theme", "Place"]);
}

#[test]
fn an_apology_reads_as_its_plain_form_and_a_wish_is_asked_for() {
    assert_eq!(read_as("Pardon me."), read_as("Excuse me."));
    // it asks for the wish that "Good luck." is
    assert_eq!(act_of("Wish me luck.").as_deref(), Some("Request"));
}

#[test]
fn news_asked_in_other_words_is_the_news_question() {
    reads(&["Tell me something new.", "Anything interesting?", "What is new?"], "AskWh", "Happen", &["Topic"]);
}

#[test]
fn closing_an_order_is_a_refusal_of_more() {
    for line in ["That is all.", "That is it.", "Nothing else.", "That will be all, thank you.", "That will be all.", "That is all, thanks.", "That's everything."] {
        assert!(act_of(line).is_some(), "{line:?}");
        assert_eq!(act_of(line), act_of("No, thank you."), "{line:?}");
    }
}

#[test]
fn a_degree_word_adds_nothing() {
    for (with, without) in [("You are very kind.", "You are kind."), ("I am really tired.", "I am tired."), ("It is so cold.", "It is cold.")] {
        assert!(read_as(without).is_some(), "{without:?}");
        assert_eq!(read_as(with), read_as(without), "{with:?}");
    }
}

#[test]
fn a_price_called_high_or_changed_reads_as_an_objection() {
    assert_eq!(act_of("That is expensive."), act_of("That is too expensive."));
    assert_eq!(read_as("A little less?"), read_as("That is too much."));
    // a request to lower the price is the refusal of it as it stands (the trade rows of answers-1d.ron)
    for line in ["Can you make it cheaper?", "Can you lower the price?", "Could you lower the price?", "Can you go lower?"] {
        assert_eq!(read_as(line).map(|r| r.0).as_deref(), Some("Refuse"), "{line:?}");
    }
}

#[test]
fn where_is_a_thing_sold_asks_who_sells_it() {
    assert!(read_as("Where is bread sold?").is_some());
    assert_eq!(read_as("Where is bread sold?"), read_as("Who sells bread?"));
}

#[test]
fn been_to_and_seen_are_the_addressees_own_past() {
    reads(&["Have you been to London?", "Have you ever been to the forest?"], "AskIf", "Go", &["Agent", "Goal"]);
    reads(&["Have you seen the sea?", "Have you ever seen the sea?"], "AskIf", "See", &["Agent", "Theme"]);
    reads(&["Have you ever met the mayor?"], "AskIf", "Meet", &["Agent"]);
    reads(&["Have you ever heard the news?"], "AskIf", "Hear", &["Agent"]);
}

#[test]
fn one_stands_for_the_kind_last_named() {
    reads(&["Do you have one?"], "AskIf", "Have", &["Agent", "Theme"]);
}

#[test]
fn two_things_joined_are_one_message() {
    for line in ["I need bread and a lamp.", "I want a lamp and rope."] {
        let cx = LanguageContext::everything();
        let a = Engine.analyze(line, &cx);
        let m = speech::heard(a.readings.first().unwrap_or_else(|| panic!("{line:?} is not read"))).0;
        assert!(matches!(m.nodes.first(), Some(Node::Op { op: crate::mcl::Op::And, .. })), "{line:?}");
    }
}

#[test]
fn what_a_kind_is_like_asks_to_be_told_about_it() {
    for line in ["What is a boar like?", "What are deer like?"] {
        assert!(read_as(line).is_some(), "{line:?}");
    }
    assert_eq!(read_as("What is a boar like?"), read_as("Tell me about a boar."));
    assert_eq!(read_as("What are deer like?"), read_as("Tell me about deer."));
    // "to see" asks about the town (the other shape lane's row), with or without the place
    assert_eq!(read_as("What is there to see in town?"), read_as("What is there to see?"));
    // a pronoun is the reference lane's: "What is he like?" keeps its reading
    assert_ne!(act_of("What is he like?"), Some("AskWh".to_string()));
}

#[test]
fn small_questions_read_as_the_line_they_ask() {
    assert_eq!(read_as("What is there to do in town?"), read_as("What can I do?"));
    assert_eq!(read_as("How well do you know the mayor?"), read_as("Do you know the mayor?"));
    assert_eq!(read_as("Who can tell me about the forest?"), read_as("Who should I ask about the forest?"));
    assert_eq!(read_as("Any advice?"), read_as("What should I do?"));
    assert_eq!(read_as("What would you do?"), read_as("What should I do?"));
    assert_eq!(read_as("And the mill, where is that?"), read_as("Where is the mill?"));
}

#[test]
fn news_in_other_words_and_a_lower_price_and_more_shapes_are_read() {
    reads(&["Anything interesting?"], "AskWh", "Happen", &["Topic"]);
    // "Anything new?" is a way of asking for the news (self-2.ron)
    reads(&["Anything new?"], "AskWh", "Be", &["Theme", "Quality"]);
    for line in ["Who keeps the inn?", "Do you know the baker well?", "The inn, is it far?", "And the smith, who is that?"] {
        assert!(read_as(line).is_some(), "{line:?}");
    }
    assert!(act_of("Pardon me.").is_some());
    assert_eq!(read_as("What would you do?"), read_as("What can I do?"));
}
