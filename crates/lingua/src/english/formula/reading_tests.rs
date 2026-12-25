//! Lines the chart reads through constructions of the package, and the words the trades are said by.

use crate::concepts::Concept;
use crate::english::graph::view;
use crate::english::{lexicon, LanguageContext};

fn message(line: &str) -> String {
    view(line, &LanguageContext::everything()).message.unwrap_or_else(|| panic!("{line}: unread"))
}

fn reads(lines: &[&str], act: &str, holds: &str) {
    for line in lines {
        let m = message(line);
        assert!(m.starts_with(act) && m.contains(holds), "{line}: {m}");
    }
}

#[test]
fn a_unit_of_an_amount_is_not_the_good() {
    reads(&["How much is a sack of salt?", "Do you have a lot of flour?"], "mcl1 Ask", "D ");
    reads(&["Can I have a sack of salt?"], "mcl1 Request", "D Salt");
    reads(&["I would like a little water."], "mcl1 Assert", "D Water");
    reads(&["A few apples, please."], "mcl1 Request", "D Apple");
}

#[test]
fn two_things_with_no_verb_are_a_choice() {
    reads(&["Bread or meat?", "Water or milk?"], "mcl1 AskIf", "Op Or");
}

#[test]
fn a_clause_after_somebody_tells_who_is_meant() {
    reads(&["Do you know someone who will not forgive you?"], "mcl1 AskIf", "Op Rel");
}

#[test]
fn whether_there_is_somebody_asks_who() {
    reads(&["Is there anyone who sells rope?", "Is there anyone who can help me?"], "mcl1 AskWh", "agent:n1");
}

#[test]
fn what_a_thing_is_kept_or_known_for_is_its_purpose() {
    reads(&["What is salt used for?", "What is the well kept for?", "What is the shrine known for?"], "mcl1 AskWh", "purpose:n3");
}

#[test]
fn good_day_takes_leave_after_thanks_or_a_closing_word() {
    reads(&["Thank you, good day.", "Well then, good day to you.", "Good day to you then."], "mcl1 Farewell", "");
    reads(&["Good day."], "mcl1 Greet", "");
}

#[test]
fn later_alone_takes_leave() {
    reads(&["Later.", "Later,", "See you later."], "mcl1 Farewell", "");
}

#[test]
fn the_trades_are_said_as_carpenter_and_warden_and_read_by_both_words() {
    for (concept, said, read) in [(Concept::Builder, "carpenter", "builder"), (Concept::Guard, "warden", "guard")] {
        assert_eq!(lexicon::noun_word(concept, false), said);
        for word in [said, read] {
            assert_eq!(lexicon::lookup(word).noun, Some((concept, false)), "{word}");
        }
    }
}
