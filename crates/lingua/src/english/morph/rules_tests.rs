//! The tables of rules give the forms English spelling asks for, and each example of the rules gives its form.

use super::*;
use grammar::morph::apply;

fn pinned(paradigm: usize, rows: &[(&str, &str)]) {
    for &(word, form) in rows {
        let want = if form.is_empty() { None } else { Some(form.to_string()) };
        assert_eq!(apply(&MORPH, paradigm, word), want, "paradigm {paradigm} {word:?}");
    }
}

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

/// Sixty-one pinned forms, their forms written out (first made by the hand-written rules the tables replaced).
#[test]
fn sixty_one_forms_across_the_seven_paradigms_keep_their_forms() {
    pinned(
        VERB_THIRD,
        &[("walk", "walks"), ("watch", "watches"), ("carry", "carries"), ("play", "plays"), ("go", "goes"), ("worship", "worships")],
    );
    pinned(
        VERB_PAST,
        &[
            ("walk", "walked"), ("agree", "agreed"), ("carry", "carried"), ("play", "played"), ("stop", "stopped"),
            ("visit", "visited"), ("open", "opened"), ("panic", "panicked"), ("plan", "planned"), ("travel", "travelled"),
            ("worship", "worshipped"), ("die", "died"),
        ],
    );
    pinned(
        VERB_PART,
        &[("stop", "stopped"), ("panic", "panicked"), ("carry", "carried"), ("travel", "travelled")],
    );
    pinned(
        VERB_ING,
        &[
            ("walk", "walking"), ("die", "dying"), ("agree", "agreeing"), ("free", "freeing"), ("dye", "dyeing"),
            ("toe", "toeing"), ("stop", "stopping"), ("visit", "visiting"), ("panic", "panicking"), ("have", "having"),
            ("begin", "beginning"), ("forget", "forgetting"),
        ],
    );
    pinned(
        NOUN_PLURAL,
        &[
            ("cat", "cats"), ("bus", "buses"), ("box", "boxes"), ("city", "cities"), ("day", "days"), ("hero", "heroes"),
            ("potato", "potatoes"), ("quiz", "quizzes"), ("chairman", "chairmen"), ("human", "humans"),
            ("church", "churches"), ("children", "children"),
        ],
    );
    pinned(
        ADJ_COMPARATIVE,
        &[
            ("big", "bigger"), ("happy", "happier"), ("nice", "nicer"), ("simple", "simpler"), ("narrow", "narrower"),
            ("clever", "cleverer"), ("left", ""), ("beautiful", ""), ("red", "redder"), ("alive", ""),
        ],
    );
    pinned(
        ADJ_SUPERLATIVE,
        &[("big", "biggest"), ("happy", "happiest"), ("nice", "nicest"), ("simple", "simplest"), ("late", "latest")],
    );
}
