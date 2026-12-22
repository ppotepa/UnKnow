//! Tests of the shared parts: which of them a grammar takes, how they are emitted, and what the checks refuse.

use super::check;
use crate::check::covers::tests::{has, package};
use crate::legend::Legend;
use crate::schema::GrammarFile;
use crate::{parse, parts, Diag};

const PARTS: &str = r#"GrammarFile(items: [
    Part(name: "Newcomer", alts: [(say: "\"new\" \"here\"", gives: "New"), (say: "\"just\" \"arrived\"", gives: "New")]),
    Rule(name: "Asker", alts: ["\"can\" Who"]),
    Rule(name: "Who", alts: ["\"you\"", "\"we\""]),
])"#;

fn legend() -> Legend {
    Legend::from_text("l.tsv", "concept\tclass\tsignature\tjoins\nNew\tquality\t-\t-\n").expect("the legend reads")
}

fn file(text: &str) -> GrammarFile {
    parse("parts/common.ron", text).unwrap_or_else(|d| panic!("{d}"))
}

/// What the checks find in a grammar beside the parts.
fn found(parts_text: &str, grammar: &str) -> Vec<Diag> {
    let mut p = package(false, grammar);
    p.manifest.parts = vec!["parts/common.ron".to_string()];
    p.parts = vec![("parts/common.ron".to_string(), file(parts_text))];
    p.texts.insert("parts/common.ron".to_string(), parts_text.to_string());
    let mut out = Vec::new();
    check(&p, &legend(), &mut out);
    out
}

fn row(rest: &str) -> String {
    format!("GrammarFile(items: [Construction(name: \"c\", {rest})])")
}

#[test]
fn a_grammar_takes_the_parts_it_names_and_what_those_name() {
    let names = |grammar: &str| -> Vec<String> {
        let own = [("a.ron".to_string(), file(grammar))];
        let library = [("parts/common.ron".to_string(), file(PARTS))];
        parts::used(&library, &own).iter().flat_map(|(_, f)| f.items.iter()).filter_map(|i| parts::alternatives(i).map(|(n, _)| n.to_string())).collect()
    };
    assert_eq!(names(&row(r#"seq: "Asker END", means: "x""#)), ["Asker", "Who"]);
    assert_eq!(names(&row(r#"seq: "Newcomer:p END", means: "x""#)), ["Newcomer"]);
    assert!(names(&row(r#"seq: "N END", means: "x""#)).is_empty());
}

#[test]
fn a_sound_grammar_has_no_problem() {
    let found = found(PARTS, &row(r#"seq: "\"i\" \"am\" Newcomer:p END", means: "x""#));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_line_with_no_slot_or_no_meaning_of_its_own_says_why() {
    let fixed = r#"seq: "\"good\" \"luck\" END", means: "x""#;
    has(&found(PARTS, &row(fixed)), "constructions/a.ron", &["no slot", "formula"]);
    assert!(found(PARTS, &row(&format!("{fixed}, formula: \"a set wish\""))).is_empty());
    let other = r#"seq: "N END", means: "as what is it?""#;
    has(&found(PARTS, &row(other)), "constructions/a.ron", &["read as another line", "older"]);
    assert!(found(PARTS, &row(&format!("{other}, older: \"the reader of forms knows it\""))).is_empty());
}

#[test]
fn a_part_is_written_once_and_stands_for_a_concept() {
    let copy = r#"GrammarFile(items: [Rule(name: "Folk", alts: ["\"we\"", "\"you\""])])"#;
    has(&found(PARTS, copy), "constructions/a.ron", &["Folk", "shared part Who"]);
    let empty = "GrammarFile(items: [])";
    has(&found(r#"GrammarFile(items: [Part(name: "P", alts: [(say: "\"x\"", gives: "Nothing")])])"#, empty), "parts/common.ron", &["Nothing", "legend"]);
    has(&found(r#"GrammarFile(items: [Part(name: "P", alts: [(say: "N", gives: "New")])])"#, empty), "parts/common.ron", &["literal"]);
    has(&found(r#"GrammarFile(items: [Rule(name: "A", alts: ["N"]), Rule(name: "A", alts: ["V"])])"#, empty), "parts/common.ron", &["twice"]);
}
