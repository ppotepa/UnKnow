//! Tests of the search budgets (B03D): deterministic counters of the work of a chart, integer budgets, and the
//! cause when one runs out. Test budgets are injected through `parse_searched` and `parse_alternatives_within`;
//! nothing here reads a clock.

use super::search::{exhaustive_reference, readings_of, reference_grammar, reference_tokens};
use super::*;
use crate::{Exhausted, SearchBudget, SearchWork};

/// A counter of the work: its cause, how to read it, and how to set its budget.
type Counter = (Exhausted, fn(&SearchWork) -> u64, fn(SearchBudget, u64) -> SearchBudget);

fn counters() -> [Counter; 4] {
    [
        (Exhausted::Insertions, |w| w.insertions, |b, n| SearchBudget { insertions: n, ..b }),
        (Exhausted::EdgeVisits, |w| w.edge_visits, |b, n| SearchBudget { edge_visits: n, ..b }),
        (Exhausted::Derivations, |w| w.derivations, |b, n| SearchBudget { derivations: n, ..b }),
        (Exhausted::PeakItems, |w| w.peak_items, |b, n| SearchBudget { peak_items: n, ..b }),
    ]
}

/// Two tokens of three tied readings each: nine tied derivations of one construction.
fn tied_pair() -> (Grammar, Vec<Token>) {
    let grammar = compile("classes N\nrule Object := N:head\nconstruction pair\n  seq Object:first Object:second\n  means pair\n");
    let tokens = vec![Token { text: "item".into(), lex: vec![lex(&grammar, "N", &[], 0); 3] }; 2];
    (grammar, tokens)
}

#[test]
fn the_work_of_a_chart_is_counted_in_whole_units_and_is_the_same_every_time() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 1);
    let first = grammar.parse_searched(&tokens, &SearchBudget::DEFAULT);
    let again = grammar.parse_searched(&tokens, &SearchBudget::DEFAULT);
    assert_eq!(first, again, "one input, one budget: one result, one count");
    assert_eq!(first.cause, None);
    let w = first.work;
    assert!(w.insertions > 0 && w.edge_visits >= w.insertions, "{w:?}");
    assert_eq!((w.derivations, w.peak_items), (0, w.insertions), "a first-only parse enumerates nothing and retains its items");
    assert_eq!(first.outcome, grammar.parse(&tokens), "`parse` is `parse_searched` at the default budget");
    assert_eq!(grammar.expectation_search(&tokens).exhausted, None);
}

#[test]
fn a_chart_budget_stops_the_search_one_below_its_work_and_not_at_or_above_it() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 1);
    let full = grammar.parse_searched(&tokens, &SearchBudget::DEFAULT);
    assert!(!full.outcome.parses.is_empty());
    let mut tried = 0;
    for (cause, read, set) in counters() {
        let n = read(&full.work);
        if n == 0 {
            continue; // `parse` does no enumeration: that counter is tried on the alternatives
        }
        tried += 1;
        let below = grammar.parse_searched(&tokens, &set(SearchBudget::DEFAULT, n - 1));
        assert_eq!(below.cause, Some(cause), "budget {} below the work {n}", n - 1);
        assert!(below.outcome.parses.is_empty(), "a cut chart names no winner");
        for budget in [n, n + 1] {
            let ok = grammar.parse_searched(&tokens, &set(SearchBudget::DEFAULT, budget));
            assert_eq!(ok.cause, None, "{cause:?} at budget {budget} for work {n}");
            assert_eq!(ok, full, "{cause:?} at budget {budget}: the very same result");
        }
    }
    assert_eq!(tried, 3, "insertions, edge visits and peak items are all exercised");
    let none = grammar.parse_searched(&tokens, &SearchBudget { insertions: 0, ..SearchBudget::DEFAULT });
    assert_eq!((none.cause, none.work.insertions), (Some(Exhausted::Insertions), 0));
}

#[test]
fn an_enumeration_budget_stops_it_one_below_its_work_and_not_at_or_above_it() {
    let (grammar, tokens) = tied_pair();
    let full = grammar.parse_alternatives_within(&tokens, &SearchBudget::DEFAULT);
    assert_eq!((full.parses.len(), full.incomplete, full.cause), (9, false, None));
    assert_eq!(full, grammar.parse_alternatives(&tokens), "`parse_alternatives` is the same search at the default budget");
    let mut tried = 0;
    for (cause, read, set) in counters() {
        let n = read(&full.work);
        assert!(n > 0, "{cause:?} is exercised by the tied pair: {:?}", full.work);
        tried += 1;
        let below = grammar.parse_alternatives_within(&tokens, &set(SearchBudget::DEFAULT, n - 1));
        assert_eq!((below.incomplete, below.cause), (true, Some(cause)), "budget {} below the work {n}", n - 1);
        assert!(below.parses.len() < full.parses.len(), "{cause:?}: a cut search does not claim every derivation");
        for budget in [n, n + 1] {
            let ok = grammar.parse_alternatives_within(&tokens, &set(SearchBudget::DEFAULT, budget));
            assert_eq!(ok, full, "{cause:?} at budget {budget} for work {n}: the very same result");
        }
    }
    assert_eq!(tried, 4);
}

