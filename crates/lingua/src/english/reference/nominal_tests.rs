//! A phrase asked alone is read as the question it is short for, by the class of the phrase.

use super::super::{LanguageContext, LanguageEngine, Engine};

fn said(line: &str) -> String {
    let read = Engine.analyze(line, &LanguageContext::everything());
    let first = read.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
    crate::english::speech::heard(first).0.spell()
}

fn same(pairs: &[(&str, &str)]) {
    for (short, whole) in pairs {
        assert_eq!(said(short), said(whole), "{short}");
    }
}

#[test]
fn a_thing_of_the_listener_asked_alone_is_what_it_is() {
    same(&[("Your trade?", "What is your trade?"), ("Your age?", "What is your age?"), ("Your house?", "What is your house?"),
        ("Your axe?", "What is your axe?"), ("Your family?", "What is your family?"), ("Your wares?", "What are your wares?")]);
}

#[test]
fn a_place_is_asked_where_and_a_person_who() {
    same(&[("The well?", "Where is the well?"), ("The mill?", "Where is the mill?"), ("The inn?", "Where is the inn?"),
        ("The mayor?", "Who is the mayor?"), ("The smith?", "Who is the smith?"), ("The baker?", "Who is the baker?")]);
}

#[test]
fn a_possessor_named_before_the_thing_is_asked_what() {
    same(&[("This town's name?", "What is this town's name?"), ("The inn's name?", "What is the inn's name?"), ("The smith's name?", "What is the smith's name?"),
        ("The baker's shop?", "What is the baker's shop?")]);
}

#[test]
fn a_time_alone_asks_what_one_does_then() {
    same(&[("Yesterday?", "What did you do yesterday?"), ("Last night?", "What did you do last night?"),
        ("Tomorrow?", "What will you do tomorrow?"), ("Tonight?", "What are you doing tonight?")]);
}

#[test]
fn a_state_alone_asks_whether_the_listener_is_so() {
    same(&[("Tired?", "Are you tired?"), ("Hungry?", "Are you hungry?"), ("All well?", "Are you well?"), ("Busy today?", "Are you busy today?")]);
}

#[test]
fn somewhere_to_do_a_thing_asks_whether_there_is() {
    same(&[("Somewhere to eat?", "Is there somewhere to eat?"), ("Somewhere to sleep?", "Is there somewhere to sleep?"),
        ("Somewhere to stay?", "Is there somewhere to stay?")]);
}
