//! Tests of the compiler: the text of a grammar, its errors and the English file.

use super::*;

#[test]
fn compile_reads_classes_rules_templates_and_constructions() {
    let g = compile(&text(&[
        "# a comment",
        "classes N V",
        "features base past",
        "open N",
        "rule Np := N:h",
        "template t<X>",
        "  seq X:x",
        "  means clause tell",
        "  example Dogs run.",
        "construction a = t<N>",
        "  example A dog.",
        "construction b",
        "  seq Np:S V:L",
        "  means clause ask",
        "  level A2",
        "  penalty 4",
        "  example Dogs run?",
        "  agree S ~ L",
    ]));
    assert_eq!(g.class("N"), Some(0));
    assert_eq!(g.class("V"), Some(1));
    assert_eq!(g.class("Q"), None);
    assert_eq!(g.class_name(1), "V");
    assert_eq!(g.feat("base"), Some(1));
    assert_eq!(g.feat("past"), Some(2));
    assert_eq!(g.feat("nope"), None);
    let cons = g.constructions();
    assert_eq!(cons.len(), 2, "a template is not a construction");
    let a = &cons[0];
    assert_eq!(a.name, "a");
    assert_eq!(a.template.as_deref(), Some("t"));
    assert_eq!(a.seq, "N:x");
    assert_eq!(a.means, "clause tell");
    assert_eq!(a.examples, vec!["Dogs run.", "A dog."]);
    assert_eq!(a.level, "");
    assert_eq!(a.penalty, 0);
    let b = &cons[1];
    assert_eq!(b.name, "b");
    assert_eq!(b.template, None);
    assert_eq!(b.seq, "Np:S V:L");
    assert_eq!(b.means, "clause ask");
    assert_eq!(b.level, "A2");
    assert_eq!(b.penalty, 4);
    assert_eq!(b.examples, vec!["Dogs run?"]);
    assert_eq!(b.fields, vec![("agree".to_string(), "S ~ L".to_string())]);
}

#[test]
fn optional_and_star_expand_and_no_rule_is_empty() {
    let g = compile(&text(&[
        "classes A B C",
        "construction c",
        "  seq A? B* C",
        "  means none",
    ]));
    let ok = |words: &[(&str, &str)]| {
        let toks: Vec<Token> = words.iter().map(|(t, c)| word(&g, t, &[*c])).collect();
        g.parse(&toks).parses.len()
    };
    assert_eq!(ok(&[("c", "C")]), 1);
    assert_eq!(ok(&[("a", "A"), ("c", "C")]), 1);
    assert_eq!(ok(&[("b", "B"), ("b", "B"), ("c", "C")]), 1);
    assert_eq!(ok(&[("a", "A"), ("b", "B"), ("b", "B"), ("c", "C")]), 1);
    assert_eq!(ok(&[("a", "A")]), 0, "A alone is not a sequence");
    let empty = Grammar::compile(&text(&[
        "classes A",
        "construction c",
        "  seq A?",
        "  means none",
    ]));
    assert!(empty.unwrap_err().contains("line 3"), "an empty sequence is an error");
}

#[test]
fn a_template_takes_its_arguments_and_none_drops_an_item() {
    let g = compile(&text(&[
        "classes PRON DO MOD V",
        "features base past",
        "template t<AUX, VF>",
        "  seq PRON:S AUX:x V(VF):L",
        "  means clause tell",
        "construction c1 = t<DO, base>",
        "construction c2 = t<MOD, past>",
        "construction c3",
        "  seq PRON:S none V:L",
        "  means none",
    ]));
    let cons = g.constructions();
    assert_eq!(cons[0].seq, "PRON:S DO:x V(base):L");
    assert_eq!(cons[1].seq, "PRON:S MOD:x V(past):L");
    let do_go = [
        word(&g, "I", &["PRON"]),
        word(&g, "do", &["DO"]),
        Token {
            text: "go".to_string(),
            lex: vec![lex(&g, "V", &["base"], 0)],
        },
    ];
    let out = g.parse(&do_go);
    assert_eq!(out.parses.len(), 1);
    assert_eq!(out.parses[0].construction, 0);
    let i_go = [word(&g, "I", &["PRON"]), word(&g, "go", &["V"])];
    let out = g.parse(&i_go);
    assert_eq!(out.parses.len(), 1);
    assert_eq!(out.parses[0].construction, 2, "none drops the middle item");
    assert_eq!(out.parses[0].tree.nodes[0].kids.len(), 2);
}

#[test]
fn errors_name_their_line() {
    let line_of = |src: &str| Grammar::compile(src).unwrap_err();
    let unknown_symbol = line_of(&text(&[
        "classes N",
        "construction c",
        "  seq Foo",
        "  means none",
    ]));
    assert!(unknown_symbol.contains("line 3"), "{unknown_symbol}");
    assert!(unknown_symbol.contains("unknown symbol Foo"), "{unknown_symbol}");

    let no_seq = line_of(&text(&["classes N", "construction c", "  means none"]));
    assert!(no_seq.contains("line 2"), "{no_seq}");

    let arguments = line_of(&text(&[
        "classes N",
        "template t<A, B>",
        "  seq A",
        "  means none",
        "construction c = t<N>",
    ]));
    assert!(arguments.contains("line 5"), "{arguments}");

    let empty_alternative = line_of(&text(&["classes N", "rule R := N |"]));
    assert!(empty_alternative.contains("line 2"), "{empty_alternative}");

    let twice = line_of(&text(&[
        "classes N",
        "construction c",
        "  seq N",
        "  means none",
        "construction c",
        "  seq N",
        "  means none",
    ]));
    assert!(twice.contains("line 5"), "{twice}");

    let many: Vec<String> = (0..65).map(|i| format!("f{i}")).collect();
    let features = line_of(&format!("features {}", many.join(" ")));
    assert!(features.contains("line 1"), "{features}");
}

#[test]
fn the_english_file_compiles() {
    let g = Grammar::compile(include_str!("../../../../languages/en/grammar.txt"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(g.constructions().len() >= 20, "{} constructions", g.constructions().len());
    for c in g.constructions() {
        assert!(!c.examples.is_empty(), "{} has no example", c.name);
    }
}

#[test]
fn fields_that_bind_a_construction_to_a_family_are_carried_and_the_template_instances_them() {
    // The grammar stays free of any language: it keeps a field it does not know in the order read, and a template's
    // field has its parameters replaced like the sequence (packet B03A). The binding rows themselves live in the language.
    let g = compile(&text(&[
        "classes PRON DO V",
        "features base",
        "template t<AUX, VF>",
        "  seq PRON:S AUX:x V(VF):L",
        "  means clause tell",
        "  binds AUX S",
        "construction c1 = t<DO, base>",
        "  example I do go.",
        "  stale L",
    ]));
    let c = &g.constructions()[0];
    assert_eq!(c.fields, vec![("binds".to_string(), "DO S".to_string()), ("stale".to_string(), "L".to_string())]);
    assert_eq!(c.seq, "PRON:S DO:x V(base):L");
}

#[test]
fn the_templates_of_the_english_file_carry_the_clauses_the_family_bindings_key_on() {
    let g = Grammar::compile(include_str!("../../../../languages/en/grammar.txt")).unwrap_or_else(|e| panic!("{e}"));
    for (template, means) in [("statement", "clause tell"), ("aux-question", "clause ask")] {
        let made: Vec<_> = g.constructions().iter().filter(|c| c.template.as_deref() == Some(template)).collect();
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
