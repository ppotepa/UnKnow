//! The shapes read first: a construction that says `first yes` is read before the older readers, and no other is.

use super::read_first;
use crate::english::LanguageContext;

#[test]
fn a_shape_marked_first_reads_its_line_and_no_other() {
    let cx = LanguageContext::everything();
    assert!(read_first("You look tired.", &cx).is_some());
    assert!(read_first("What do you think of the smith?", &cx).is_some());
    // a line of no such shape is left to the readers in their order; a shape not marked first is one of them
    assert!(read_first("Hello.", &cx).is_none());
    assert!(read_first("How do I get there?", &cx).is_none());
}

#[test]
fn a_construction_that_reads_first_says_so_in_the_grammar_text() {
    let g = grammar::Grammar::compile(&format!("{}", include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt")))).expect("the grammar compiles");
    let first: Vec<&str> = g.constructions().iter().filter(|c| c.fields.iter().any(|(k, v)| k == "first" && v == "yes")).map(|c| c.name.as_str()).collect();
    assert!(first.contains(&"looks-adjective") && !first.contains(&"how-get-there"), "{first:?}");
}
