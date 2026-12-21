//! Tests of the checks of the general words, the words of the concepts and the word lists: one for each.

use super::check;
use crate::schema::{Core, General, Lists};
use crate::{parse, Diag, Legend, Package};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, path::PathBuf};

fn read<T: DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

fn package() -> Package {
    Package {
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
        families: ("fa.ron".to_string(), read("fa.ron", "Families(items: [])")),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        core: Vec::new(),
        lists: Vec::new(),
        catalogue: Vec::new(),
        texts: BTreeMap::new(),
    }
}

fn legend() -> Legend {
    Legend::from_text("l.tsv", "concept\tclass\tsignature\tjoins\nGo\tevent\t\t\nAvoid\tevent\t\t\nThing\tentity\t\t\n").unwrap()
}

fn with_general(text: &str) -> Package {
    let mut p = package();
    p.general.push(("g.ron".to_string(), read::<General>("g.ron", text)));
    p.texts.insert("g.ron".to_string(), text.to_string());
    p
}

fn with_core(text: &str) -> Package {
    let mut p = package();
    p.core.push(("c.ron".to_string(), read::<Core>("c.ron", text)));
    p.texts.insert("c.ron".to_string(), text.to_string());
    p
}

fn with_lists(text: &str) -> Package {
    let mut p = package();
    p.lists = vec![("l.ron".to_string(), read::<Lists>("l.ron", text))];
    p.texts.insert("l.ron".to_string(), text.to_string());
    p
}

fn problems(p: &Package) -> Vec<Diag> {
    let mut out = Vec::new();
    check(p, &legend(), &mut out);
    out
}

#[test]
fn sound_tables_have_no_problem() {
    let p = with_general(r#"General(classes: [(name: "a verb", cat: Verb, concept: "Go", plain: ["run"], own: [(word: "go", forms: ["went", "gone"])])])"#);
    assert!(problems(&p).is_empty());
}

#[test]
fn a_class_name_is_unique() {
    let p = with_general(
        "General(classes: [\n(name: \"a verb\", cat: Verb, concept: \"Go\"),\n(name: \"a verb\", cat: Verb, concept: \"Go\"),\n])",
    );
    let found = problems(&p);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 3);
    assert!(found[0].message.contains("written twice"));
}

#[test]
fn a_class_concept_and_an_own_concept_are_in_the_legend() {
    let p = with_general(
        "General(classes: [\n(name: \"a verb\", cat: Verb, concept: \"Nowhere\", own: [(word: \"go\", concept: \"Elsewhere\")]),\n])",
    );
    let messages: Vec<String> = problems(&p).into_iter().map(|d| d.message).collect();
    assert_eq!(messages, ["class a verb: unknown concept Nowhere", "go: unknown concept Elsewhere"]);
}

#[test]
fn words_are_lower_case() {
    let p = with_general(r#"General(classes: [(name: "a noun", cat: Noun, concept: "Thing", plain: ["Cat"], own: [(word: "mouse", forms: ["Mice"])])])"#);
    assert_eq!(problems(&p).len(), 2);
}

#[test]
fn own_forms_fit_the_part_of_speech() {
    let p = with_general(
        r#"General(classes: [
    (name: "v", cat: Verb, concept: "Go", own: [(word: "a", forms: ["x"])]),
    (name: "j", cat: Adj, concept: "Thing", own: [(word: "b", forms: ["x", "y", "z"])]),
    (name: "d", cat: Adv, concept: "Thing", own: [(word: "c", forms: ["x", "y"])]),
])"#,
    );
    assert_eq!(problems(&p).len(), 3);
}

#[test]
fn a_core_row_has_two_forms_for_a_noun_and_five_for_a_verb() {
    let p = with_core(
        "Core(rows: [\n(concept: \"A\", forms: [\"a\"]),\n(concept: \"B\", verb: true, forms: [\"b\", \"bs\"]),\n(concept: \"C\", forms: [\"c\", \"cs\"]),\n])",
    );
    let found = problems(&p);
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].line, found[1].line), (2, 3));
}

#[test]
fn a_core_form_is_not_empty() {
    let p = with_core(r#"Core(rows: [(concept: "A", forms: ["a", ""])])"#);
    assert_eq!(problems(&p).len(), 1);
}

#[test]
fn list_names_are_unique_and_upper_case() {
    let p = with_lists(
        "Lists(\nwords: [(name: \"ONES\", words: [\"one\"]), (name: \"ones\", words: [\"one\"])],\npairs: [(name: \"ONES\", rows: [(\"a\", \"A\")])],\n)",
    );
    let messages: Vec<String> = problems(&p).into_iter().map(|d| d.message).collect();
    assert_eq!(messages, ["list name ones is not upper case with _", "list ONES is written twice"]);
}

/// A name written in two files is one error, at the file and line of the second writing.
#[test]
fn a_list_name_written_in_two_files_is_an_error_at_the_second() {
    let mut p = package();
    let first = "Lists(words: [(name: \"ONES\", words: [\"one\"])])";
    let second = "Lists(\nwords: [(name: \"TWOS\", words: [\"two\"]),\n(name: \"ONES\", words: [\"one\"])],\n)";
    for (rel, text) in [("a.ron", first), ("b.ron", second)] {
        p.lists.push((rel.to_string(), read::<Lists>(rel, text)));
        p.texts.insert(rel.to_string(), text.to_string());
    }
    let found = problems(&p);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].message, "list ONES is written twice");
    assert_eq!(found[0].file, "b.ron");
    assert_eq!(found[0].line, 3);
}

#[test]
fn a_list_has_an_item() {
    let p = with_lists(r#"Lists(words: [(name: "NONE_YET", words: [])])"#);
    let found = problems(&p);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].message, "list NONE_YET has no item");
}

/// The real data passes every check, against the real legend.
#[test]
fn the_real_data_is_sound() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../languages/en");
    let legend = Legend::read(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/mcl-legend.tsv")).unwrap_or_else(|d| panic!("{d:?}"));
    let mut p = package();
    let mut take = |rel: &str| {
        let text = std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
        p.texts.insert(rel.to_string(), text.clone());
        (rel.to_string(), text)
    };
    let mut general = Vec::new();
    for part in 1..=4 {
        let (rel, text) = take(&format!("lexicon/general-{part}.ron"));
        general.push((rel.clone(), read::<General>(&rel, &text)));
    }
    let (rel, text) = take("lexicon/core.ron");
    let core = vec![(rel.clone(), read::<Core>(&rel, &text))];
    let mut lists = Vec::new();
    for part in 1..=3 {
        let (rel, text) = take(&format!("function/lists-{part}.ron"));
        lists.push((rel.clone(), read::<Lists>(&rel, &text)));
    }
    p.general = general;
    p.core = core;
    p.lists = lists;
    let mut out = Vec::new();
    check(&p, &legend, &mut out);
    assert!(out.is_empty(), "{out:?}");
}
