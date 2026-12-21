//! The edges of the search budgets (F021, F022, F023, F026): zero limits, limits that are never wrapped, the counters
//! that go on from the chart into the enumeration, and a cut enumeration that never names a derivation the full one
//! does not have. Nothing here reads a clock.

use super::search::{reference_grammar, reference_tokens};
use super::*;
use crate::{ExpectationLimit, Exhausted, Parse, SearchBudget};

/// Two tokens of `n` tied readings each: `n * n` tied derivations of one construction.
fn tied(n: usize) -> (Grammar, Vec<Token>) {
    let grammar = compile("classes N\nrule Object := N:head\nconstruction pair\n  seq Object:first Object:second\n  means pair\n");
    let tokens = vec![Token { text: "item".into(), lex: vec![lex(&grammar, "N", &[], 0); n] }; 2];
    (grammar, tokens)
}

/// The readings (indexes into the token's `lex`) a parse took, in token order.
fn readings(parse: &Parse) -> Vec<usize> {
    parse.tree.leaves(0).into_iter().map(|id| parse.tree.nodes[id].leaf.as_ref().unwrap().lex.unwrap()).collect()
}

#[test]
fn a_zero_budget_stops_every_counter_at_its_first_unit_and_does_no_more_than_that_unit() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 1);
    let d = SearchBudget::DEFAULT;
    let cases = [
        (Exhausted::Insertions, SearchBudget { insertions: 0, ..d }),
        (Exhausted::EdgeVisits, SearchBudget { edge_visits: 0, ..d }),
        (Exhausted::PeakItems, SearchBudget { peak_items: 0, ..d }),
    ];
    for (cause, budget) in cases {
        let cut = grammar.parse_searched(&tokens, &budget);
        assert_eq!(cut.cause, Some(cause));
        assert!(cut.outcome.parses.is_empty(), "{cause:?}: a cut chart names no winner");
        assert!(cut.work.edge_visits <= 1 && cut.work.insertions <= 1, "{cause:?}: at most the one unit that was refused: {:?}", cut.work);
        // `Meter::charge` never counts the unit it refuses, so the counter of the cause stays at zero; the peak is zero
        // when the first insertion was the unit refused; the edge it came from was charged first (chart.rs add)
        match cause {
            Exhausted::Insertions => assert_eq!((cut.work.insertions, cut.work.edge_visits, cut.work.peak_items), (0, 1, 0), "{cause:?}: only the edge charged before the refused insertion"),
            Exhausted::EdgeVisits => assert!(cut.work.edge_visits == 0 && cut.work.peak_items <= cut.work.insertions, "{cause:?}: {:?}", cut.work),
            _ => assert_eq!(cut.work.peak_items, 0, "{cause:?}: nothing was retained"),
        }
        let search = grammar.expectation_search_within(&tokens[..1], &budget);
        assert_eq!((search.exhausted, search.work), (Some(cause), cut.work), "{cause:?}: the expectation search stops at the same place");
    }
    let (pair, tokens) = tied(3);
    let chart_only = pair.parse_searched(&tokens, &SearchBudget::DEFAULT).work;
    let none = pair.parse_alternatives_within(&tokens, &SearchBudget { derivations: 0, ..d });
    assert_eq!((none.incomplete, none.cause), (true, Some(Exhausted::Derivations)));
    assert!(none.parses.is_empty(), "a derivation needs one unit of the budget: none was allowed, none was built");
    assert_eq!(none.work.derivations, 0);
    assert_eq!((none.work.insertions, none.work.edge_visits), (chart_only.insertions, chart_only.edge_visits), "the chart before the enumeration was whole");
}

