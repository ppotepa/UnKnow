//! Tests of the compiler and the chart, on small grammars written here and on the English file.

use crate::{Expectation, Grammar, Lex, Token};

#[test]
fn nested_parse_keeps_the_cheapest_of_nine_lexical_readings() {
    let g = compile("classes N\nrule Object := N\nconstruction thing\n  seq Object\n  means thing\n");
    let mut token = Token {
        text: "item".into(),
        lex: (0..9).map(|p| lex(&g, "N", &[], p)).collect(),
    };
    assert_eq!(g.parse(&[token.clone()]).parses[0].penalty, 0);
    token.lex.reverse();
    assert_eq!(g.parse(&[token]).parses[0].penalty, 0);
}

#[test]
fn expectation_search_reports_depth_budget_without_changing_parse() {
    let mut source = String::from("classes N\n");
    for i in 0..70 {
        source.push_str(&format!("rule R{i} := R{}:child\n", i + 1));
    }
    source.push_str("rule R70 := N:head\nconstruction deep\n  seq R0:root\n  means deep\n");
    let grammar = compile(&source);
    let search = grammar.expectation_search(&[]);
    assert!(search.paths.is_empty());
    assert!(search.limits.contains(&crate::ExpectationLimit::Depth));
    assert_eq!(grammar.parse(&[word(&grammar, "item", &["N"])]).parses.len(), 1);
}

#[test]
fn packed_choice_matches_a_small_exhaustive_reference() {
    let grammar = compile(&text(&[
        "classes N V",
        "rule Object := N",
        "construction two-objects",
        "  seq Object Object",
        "  means none",
        "  penalty 1",
        "construction object-verb",
        "  seq Object V",
        "  means none",
        "construction verb-object",
        "  seq V Object",
        "  means none",
    ]));
    let legs = [(["N", "N"], 1), (["N", "V"], 0), (["V", "N"], 0)];
    for left_n in 0..4 {
        for right_n in 0..4 {
            let tokens = [
                Token { text: "left".into(), lex: vec![lex(&grammar, "N", &[], left_n), lex(&grammar, "V", &[], 2), lex(&grammar, "N", &[], 1)] },
                Token { text: "right".into(), lex: vec![lex(&grammar, "N", &[], right_n), lex(&grammar, "V", &[], 1), lex(&grammar, "V", &[], 1)] },
            ];
            let mut reference = Vec::new();
            for (construction, (symbols, extra)) in legs.iter().enumerate() {
                let mut possible = Vec::new();
                for (left, first) in tokens[0].lex.iter().enumerate() {
                    for (right, second) in tokens[1].lex.iter().enumerate() {
                        if [first.class, second.class] == symbols.map(|name| class(&grammar, name)) {
                            possible.push((u32::from(first.penalty) + u32::from(second.penalty) + extra, [left, right]));
                        }
                    }
                }
                let (penalty, leaves) = possible.into_iter().min().unwrap();
                reference.push((penalty, construction, leaves));
            }
            reference.sort();
            let actual: Vec<_> = grammar.parse(&tokens).parses.into_iter().map(|p| {
                let leaves = p.tree.leaves(0).into_iter()
                    .map(|id| p.tree.nodes[id].leaf.as_ref().unwrap().lex.unwrap()).collect::<Vec<_>>();
                (p.penalty, p.construction, <[usize; 2]>::try_from(leaves).unwrap())
            }).collect();
            assert_eq!(actual, reference, "penalties {left_n} and {right_n}");
        }
    }
}

#[test]
fn repeated_lexical_ambiguity_stays_packed() {
    let grammar = compile("classes N\nconstruction line\n  seq N N N N N N N N\n  means none\n");
    let sample = |n| vec![Token { text: "token".into(), lex: vec![lex(&grammar, "N", &[], 0); 8] }; n];
    let half = grammar.expectation_search(&sample(4)).chart;
    let full = grammar.expectation_search(&sample(8)).chart;
    assert_eq!((half.positions, full.positions), (5, 9));
    assert!(full.items <= 2 * half.items && full.edges <= 2 * half.edges, "{half:?} -> {full:?}");
    println!("four tokens: {half:?}, eight tokens: {full:?}");
}

