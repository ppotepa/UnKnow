//! Tests of the parse: penalties, ties, trees, open slots and determinism.

use super::*;
use crate::{Parse, SearchBudget};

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

/// The grammar of the small exhaustive reference: three ways to read two tokens as two objects or an object and a verb.
pub(super) fn reference_grammar() -> Grammar {
    compile(&text(&[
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
    ]))
}

/// The two tokens of the reference with three readings each; the penalties of the first readings are given.
pub(super) fn reference_tokens(grammar: &Grammar, left_n: u8, right_n: u8) -> [Token; 2] {
    [
        Token { text: "left".into(), lex: vec![lex(grammar, "N", &[], left_n), lex(grammar, "V", &[], 2), lex(grammar, "N", &[], 1)] },
        Token { text: "right".into(), lex: vec![lex(grammar, "N", &[], right_n), lex(grammar, "V", &[], 1), lex(grammar, "V", &[], 1)] },
    ]
}

/// What a plain enumeration of every pair of readings gives: (penalty, construction, readings), sorted.
pub(super) fn exhaustive_reference(grammar: &Grammar, tokens: &[Token; 2]) -> Vec<(u32, usize, [usize; 2])> {
    let legs = [(["N", "N"], 1), (["N", "V"], 0), (["V", "N"], 0)];
    let mut reference = Vec::new();
    for (construction, (symbols, extra)) in legs.iter().enumerate() {
        let mut possible = Vec::new();
        for (left, first) in tokens[0].lex.iter().enumerate() {
            for (right, second) in tokens[1].lex.iter().enumerate() {
                if [first.class, second.class] == symbols.map(|name| class(grammar, name)) {
                    possible.push((u32::from(first.penalty) + u32::from(second.penalty) + extra, [left, right]));
                }
            }
        }
        let (penalty, leaves) = possible.into_iter().min().unwrap();
        reference.push((penalty, construction, leaves));
    }
    reference.sort();
    reference
}

/// The parses as (penalty, construction, readings) in the order given.
pub(super) fn readings_of(parses: Vec<Parse>) -> Vec<(u32, usize, [usize; 2])> {
    parses.into_iter().map(|p| {
        let leaves = p.tree.leaves(0).into_iter()
            .map(|id| p.tree.nodes[id].leaf.as_ref().unwrap().lex.unwrap()).collect::<Vec<_>>();
        (p.penalty, p.construction, <[usize; 2]>::try_from(leaves).unwrap())
    }).collect()
}

#[test]
fn packed_choice_matches_a_small_exhaustive_reference() {
    let grammar = reference_grammar();
    for left_n in 0..4 {
        for right_n in 0..4 {
            let tokens = reference_tokens(&grammar, left_n, right_n);
            let reference = exhaustive_reference(&grammar, &tokens);
            let actual = readings_of(grammar.parse(&tokens).parses);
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

/// Three constructions of one shape, `seq N` and `means none`, whose penalties are the extremes of a u32. The one token
/// costs 1. The sums are 4294967296 (= 2^32), 4294967295 (= u32::MAX exactly) and 1: no sum wraps, and they rank in that
/// order reversed.
fn extreme_penalties() -> (Grammar, [Token; 1]) {
    let grammar = compile(&text(&[
        "classes N",
        "construction heavy",
        "  seq N",
        "  means none",
        "  penalty 4294967295",
        "construction edge",
        "  seq N",
        "  means none",
        "  penalty 4294967294",
        "construction light",
        "  seq N",
        "  means none",
    ]));
    let token = Token { text: "x".into(), lex: vec![lex(&grammar, "N", &[], 1)] };
    (grammar, [token])
}

#[test]
fn a_construction_penalty_of_u32_max_cannot_wrap_and_rank_before_a_cheap_one() {
    let (grammar, tokens) = extreme_penalties();
    let shown = |parses: &[Parse]| parses.iter().map(|p| (p.construction, p.penalty)).collect::<Vec<_>>();
    // light (2) costs 1, edge (1) exactly u32::MAX, heavy (0) 2^32 which `Parse::penalty` shows as u32::MAX.
    let first_only = grammar.parse(&tokens).parses;
    assert_eq!(shown(&first_only), [(2, 1), (1, u32::MAX), (0, u32::MAX)]);
    let all = grammar.parse_alternatives(&tokens);
    assert!(!all.incomplete);
    assert_eq!(shown(&all.parses), [(2, 1), (1, u32::MAX), (0, u32::MAX)], "parse_alternatives ranks the same way");
}

#[test]
fn the_exact_sum_u32_max_is_kept_and_two_of_equal_shown_cost_are_ranked_by_the_true_sum() {
    let (grammar, tokens) = extreme_penalties();
    let costs = grammar.parse(&tokens).parses;
    // `edge` shows u32::MAX with no clamp; `heavy` shows the same number but costs one more, so it comes after it
    // whatever their order in the grammar (heavy is declared first).
    let position = |construction| costs.iter().position(|p| p.construction == construction).unwrap();
    assert_eq!(costs[position(1)].penalty, u32::MAX);
    assert!(position(1) < position(0), "{costs:?}");
    // Valid data keeps its old rule: equal costs are ordered by construction number.
    let tie = compile(&text(&["classes N", "construction b", "  seq N", "  means none", "construction a", "  seq N", "  means none"]));
    let token = [Token { text: "x".into(), lex: vec![lex(&tie, "N", &[], 3)] }];
    let order: Vec<_> = tie.parse(&token).parses.iter().map(|p| (p.construction, p.penalty)).collect();
    assert_eq!(order, [(0, 3), (1, 3)]);
}

/// A production the rest of the line cannot complete is not opened by a search that reads the parses alone: it finds the
/// same parses with less work, and a mark, a word or a length that is there again opens it.
#[test]
fn what_the_rest_of_the_line_cannot_complete_is_not_searched() {
    let g = compile(&text(&[
        "classes N V P",
        "rule Thing := N | N \"and\" Thing",
        "rule Lead := N P",
        "construction plain",
        "  seq Thing V",
        "  means none",
        "construction led",
        "  seq Lead Thing V",
        "  means none",
        "  penalty 1",
        "construction named",
        "  seq Thing V \"so\"",
        "  means none",
    ]));
    let word = |t: &str| {
        let class = match t {
            "," => "P",
            "goes" => "V",
            "and" | "so" => return Token { text: t.into(), lex: Vec::new() },
            _ => "N",
        };
        Token { text: t.into(), lex: vec![lex(&g, class, &[], 0)] }
    };
    for (line, name) in [("ann goes", "plain"), ("ann and bob goes", "plain"), ("well , ann goes", "led"), ("ann goes so", "named"), ("ann and", ""), ("goes ann", "")] {
        let tokens: Vec<Token> = line.split(' ').map(word).collect();
        let whole = g.parse_searched(&tokens, &SearchBudget::DEFAULT);
        let bare = g.parse_searched_bare(&tokens, &SearchBudget::DEFAULT);
        assert_eq!(whole.outcome.parses, bare.outcome.parses, "{line}");
        assert_eq!(whole.outcome.parses.first().map_or("", |p| g.constructions()[p.construction].name.as_str()), name, "{line}");
        assert!(bare.work.insertions < whole.work.insertions, "{line}: {:?} {:?}", bare.work, whole.work);
    }
}
