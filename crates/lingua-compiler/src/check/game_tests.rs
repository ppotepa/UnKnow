//! Tests of the checks of the words of the game.

use super::check;
use crate::schema::Lexicon;
use crate::{parse, Diag, Legend, Package};
use std::{collections::BTreeMap, path::PathBuf};

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

fn package(text: &str) -> Package {
    let mut texts = BTreeMap::new();
    texts.insert("w.ron".to_string(), text.to_string());
    Package {
        root: PathBuf::new(),
        manifest: read(
            "manifest.ron",
            r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: [])"#,
        ),
        lexicon: vec![("w.ron".to_string(), read::<Lexicon>("w.ron", text))],
        overlay: ("o.ron".to_string(), read("o.ron", "Overlay(verbs: [])")),
        valency: Vec::new(),
        function: ("f.ron".to_string(), read("f.ron", "FunctionWords(rows: [])")),
        grammars: Vec::new(),
        parts: Vec::new(),
        families: ("fa.ron".to_string(), read("fa.ron", "Families(items: [])")),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: Vec::new(),
        variation: None,
        acts: None,
        ui: None,
        texts,
    }
}

fn problems(text: &str) -> Vec<Diag> {
    let mut out = Vec::new();
    let legend = Legend::from_text("l.tsv", "h\nCarpenter\ttrade\t-\tTRADES carpenter; english Builder\nBuilder\ttrade\t-\tx\nWarden\ttrade\t-\tx\n").unwrap();
    check(&package(text), &legend, &mut out);
    out
}

#[test]
fn sound_words_of_the_game_have_no_problem() {
    let found = problems(
        r#"Lexicon(words: [
    (lemma: "man", cat: Noun, plural: "men", game: (concept: "Man", order: 10, gen: "Person"), level: A1),
    (lemma: "person", cat: Noun, game: (concept: "Person", order: 20, alt_pl: ["persons"], person: true), level: A1),
    (lemma: "cat", cat: Noun, level: A1),
])"#,
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_order_is_given_once() {
    let found = problems(
        "Lexicon(words: [\n(lemma: \"a\", cat: Noun, game: (concept: \"A\", order: 10), level: A1),\n(lemma: \"b\", cat: Noun, game: (concept: \"B\", order: 10), level: A1),\n])",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 3);
    assert!(found[0].message.contains("order 10 is also the order of a"));
}

#[test]
fn a_gen_is_a_concept_of_a_word_of_the_game() {
    let found = problems(r#"Lexicon(words: [(lemma: "a", cat: Noun, game: (concept: "A", order: 10, gen: "Nowhere"), level: A1)])"#);
    assert_eq!(found.len(), 1);
    assert!(found[0].message.contains("gen Nowhere"));
}

#[test]
fn a_word_of_the_game_is_a_noun_or_a_verb_with_a_name() {
    let found = problems(
        r#"Lexicon(words: [
    (lemma: "big", cat: Adj, game: (concept: "Big", order: 10), level: A1),
    (lemma: "a", cat: Noun, game: (concept: "a b", order: 20), level: A1),
])"#,
    );
    assert_eq!(found.len(), 2);
}

#[test]
fn own_forms_are_two_for_a_noun_and_five_for_a_verb_and_none_is_empty() {
    let found = problems(
        r#"Lexicon(words: [
    (lemma: "a", cat: Noun, game: (concept: "A", order: 10, forms: ["a"]), level: A1),
    (lemma: "b", cat: Verb, game: (concept: "B", order: 20, forms: ["b", "bs"]), level: A1),
    (lemma: "c", cat: Noun, game: (concept: "C", order: 30, alt: [""]), level: A1),
])"#,
    );
    assert_eq!(found.len(), 3);
}

#[test]
fn the_concept_of_the_game_is_the_rows_or_the_one_the_legend_names() {
    let found = problems(
        r#"Lexicon(words: [
    (lemma: "builder", cat: Noun, concept: "Carpenter", game: (concept: "Builder", order: 10), level: A1),
    (lemma: "carpenter", cat: Noun, concept: "Carpenter", game: (order: 20), level: A1),
])"#,
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_concept_of_the_game_that_repeats_or_contradicts_its_row_is_an_error() {
    let found = problems(
        r#"Lexicon(words: [
    (lemma: "a", cat: Noun, concept: "Carpenter", game: (concept: "Carpenter", order: 10), level: A1),
    (lemma: "b", cat: Noun, concept: "Warden", game: (concept: "Builder", order: 20), level: A1),
    (lemma: "c", cat: Noun, game: (order: 30), level: A1),
])"#,
    );
    assert_eq!(found.len(), 3, "{found:?}");
    assert_eq!(found[0].line, 2);
    assert!(found[0].message.contains("repeats"));
    assert_eq!(found[1].line, 3);
    assert!(found[1].message.contains("names another concept than its row (Warden)"));
    assert!(found[2].message.contains("has no concept"));
}
