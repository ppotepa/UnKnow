//! Tests of `lingua-constructions.tsv`: the text of two RON rows, and the proof that the seven real parts give the document.

use super::text;
use crate::schema::{Catalogue, Families, FunctionWords, Manifest, Overlay};
use crate::{parse, Package};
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

const TWO_ROWS: &str = r#"Catalogue(rows: [
    (id: "a1.function.greeting", level: "A1", area: "function", name: "greeting", example: "Hello.", read: "yes", written: "yes", composed: "yes"),
    (id: "a1.function.thanks", level: "A1", area: "function", name: "thanks", example: "Thank you.", read: "yes", written: "no"),
])"#;

#[test]
fn two_rows_give_the_header_and_one_tab_line_each_with_an_empty_cell_for_a_missing_mark() {
    let p = package(&[("catalogue/a1.ron", TWO_ROWS)]);
    assert_eq!(
        text(&p),
        "level\tarea\tconstruction\texample\tread\twritten\tcomposed\n\
         A1\tfunction\tgreeting\tHello.\tyes\tyes\tyes\n\
         A1\tfunction\tthanks\tThank you.\tyes\tno\t\n"
    );
}

#[test]
fn an_empty_catalogue_gives_the_header_line_only() {
    let p = package(&[]);
    assert_eq!(text(&p), "level\tarea\tconstruction\texample\tread\twritten\tcomposed\n");
}

#[test]
fn the_seven_real_parts_in_order_give_the_table_the_engine_reads() {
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
    let p = package(&refs);
    // The table was the document `docs/lingua-constructions.tsv` until the package took it over; the emitted text equalled it
    // byte for byte before the document was deleted.
    let table = text(&p);
    let lines: Vec<&str> = table.lines().collect();
    assert_eq!(lines.len(), 283, "a header and 282 rows");
    assert_eq!(lines[0], "level\tarea\tconstruction\texample\tread\twritten\tcomposed");
    assert_eq!(lines[1], "A1\tfunction\tgreeting\tHello.\tyes\tyes\tyes");
    assert!(lines.iter().all(|line| line.split('\t').count() == 7), "seven columns in every line");
}
