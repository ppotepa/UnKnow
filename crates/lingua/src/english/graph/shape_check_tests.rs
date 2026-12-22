//! The shapes read first, checked against the examples of the package.

use super::classes::classify;
use super::*;

/// Two shapes read first that cover one example line of the package are an ambiguity: between them the file order decides, which no
/// author meant. A line two of them cover is named here, so that one of the two rows is narrowed.
#[test]
fn no_example_is_covered_by_two_shapes_read_first() {
    let g = Grammar::compile(GRAMMAR).expect("grammar.txt compiles");
    // an unnamed-verb row (with a penalty) ranks below a specific row: that order is written, so the pair is no ambiguity; two rows
    // of one rank covering a line are
    let penalised = |c: usize| g.constructions()[c].penalty > 0;
    let first = |c: usize| g.constructions()[c].fields.iter().any(|(k, v)| k == "first" && v == "yes");
    let mut twice = Vec::new();
    for c in g.constructions() {
        for line in &c.examples {
            let out = g.parse_alternatives_within(&tokens(&g, &classify(line)), &budget());
            for rank in [false, true] {
                let mut names: Vec<&str> = out.parses.iter().filter(|p| first(p.construction) && penalised(p.construction) == rank).map(|p| g.constructions()[p.construction].name.as_str()).collect();
                names.sort_unstable();
                names.dedup();
                if names.len() > 1 {
                    twice.push(format!("{line:?}: {names:?}"));
                }
            }
        }
    }
    assert!(twice.is_empty(), "lines covered by two shapes read first: {twice:#?}");
}
