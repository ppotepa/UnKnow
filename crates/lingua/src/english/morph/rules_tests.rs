//! The tables of rules give, for every word of the lexicon the hand-written rules treat as regular, the form the
//! hand-written rules give.

use super::*;
use crate::english::entry::ENTRIES;
use crate::english::irregular::{IRREGULAR_ADJS, IRREGULAR_NOUNS, IRREGULAR_VERBS};
use crate::english::morph::{adj_form, noun_form, verb_form, AForm, Cat, NForm, VForm};
use grammar::morph::apply;

/// How many differences a failure lists.
const SHOWN: usize = 40;

fn fail_with(what: &str, found: &[String]) {
    let listed: Vec<&str> = found.iter().take(SHOWN).map(String::as_str).collect();
    assert!(found.is_empty(), "{} {what}; the first {}:\n{}", found.len(), listed.len(), listed.join("\n"));
}

#[test]
fn every_example_of_the_rules_gives_its_form() {
    let mut found = Vec::new();
    for &(paradigm, word, form) in MORPH_EXAMPLES {
        let want = if form.is_empty() { None } else { Some(form.to_string()) };
        let got = apply(&MORPH, paradigm, word);
        if got != want {
            found.push(format!("paradigm {paradigm} {word:?}: {got:?}, example {want:?}"));
        }
    }
    assert!(!MORPH_EXAMPLES.is_empty());
    fail_with("examples differ", &found);
}

/// Every form of a regular word of the lexicon from the tables equals the hand-written form. A word the
/// hand-written tables give a form of its own is left out of that form's comparison.
#[test]
fn the_tables_give_the_forms_the_hand_written_rules_give() {
    let mut found = Vec::new();
    let mut compared = 0usize;
    let mut check = |lemma: &str, name: &str, paradigm: usize, hand: Option<String>| {
        compared += 1;
        let got = apply(&MORPH, paradigm, lemma);
        if got != hand {
            found.push(format!("{lemma} {name}: tables {got:?}, hand-written {hand:?}"));
        }
    };
    for e in ENTRIES.iter() {
        let l = e.lemma;
        match e.cat {
            Cat::Verb => {
                if l != "be" {
                    check(l, "ing", VERB_ING, Some(verb_form(l, VForm::Ing)));
                }
                if !matches!(l, "be" | "have") {
                    check(l, "third", VERB_THIRD, Some(verb_form(l, VForm::Third)));
                }
                if !IRREGULAR_VERBS.iter().any(|t| t.0 == l) {
                    check(l, "past", VERB_PAST, Some(verb_form(l, VForm::Past)));
                    check(l, "part", VERB_PART, Some(verb_form(l, VForm::Participle)));
                }
            }
            Cat::Noun => {
                if !IRREGULAR_NOUNS.iter().any(|t| t.0 == l) {
                    check(l, "plural", NOUN_PLURAL, Some(noun_form(l, NForm::Plural)));
                }
            }
            Cat::Adj => {
                if !IRREGULAR_ADJS.iter().any(|t| t.0 == l) {
                    check(l, "comparative", ADJ_COMPARATIVE, adj_form(l, AForm::Comparative));
                    check(l, "superlative", ADJ_SUPERLATIVE, adj_form(l, AForm::Superlative));
                }
            }
            Cat::Adv => {}
        }
    }
    assert!(compared > 0, "no form was compared");
    fail_with("forms differ", &found);
}
