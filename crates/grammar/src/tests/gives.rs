//! Tests of `gives`: what the alternatives of a rule stand for, and which of them a construction carries.

use super::*;
use crate::Given;

const HEAD: [&str; 4] = ["classes N END", "rule New := \"new\" \"here\" | \"just\" \"arrived\"", "gives New \"new\" \"here\" = Fresh", "gives New \"just\" \"arrived\" = Fresh"];

fn with(rest: &[&str]) -> String {
    text(&[&HEAD, rest].concat())
}

#[test]
fn a_construction_carries_the_values_of_the_rules_it_reaches() {
    let g = compile(&with(&["rule Said := \"i\" \"am\" New", "construction told", "  seq Said END", "  means told", "construction bare", "  seq N END", "  means bare"]));
    assert_eq!(g.gives().len(), 2);
    let given = |words: &[&str]| Given { rule: "New".into(), words: words.iter().map(|w| w.to_string()).collect(), value: "Fresh".into() };
    assert_eq!(g.constructions()[0].gives, [given(&["new", "here"]), given(&["just", "arrived"])]);
    assert!(g.constructions()[1].gives.is_empty());
}

#[test]
fn a_value_of_no_alternative_or_no_rule_is_refused_with_its_line() {
    let refused = |line: &str| Grammar::compile(&with(&[line, "construction c", "  seq New END", "  means c"])).expect_err(line);
    for line in ["gives New \"old\" = Old", "gives Old \"old\" = Old", "gives New \"new\" \"here\" = Again", "gives New = Fresh", "gives New new = Fresh"] {
        assert!(refused(line).starts_with("line 5:"), "{line}: {}", refused(line));
    }
}
