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
        parts: Vec::new(),
        families: ("families.ron".to_string(), Families { items: Vec::new() }),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: Vec::new(),
        variation: None,
        acts: None,
        ui: None,
        texts: BTreeMap::new(),
    }
}

fn legend(names: &[&str], events: &[&str]) -> Legend {
    Legend {
        names: names.iter().map(|name| name.to_string()).collect(),
        english: Default::default(),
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
            (lemma: "buy", cat: Verb, concept: "Buy", past: "bought", part: "bought", class: Transfer, level: A1),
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
/// The number of rows the package gives, counted by the compiler: the tests compare `ENTRIES` with it.
#[cfg(test)]
pub const ENTRY_COUNT: usize = 2;
/// The verbs whose concept `languages/en/lexicon/overlay.ron` gives: each is the table's entry with that concept. `entries_for`
/// serves these in place of the table's entries.
pub const VERB_OVERLAY: [Entry; 0] = [
];
"##;
    assert_eq!(t.entries, expected);
}

#[test]
fn an_overlay_verb_gives_the_overlay_table() {
    let p = package(
        r#"(words: [(lemma: "send", cat: Verb, past: "sent", part: "sent", class: Transfer, level: B1)])"#,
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
/// The number of rows the package gives, counted by the compiler: the tests compare `ENTRIES` with it.
#[cfg(test)]
pub const ENTRY_COUNT: usize = 1;
/// The verbs whose concept `languages/en/lexicon/overlay.ron` gives: each is the table's entry with that concept. `entries_for`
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
/// The number of verbs the package gives, counted by the compiler: the tests compare `VALENCY` with it.
#[cfg(test)]
pub const VALENCY_COUNT: usize = 1;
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

/// The `irregular` column of the one entry that `words` gives.
fn column(words: &str) -> String {
    let p = package(&format!("(words: [{words}])"), "(verbs: [])", "(verbs: [])");
    let t = expect_tables(tables(&p, &legend(&["Brad"], &[])));
    let row = t.entries.lines().find(|line| line.starts_with("    Entry")).expect("an entry row").to_string();
    let from = row.find("irregular: ").expect("a column");
    let to = row.find(", class: ").expect("the next column");
    row[from..to].to_string()
}

#[test]
fn a_verb_gives_past_participle_and_variants() {
    let word = r#"(lemma: "learn", cat: Verb, past: "learned", part: "learned", variants: [(Past, "learnt"), (Participle, "learnt")], level: A1)"#;
    assert_eq!(column(word), r#"irregular: Some(&["learned", "learned", "learnt", "learnt"])"#);
}

#[test]
fn a_mass_noun_gives_its_own_lemma() {
    assert_eq!(column(r#"(lemma: "bread", cat: Noun, mass: true, level: A1)"#), r#"irregular: Some(&["bread"])"#);
}

#[test]
fn a_noun_gives_plural_and_variants() {
    let word = r#"(lemma: "person", cat: Noun, plural: "people", variants: [(Plural, "persons")], level: A1)"#;
    assert_eq!(column(word), r#"irregular: Some(&["people", "persons"])"#);
}

#[test]
fn an_adjective_pair_gives_both_forms() {
    let word = r#"(lemma: "good", cat: Adj, comparative: "better", superlative: "best", level: A1)"#;
    assert_eq!(column(word), r#"irregular: Some(&["better", "best"])"#);
}

#[test]
fn a_forms_only_row_is_not_in_entries() {
    let p = package(
        r#"(words: [(lemma: "many", cat: Adj, comparative: "more", superlative: "most", forms_only: true, level: A1), (lemma: "cat", cat: Noun, level: A1)])"#,
        "(verbs: [])",
        "(verbs: [])",
    );
    let t = expect_tables(tables(&p, &legend(&["Brad"], &[])));
    assert!(t.entries.contains("pub const ENTRIES: [Entry; 1]"));
    assert!(!t.entries.contains("many"));
}
