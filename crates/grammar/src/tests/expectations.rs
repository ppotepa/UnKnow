//! Tests of the expectations: roles, literals, bounds and determinism.

use super::*;
use crate::Expectation;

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
