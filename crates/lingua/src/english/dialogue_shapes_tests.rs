//! The sentence shapes of plain talk (`languages/en/constructions/chart-0.ron`, packet A of the talk wave): each line reads as
//! the act its form has, with the event and the roles its words fill. A line is tried as typed, in lower case and with no final
//! mark where it has one.

use super::*;
use crate::mcl::{legend, Node};

/// The act, the root event and its roles, in the order of the message, of the best reading of a line.
pub(super) fn read_as(line: &str) -> Option<(String, String, Vec<String>)> {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(line, &cx);
    let m = speech::heard(a.readings.first()?).0;
    let Node::Ev { concept, roles, .. } = m.nodes.first()? else { return None };
    let roles = roles.iter().map(|(r, _)| format!("{r:?}")).collect();
    Some((m.act.name().to_string(), legend::name_of(*concept).to_string(), roles))
}

/// The node a role of the root event points at, spelled as MCL spells it.
pub(super) fn node_of(line: &str, role: &str) -> Option<String> {
    let cx = LanguageContext::everything();
    let a = Engine.analyze(line, &cx);
    let m = speech::heard(a.readings.first()?).0;
    let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
    let (_, id) = roles.iter().find(|(r, _)| format!("{r:?}") == role)?;
    Some(format!("{:?}", m.nodes[usize::from(id.0)]))
}

/// Whether every form of a line reads as the act and event, with these roles among those it fills.
pub(super) fn reads(forms: &[&str], act: &str, event: &str, roles: &[&str]) {
    for line in forms {
        let Some((a, e, r)) = read_as(line) else { panic!("{line:?} is not read") };
        assert_eq!((a.as_str(), e.as_str()), (act, event), "{line:?}");
        for role in roles {
            assert!(r.iter().any(|x| x == role), "{line:?} fills {r:?}, not {role}");
        }
    }
}

#[test]
fn how_do_i_get_there_asks_the_way() {
    reads(&["How do I get there?", "how do i get there"], "AskWh", "Be", &["Theme", "Place"]);
    reads(&["How do I get to the mill?", "how do i get to the mill"], "AskWh", "Be", &["Theme", "Place"]);
    reads(&["How do I get that thing?"], "AskWh", "Get", &["Agent", "Theme", "Instrument"]);
}

#[test]
fn what_jobs_are_there_asks_for_work() {
    reads(&["What jobs are there?", "what jobs are there"], "AskIf", "Be", &["Theme", "Place"]);
}

#[test]
fn how_is_business_asks_the_quality() {
    reads(&["How's business?", "How is business?", "how is your work"], "AskWh", "Be", &["Theme", "Quality"]);
}

#[test]
fn what_do_you_think_of_asks_what_do_you_like_asks() {
    reads(&["What do you think of the smith?", "what do you think about the smith"], "AskIf", "Like", &["Agent", "Patient"]);
    assert_eq!(read_as("What do you think of the smith?"), read_as("Do you like the smith?"));
}

#[test]
fn an_object_question_with_do_asks_the_object() {
    reads(&["Who do you like?", "who do you like"], "AskWh", "Like", &["Agent", "Patient"]);
    reads(&["What do you sell?", "what do you sell"], "AskWh", "Sell", &["Agent", "Theme"]);
}

#[test]
fn a_do_question_with_no_object_is_a_question() {
    // "dream" and "sing" name an event of the legend now: the line reads with its own event.
    reads(&["Do you dream?"], "AskIf", "Dream", &["Agent"]);
    reads(&["Can you sing?"], "AskIf", "Sing", &["Agent"]);
    reads(&["Do you believe me?", "do you believe me"], "AskIf", "Believe", &["Agent", "Topic"]);
    reads(&["Have you ever been in love?", "have you ever been in love"], "AskIf", "Do", &["Agent"]);
}

#[test]
fn an_adjective_and_a_noun_after_be_ask_the_quality() {
    reads(&["Is the smith a good man?", "is the smith a good man"], "AskIf", "Be", &["Theme", "Quality"]);
    reads(&["Is this a good town?", "is this a good town"], "AskIf", "Be", &["Theme", "Quality"]);
    assert!(node_of("Is this a good town?", "Quality").is_some_and(|q| q.contains("Desc")));
}

