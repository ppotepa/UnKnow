//! Tests of the checks of the wording a speaker varies.

use super::check;
use crate::schema::{Lexicon, Lists, Wording};
use crate::{parse, Diag, Legend, Package};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, path::PathBuf};

fn read<T: DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

const LISTS: &str = r#"Lists(words: [
(name: "VOICE_YES", words: ["a", "b", "c", "d", "e"]),
(name: "VOICE_NO", words: ["a", "b", "c", "d", "e"]),
(name: "VOICE_THANKS", words: ["a", "b", "c", "d", "e"]),
(name: "VOICE_FAREWELLS", words: ["a", "b", "c", "d", "e", "f"]),
])"#;

const LEXICON: &str = r#"Lexicon(words: [
(lemma: "wood", cat: Noun, concept: "Thing", level: A1),
(lemma: "timber", cat: Noun, concept: "Thing", level: A1),
(lemma: "inn", cat: Noun, concept: "Go", level: A1),
])"#;

fn sound() -> String {
    r#"Wording(greetings: ["hello"], openers: ["", "well", "hm", "um", "er"], hedges: ["I think", "I believe"],
item_synonyms: [(concept: "Thing", lemma: "wood", word: "timber")],
safe_synonyms: [(primary: "wood", alternatives: ["timber"])])"#
        .to_string()
}

fn package(wording: &str) -> Package {
    let mut p = Package {
        root: PathBuf::new(),
        manifest: read(
            "manifest.ron",
            r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: [])"#,
        ),
        lexicon: vec![("w.ron".to_string(), read::<Lexicon>("w.ron", LEXICON))],
        overlay: ("o.ron".to_string(), read("o.ron", "Overlay(verbs: [])")),
        valency: Vec::new(),
        function: ("f.ron".to_string(), read("f.ron", "FunctionWords(rows: [])")),
        grammars: Vec::new(),
        parts: Vec::new(),
        families: ("fa.ron".to_string(), read("fa.ron", "Families(items: [])")),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        lists: vec![("l.ron".to_string(), read::<Lists>("l.ron", LISTS))],
        catalogue: Vec::new(),
        variation: Some(("v.ron".to_string(), read::<Wording>("v.ron", wording))),
        acts: None,
        ui: None,
        texts: BTreeMap::new(),
    };
    p.texts.insert("v.ron".to_string(), wording.to_string());
    p
}

fn legend() -> Legend {
    Legend::from_text("l.tsv", "concept\tclass\tsignature\tjoins\nGo\tevent\t\t\nThing\tentity\t\t\n").unwrap()
}

fn problems(p: &Package) -> Vec<Diag> {
    let mut out = Vec::new();
    check(p, &legend(), &mut out);
    out
}

#[test]
fn a_sound_wording_has_no_problem() {
    assert!(problems(&package(&sound())).is_empty());
}

#[test]
fn a_synonym_of_another_concept_is_an_error() {
    let text = sound().replace(r#"alternatives: ["timber"]"#, r#"alternatives: ["inn"]"#);
    let found = problems(&package(&text));
    assert_eq!(found.len(), 1);
    assert!(found[0].message.contains("wood / inn"));
}

#[test]
fn an_item_synonym_must_say_its_concept() {
    let text = sound().replace(r#"concept: "Thing""#, r#"concept: "Go""#);
    assert_eq!(problems(&package(&text)).len(), 2);
}

#[test]
fn a_changed_size_of_an_idiom_place_stops_the_build() {
    let text = sound().replace(r#""er"]"#, r#""er", "eh"]"#);
    let found = problems(&package(&text));
    assert_eq!(found.len(), 1);
    assert!(found[0].message.contains("recorded as"));
}