#[test]
fn the_enumeration_goes_on_from_the_counters_of_the_chart_and_never_starts_them_again() {
    let (grammar, tokens) = tied(3);
    let chart = grammar.parse_searched(&tokens, &SearchBudget::DEFAULT).work;
    let all = grammar.parse_alternatives_within(&tokens, &SearchBudget::DEFAULT);
    assert_eq!((all.work.insertions, all.work.edge_visits), (chart.insertions, chart.edge_visits));
    assert!(all.work.derivations > 0 && chart.derivations == 0);
    assert!(all.work.peak_items >= chart.peak_items + 1, "the derivations alive count with the items: {:?} after {chart:?}", all.work);
    // The limits of the chart hold for the enumeration too: a budget of the chart's own work stops it at the same place.
    for (budget, cause) in [
        (SearchBudget { insertions: chart.insertions - 1, ..SearchBudget::DEFAULT }, Exhausted::Insertions),
        (SearchBudget { edge_visits: chart.edge_visits - 1, ..SearchBudget::DEFAULT }, Exhausted::EdgeVisits),
    ] {
        let cut = grammar.parse_alternatives_within(&tokens, &budget);
        assert_eq!((cut.incomplete, cut.cause, cut.work.derivations), (true, Some(cause), 0), "{cause:?}: the enumeration never began");
        assert!(cut.parses.is_empty());
    }
}

#[test]
fn a_budget_of_the_largest_number_cannot_wrap_and_gives_the_default_result() {
    let top = SearchBudget { insertions: u64::MAX, edge_visits: u64::MAX, derivations: u64::MAX, peak_items: u64::MAX };
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 1, 0);
    assert_eq!(grammar.parse_searched(&tokens, &top), grammar.parse_searched(&tokens, &SearchBudget::DEFAULT));
    assert_eq!(grammar.parse_alternatives_within(&tokens, &top), grammar.parse_alternatives_within(&tokens, &SearchBudget::DEFAULT));
    assert_eq!(grammar.expectation_search_within(&tokens[..1], &top), grammar.expectation_search_within(&tokens[..1], &SearchBudget::DEFAULT));
}

#[test]
fn a_cut_enumeration_names_only_derivations_the_whole_one_has_and_says_it_is_cut() {
    let (grammar, tokens) = tied(3);
    let full = grammar.parse_alternatives_within(&tokens, &SearchBudget::DEFAULT);
    assert_eq!((full.parses.len(), full.incomplete), (9, false));
    let limit = full.work.derivations;
    let mut cut_at_least_once = false;
    for allowed in 0..=limit {
        let found = grammar.parse_alternatives_within(&tokens, &SearchBudget { derivations: allowed, ..SearchBudget::DEFAULT });
        for parse in &found.parses {
            assert!(full.parses.contains(parse), "{allowed}: a parse the whole enumeration does not have");
        }
        assert!(found.work.derivations <= allowed, "{allowed}: {:?}", found.work);
        assert_eq!(found.incomplete, allowed < limit, "{allowed} of {limit}");
        assert_eq!(found.cause.is_some(), found.incomplete);
        cut_at_least_once |= found.incomplete;
        let again = grammar.parse_alternatives_within(&tokens, &SearchBudget { derivations: allowed, ..SearchBudget::DEFAULT });
        assert_eq!(found, again, "{allowed}: the same cut every time");
    }
    assert!(cut_at_least_once);
}

#[test]
fn the_tie_kept_at_the_cap_of_alternatives_is_reproducible_distinct_and_all_of_the_best_cost() {
    let (grammar, tokens) = tied(9);
    let first = grammar.parse_alternatives(&tokens);
    assert_eq!((first.parses.len(), first.incomplete, first.cause), (64, true, Some(Exhausted::Alternatives)));
    assert_eq!(first, grammar.parse_alternatives(&tokens), "the same 64 in the same order");
    let mut seen: Vec<Vec<usize>> = first.parses.iter().map(readings).collect();
    assert!(seen.iter().all(|r| r.len() == 2 && r.iter().all(|&i| i < 9)), "{seen:?}");
    assert!(first.parses.iter().all(|p| p.penalty == first.parses[0].penalty), "one cost: a tie");
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), 64, "no derivation is listed twice");
}

/// A chain of `depth` rules, each reading one `N` and then the next rule: a prefix of k tokens leaves the chain open
/// k rules deep.
fn chain(depth: usize) -> Grammar {
    let mut source = String::from("classes N\n");
    for i in 0..depth {
        source.push_str(&format!("rule R{i} := N:a R{}:next\n", i + 1));
    }
    source.push_str(&format!("rule R{depth} := N:a\nconstruction deep\n  seq R0:root\n  means deep\n"));
    compile(&source)
}

