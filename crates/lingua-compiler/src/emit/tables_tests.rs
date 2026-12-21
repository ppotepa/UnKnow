//! Tests of the Rust tables: small packages written in RON, and the exact text `crates/lingua/build.rs` gives for them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::{tables, Tables};
use crate::schema::{Families, FunctionWords, Lexicon, Manifest, Overlay, Valency};
use crate::{parse, Diag, Legend, Package};

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    match parse(file, text) {
        Ok(value) => value,
        Err(diag) => panic!("{diag}"),
    }
}

/// A package with one lexicon part, the overlay and one valency part, the texts being RON.
fn package(lexicon: &str, overlay: &str, valency: &str) -> Package {
    let manifest: Manifest = read(
        "manifest.ron",
        r#"(language: "en", legend: "legend.tsv", lexicon: [], overlay: "overlay.ron", valency: [], function: "function.ron", grammars: [], families: "families.ron", sections: [])"#,
    );
    let lexicon_part: Lexicon = read("words-1.ron", lexicon);
    let overlay_part: Overlay = read("overlay.ron", overlay);
    let valency_part: Valency = read("verbs-1.ron", valency);
    Package {
        root: PathBuf::new(),
        manifest,
        lexicon: vec![("words-1.ron".to_string(), lexicon_part)],
        overlay: ("overlay.ron".to_string(), overlay_part),
        valency: vec![("verbs-1.ron".to_string(), valency_part)],
        function: ("function.ron".to_string(), FunctionWords { rows: Vec::new() }),
        grammars: Vec::new(),
        families: ("families.ron".to_string(), Families { items: Vec::new() }),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        core: Vec::new(),
        lists: None,
        catalogue: Vec::new(),
        texts: BTreeMap::new(),
    }
}

fn legend(names: &[&str], events: &[&str]) -> Legend {
    Legend {
        names: names.iter().map(|name| name.to_string()).collect(),
        events: events.iter().map(|event| event.to_string()).collect(),
    }
}

fn expect_tables(result: Result<Tables, Vec<Diag>>) -> Tables {
    match result {
        Ok(found) => found,
        Err(diags) => panic!(
            "{}",
            diags.iter().map(|diag| diag.to_string()).collect::<Vec<_>>().join("; ")
        ),
    }
}

#[test]
fn two_words_give_the_entries_table() {
    let p = package(
        r#"(words: [
            (lemma: "buy", cat: Verb, concept: "Buy", irregular: ["bought", "bought"], class: Transfer, level: A1),
            (lemma: "cat", cat: Noun, level: A1),
        ])"#,
        r#"(verbs: [])"#,
        r#"(verbs: [])"#,
    );
    let t = expect_tables(tables(&p, &legend(&["Brad", "Buy", "Shop"], &["Buy"])));
    let expected = r##"/// Every entry: the present lexicon, every verb of the valency, every irregular word, the nouns of
/// the legend and common adjectives and adverbs.
#[allow(clippy::large_const_arrays)]
pub const ENTRIES: [Entry; 2] = [
    Entry { lemma: "buy", cat: Cat::Verb, concept: Some(Concept(1)), irregular: Some(&["bought", "bought"]), class: Some(VerbClass::Transfer), register: Register::Neutral, level: Level::A1 },
    Entry { lemma: "cat", cat: Cat::Noun, concept: None, irregular: None, class: None, register: Register::Neutral, level: Level::A1 },
];
/// The verbs whose concept `languages/en/verbs.txt` gives: each is the table's entry with that concept. `entries_for`
/// serves these in place of the table's entries.
pub const VERB_OVERLAY: [Entry; 0] = [
];
"##;
    assert_eq!(t.entries, expected);
}

#[test]
fn an_overlay_verb_gives_the_overlay_table() {
    let p = package(
        r#"(words: [(lemma: "send", cat: Verb, irregular: ["sent", "sent"], class: Transfer, level: B1)])"#,
        r#"(verbs: [(lemma: "send", concept: "Send")])"#,
        r#"(verbs: [(lemma: "send", class: Transfer, patterns: [
            (comps: [Np, PpTo], roles: [Theme, Recipient], example: "She sent a letter to him."),
        ])])"#,
    );
    let t = expect_tables(tables(&p, &legend(&["Brad", "Send"], &["Send"])));
    let expected = r##"/// Every entry: the present lexicon, every verb of the valency, every irregular word, the nouns of
/// the legend and common adjectives and adverbs.
#[allow(clippy::large_const_arrays)]
pub const ENTRIES: [Entry; 1] = [
    Entry { lemma: "send", cat: Cat::Verb, concept: None, irregular: Some(&["sent", "sent"]), class: Some(VerbClass::Transfer), register: Register::Neutral, level: Level::B1 },
];
/// The verbs whose concept `languages/en/verbs.txt` gives: each is the table's entry with that concept. `entries_for`
/// serves these in place of the table's entries.
pub const VERB_OVERLAY: [Entry; 1] = [
    Entry { lemma: "send", cat: Cat::Verb, concept: Some(Concept(1)), irregular: Some(&["sent", "sent"]), class: Some(VerbClass::Transfer), register: Register::Neutral, level: Level::B1 },
];
"##;
    assert_eq!(t.entries, expected);
}

#[test]
fn a_verb_with_two_patterns_gives_the_valency_table() {
    let p = package(
        r#"(words: [])"#,
        r#"(verbs: [])"#,
        r#"(verbs: [(lemma: "run", class: Motion, patterns: [
            (comps: [Particle("away"), Np], roles: [Theme, Goal], example: "He ran the car away."),
            (example: "He ran."),
        ])])"#,
    );
    let t = expect_tables(tables(&p, &legend(&["Brad"], &[])));
    let expected = r##"/// The verbs that have a valency.
pub const VALENCY: [Valency; 1] = [
    Valency { lemma: "run", class: VerbClass::Motion, patterns: &[
        Pattern { comps: &[Comp::Particle("away"), Comp::Np], roles: &[Role::Theme, Role::Goal], example: "He ran the car away." },
        Pattern { comps: &[], roles: &[], example: "He ran." },
    ] },
];
"##;
    assert_eq!(t.valency, expected);
}

#[test]
fn an_unknown_concept_is_a_diagnostic() {
    let p = package(
        r#"(words: [(lemma: "buy", cat: Verb, concept: "Nope", level: A1)])"#,
        r#"(verbs: [])"#,
        r#"(verbs: [])"#,
    );
    let diags = match tables(&p, &legend(&["Buy"], &[])) {
        Ok(_) => panic!("an unknown concept must not give tables"),
        Err(diags) => diags,
    };
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].message, "unknown concept Nope");
    assert_eq!(diags[0].file, "words-1.ron");
}
