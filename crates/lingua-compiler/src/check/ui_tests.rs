//! Tests of the checks of the table of the game's own lines.

use super::check;
use crate::schema::{Lexicon, Ui};
use crate::{parse, Diag, Legend, Package};
use std::{collections::BTreeMap, path::PathBuf};

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

fn problems(ui: &str) -> Vec<Diag> {
    let mut texts = BTreeMap::new();
    texts.insert("ui.ron".to_string(), ui.to_string());
    let p = Package {
        root: PathBuf::new(),
        manifest: read(
            "manifest.ron",
            r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: [])"#,
        ),
        lexicon: vec![("w.ron".to_string(), read::<Lexicon>("w.ron", r#"Lexicon(words: [(lemma: "knife", cat: Noun, concept: "Knife", level: A1)])"#))],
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
        ui: Some(("ui.ron".to_string(), read::<Ui>("ui.ron", ui))),
        variation: None,
        acts: None,
        texts,
    };
    let legend = Legend::from_text("l.tsv", "h\nKnife\tthing\t-\tx\nBow\tthing\t-\tx\n").unwrap();
    let mut out = Vec::new();
    check(&p, &legend, &mut out);
    out
}

#[test]
fn a_sound_table_has_no_problem() {
    let found = problems(r#"Ui(lines: [(variant: "Offer", slots: ["item", "price"], template: "{item} for {price}."), (variant: "Shut", template: "No.")], items: [("Knife", "knife")])"#);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_variant_has_one_template() {
    let found = problems(r#"Ui(lines: [(variant: "Shut", template: "No."), (variant: "Shut", template: "No.")])"#);
    assert_eq!(found.len(), 1);
    assert!(found[0].message.contains("more than one template"));
}

#[test]
fn the_marks_of_a_template_are_its_slots() {
    let found = problems(r#"Ui(lines: [(variant: "A", slots: ["x"], template: "{y}"), (variant: "B", template: "{open"), (variant: "C", slots: ["z"], template: "none")])"#);
    assert_eq!(found.len(), 3, "{found:?}");
}

#[test]
fn an_item_needs_a_concept_with_a_noun() {
    let found = problems(r#"Ui(lines: [], items: [("Bow", "bow"), ("Nowhere", "x")])"#);
    assert_eq!(found.len(), 3, "{found:?}");
}