#[test]
fn packed_ties_keep_each_nested_derivation_and_report_truncation() {
    let grammar = compile("classes N\nrule Object := N:head\nconstruction pair\n  seq Object:first Object:second\n  means pair\n");
    let sample = |ties| vec![Token { text: "item".into(), lex: vec![lex(&grammar, "N", &[], 0); ties] }; 2];
    let pair = sample(2);
    let alternatives = grammar.parse_alternatives(&pair);
    assert!(!alternatives.incomplete);
    assert_eq!(alternatives.parses.first(), grammar.parse(&pair).parses.first());
    let leaves: std::collections::BTreeSet<_> = alternatives.parses.iter().map(|parse| {
        let choices: Vec<_> = parse.tree.leaves(0).into_iter()
            .map(|id| parse.tree.nodes[id].leaf.as_ref().unwrap().lex.unwrap()).collect();
        choices
    }).collect();
    assert_eq!(leaves, [vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]].into());
    let many = grammar.parse_alternatives(&sample(9));
    assert_eq!(many.parses.len(), 64);
    assert!(many.incomplete);
}

/// A grammar's text from its lines.
fn text(lines: &[&str]) -> String {
    lines.join("\n")
}

fn compile(src: &str) -> Grammar {
    Grammar::compile(src).unwrap_or_else(|e| panic!("{e}"))
}

fn class(g: &Grammar, name: &str) -> u16 {
    g.class(name).unwrap_or_else(|| panic!("no class {name}"))
}

fn feats(g: &Grammar, names: &[&str]) -> u64 {
    names
        .iter()
        .fold(0, |mask, n| mask | g.feat(n).unwrap_or_else(|| panic!("no feature {n}")))
}

/// One reading of a class, with the features and the penalty given.
fn lex(g: &Grammar, class_name: &str, feat_names: &[&str], penalty: u8) -> Lex {
    Lex {
        class: class(g, class_name),
        feats: feats(g, feat_names),
        penalty,
        tag: 0,
    }
}

/// A word with one reading (no features, no penalty) for each class given.
fn word(g: &Grammar, text: &str, class_names: &[&str]) -> Token {
    Token {
        text: text.to_string(),
        lex: class_names.iter().map(|c| lex(g, c, &[], 0)).collect(),
    }
}

/// A word with no reading at all.
fn unknown(text: &str) -> Token {
    Token {
        text: text.to_string(),
        lex: Vec::new(),
    }
}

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
fn the_tree_has_labels_spans_and_no_synthetic_node() {
    let g = compile(&text(&[
        "classes DET ADJ N V",
        "features base",
        "open N ADJ V",
        "rule Np := DET:d? ADJ:q* N:h",
        "construction s",
        "  seq Np:S V:L Np:O",
        "  means clause tell",
    ]));
    let toks = [
        word(&g, "the", &["DET"]),
        word(&g, "big", &["ADJ"]),
        word(&g, "red", &["ADJ"]),
        word(&g, "dog", &["N"]),
        word(&g, "bites", &["V"]),
        word(&g, "the", &["DET"]),
        word(&g, "cat", &["N"]),
    ];
    let out = g.parse(&toks);
    assert_eq!(out.parses.len(), 1);
    let t = &out.parses[0].tree;
    assert_eq!(t.nodes[0].sym, "s");
    assert_eq!((t.nodes[0].from, t.nodes[0].to), (0, 7));
    let subj = t.kid(0, "S").expect("subject");
    assert_eq!(t.nodes[subj].sym, "Np");
    assert_eq!((t.nodes[subj].from, t.nodes[subj].to), (0, 4));
    let verb = t.kid(0, "L").expect("verb");
    assert_eq!(t.nodes[verb].sym, "V");
    assert_eq!(t.nodes[verb].leaf.as_ref().map(|l| l.token), Some(4));
    let obj = t.kid(0, "O").expect("object");
    assert_eq!((t.nodes[obj].from, t.nodes[obj].to), (5, 7));
    let tokens_of: Vec<usize> = t
        .leaves(subj)
        .iter()
        .filter_map(|&l| t.nodes[l].leaf.as_ref().map(|f| f.token))
        .collect();
    assert_eq!(tokens_of, vec![0, 1, 2, 3]);
    assert_eq!(t.kids(subj, "q").len(), 2, "the adjectives of a repetition are kids of the noun phrase");
    let head = t.kid(subj, "h").expect("head");
    assert_eq!(t.nodes[head].sym, "N");
    let det = t.kid(subj, "d").expect("determiner");
    assert_eq!(t.nodes[det].sym, "DET");
    assert!(t.nodes.iter().all(|n| !n.sym.starts_with("_star")));
    assert_eq!(t.find("h"), Some(head));
}

#[test]
fn every_feature_of_an_item_must_hold() {
    let g = compile(&text(&[
        "classes V",
        "features base past",
        "construction c",
        "  seq V(past):L",
        "  means none",
    ]));
    let went = [Token {
        text: "went".to_string(),
        lex: vec![lex(&g, "V", &["past"], 0)],
    }];
    assert_eq!(g.parse(&went).parses.len(), 1);
    let go = [Token {
        text: "go".to_string(),
        lex: vec![lex(&g, "V", &["base"], 0)],
    }];
    let out = g.parse(&go);
    assert!(out.parses.is_empty());
    assert_eq!(out.furthest, 0);
}

