//! Tests of `@NAME`: a construction standing as a symbol inside another, within one budget.

use super::*;
use crate::{Capture, Exhausted, SearchBudget, MAX_NESTING};

/// `verbed` is a verb and a `pair` (two nouns); `pair` costs 3 where it stands inside another.
fn grammar() -> Grammar {
    compile(&text(&[
        "classes N V",
        "construction pair",
        "  seq N:a N:b",
        "  means pair",
        "  penalty 3",
        "construction verbed",
        "  seq V:v @pair:obj",
        "  means verbed",
    ]))
}

fn line(g: &Grammar, classes: &[&str]) -> Vec<Token> {
    classes.iter().map(|c| word(g, &c.to_lowercase(), &[c])).collect()
}

fn error(lines: &[&str]) -> String {
    Grammar::compile(&text(lines)).expect_err("this text must be refused")
}

#[test]
fn a_construction_stands_inside_another_as_a_node_of_its_own_tree() {
    let g = grammar();
    let out = g.parse(&line(&g, &["V", "N", "N"]));
    let parse = out.parses.iter().find(|p| g.constructions()[p.construction].name == "verbed").expect("verbed parses");
    assert_eq!(parse.penalty, 3, "the inner construction's penalty counts where it stands inside another");
    let Capture::One(obj) = parse.tree.capture(0, &["obj"]) else { panic!("obj is one node") };
    assert_eq!((parse.tree.nodes[obj].sym.as_str(), parse.tree.nodes[obj].from, parse.tree.nodes[obj].to), ("pair", 1, 3));
    assert_eq!(parse.tree.capture(0, &["obj", "a"]), Capture::One(parse.tree.kid(obj, "a").unwrap()));
    // The inner construction is still a root of its own on its own line.
    let alone = g.parse(&line(&g, &["N", "N"]));
    assert_eq!(alone.parses.iter().map(|p| g.constructions()[p.construction].name.as_str()).collect::<Vec<_>>(), ["pair"]);
    assert!(g.parse(&line(&g, &["V", "N"])).parses.is_empty(), "the inner construction must be whole");
}

#[test]
fn the_inner_parse_is_charged_to_the_one_budget_of_the_turn() {
    let g = grammar();
    let tokens = line(&g, &["V", "N", "N"]);
    let full = g.parse_searched(&tokens, &SearchBudget::DEFAULT);
    assert_eq!(full.cause, None);
    let n = full.work.edge_visits;
    let below = g.parse_searched(&tokens, &SearchBudget { edge_visits: n - 1, ..SearchBudget::DEFAULT });
    assert_eq!(below.cause, Some(Exhausted::EdgeVisits));
    assert!(below.outcome.parses.is_empty(), "a cut search names no winner");
    let ins = g.parse_searched(&tokens, &SearchBudget { insertions: full.work.insertions - 1, ..SearchBudget::DEFAULT });
    assert_eq!(ins.cause, Some(Exhausted::Insertions));
    let flat = compile("classes V N\nconstruction verbed\n  seq V N N\n  means verbed\n");
    let flat_work = flat.parse_searched(&line(&flat, &["V", "N", "N"]), &SearchBudget::DEFAULT).work;
    assert!(full.work.edge_visits > flat_work.edge_visits, "the inner work is counted, not free");
}

#[test]
fn alternatives_keep_the_inner_node_and_its_cost() {
    let g = grammar();
    let alts = g.parse_alternatives(&line(&g, &["V", "N", "N"]));
    assert!(!alts.incomplete);
    let verbed = alts.parses.iter().find(|p| g.constructions()[p.construction].name == "verbed").expect("verbed");
    assert_eq!(verbed.penalty, 3);
    assert!(verbed.tree.find("obj").is_some());
}

#[test]
fn two_constructions_may_stand_under_one_and_a_third_is_refused() {
    let ok = compile(&text(&[
        "classes N",
        "construction a", "  seq @b", "  means a",
        "construction b", "  seq @c", "  means b",
        "construction c", "  seq N", "  means c",
    ]));
    assert_eq!(ok.constructions().len(), 3);
    assert_eq!(MAX_NESTING, 2);
    let e = error(&[
        "classes N",
        "construction a", "  seq @b", "  means a",
        "construction b", "  seq @c", "  means b",
        "construction c", "  seq @d", "  means c",
        "construction d", "  seq N", "  means d",
    ]);
    assert!(e.starts_with("line 3:") && e.contains("construction a"), "{e}");
}

#[test]
fn a_construction_may_not_name_itself_directly_or_through_another() {
    let e = error(&["classes N", "construction a", "  seq N @a?", "  means a"]);
    assert!(e.starts_with("line 3:") && e.contains("names itself"), "{e}");
    let e = error(&["classes N", "construction a", "  seq N @b", "  means a", "construction b", "  seq N @a", "  means b"]);
    assert!(e.contains("names itself"), "{e}");
}

#[test]
fn a_reference_is_checked_with_its_line() {
    assert!(error(&["classes N", "construction a", "  seq N @nope", "  means a"]).starts_with("line 3: @nope names no construction"));
    assert!(error(&["classes N", "construction b", "  seq N", "  means b", "rule R := N @b"]).contains("only in a seq"));
    assert!(error(&["classes N", "features f", "construction b", "  seq N", "  means b", "construction a", "  seq @b(f)", "  means a"]).contains("takes no features"));
}
