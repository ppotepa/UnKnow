//! Tests of the checks of the table of the acts.

use super::{check, ACTS};
use crate::schema::Acts;
use crate::{parse, Diag, Package};
use std::{collections::BTreeMap, path::PathBuf};

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

/// A table with one sound row for each act, then `more` rows and `rest` lists.
fn table(skip: &str, more: &str, rest: &str) -> String {
    let rows: String = ACTS
        .iter()
        .filter(|a| **a != skip)
        .map(|a| format!(r#"(act: "{a}", id: "{a}", level: A1, example: "x", kind: "Formula"),"#))
        .collect();
    format!("Acts(shapes: [{rows}{more}], {rest})")
}

fn problems(acts: &str) -> Vec<Diag> {
    let mut texts = BTreeMap::new();
    texts.insert("a.ron".to_string(), acts.to_string());
    let p = Package {
        root: PathBuf::new(),
        manifest: read(
            "manifest.ron",
            r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: [])"#,
        ),
        lexicon: Vec::new(),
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
        ui: None,
        variation: None,
        acts: Some(("a.ron".to_string(), read::<Acts>("a.ron", acts))),
        texts,
    };
    let mut out = Vec::new();
    check(&p, &mut out);
    out
}

fn one(acts: &str, expected: &str) {
    let found = problems(acts);
    assert!(found.iter().any(|d| d.message.contains(expected)), "{expected}: {found:?}");
}

#[test]
fn a_sound_table_has_no_problem() {
    let found = problems(&table("", "", r#"words: [(name: "A", text: "a")]"#));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn an_act_kind_or_modal_that_is_unknown_is_refused() {
    one(&table("", r#"(act: "Shout", id: "s", level: A1, example: "x", kind: "Formula"),"#, ""), "unknown act Shout");
    one(&table("Greet", r#"(act: "Greet", id: "g", level: A1, example: "x", kind: "Song"),"#, ""), "unknown kind Song");
    one(&table("Greet", r#"(act: "Greet", id: "g", level: A1, example: "x", kind: "Wh", modal: "Ought"),"#, ""), "unknown modal Ought");
}

#[test]
fn an_act_stands_once_and_none_is_missing() {
    one(&table("", r#"(act: "Greet", id: "g2", level: A1, example: "x", kind: "Formula"),"#, ""), "more than one row");
    one(&table("Cancel", "", ""), "the act Cancel has no row");
    one(&table("Greet", r#"(act: "Greet", id: "g", level: A1, example: "x", kind: "Formula"),"#, ""), "not in the order");
}

#[test]
fn a_wording_has_a_name_of_its_own_and_is_not_empty() {
    one(&table("", "", r#"words: [(name: "A", text: "a"), (name: "A", text: "b")]"#), "named twice");
    one(&table("", "", r#"words: [(name: "a", text: "a")]"#), "not a name");
    one(&table("", "", r#"registers: [(name: "B", plain: "a", warm: "", polite: "a", curt: "a")]"#), "empty wording");
    one(&table("", "", r#"joined: [(act: "Assert", id: "Greet", level: B1, example: "x")]"#), "named twice");
}
