//! A test of the emitted table of the acts.

use super::text;
use crate::parse;
use crate::schema::Acts;

#[test]
fn the_rows_and_the_words_are_written_as_constants() {
    let acts: Acts = parse(
        "a.ron",
        r#"Acts(shapes: [(act: "Deny", id: "deny", level: A1, example: "No.", kind: "Statement", bare: "No.", modal: "Can", negate: true)],
            words: [(name: "SAY_NO", text: "no")], lists: [(name: "L", words: ["a", "b"])], pairs: [(name: "P", rows: [("Joy", "happy")])])"#,
    )
    .unwrap();
    let out = text(&acts);
    assert!(out.contains(r#"Construction { id: "deny", act: Act::Deny, level: "A1", example: "No." },"#), "{out}");
    assert!(out.contains(r#"Shape { act: Act::Deny, lead: "", bare: "No.", kind: Kind::Statement, modal: Some(Modal::Can), future: false, negate: true, we: false },"#), "{out}");
    assert!(out.contains("const SAY_NO: &str = \"no\";\n"), "{out}");
    assert!(out.contains("const L: [&str; 2] = [\"a\", \"b\"];\n") && out.contains("const P: [(&str, &str); 1] = [(\"Joy\", \"happy\")];\n"), "{out}");
}
