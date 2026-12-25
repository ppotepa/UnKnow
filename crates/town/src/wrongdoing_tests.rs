use kernel::PersonId;
use lingua::mcl::{legend, Message, Node};
use lingua::speech_plan::LanguageContext;

use super::{normalised, rules, Whose};
use crate::test_tongue::tongue;

const BY: PersonId = PersonId(900);
const TO: PersonId = PersonId(1);

fn heard(line: &str) -> Message {
    let r = tongue().analyze(line, &LanguageContext::everything()).readings.into_iter().next().unwrap_or_else(|| panic!("{line}: no reading"));
    tongue().heard(&r).0
}

fn event(m: &Message) -> &'static str {
    match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => legend::name_of(*concept),
        _ => "?",
    }
}

#[test]
fn every_example_of_a_deed_is_named_for_what_it_amounts_to() {
    for rule in &rules().rules {
        for line in &rule.examples {
            let got = normalised(&heard(line), BY, TO, Whose::default());
            assert_eq!(event(&got), legend::name_of(rule.to), "{line}");
            assert!(got.validate().is_ok(), "{line}");
        }
    }
}

#[test]
fn ones_own_thing_is_not_stolen() {
    for line in ["I took my own purse.", "I paid for it."] {
        let m = heard(line);
        assert_eq!(normalised(&m, BY, TO, Whose::default()), m, "{line}");
    }
}

#[test]
fn a_simile_to_a_thing_is_an_insult_and_a_bad_word_on_what_is_theirs_is_against_them() {
    let m = heard("You look like a sack of wet turnips.");
    assert_eq!(crate::slight::classify_with(&m, BY, TO, true), Some(crate::slight::Kind::Insult));
    assert_eq!(crate::slight::classify_with(&m, BY, TO, false), None);
    assert_eq!(crate::answers::statement::listener_side(&heard("Your bread is terrible.")), Some(false));
}
