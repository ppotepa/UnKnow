//! Tests of the covers checks: a small package with a catalogue part and one grammar file, given to `check` one problem
//! at a time, and a sound one.

use super::check;
use crate::load::Grammar;
use crate::schema::{Catalogue, Families, FunctionWords, GrammarFile, Manifest, Overlay};
use crate::{parse, Diag, Package};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, path::PathBuf};

const CATALOGUE: &str = r#"Catalogue(rows: [
    (id: "a1.function.thanks", level: "A1", area: "function", name: "thanks", example: "Thank you."),
    (id: "a1.function.apology", level: "A1", area: "function", name: "apology", example: "Sorry."),
])"#;

const SOUND: &str = r#"GrammarFile(items: [
    Construction(name: "thanks", seq: "THANKS END", means: "thank", covers: ["a1.function.apology", "a1.function.thanks"]),
    Template(name: "tpl", params: ["P"], seq: "P END", means: "none"),
])"#;

fn read<T: DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

/// A package with the catalogue (when `catalogue` is set) and the grammar file `grammar`, one construction file.
pub(crate) fn package(catalogue: bool, grammar: &str) -> Package {
    let named = if catalogue { r#", catalogue: ["catalogue/a1.ron"]"# } else { "" };
    let manifest_text = format!(
        r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: []{named})"#
    );
    let manifest: Manifest = read("manifest.ron", &manifest_text);
    let overlay: Overlay = read("o.ron", "Overlay(verbs: [])");
    let function: FunctionWords = read("f.ron", "FunctionWords(rows: [])");
    let families: Families = read("fa.ron", "Families(items: [])");
    let file: GrammarFile = read("constructions/a.ron", grammar);
    let mut texts = BTreeMap::new();
    texts.insert("constructions/a.ron".to_string(), grammar.to_string());
    let mut parts = Vec::new();
    if catalogue {
        let part: Catalogue = read("catalogue/a1.ron", CATALOGUE);
        texts.insert("catalogue/a1.ron".to_string(), CATALOGUE.to_string());
        parts.push(("catalogue/a1.ron".to_string(), part));
    }
    Package {
        root: PathBuf::new(),
        manifest,
        lexicon: Vec::new(),
        overlay: ("o.ron".to_string(), overlay),
        valency: Vec::new(),
        function: ("f.ron".to_string(), function),
        grammars: vec![Grammar { emit: "grammar.txt".to_string(), recipes: None, files: vec![("constructions/a.ron".to_string(), file)] }],
        parts: Vec::new(),
        families: ("fa.ron".to_string(), families),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: parts,
        variation: None,
        acts: None,
        ui: None,
        texts,
    }
}

/// What the covers checks find in the package.
fn found(catalogue: bool, grammar: &str) -> Vec<Diag> {
    let p = package(catalogue, grammar);
    let mut out = Vec::new();
    check(&p, &mut out);
    out
}

/// The `Diag` in a file whose message holds every word; it has a line above 0.
pub(crate) fn has<'a>(diags: &'a [Diag], file: &str, words: &[&str]) -> &'a Diag {
    let diag = diags
        .iter()
        .find(|d| d.file.ends_with(file) && words.iter().all(|w| d.message.contains(w)))
        .unwrap_or_else(|| panic!("no diag in {file} with {words:?} among {diags:#?}"));
    assert!(diag.line > 0, "no line: {diag}");
    diag
}

#[test]
fn a_package_whose_covers_are_catalogue_rows_gives_no_problem() {
    let diags = found(true, SOUND);
    assert!(diags.is_empty(), "{diags:#?}");
}

#[test]
fn a_cover_is_a_row_of_the_catalogue() {
    let grammar = SOUND.replace("a1.function.apology", "a1.function.nope");
    let diags = found(true, &grammar);
    let diag = has(&diags, "constructions/a.ron", &["thanks", "a1.function.nope", "no row of the catalogue"]);
    assert_eq!(diag.line, 2, "{diag}");
}

#[test]
fn a_cover_given_twice_in_one_construction_is_a_problem() {
    let grammar = r#"GrammarFile(items: [
    Construction(
        name: "thanks",
        seq: "THANKS END",
        means: "thank",
        covers: ["a1.function.thanks", "a1.function.thanks"],
    ),
])"#;
    let diags = found(true, grammar);
    let diag = has(&diags, "constructions/a.ron", &["thanks", "covers a1.function.thanks twice"]);
    assert_eq!(diag.line, 6, "{diag}");
}

#[test]
fn covers_with_no_catalogue_in_the_package_is_a_problem() {
    let diags = found(false, SOUND);
    has(&diags, "constructions/a.ron", &["thanks", "a1.function.apology", "names no catalogue"]);
    has(&diags, "constructions/a.ron", &["thanks", "a1.function.thanks", "names no catalogue"]);
}

#[test]
fn a_template_with_params_has_no_covers() {
    let grammar = r#"GrammarFile(items: [
    Template(name: "tpl", params: ["P"], seq: "P END", means: "none", covers: ["a1.function.thanks"]),
])"#;
    let diags = found(true, grammar);
    has(&diags, "constructions/a.ron", &["tpl", "has params"]);
}
