//! Tests of the `agree` lines: the field, the check of the engine and the penalty of a broken agreement.

use super::*;
use crate::{broken, AGREEMENT_PENALTY};

const HEAD: [&str; 3] = ["classes PRON V END", "features 3s 1s 3p base", "construction c"];

fn small(extra: &[&str]) -> Grammar {
    let mut lines: Vec<&str> = HEAD.to_vec();
    lines.extend_from_slice(&["  seq PRON:S V:L END", "  means tell"]);
    lines.extend_from_slice(extra);
    compile(&text(&lines))
}

fn line(g: &Grammar, subject: &[&str], verb: &[&str]) -> Vec<Token> {
    vec![
        Token { text: "he".into(), lex: vec![lex(g, "PRON", subject, 0)] },
        Token { text: "go".into(), lex: vec![lex(g, "V", verb, 0)] },
        word(g, ".", &["END"]),
    ]
}

fn broken_of(g: &Grammar, toks: &[Token]) -> Vec<usize> {
    let out = g.parse(toks);
    broken(g, &out.parses[0], toks)
}

#[test]
fn slots_that_share_a_listed_feature_agree() {
    let g = small(&["  agree S ~ L : 3s 1s 3p"]);
    assert_eq!(g.constructions()[0].agreements().len(), 1);
    assert!(broken_of(&g, &line(&g, &["3s"], &["3s", "base"])).is_empty());
}

#[test]
fn slots_with_different_listed_features_disagree_and_cost_the_penalty() {
    let g = small(&["  agree S ~ L : 3s 1s 3p"]);
    let toks = line(&g, &["3s"], &["3p"]);
    assert_eq!(broken_of(&g, &toks), [0]);
    let plain = small(&[]);
    let base = plain.parse(&line(&plain, &["3s"], &["3p"])).parses[0].penalty;
    assert_eq!(g.parse(&toks).parses[0].penalty, base + AGREEMENT_PENALTY);
}

#[test]
fn a_side_with_none_of_the_listed_features_agrees() {
    let g = small(&["  agree S ~ L : 3s 1s 3p"]);
    assert!(broken_of(&g, &line(&g, &["3s"], &["base"])).is_empty());
    assert!(broken_of(&g, &line(&g, &[], &["3p"])).is_empty());
}

#[test]
fn only_the_listed_features_are_compared() {
    let g = small(&["  agree S ~ L : 3s"]);
    assert!(broken_of(&g, &line(&g, &["3s", "1s"], &["3p", "1s"])).is_empty());
}

#[test]
fn a_template_instance_copies_the_line_with_its_parameters_replaced() {
    let g = compile(&text(&[
        "classes PRON V END",
        "features 3s 3p",
        "template t<A, B>",
        "  seq PRON:A V:B END",
        "  means tell",
        "  agree A ~ B : 3s 3p",
        "construction c = t<S, L>",
    ]));
    assert_eq!(g.constructions()[0].agreements()[0].left, [["S"]]);
    let toks = line(&g, &["3s"], &["3p"]);
    assert_eq!(broken_of(&g, &toks), [0]);
}

#[test]
fn a_broken_agreement_reorders_two_parses() {
    let g = compile(&text(&[
        "classes PRON V END",
        "features 3s 3p",
        "construction a",
        "  seq PRON:S V:L END",
        "  means tell",
        "  agree S ~ L : 3s 3p",
        "construction b",
        "  seq PRON V END",
        "  means tell",
        "  penalty 1",
    ]));
    let toks = line(&g, &["3s"], &["3p"]);
    let out = g.parse(&toks);
    let names: Vec<&str> = out.parses.iter().map(|p| g.constructions()[p.construction].name.as_str()).collect();
    assert_eq!(names, ["b", "a"]);
    let alt = g.parse_alternatives(&toks);
    assert_eq!(alt.parses[0].construction, 1);
    let ok = line(&g, &["3s"], &["3s"]);
    assert_eq!(g.parse(&ok).parses[0].construction, 0);
}

#[test]
fn a_bad_agree_line_is_an_error_with_its_line() {
    let e = Grammar::compile(&text(&["classes PRON V END", "features 3s", "construction c", "  seq PRON:S V:L END", "  means t", "  agree S ~ L : 9z"])).unwrap_err();
    assert!(e.starts_with("line 6:") && e.contains("9z"), "{e}");
    let e = Grammar::compile(&text(&["classes PRON V END", "features 3s", "construction c", "  seq PRON:S V:L END", "  means t", "  agree S ~ Q : 3s"])).unwrap_err();
    assert!(e.starts_with("line 6:"), "{e}");
    let e = Grammar::compile(&text(&["classes PRON V END", "features 3s", "construction c", "  seq PRON:S V:L END", "  means t", "  agree S L"])).unwrap_err();
    assert!(e.starts_with("line 6:"), "{e}");
}

#[test]
fn a_side_names_alternatives_and_the_first_that_captures_a_node_is_used() {
    let g = compile(&text(&[
        "classes PRON MOD V END",
        "features 3s 3p",
        "construction c",
        "  seq PRON:S MOD:x? V:L END",
        "  means tell",
        "  agree S ~ x|L : 3s 3p",
    ]));
    let v = |f: &[&str]| Token { text: "go".into(), lex: vec![lex(&g, "V", f, 0)] };
    let he = Token { text: "he".into(), lex: vec![lex(&g, "PRON", &["3s"], 0)] };
    let end = word(&g, ".", &["END"]);
    // No modal: the verb is compared.
    assert_eq!(broken_of(&g, &[he.clone(), v(&["3p"]), end.clone()]), [0]);
    assert!(broken_of(&g, &[he.clone(), v(&["3s"]), end.clone()]).is_empty());
    // A modal with no person: it is the one compared, so the verb's tag is not.
    let modal = Token { text: "will".into(), lex: vec![lex(&g, "MOD", &[], 0)] };
    assert!(broken_of(&g, &[he.clone(), modal, v(&["3p"]), end.clone()]).is_empty());
    let bad = Token { text: "do".into(), lex: vec![lex(&g, "MOD", &["3p"], 0)] };
    assert_eq!(broken_of(&g, &[he, bad, v(&["3s"]), end]), [0]);
}