#[test]
fn a_literal_matches_the_token_text_only() {
    let g = compile(&text(&[
        "classes N",
        "construction c",
        "  seq \"any\" N:n",
        "  means none",
    ]));
    let yes = [word(&g, "any", &["N"]), word(&g, "bread", &["N"])];
    assert_eq!(g.parse(&yes).parses.len(), 1);
    let no = [word(&g, "many", &["N"]), word(&g, "bread", &["N"])];
    let out = g.parse(&no);
    assert!(out.parses.is_empty());
    assert_eq!(out.furthest, 0);
}

#[test]
fn a_token_of_two_classes_follows_both() {
    let g = compile(&text(&[
        "classes N V",
        "construction n",
        "  seq N:x",
        "  means none",
        "construction v",
        "  seq V:x",
        "  means none",
    ]));
    let can = [word(&g, "can", &["N", "V"])];
    let out = g.parse(&can);
    assert_eq!(out.parses.len(), 2);
    assert_eq!(out.parses[0].construction, 0);
    assert_eq!(out.parses[1].construction, 1);
}

#[test]
fn the_least_penalty_wins_and_a_tie_goes_to_the_first_construction() {
    let g = compile(&text(&[
        "classes N",
        "construction first",
        "  seq N:x",
        "  means none",
        "  penalty 3",
        "construction second",
        "  seq N:x",
        "  means none",
    ]));
    let out = g.parse(&[word(&g, "bread", &["N"])]);
    assert_eq!(out.parses.len(), 2);
    assert_eq!((out.parses[0].construction, out.parses[0].penalty), (1, 0));
    assert_eq!((out.parses[1].construction, out.parses[1].penalty), (0, 3));

    let tie = compile(&text(&[
        "classes N",
        "construction first",
        "  seq N:x",
        "  means none",
        "construction second",
        "  seq N:x",
        "  means none",
    ]));
    let out = tie.parse(&[word(&tie, "bread", &["N"])]);
    assert_eq!(out.parses[0].construction, 0);
    assert_eq!(out.parses[1].construction, 1);

    let readings = [Token {
        text: "bread".to_string(),
        lex: vec![lex(&tie, "N", &[], 4), lex(&tie, "N", &[], 1)],
    }];
    let out = tie.parse(&readings);
    assert_eq!(out.parses[0].penalty, 1, "the reading of penalty 1 is taken");
}

#[test]
fn an_unknown_word_stands_for_an_open_class_with_penalty_5_and_for_no_closed_class() {
    let g = compile(&text(&[
        "classes N V",
        "open N",
        "construction v",
        "  seq V:x",
        "  means none",
        "construction n",
        "  seq N:x",
        "  means none",
    ]));
    let out = g.parse(&[unknown("zorb")]);
    assert_eq!(out.parses.len(), 1);
    assert_eq!(out.parses[0].construction, 1);
    assert_eq!(out.parses[0].penalty, 5);
    let leaf = &out.parses[0].tree.nodes[1];
    assert_eq!(leaf.sym, "N");
    assert_eq!(leaf.leaf.as_ref().map(|l| (l.unknown, l.lex)), Some((true, None)));
}

#[test]
fn a_line_cut_short_gives_the_open_slot_and_the_expected_classes() {
    let g = compile(&text(&[
        "classes WH COP N END",
        "open N",
        "rule Np := N:h",
        "construction ask",
        "  seq WH:w COP:x Np:S END",
        "  means clause ask",
    ]));
    let out = g.parse(&[word(&g, "where", &["WH"]), word(&g, "is", &["COP"])]);
    assert!(out.parses.is_empty());
    assert_eq!(out.furthest, 2);
    assert_eq!(out.open.len(), 1);
    assert_eq!(out.open[0].construction, 0);
    assert_eq!(out.open[0].slot_sym, "Np");
    assert_eq!(out.open[0].label.as_deref(), Some("S"));
    assert_eq!(out.expected, vec!["N"]);
}

#[test]
fn a_token_off_the_list_stops_at_its_place() {
    let g = compile(&text(&[
        "classes WH COP N",
        "construction ask",
        "  seq WH:w COP:x N:S",
        "  means clause ask",
    ]));
    let out = g.parse(&[
        word(&g, "where", &["WH"]),
        word(&g, "is", &["COP"]),
        word(&g, "is", &["COP"]),
    ]);
    assert!(out.parses.is_empty());
    assert_eq!(out.furthest, 2);
}