#[test]
fn small_inputs_under_a_budget_equal_to_their_work_equal_the_exhaustive_reference() {
    let grammar = reference_grammar();
    for left_n in 0..4 {
        for right_n in 0..4 {
            let tokens = reference_tokens(&grammar, left_n, right_n);
            let reference = exhaustive_reference(&grammar, &tokens);
            let measured = grammar.parse_alternatives_within(&tokens, &SearchBudget::DEFAULT).work;
            let exact = SearchBudget { insertions: measured.insertions, edge_visits: measured.edge_visits, derivations: measured.derivations, peak_items: measured.peak_items };
            let searched = grammar.parse_searched(&tokens, &exact);
            assert_eq!(searched.cause, None, "penalties {left_n} and {right_n}");
            assert_eq!(readings_of(searched.outcome.parses), reference, "penalties {left_n} and {right_n}");
            let all = grammar.parse_alternatives_within(&tokens, &exact);
            assert_eq!((all.incomplete, all.cause), (false, None), "penalties {left_n} and {right_n}");
            // Every parse of the reference is among the tied derivations the enumeration found.
            let found = readings_of(all.parses);
            assert!(!found.is_empty());
            for expected in &reference {
                assert!(found.contains(expected), "{expected:?} in {found:?}");
            }
        }
    }
}

#[test]
fn the_cap_on_explicit_alternatives_is_its_own_cause_and_not_a_budget() {
    let grammar = compile("classes N\nrule Object := N:head\nconstruction pair\n  seq Object:first Object:second\n  means pair\n");
    let tokens = vec![Token { text: "item".into(), lex: vec![lex(&grammar, "N", &[], 0); 9] }; 2];
    let many = grammar.parse_alternatives(&tokens);
    assert_eq!((many.parses.len(), many.incomplete, many.cause), (64, true, Some(Exhausted::Alternatives)));
    assert!(many.work.derivations > 0);
    // The same search with a budget too small for it names the budget instead.
    let tight = grammar.parse_alternatives_within(&tokens, &SearchBudget { derivations: 3, ..SearchBudget::DEFAULT });
    assert_eq!((tight.incomplete, tight.cause), (true, Some(Exhausted::Derivations)));
}

#[test]
fn a_tiny_chart_budget_gives_no_winner_but_still_says_how_far_it_got() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 0);
    let cut = grammar.parse_searched(&tokens, &SearchBudget { edge_visits: 3, ..SearchBudget::DEFAULT });
    assert_eq!(cut.cause, Some(Exhausted::EdgeVisits));
    assert!(cut.outcome.parses.is_empty());
    assert!(cut.work.edge_visits <= 3, "{:?}", cut.work);
    let search = grammar.expectation_search(&tokens);
    assert_eq!(search.exhausted, None, "the default budget does not cut a two-token line");
    assert!(!grammar.parse(&tokens).parses.is_empty());
}

// ---- The expectation search under a budget (wave 5) ----

/// The constructions and terminals expected, without the role paths, sorted and without repeats.
fn expected_terminals(search: &crate::ExpectationSearch) -> Vec<(usize, String)> {
    let mut v: Vec<(usize, String)> = search.paths.iter().map(|e| (e.construction, e.terminal.clone())).collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn the_expectation_search_counts_the_work_of_the_chart_the_parse_counts() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 1);
    for prefix in [1, 2] {
        let line = &tokens[..prefix];
        let parsed = grammar.parse_searched(line, &SearchBudget::DEFAULT);
        let search = grammar.expectation_search_within(line, &SearchBudget::DEFAULT);
        assert_eq!(search.work, parsed.work, "{prefix} tokens: one chart, one count");
        assert_eq!(search.exhausted, parsed.cause);
        assert_eq!(search, grammar.expectation_search(line), "`expectation_search` is the same search at the default budget");
        assert!(search.work.insertions > 0, "{:?}", search.work);
    }
}