fn prefix(grammar: &Grammar, k: usize) -> Vec<Token> {
    vec![word(grammar, "x", &["N"]); k]
}

#[test]
fn a_deep_incomplete_prefix_gives_its_path_when_short_and_names_the_depth_limit_when_not() {
    let grammar = chain(70);
    let short = grammar.expectation_search(&prefix(&grammar, 10));
    assert_eq!(short.exhausted, None);
    assert!(short.limits.is_empty(), "{:?}", short.limits);
    assert_eq!(short.paths.len(), 1, "{:?}", short.paths);
    assert_eq!((short.paths[0].construction, short.paths[0].terminal.as_str(), short.paths[0].path.first().map(String::as_str)), (0, "N", Some("root")));
    // The chain stays open one rule per token, and the walk gives up at `MAX_EXPECTATION_DEPTH` (64) rules: 66 tokens
    // are past it, 10 are far short of it (the same limit that tests/expectations.rs meets with 70 rules and no token).
    let deep = grammar.expectation_search(&prefix(&grammar, 66));
    assert_eq!(deep.exhausted, None, "the chart itself was within its budget");
    assert!(deep.limits.contains(&ExpectationLimit::Depth), "{:?}", deep.limits);
    assert!(deep.paths.is_empty(), "a path past the depth limit is not claimed: {:?}", deep.paths);
    assert_eq!(deep, grammar.expectation_search(&prefix(&grammar, 66)), "the same answer every time");
    let parsed = grammar.parse(&prefix(&grammar, 66));
    assert!(parsed.parses.is_empty() && parsed.furthest == 66, "an open prefix is no parse: {:?}", parsed.furthest);
}

#[test]
fn a_deep_incomplete_prefix_under_a_budget_stops_with_its_cause_and_bounded_work() {
    let grammar = chain(70);
    let line = prefix(&grammar, 40);
    let full = grammar.expectation_search_within(&line, &SearchBudget::DEFAULT);
    assert_eq!(full.exhausted, None);
    assert!(full.work.edge_visits > 1 && full.work.insertions > 1, "{:?}", full.work);
    for (cause, budget) in [
        (Exhausted::EdgeVisits, SearchBudget { edge_visits: full.work.edge_visits - 1, ..SearchBudget::DEFAULT }),
        (Exhausted::Insertions, SearchBudget { insertions: full.work.insertions - 1, ..SearchBudget::DEFAULT }),
    ] {
        let cut = grammar.expectation_search_within(&line, &budget);
        assert_eq!(cut.exhausted, Some(cause));
        assert!(cut.work.edge_visits <= budget.edge_visits && cut.work.insertions <= budget.insertions, "{cause:?}: {:?}", cut.work);
    }
}

#[test]
fn a_highly_ambiguous_prefix_keeps_one_path_and_a_chart_that_holds_every_way() {
    let grammar = compile("classes N\nrule Object := N:head\nconstruction five\n  seq Object Object Object Object Object\n  means five\n");
    let line = vec![Token { text: "item".into(), lex: vec![lex(&grammar, "N", &[], 0); 9] }; 4];
    let search = grammar.expectation_search(&line);
    assert_eq!(search.exhausted, None);
    assert!(search.limits.is_empty(), "{:?}", search.limits);
    assert_eq!(search.paths.len(), 1, "nine readings of a word are one expectation: {:?}", search.paths);
    // The same line with one reading of each word has the same items and fewer ways into them: the nine readings are
    // packed into the chart, not spread into copies of its items.
    let plain = vec![Token { text: "item".into(), lex: vec![lex(&grammar, "N", &[], 0)] }; 4];
    let single = grammar.expectation_search(&plain);
    assert_eq!(single.paths, search.paths);
    assert_eq!(single.chart.items, search.chart.items, "{:?} against {:?}", single.chart, search.chart);
    assert!(search.chart.edges > single.chart.edges, "{:?} against {:?}", single.chart, search.chart);
    assert_eq!(search, grammar.expectation_search(&line));
}
