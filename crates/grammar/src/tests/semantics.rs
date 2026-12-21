//! Tests of the meaning-recipe lines kept on a construction, and of `Tree::capture`.

use super::*;
use crate::{Capture, TNode, Tree};

#[test]
fn recipe_lines_are_kept_verbatim_in_order_with_their_lines() {
    let g = compile(&text(&[
        "classes N",
        "construction c",
        "  seq N:h",
        "  meaning Assert Have neg",
        "  bind theme <- S.h : Thing|Material",
        "  fixed agent = unknown",
        "  require S.d = \"no\"",
        "  direction input",
        "  level A1",
    ]));
    let c = &g.constructions()[0];
    assert_eq!(c.means, "");
    assert_eq!(
        c.semantics,
        [
            "meaning Assert Have neg",
            "bind theme <- S.h : Thing|Material",
            "fixed agent = unknown",
            "require S.d = \"no\"",
            "direction input",
        ]
    );
    assert_eq!(c.semantics_lines, [4, 5, 6, 7, 8]);
    assert!(c.fields.is_empty());
}

#[test]
fn a_construction_with_means_and_meaning_keeps_both() {
    let g = compile(&text(&[
        "classes N",
        "construction c",
        "  seq N",
        "  means none",
        "  meaning Assert Have",
    ]));
    let c = g.constructions().iter().find(|c| c.name == "c").expect("c is a construction");
    assert_eq!(c.means, "none");
    assert_eq!(c.semantics, ["meaning Assert Have"]);
}

#[test]
fn a_template_expands_its_recipe_lines_like_its_other_fields() {
    let g = compile(&text(&[
        "classes N M",
        "template t<X, W>",
        "  seq X:h",
        "  meaning Assert Have",
        "  bind theme <- S.h : W",
        "construction a = t<N, Thing>",
        "  direction both",
        "construction b = t<M, Place>",
    ]));
    let a = &g.constructions()[0];
    assert_eq!(a.semantics, ["meaning Assert Have", "bind theme <- S.h : Thing", "direction both"]);
    assert_eq!(a.semantics_lines, [4, 5, 7]);
    assert_eq!(g.constructions()[1].semantics[1], "bind theme <- S.h : Place");
}

fn node(sym: &str, label: Option<&str>, kids: &[usize]) -> TNode {
    TNode {
        sym: sym.to_string(),
        label: label.map(str::to_string),
        from: 0,
        to: 0,
        kids: kids.to_vec(),
        leaf: None,
    }
}

/// 0 Line(S: 1 Np(h: 3 N), 2 Rest(Np: 4 Np (n), Np: 5 Np (m), Pp (no label): 6 Pp(o: 7 N)))
fn sample() -> Tree {
    Tree {
        nodes: vec![
            node("c", None, &[1, 2]),
            node("Np", Some("S"), &[3]),
            node("Rest", Some("Rest"), &[4, 5, 6]),
            node("N", Some("h"), &[]),
            node("Np", Some("n"), &[]),
            node("Np", Some("n"), &[]),
            node("Pp", None, &[7]),
            node("N", Some("o"), &[]),
        ],
    }
}

#[test]
fn capture_repeated_labels_under_one_parent_are_many() {
    assert_eq!(sample().capture(0, &["Rest", "n"]), Capture::Many(vec![4, 5]));
}

#[test]
fn capture_follows_labels_one_step_at_a_time() {
    let t = sample();
    assert_eq!(t.capture(0, &["S", "h"]), Capture::One(3));
    assert_eq!(t.capture(0, &["S"]), Capture::One(1));
}

#[test]
fn capture_missing_step_is_missing() {
    let t = sample();
    assert_eq!(t.capture(0, &["S", "x"]), Capture::Missing);
    assert_eq!(t.capture(0, &["Nope", "h"]), Capture::Missing);
    assert_eq!(t.capture(99, &["S"]), Capture::Missing);
}

#[test]
fn capture_symbol_step_matches_a_kid_without_label_only() {
    let t = sample();
    assert_eq!(t.capture(0, &["Rest", "Pp", "o"]), Capture::One(7));
    // a labelled kid is not matched by its symbol
    assert_eq!(t.capture(0, &["Np"]), Capture::Missing);
}