#[test]
fn an_expectation_budget_stops_the_search_one_below_its_work_and_not_at_or_above_it() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 1);
    let line = &tokens[..1];
    let full = grammar.expectation_search_within(line, &SearchBudget::DEFAULT);
    assert_eq!(full.exhausted, None);
    assert!(!full.paths.is_empty(), "the first word leaves something to expect");
    let mut tried = 0;
    for (cause, read, set) in counters() {
        let n = read(&full.work);
        if n == 0 {
            continue; // a chart enumerates no derivations
        }
        tried += 1;
        let below = grammar.expectation_search_within(line, &set(SearchBudget::DEFAULT, n - 1));
        assert_eq!(below.exhausted, Some(cause), "budget {} below the work {n}", n - 1);
        assert!(below.work.insertions <= full.work.insertions && below.work.edge_visits <= full.work.edge_visits, "{:?}", below.work);
        for budget in [n, n + 1] {
            let ok = grammar.expectation_search_within(line, &set(SearchBudget::DEFAULT, budget));
            assert_eq!(ok.exhausted, None, "{cause:?} at budget {budget} for work {n}");
            assert_eq!(ok, full, "{cause:?} at budget {budget}: the very same result");
        }
    }
    assert_eq!(tried, 3, "insertions, edge visits and peak items are all exercised");
    let none = grammar.expectation_search_within(line, &SearchBudget { insertions: 0, ..SearchBudget::DEFAULT });
    assert_eq!((none.exhausted, none.work.insertions), (Some(Exhausted::Insertions), 0));
}

#[test]
fn small_inputs_under_an_expectation_budget_equal_to_their_work_equal_the_exhaustive_reference() {
    let grammar = reference_grammar();
    // After the first word: two objects (an object next), an object then a verb (a verb next) and a verb then
    // an object (an object next). Written out here, not read from the search.
    let reference = vec![(0, "N".to_string()), (1, "V".to_string()), (2, "N".to_string())];
    for left_n in 0..4 {
        for right_n in 0..4 {
            let tokens = reference_tokens(&grammar, left_n, right_n);
            let line = &tokens[..1];
            let work = grammar.expectation_search_within(line, &SearchBudget::DEFAULT).work;
            let exact = SearchBudget { insertions: work.insertions, edge_visits: work.edge_visits, derivations: work.derivations, peak_items: work.peak_items };
            let search = grammar.expectation_search_within(line, &exact);
            assert_eq!(search.exhausted, None, "penalties {left_n} and {right_n}");
            assert_eq!(expected_terminals(&search), reference, "penalties {left_n} and {right_n}");
            // A line that is read whole expects nothing more.
            let whole = grammar.expectation_search_within(&tokens, &SearchBudget::DEFAULT);
            assert!(whole.paths.is_empty(), "{:?}", whole.paths);
        }
    }
}

#[test]
fn a_bare_search_gives_the_parses_the_work_and_the_cause_of_the_whole_one() {
    let grammar = reference_grammar();
    let tokens = reference_tokens(&grammar, 0, 1);
    for budget in [SearchBudget::DEFAULT, SearchBudget { insertions: 3, ..SearchBudget::DEFAULT }] {
        let whole = grammar.parse_searched(&tokens, &budget);
        let bare = grammar.parse_searched_bare(&tokens, &budget);
        assert_eq!((&bare.outcome.parses, bare.outcome.furthest, bare.work, bare.cause), (&whole.outcome.parses, whole.outcome.furthest, whole.work, whole.cause));
        assert!(bare.outcome.expected.is_empty() && bare.outcome.open.is_empty());
    }
}

#[test]
fn a_search_for_some_constructions_lists_derivations_only_when_one_of_them_reads_the_line() {
    let (grammar, tokens) = tied_pair();
    let full = grammar.parse_alternatives_within(&tokens, &SearchBudget::DEFAULT);
    assert_eq!(grammar.parse_alternatives_where(&tokens, &SearchBudget::DEFAULT, |_| true), full);
    let none = grammar.parse_alternatives_where(&tokens, &SearchBudget::DEFAULT, |_| false);
    assert_eq!((none.parses.len(), none.incomplete, none.work.derivations), (0, false, 0));
    assert_eq!(none.work.edge_visits, grammar.parse_searched(&tokens, &SearchBudget::DEFAULT).work.edge_visits, "the chart alone");
    let cut = SearchBudget { insertions: 1, ..SearchBudget::DEFAULT };
    assert_eq!(grammar.parse_alternatives_where(&tokens, &cut, |_| false), grammar.parse_alternatives_within(&tokens, &cut));
}
