//! The shapes read first: a construction that says `first yes` is read before the older readers, and no other is.

use super::read_first;
use crate::english::LanguageContext;

#[test]
fn a_shape_marked_first_reads_its_line_and_no_other() {
    let cx = LanguageContext::everything();
    assert!(read_first("You look tired.", &cx).is_some());
    assert!(read_first("What do you think of the smith?", &cx).is_some());
    // a line of no such shape is left to the readers in their order; a shape not marked first is one of them
    assert!(read_first("How do I get there?", &cx).is_none());
}

/// The names of the constructions of the package's grammar.txt that are marked `first: true`, read from its files.
fn marked_first() -> Vec<String> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../languages/en/");
    let read = |file: &str| std::fs::read_to_string(format!("{root}{file}")).unwrap_or_else(|e| panic!("{file}: {e}"));
    let manifest = read("manifest.ron");
    let entry = manifest.lines().find(|l| l.contains("emit: \"grammar.txt\"")).expect("the entry of grammar.txt");
    let mut names = Vec::new();
    for file in entry.split('"').filter(|p| p.starts_with("constructions/")) {
        for block in read(file).split("Construction(").skip(1) {
            let rows: Vec<&str> = block.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
            let block = rows.join("\n");
            if block.contains("first: true") {
                let name = block.split("name: \"").nth(1).and_then(|t| t.split('"').next()).expect("a name");
                names.push(name.to_string());
            }
        }
    }
    names.sort();
    names
}

#[test]
fn a_construction_that_reads_first_says_so_in_the_grammar_text() {
    let g = grammar::Grammar::compile(&format!("{}", include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt")))).expect("the grammar compiles");
    let mut first: Vec<String> = g.constructions().iter().filter(|c| c.fields.iter().any(|(k, v)| k == "first" && v == "yes")).map(|c| c.name.clone()).collect();
    first.sort();
    assert!(!first.is_empty());
    assert_eq!(first, marked_first());
}
