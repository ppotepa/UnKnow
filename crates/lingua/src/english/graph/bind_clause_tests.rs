//! Tests of the general clause (docs/lingua.md 22.25, decision 405): the roles the valency of the verb gives to what follows it, the
//! adjuncts any verb takes, the gap a question word fills, and the lines the binder refuses.

use crate::english::graph::{classify, meaning, run, with_grammar};
use crate::english::LanguageContext;

/// The message the general row `name` reads the line as, without who speaks to whom; none when it does not read it.
pub(super) fn read(name: &str, line: &str) -> Option<String> {
    let words = classify(line);
    with_grammar(|g| {
        let out = run(g, line, &words).outcome.clone();
        out.parses.iter().filter(|p| g.constructions()[p.construction].name == name).find_map(|p| match meaning::of(g, p, &words, line, &LanguageContext::everything()) {
            Ok(meaning::Meaning::Reading(_, m)) => Some(m.spell()),
            _ => None,
        })
    })
    .expect("the English grammar compiles")
}

pub(super) fn holds(name: &str, line: &str, parts: &[&str]) {
    let message = read(name, line).unwrap_or_else(|| panic!("{name} does not read {line}"));
    for part in parts {
        assert!(message.contains(part), "{line}: no `{part}` in {message}");
    }
}

#[test]
fn the_valency_of_the_verb_gives_the_roles() {
    holds("simple-statement", "He talked to the baker about the wolf.", &["Ev Talk agent:n1 recipient:n2 topic:n3 t:past", "n2 En D Baker given", "n3 En D Wolf given"]);
    holds("simple-statement", "He paid the smith five coins.", &["Ev Pay agent:n1 recipient:n2 amount:n3 t:past", "n3 Nu 5c"]);
    holds("simple-statement", "He paid the smith for the axe.", &["Ev Pay agent:n1 recipient:n2 purpose:n3", "n3 En D Axe given"]);
    holds("simple-statement", "She sold him the axe.", &["theme:", "recipient:", "En D Axe given"]);
}

#[test]
fn any_verb_takes_a_place_and_a_time() {
    holds("simple-statement", "I saw a boar near the well yesterday.", &["Ev See agent:n1 theme:n2 place:n3 time:n4 t:past", "En D Well given", "En D Yesterday"]);
    holds("do-question", "Did the wolf attack him at night?", &["Ev Attack agent:n1 patient:n2 time:n3 t:past", "En D Night"]);
    holds("simple-statement", "I saw a boar over there.", &["Ev See agent:n1 theme:n2 place:n3"]);
}

#[test]
fn a_question_word_fills_the_role_its_gap_leaves() {
    holds("do-question", "What did you talk about?", &["AskWh", "Ev Talk agent:n1 topic:n2 t:past", "n2 En asked"]);
    holds("do-question", "Who did you give the bread to?", &["AskWh", "Ev Give agent:n1 theme:n2 recipient:n3", "n3 En asked"]);
    holds("do-question", "Where did you see it?", &["AskWh", "Ev See agent:n1 theme:n2 place:n3", "n3 En asked"]);
    holds("modal-question", "Who can they trust?", &["AskWh", "Ev Have agent:n1 theme:n2 t:now m:can", "n2 En D Trust of:n3", "n3 En asked"]);
    holds("subject-question", "What frightens you?", &["AskWh", "Ev Frighten agent:n1 patient:n2", "n1 En asked"]);
}

#[test]
fn a_person_believed_is_what_they_told() {
    holds("simple-statement", "She believes him.", &["Ev Believe agent:n1 topic:n2", "n2 Ev Tell agent:n3 recipient:n1 topic:n4 t:past"]);
}

#[test]
fn a_modal_says_the_tense_and_the_modality() {
    holds("modal-statement", "He must talk to the baker.", &["Assert", "t:now m:must"]);
    holds("modal-statement", "I will come here tomorrow.", &["Promise", "t:fut"]);
    holds("modal-question", "Can I trust him?", &["AskIf", "t:now m:can"]);
}

#[test]
fn the_doer_of_a_passive_stands_behind_by() {
    holds("passive-statement", "The boar was killed by the hunter yesterday.", &["Ev Kill agent:n1 patient:n2 time:n3 t:past", "n1 En D Hunter given", "n2 En D Boar given"]);
    holds("passive-statement", "The boar was killed near the mill.", &["n1 En unknown", "En D Mill given"]);
}

#[test]
fn a_phrase_with_no_role_refuses_the_clause() {
    assert_eq!(read("simple-statement", "He never talked to the baker."), None);
    assert_eq!(read("simple-statement", "We walked to the mill together."), None);
    assert_eq!(read("simple-statement", "I saw a boar during the bread."), None);
}

#[test]
fn the_subject_of_be_is_what_is_so_and_to_be_back_is_to_have_come() {
    holds("copula-statement", "Nobody was there.", &["Ev Be theme:n1 place:n2 t:past neg", "n1 En D Person"]);
    holds("modal-statement", "It will be cold tomorrow.", &["Ev Be theme:n1 time:n2 quality:n3 t:fut", "n3 En D Cold"]);
    holds("modal-statement", "I will be back tomorrow.", &["Promise", "Ev Come agent:n1 goal:n2 time:n3 t:fut"]);
    holds("wh-copula-question", "Why is the bread so expensive?", &["Ev Be theme:n1 cause:n2 quality:n3", "n2 En asked"]);
}

#[test]
fn the_length_of_a_deed_is_asked_of_any_verb() {
    holds("how-long-did-question", "How long did he work at the mill?", &["AskWh", "Ev Labour agent:n1 place:n2 time:n3 amount:n4 t:past", "n4 En asked"]);
}

#[test]
fn a_place_is_no_seller_and_a_degree_word_is_no_predicate() {
    holds("simple-statement", "Kana stole bread from the store.", &["source:n3 place:n4", "n3 En unknown", "n4 En D Shop given"]);
    holds("copula-statement", "This is very good.", &["Ev Be theme:n1 quality:n2", "n2 En D Good"]);
}

#[test]
fn a_thing_is_asked_for_and_a_relation_is_asked_about() {
    holds("modal-question", "Can I have it?", &["Request", "Ev Have agent:n1 theme:n2"]);
    holds("modal-question", "Can I trust him?", &["AskIf", "D Trust of:n3"]);
    holds("modal-question", "Will you work tomorrow?", &["AskIf", "Ev Labour agent:n1 time:n2 t:fut"]);
}

#[test]
fn the_two_of_you_is_a_question_of_a_tie() {
    let alone = read("are-you-two-friends", "Are you two friends?").expect("read");
    assert!(alone.contains("theme:n1") && alone.contains("side:n3") && alone.contains("D Friend"), "{alone}");
    let named = read("are-you-and-one-friends", "Are you and Ada friends?").expect("read");
    assert!(named.contains("side:n3") && named.contains("Ada"), "{named}");
}
