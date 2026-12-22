//! Tests of the check of the shapes read first.

use super::check;
use super::super::covers::tests::{has, package};
use crate::Diag;

fn found(grammar: &str) -> Vec<Diag> {
    let p = package(false, grammar);
    let mut out = Vec::new();
    check(&p, &mut out);
    out
}

#[test]
fn a_shape_read_first_with_no_meaning_is_a_problem() {
    let grammar = r#"GrammarFile(items: [
    Construction(
        name: "hollow",
        seq: "THANKS END",
        means: "none",
        first: true,
    ),
])"#;
    let diags = found(grammar);
    let diag = has(&diags, "constructions/a.ron", &["hollow", "read first", "no meaning"]);
    assert_eq!(diag.line, 3, "{diag}");
}

#[test]
fn a_shape_read_first_that_means_something_is_sound() {
    let grammar = r#"GrammarFile(items: [
    Construction(name: "a", seq: "THANKS END", means: "as Hello.", first: true),
    Construction(name: "b", seq: "THANKS END", means: "none"),
])"#;
    assert!(found(grammar).is_empty());
}
