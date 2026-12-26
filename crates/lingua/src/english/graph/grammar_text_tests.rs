//! Tests of the English grammar text as the build emits it: the grammar crate knows no language, so the two tests that
//! compile the chart (`languages/en/constructions/chart-1.ron`) live here, where the emitted text is in `OUT_DIR`.

use grammar::Grammar;

#[test]
fn the_english_file_compiles() {
    let g = Grammar::compile(include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt")))
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(g.constructions().len() >= 20, "{} constructions", g.constructions().len());
    for c in g.constructions() {
        assert!(!c.examples.is_empty(), "{} has no example", c.name);
    }
}

#[test]
fn the_templates_of_the_english_file_carry_the_clauses_the_family_bindings_key_on() {
    let g = Grammar::compile(include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt")))
        .unwrap_or_else(|e| panic!("{e}"));
    // a row with a clause head of its own says what it means there, and its `means` is none
    for (template, means) in [("statement", "clause tell"), ("aux-question", "clause ask")] {
        let made: Vec<_> = g.constructions().iter().filter(|c| c.template.as_deref() == Some(template) && c.means != "none").collect();
        assert!(made.len() >= 4, "{template} makes only {} constructions", made.len());
        for c in made {
            assert_eq!(c.means, means, "{}", c.name);
            assert!(c.seq.contains("Np:S") && c.seq.contains("V("), "{} has no subject or verb: {}", c.name, c.seq);
        }
    }
    // The construction that tells where a stock is lacking has a shape and no message of its own in the grammar: the
    // language gives it one by its symbol.
    let there = g.constructions().iter().find(|c| c.name == "there-is").expect("there-is is a construction");
    // Its meaning is a recipe now (lingua.md 22.22): no `means`, the recipe lines kept as text.
    assert_eq!(there.means, "");
    assert!(there.semantics.iter().any(|l| l.starts_with("meaning ")), "{:?}", there.semantics);
    assert!(there.template.is_none());
    assert!(there.seq.contains("Np:S") && there.seq.contains("Rest*"), "{}", there.seq);
}
