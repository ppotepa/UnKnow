//! The shapes read first, checked against the examples of the package.

use super::classes::classify;
use super::*;

/// Two shapes read first that cover one example line of the package are an ambiguity: between them the file order decides, which no
/// author meant. A line two of them cover is named here, so that one of the two rows is narrowed.
#[test]
fn no_example_is_covered_by_two_shapes_read_first() {
    let g = Grammar::compile(GRAMMAR).expect("grammar.txt compiles");
    // a row with a penalty ranks below the rows without one (the unnamed-verb families): that order is written, not left to the file
    let first = |c: usize| {
        let c = &g.constructions()[c];
        c.penalty == 0 && c.fields.iter().any(|(k, v)| k == "first" && v == "yes")
    };
    let mut twice = Vec::new();
    for c in g.constructions() {
        for line in &c.examples {
            let out = g.parse_alternatives_within(&tokens(&g, &classify(line)), &budget());
            let mut names: Vec<&str> = out.parses.iter().filter(|p| first(p.construction)).map(|p| g.constructions()[p.construction].name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            if names.len() > 1 {
                twice.push(format!("{line:?}: {names:?}"));
            }
        }
    }
    assert!(twice.is_empty(), "lines covered by two shapes read first: {twice:#?}");
}