#[test]
fn the_weather_and_the_day_are_the_theme() {
    reads(&["It is cold today.", "it is cold today"], "Assert", "Be", &["Theme", "Quality", "Time"]);
    reads(&["Long day?"], "AskIf", "Be", &["Theme", "Quality"]);
}

#[test]
fn look_and_seem_with_an_adjective_say_the_quality_of_the_addressee() {
    reads(&["You look tired.", "you look tired", "You seem tired."], "Assert", "Be", &["Theme", "Quality"]);
}

#[test]
fn can_you_asks_whether_the_addressee_can() {
    reads(&["Can you dream?"], "AskIf", "Dream", &["Agent"]);
}

#[test]
fn got_for_have_asks_for_stock() {
    for line in ["u got bread?", "You got bread?", "Got any bread?", "you got bread"] {
        assert_eq!(read_as(line), read_as("Do you have bread?"), "{line:?}");
    }
}

#[test]
fn would_like_wants() {
    assert_eq!(read_as("I would like a meal."), read_as("I want a meal."));
}

#[test]
fn anything_to_eat_asks_for_food() {
    assert_eq!(read_as("Is there anything to eat?"), read_as("Do you have food?"));
}

#[test]
fn a_direction_of_here_is_a_place() {
    reads(&["What is north of here?", "what is north of here"], "AskWh", "Be", &["Theme", "Place"]);
}

#[test]
fn purpose_and_material_are_asked() {
    reads(&["What is an axe for?", "What is salt used for?", "what is salt used for"], "AskWh", "Use", &["Theme", "Purpose"]);
    reads(&["What is bread made of?", "what is bread made of"], "AskWh", "Make", &["Theme", "Source"]);
}

#[test]
fn advice_is_asked_with_should() {
    reads(&["What should I do?", "What should I do first?", "what should i do first"], "AskWh", "Do", &["Agent", "Theme"]);
    assert_eq!(read_as("What should I do first?"), read_as("What should I do?"));
}

#[test]
fn where_are_you_from_asks_the_source() {
    reads(&["Where are you from?", "where am i from", "Where am I from?"], "AskWh", "Come", &["Agent", "Place"]);
}

#[test]
fn work_for_me_asks_for_work_and_offers_it() {
    assert_eq!(read_as("Do you have any work for me?"), read_as("Is there any work in town?"));
    reads(&["Can I work for you?", "can i work for you"], "Assert", "Need", &["Agent", "Theme"]);
}

/// The words of the line the analysis reports as known by their class only: what the hearer asks about.
fn reported(line: &str) -> Vec<String> {
    let a = Engine.analyze(line, &LanguageContext::everything());
    a.class_only.iter().map(|&(s, e)| line[s..e].to_lowercase()).collect()
}

#[test]
fn a_verb_with_no_event_is_reported_and_the_act_stays() {
    for (line, act, word) in [
        ("Do you trust?", "AskIf", "trust"),
        ("Can you fear?", "AskIf", "fear"),
        ("Have you ever been in love?", "AskIf", "love"),
        ("Can you trust?", "AskIf", "trust"),
        ("do you trust", "AskIf", "trust"),
    ] {
        assert_eq!(read_as(line).map(|r| r.0).as_deref(), Some(act), "{line:?}");
        assert_eq!(reported(line), vec![word.to_string()], "{line:?}");
    }
    // a verb that names an event is no such word (dream, sing and like name one)
    for line in ["Who do you like?", "Do you dream?", "Can you sing?"] {
        assert!(reported(line).is_empty(), "{line:?}");
    }
}

#[test]
fn you_got_is_a_question_only_as_one() {
    assert_eq!(read_as("You got bread?").map(|r| (r.0, r.1)), Some(("AskIf".into(), "Have".into())));
    assert_ne!(read_as("You got the bread.").map(|r| r.0).as_deref(), Some("AskIf"));
}
