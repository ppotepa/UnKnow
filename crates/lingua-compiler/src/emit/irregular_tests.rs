//! The six tables of `irregular.rs` for small lexicons written in RON.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::text;
use crate::schema::{Families, FunctionWords, Lexicon, Manifest, Overlay};
use crate::{parse, Package};

fn read<T: serde::de::DeserializeOwned>(file: &str, source: &str) -> T {
    match parse(file, source) {
        Ok(value) => value,
        Err(diag) => panic!("{diag}"),
    }
}

fn package(words: &str) -> Package {
    let manifest: Manifest = read(
        "manifest.ron",
        r#"(language: "en", legend: "legend.tsv", lexicon: [], overlay: "overlay.ron", valency: [], function: "function.ron", grammars: [], families: "families.ron", sections: [])"#,
    );
    let lexicon: Lexicon = read("words-1.ron", &format!("(words: [{words}])"));
    let overlay: Overlay = read("overlay.ron", "(verbs: [])");
    Package {
        root: PathBuf::new(),
        manifest,
        lexicon: vec![("words-1.ron".to_string(), lexicon)],
        overlay: ("overlay.ron".to_string(), overlay),
        valency: Vec::new(),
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

#[test]
fn five_words_give_the_six_tables() {
    let p = package(
        r#"
        (lemma: "be", cat: Verb, third: "is", past: "was", part: "been", ing: "being", variants: [(Base, "am"), (Past, "were")], level: A1),
        (lemma: "learn", cat: Verb, past: "learned", part: "learned", variants: [(Past, "learnt")], level: A1),
        (lemma: "person", cat: Noun, plural: "people", variants: [(Plural, "persons")], level: A1),
        (lemma: "bread", cat: Noun, mass: true, level: A1),
        (lemma: "good", cat: Adj, comparative: "better", superlative: "best", level: A1),
        (lemma: "many", cat: Adj, comparative: "more", superlative: "most", forms_only: true, level: A1),
        (lemma: "cat", cat: Noun, level: A1),
        "#,
    );
    let expected = r##"/// Irregular verbs: base, past, participle.
pub const IRREGULAR_VERBS: [(&str, &str, &str); 2] = [
    ("be", "was", "been"),
    ("learn", "learned", "learned"),
];

/// Irregular nouns: singular, plural.
pub const IRREGULAR_NOUNS: [(&str, &str); 1] = [
    ("person", "people"),
];

/// Nouns whose plural is the same word (masses, and words only said in the plural).
pub const UNCOUNTABLE: [&str; 1] = ["bread"];

/// Other spellings of a verb form: lemma, form, which form it is.
pub const VARIANT_VERBS: [(&str, &str, VForm); 3] = [
    ("be", "am", VForm::Base),
    ("be", "were", VForm::Past),
    ("learn", "learnt", VForm::Past),
];

/// Other plurals of a noun: singular, plural.
pub const VARIANT_NOUNS: [(&str, &str); 1] = [
    ("person", "persons"),
];

/// Adjectives with their own comparative and superlative: base, comparative, superlative.
pub const IRREGULAR_ADJS: [(&str, &str, &str); 2] = [
    ("good", "better", "best"),
    ("many", "more", "most"),
];

/// Third-person and "-ing" forms a verb row gives itself: lemma, form, text.
pub const OTHER_FORMS: [(&str, VForm, &str); 2] = [
    ("be", VForm::Third, "is"),
    ("be", VForm::Ing, "being"),
];
"##;
    assert_eq!(text(&p).expect("the tables"), expected);
}

#[test]
fn an_empty_lexicon_gives_empty_tables() {
    let out = text(&package("")).expect("the tables");
    assert!(out.contains("pub const UNCOUNTABLE: [&str; 0] = [];"));
    assert!(out.contains("pub const OTHER_FORMS: [(&str, VForm, &str); 0] = [\n];"));
    assert!(out.contains("pub const VARIANT_VERBS: [(&str, &str, VForm); 0] = [\n];"));
}