#[test]
fn left_recursion_is_read() {
    let g = compile(&text(&[
        "classes N",
        "rule List := List N | N",
        "construction c",
        "  seq List:l",
        "  means none",
    ]));
    let toks = [word(&g, "a", &["N"]), word(&g, "b", &["N"]), word(&g, "c", &["N"])];
    let out = g.parse(&toks);
    assert_eq!(out.parses.len(), 1);
    assert_eq!(out.parses[0].penalty, 0);
    assert_eq!(out.parses[0].tree.leaves(0).len(), 3);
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
fn the_same_tokens_give_the_same_outcome_twice() {
    let src = text(&[
        "classes DET N V",
        "open N",
        "rule Np := DET:d? N:h",
        "construction s",
        "  seq Np:S V:L Np:O",
        "  means clause tell",
    ]);
    let g = compile(&src);
    assert_eq!(g, compile(&src));
    let toks = [
        word(&g, "the", &["DET"]),
        word(&g, "dog", &["N"]),
        word(&g, "bites", &["V"]),
        unknown("zorb"),
    ];
    assert_eq!(g.parse(&toks), g.parse(&toks));
}

#[test]
fn the_english_file_compiles() {
    let g = Grammar::compile(include_str!("../../../languages/en/grammar.txt"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(g.constructions().len() >= 20, "{} constructions", g.constructions().len());
    for c in g.constructions() {
        assert!(!c.examples.is_empty(), "{} has no example", c.name);
    }
}

#[test]
fn expectations_keep_nested_roles_for_a_shared_child() {
    let g = compile(&text(&[
        "classes WORD END",
        "rule Np := WORD:head",
        "rule Shared := Np:noun",
        "construction first",
        "  seq Shared:subject END",
        "  means none",
        "construction second",
        "  seq Shared:object END",
        "  means none",
    ]));
    assert_eq!(
        g.expectations(&[]),
        vec![
            Expectation {
                construction: 0,
                path: vec!["subject".into(), "noun".into(), "head".into()],
                terminal: "WORD".into(),
            },
            Expectation {
                construction: 1,
                path: vec!["object".into(), "noun".into(), "head".into()],
                terminal: "WORD".into(),
            },
        ]
    );
}

#[test]
fn expectations_use_rule_names_when_nested_items_are_unlabelled() {
    let g = compile(&text(&[
        "classes WORD END",
        "rule Inner := WORD:head",
        "rule Outer := Inner",
        "construction c",
        "  seq Outer:topic END",
        "  means none",
    ]));
    assert_eq!(
        g.expectations(&[]),
        vec![Expectation {
            construction: 0,
            path: vec!["topic".into(), "Inner".into(), "head".into()],
            terminal: "WORD".into(),
        }]
    );
}

#[test]
fn expectations_include_end_classes_and_format_literals_like_expected() {
    let g = compile(&text(&[
        "classes WORD END",
        "construction end",
        "  seq WORD END:ending",
        "  means none",
        "construction punctuation",
        "  seq WORD \"?\"",
        "  means none",
    ]));
    let input = [word(&g, "word", &["WORD"])];
    assert_eq!(
        g.expectations(&input),
        vec![
            Expectation {
                construction: 0,
                path: vec!["ending".into()],
                terminal: "END".into(),
            },
            Expectation {
                construction: 1,
                path: Vec::new(),
                terminal: "\"?\"".into(),
            },
        ]
    );
}

#[test]
fn expectations_return_nothing_for_an_invalid_prefix() {
    let g = compile(&text(&[
        "classes A B C",
        "construction c",
        "  seq A B",
        "  means none",
    ]));
    assert!(g.expectations(&[word(&g, "bad", &["C"])]).is_empty());
    assert!(
        g.expectations(&[word(&g, "a", &["A"]), word(&g, "c", &["C"])]).is_empty()
    );
}

#[test]
fn expectations_hide_repetition_rules() {
    let g = compile(&text(&[
        "classes WORD END",
        "rule Np := WORD:head",
        "construction c",
        "  seq Np:items* END",
        "  means none",
    ]));
    let actual = g.expectations(&[]);
    let word = actual.iter().find(|e| e.terminal == "WORD").expect("word expectation");
    assert_eq!(word.path, vec!["items", "head"]);
    assert!(actual.iter().any(|e| e.terminal == "END"));
    assert!(actual.iter().all(|e| !e.path.iter().any(|part| part.starts_with("_star"))));
}

#[test]
fn expectations_terminate_on_recursive_rules_and_are_deterministic() {
    let g = compile(&text(&[
        "classes WORD",
        "rule R := R:again | WORD:word",
        "construction c",
        "  seq R:root",
        "  means none",
    ]));
    let first = g.expectations(&[]);
    assert!(!first.is_empty());
    assert_eq!(first, g.expectations(&[]));
    assert!(first.len() < 10, "recursive paths are bounded: {first:?}");
}
