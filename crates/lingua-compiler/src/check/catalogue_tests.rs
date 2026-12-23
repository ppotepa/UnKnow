//! Tests of the catalogue checks: small RON parts given to `check`, one problem at a time, and the seven real parts.

use super::check;
use crate::schema::{Catalogue, Families, FunctionWords, Manifest, Overlay};
use crate::{parse, Diag, Package};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, fs, path::{Path, PathBuf}};

fn read<T: DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

/// A package whose only content is the catalogue: each part as (path, RON text), in manifest order.
fn package(parts: &[(&str, &str)]) -> Package {
    let manifest: Manifest = read(
        "manifest.ron",
        r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: [])"#,
    );
    let overlay: Overlay = read("o.ron", "Overlay(verbs: [])");
    let function: FunctionWords = read("f.ron", "FunctionWords(rows: [])");
    let families: Families = read("fa.ron", "Families(items: [])");
    Package {
        root: PathBuf::new(),
        manifest,
        lexicon: Vec::new(),
        overlay: ("o.ron".to_string(), overlay),
        valency: Vec::new(),
        function: ("f.ron".to_string(), function),
        grammars: Vec::new(),
        parts: Vec::new(),
        families: ("fa.ron".to_string(), families),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: parts.iter().map(|(rel, text)| (rel.to_string(), read::<Catalogue>(rel, text))).collect(),
        variation: None,
        acts: None,
        ui: None,
        texts: parts.iter().map(|(rel, text)| (rel.to_string(), text.to_string())).collect::<BTreeMap<_, _>>(),
    }
}

/// The problems `check` finds in the given parts.
fn found(parts: &[(&str, &str)]) -> Vec<Diag> {
    let p = package(parts);
    let mut out = Vec::new();
    check(&p, &mut out);
    out
}

/// One row of the catalogue, on line 2 of its text (line 1 is the opening of `rows`).
fn one_row(row: &str) -> String {
    format!("Catalogue(rows: [\n    {row},\n])")
}

const SOUND: &str = r#"(id: "a1.function.greeting", level: "A1", area: "function", name: "greeting", example: "Hello.", read: "yes", written: "no", composed: "yes")"#;

#[test]
fn a_sound_row_with_its_marks_left_out_gives_no_problem() {
    let plain = r#"(id: "fam.act.greet-plain", level: "FAM", area: "act", name: "greet/plain", example: "Hello.")"#;
    assert!(found(&[("catalogue/a1.ron", &one_row(SOUND)), ("catalogue/fam.ron", &one_row(plain))]).is_empty());
}

#[test]
fn an_id_given_twice_is_reported_at_its_second_line_in_its_own_file() {
    let first = one_row(SOUND);
    let second = format!("// the second part\n{}", one_row(SOUND));
    let diags = found(&[("catalogue/a1.ron", &first), ("catalogue/b1.ron", &second)]);
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert_eq!(diags[0].file, "catalogue/b1.ron");
    assert_eq!(diags[0].line, 3);
    assert!(diags[0].message.contains("a1.function.greeting"), "{}", diags[0].message);
}

#[test]
fn an_id_with_a_capital_letter_or_another_character_is_reported() {
    for bad in ["A1.function.greeting", "a1_function", "a1 function", "a1/function"] {
        let row = SOUND.replace("a1.function.greeting", bad);
        let diags = found(&[("catalogue/a1.ron", &one_row(&row))]);
        assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        assert!(diags[0].message.contains(bad), "{bad}: {}", diags[0].message);
    }
}

#[test]
fn a_level_other_than_the_seven_is_reported() {
    let row = SOUND.replace("level: \"A1\"", "level: \"A3\"");
    let diags = found(&[("catalogue/a1.ron", &one_row(&row))]);
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert_eq!(diags[0].line, 2);
    assert!(diags[0].message.contains("A3"), "{}", diags[0].message);
}

#[test]
fn a_mark_other_than_yes_or_no_is_reported_by_its_column() {
    let row = SOUND.replace("written: \"no\"", "written: \"maybe\"");
    let diags = found(&[("catalogue/a1.ron", &one_row(&row))]);
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert!(diags[0].message.contains("written") && diags[0].message.contains("maybe"), "{}", diags[0].message);
}

#[test]
fn an_empty_area_name_or_example_is_reported() {
    for (field, bad) in [("area: \"function\"", "area: \"\""), ("name: \"greeting\"", "name: \"  \""), ("example: \"Hello.\"", "example: \"\"")] {
        let row = SOUND.replace(field, bad);
        let diags = found(&[("catalogue/a1.ron", &one_row(&row))]);
        assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        assert!(diags[0].message.contains("empty"), "{bad}: {}", diags[0].message);
    }
}

#[test]
fn a_tab_or_a_line_break_in_area_name_or_example_is_reported() {
    // The RON escapes `\t` and `\n` make a real tab and a real line break in the value.
    let cases = [
        ("area: \"function\"", "area: \"fun\\tction\""),
        ("name: \"greeting\"", "name: \"greet\\ning\""),
        ("example: \"Hello.\"", "example: \"Hello.\\r\""),
    ];
    for (field, bad) in cases {
        let row = SOUND.replace(field, bad);
        let diags = found(&[("catalogue/a1.ron", &one_row(&row))]);
        assert_eq!(diags.len(), 1, "{bad}: {diags:?}");
        assert!(diags[0].message.contains("tab or a line break"), "{bad}: {}", diags[0].message);
    }
}

#[test]
fn every_problem_of_a_row_is_reported_not_the_first() {
    let row = SOUND.replace("level: \"A1\"", "level: \"Z9\"").replace("written: \"no\"", "written: \"x\"").replace("example: \"Hello.\"", "example: \"\"");
    let diags = found(&[("catalogue/a1.ron", &one_row(&row))]);
    assert_eq!(diags.len(), 3, "{diags:?}");
}

#[test]
fn the_seven_real_parts_give_no_problem() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let parts: Vec<(String, String)> = ["a1", "a2", "b1", "b2", "c1", "c2", "fam"]
        .iter()
        .map(|level| {
            let rel = format!("languages/en/catalogue/{level}.ron");
            let file = fs::read_to_string(root.join(&rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
            (rel, file)
        })
        .collect();
    let refs: Vec<(&str, &str)> = parts.iter().map(|(rel, file)| (rel.as_str(), file.as_str())).collect();
    let diags = found(&refs);
    assert!(diags.is_empty(), "{diags:?}");
}
