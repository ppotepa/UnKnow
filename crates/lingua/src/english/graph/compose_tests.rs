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
    for (line, part) in lines {
        let message = read(name, line).unwrap_or_else(|| panic!("{name} does not read {line}"));
        assert!(message.contains(part), "{line}: no `{part}` in {message}");
    }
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

/// The rows made of parts, each with the examples of its file.
const ROWS: &[&str] = &[
    "modal-perfect-statement", "modal-perfect-question", "modal-perfect-subject-question", "modal-progressive-statement", "modal-progressive-question",
    "modal-progressive-subject-question", "perfect-progressive-statement", "perfect-progressive-question", "perfect-progressive-subject-question",
    "modal-subject-question", "perfect-subject-question", "passive-perfect-statement", "passive-modal-perfect-statement", "how-long-have-been-question",
];

#[test]
fn every_row_made_of_parts_reads_its_examples() {
    let examples = |name: &str| with_grammar(|g| g.constructions().iter().find(|c| c.name == name).map(|c| c.examples.clone())).flatten().unwrap_or_else(|| panic!("no row {name}"));
    let silent: Vec<(&str, String)> = ROWS.iter().flat_map(|name| examples(name).into_iter().map(move |line| (*name, line))).filter(|(name, line)| read(name, line).is_none()).collect();
    assert_eq!(silent, Vec::new());
}
