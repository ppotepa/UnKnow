//! Tests of the clause made of parts (docs/lingua.md 22.24): the verb group, the noun group, the edge pieces and coordination.

use crate::english::graph::{classify, meaning, run, with_grammar};
use crate::english::LanguageContext;

/// The message the row `name` reads the line as; none when it does not read it.
fn read(name: &str, line: &str) -> Option<String> {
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

/// Each line is read by the row, and its message has the part.
fn each(name: &str, lines: &[(&str, &str)]) {
    let wrong: Vec<String> = lines.iter().filter_map(|(line, part)| match read(name, line) {
        None => Some(format!("{name} does not read {line}")),
        Some(message) => (!message.contains(part)).then(|| format!("{line}: no `{part}` in {message}")),
    }).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_modal_says_how_sure_a_deed_gone_by_is() {
    each("modal-perfect-statement", &[
        ("He might have taken the axe.", "Ev Take agent:n1 theme:n2 t:past m:may"),
        ("She must have seen the wolf.", "Ev See agent:n1 theme:n2 t:past m:must"),
        ("You should not have sold the bread.", "t:past m:should neg"),
    ]);
    each("modal-perfect-question", &[
        ("Could he have stolen the bread?", "AskIf"),
        ("What should I have done?", "Ev Do agent:n1 theme:n2 t:past m:should"),
        ("Why should I have helped you?", "cause:n3 t:past m:should"),
    ]);
    each("modal-perfect-subject-question", &[
        ("Who might have taken them?", "Ev Take agent:n1 theme:n2 t:past m:may | n1 En asked"),
        ("What could have killed the boar?", "Ev Kill agent:n1 patient:n2 t:past m:can | n1 En asked"),
        ("Who should have helped the smith?", "Ev Aid agent:n1 recipient:n2 t:past m:should | n1 En asked"),
    ]);
    // what would have been is against what was, and the legend has no word for it here
    assert_eq!(read("modal-perfect-statement", "I would have come."), None);
}

#[test]
fn a_modal_stands_over_a_deed_under_way() {
    each("modal-progressive-statement", &[
        ("I might be working tomorrow.", "a:ong m:may"),
        ("She will be baking bread.", "Ev Make agent:n1 theme:n2 t:fut a:ong"),
        ("He must be sleeping.", "Ev Sleep agent:n1 t:now a:ong m:must"),
    ]);
    each("modal-progressive-question", &[
        ("Will you be working tomorrow?", "Ev Labour agent:n1 time:n2 t:fut a:ong"),
        ("Could he be hiding in the inn?", "Ev Conceal agent:n1 place:n2 t:now a:ong m:can"),
        ("What will she be baking?", "n2 En asked"),
    ]);
}

#[test]
fn a_deed_goes_on_till_now() {
    each("perfect-progressive-statement", &[
        ("I have been sleeping in the inn for a week.", "Ev Sleep agent:n1 place:n2 time:n3 t:now a:doneong"),
        ("He has been stealing bread.", "Ev Steal"),
        ("She has not been working.", "a:doneong neg"),
    ]);
    each("perfect-progressive-question", &[
        ("Have you been waiting for me?", "a:doneong"),
        ("What has he been selling?", "Ev Sell"),
        ("Has she been working here?", "Ev Labour"),
    ]);
    each("how-long-have-been-question", &[
        ("How long have you been working with wood?", "Ev Labour agent:n1 time:n2 instrument:n3 amount:n4 t:now a:doneong"),
        ("How long has he been living here?", "Ev Live"),
        ("How long have they been waiting?", "a:doneong"),
    ]);
}

#[test]
fn the_one_who_does_it_is_asked_with_any_verb_group() {
    each("modal-subject-question", &[("Who will come tomorrow?", "Ev Come agent:n1"), ("Who would buy an axe?", "Ev Buy agent:n1 theme:n2 t:fut"), ("Who might need help?", "m:may")]);
    each("perfect-subject-question", &[("Who has seen him?", "Ev See agent:n1 theme:n2 t:now a:done"), ("Who has bought an axe?", "Ev Buy"), ("What has killed the boar?", "Ev Kill")]);
    each("subject-progressive-question", &[("Who is working here?", "a:ong"), ("Who else is coming?", "Ev Come"), ("Who is baking bread?", "Ev Make")]);
}

#[test]
fn what_would_be_is_to_come() {
    each("modal-question", &[
        ("Would you come with me to the inn?", "Request"),
        ("Would she lend me the axe?", "Ev Lend"),
        ("What would you pay me for the axe?", "Ev Pay agent:n1 recipient:n2 purpose:n3 amount:n4 t:fut"),
    ]);
    // it binds nobody: neither a promise nor a refusal
    each("modal-statement", &[("I would not blame you.", "Assert"), ("I would not sell it.", "Assert"), ("She would help you.", "Ev Aid agent:n1 recipient:n2 t:fut")]);
    // what one would like is what one wants now
    each("modal-question", &[("What would you like?", "Ev Want agent:n1 theme:n2 t:now")]);
}

#[test]
fn a_question_within_the_clause_takes_any_verb_group() {
    each("told-statement", &[
        ("I know what he has been selling.", "Ev Sell agent:n3 theme:n4 t:now a:doneong"),
        ("I know where she will be sleeping.", "Ev Sleep agent:n3 place:n4 t:fut a:ong"),
        ("I know who might have taken it.", "Ev Take agent:n3 theme:n4 t:past m:may"),
    ]);
}

#[test]
fn a_thing_is_someones_or_a_measure_of_something() {
    each("simple-statement", &[
        ("I met a friend of yours.", "of:n"),
        ("She sold an axe of mine.", "of:n"),
        ("He found a horse of my brother's.", "of:n"),
        ("I bought a bag of flour.", "Ev Buy"),
        ("She sold two sacks of flour.", "x2"),
        ("He ate a piece of bread.", "D Bread"),
    ]);
    // "a small one" is a thing of a kind the talk says
    each("simple-statement", &[("I bought a small one.", "D Thing q:Small"), ("She sold the old one.", "D Thing q:Old given"), ("He took that one.", "D Thing given")]);
}

#[test]
fn a_house_is_called_by_its_family_and_a_place_by_its_name() {
    each("do-question", &[("Does the Brantham house sell bread?", "D Home of:n"), ("Do you know the Rusk house?", "names Rusk"), ("Did he see the Kellham forge?", "names Kellham")]);
    each("how-get-to", &[("How do I get to the Shrine of Aelur?", "names Aelur"), ("How do I get to Cordham Farm?", "names Cordham Farm"), ("How do I get to the mill?", "D Mill")]);
}

#[test]
fn what_stands_before_the_verb_is_set_apart_by_its_place() {
    each("do-question-of-one", &[("Do the people at the mill sell bread?", "of:n"), ("Does the man from the inn buy wood?", "of:n"), ("Do the guards near the well help you?", "of:n")]);
    each("copula-question-of-one", &[("Is the bread from the inn good?", "D Bread of:n"), ("Is that man over there your brother?", "D Man given"), ("Is the water in this well cold?", "D Water of:n")]);
}

#[test]
fn a_preposition_may_be_more_than_one_word() {
    each("simple-statement", &[
        ("She ran out of bread.", "Ev Lack"),
        ("He came out of the inn.", "source:n"),
        ("I walked from the inn to the mill.", "source:n2 goal:n3"),
        ("She slept next to the well.", "place:n"),
        ("He worked in front of the inn.", "place:n"),
    ]);
    // of two places the second says which one the first is
    each("simple-statement", &[("She slept in the house next to the well.", "of:n"), ("He worked at the mill near the inn.", "of:n"), ("I live on the farm beside the well.", "of:n")]);
}

#[test]
fn a_quality_has_a_grade_and_an_equal() {
    each("copula-question", &[("Is it always this cold?", "D Cold"), ("Is it warm enough?", "D Warm"), ("Is she as old as the mayor?", "D Old of:n")]);
    each("copula-statement", &[("It was that bad.", "D Bad"), ("The bread is good enough.", "D Good"), ("He is as tall as my brother.", "of:n")]);
}

#[test]
fn a_time_comes_back_and_a_time_is_of_a_kind() {
    each("do-question", &[("Do you sleep here every night?", "D Night"), ("Do you work every morning?", "D Morning"), ("Do you walk the square every evening?", "D Evening")]);
    each("going-to-question", &[("Is it going to be a dry week?", "D Week q:Dry"), ("Is it going to be a cold night?", "D Night q:Cold"), ("Is it going to be a long day?", "D Day q:Long")]);
}

#[test]
fn a_clause_closes_with_one_within_it() {
    each("do-question-told", &[("What do you need to make bread?", "Op SoThat"), ("What do you do to help people?", "Op SoThat"), ("Why did you come to see me?", "Op SoThat")]);
    each("going-to-question-told", &[("Are you going to teach me to hunt?", "t:fut"), ("Are you going to ask him to come?", "t:fut"), ("Is she going to tell him to wait?", "t:fut")]);
    // what is to come is no going for a purpose
    assert_eq!(read("progressive-question-told", "Are you going to help me?"), None);
}

#[test]
fn how_long_and_how_far_are_asked_of_the_deed_and_the_way() {
    each("how-long-it-takes-to", &[("How long does it take to walk from here to the mill?", "source:n"), ("How long would it take you to bake bread?", "Ev Make"), ("How long will it take to repair the axe?", "Ev Repair")]);
    each("how-long-a-thing-takes-to", &[("How long does an axe take you to make?", "theme:n2"), ("How long does the bread take to bake?", "D Bread"), ("How long will the axe take to repair?", "D Axe")]);
    each("how-long-it-lasts", &[("How long does the night last?", "D Night"), ("How long do the days last in summer?", "D Summer"), ("How long does the winter last here?", "D Winter")]);
    each("is-it-far-to", &[("Is it far from here to the mill?", "D Mill"), ("Is it a long walk to Cordham Farm?", "names Cordham Farm"), ("Is it a long way from the inn to the well?", "D Well")]);
    each("what-does-one-think-of", &[("What does she think of the shrine?", "Ev Like"), ("What do they think about the mayor?", "D Mayor"), ("What did he think of my bread?", "t:past")]);
}

/// The rows made of parts, each with the examples of its file.
const ROWS: &[&str] = &[
    "modal-perfect-statement", "modal-perfect-question", "modal-perfect-subject-question", "modal-progressive-statement", "modal-progressive-question",
    "modal-progressive-subject-question", "perfect-progressive-statement", "perfect-progressive-question", "perfect-progressive-subject-question",
    "modal-subject-question", "perfect-subject-question", "passive-perfect-statement", "passive-modal-perfect-statement", "how-long-have-been-question",
    "do-question-told", "modal-question-told", "perfect-question-told", "progressive-question-told", "going-to-question-told", "perfect-statement-told",
    "progressive-statement-told", "going-to-statement-told", "do-question-of-one", "modal-question-of-one", "perfect-question-of-one", "progressive-question-of-one",
    "passive-question-of-one", "do-statement-of-one", "modal-statement-of-one", "perfect-statement-of-one", "progressive-statement-of-one", "passive-statement-of-one",
    "simple-statement-of-one", "copula-question-of-one", "copula-statement-of-one", "wh-copula-question-of-one", "is-there-any", "how-long-it-takes-to",
    "how-long-a-thing-takes-to", "how-long-it-lasts", "is-it-far-to", "what-does-one-think-of",
];

#[test]
fn every_row_made_of_parts_reads_its_examples() {
    let examples = |name: &str| with_grammar(|g| g.constructions().iter().find(|c| c.name == name).map(|c| c.examples.clone())).flatten().unwrap_or_else(|| panic!("no row {name}"));
    let silent: Vec<(&str, String)> = ROWS.iter().flat_map(|name| examples(name).into_iter().map(move |line| (*name, line))).filter(|(name, line)| read(name, line).is_none()).collect();
    assert_eq!(silent, Vec::new());
}
