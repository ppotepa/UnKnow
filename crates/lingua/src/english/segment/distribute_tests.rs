//! Compound subjects on the reading side (decision 310): "X and Y V ..." is two clauses joined by
//! "and", one subject each, sharing the verb group; a collective predicate is not split.

use super::*;
use crate::english::token::tokenize;

fn seg(text: &str) -> Vec<Segmentation> {
    let toks = tokenize(text);
    let words: Vec<&str> = toks.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
    segment(&words)
}

fn first(text: &str) -> Segmentation {
    let mut all = seg(text);
    assert!(!all.is_empty(), "{text}: no reading");
    all.remove(0)
}

fn said(s: &Segmentation, r: &Option<Range<usize>>) -> String {
    let r = r.clone().expect("a subject");
    s.words[r].join(" ")
}

#[test]
fn a_compound_subject_is_two_clauses_with_one_subject_each() {
    let s = first("Mira and Tom sell bread.");
    assert_eq!(s.segments.len(), 2, "{:?}", s.segments);
    let (a, b) = (&s.segments[0], &s.segments[1]);
    assert_eq!((a.link, a.parent), (Link::Root, None));
    assert_eq!((b.link, b.parent), (Link::Coordinate("and"), Some(0)));
    assert_eq!(said(&s, &a.subject), "mira");
    assert_eq!(said(&s, &b.subject), "tom");
    assert!(!b.elided_subject);
    assert_eq!((a.form, b.form), (ClauseForm::Statement, ClauseForm::Statement));
    // The same verb group and the same readings; the object is the same words.
    assert_eq!(a.verb, b.verb);
    assert_eq!(a.readings, b.readings);
    assert!(!a.readings.is_empty());
    assert_eq!(s.words[a.verb.clone()].join(" "), "sell");
    assert_eq!(s.words[b.span.clone()].join(" "), "tom sell bread");
}

#[test]
fn the_second_clause_borrows_the_verb_of_the_first_and_no_other_clause_does() {
    let s = first("Mira and Tom sell bread.");
    let own = s.segments[1].borrowed_from_parent(&s.segments[0]).expect("a shared verb group");
    assert_eq!(s.words[own].join(" "), "and tom");
    // A second clause with a verb group of its own borrows nothing.
    let s = first("I went home and I ate.");
    assert_eq!(s.segments.len(), 2);
    assert!(s.segments[1].borrowed_from_parent(&s.segments[0]).is_none());
}

#[test]
fn a_collective_predicate_is_not_split_and_is_named() {
    let s = first("Mira and Tom sell bread together.");
    assert_eq!(s.segments.len(), 1, "{:?}", s.segments);
    let at = s.collective_predicate().expect("a collective predicate");
    assert_eq!(s.words[at], "together");
    // The distributive line has none.
    assert_eq!(first("Mira and Tom sell bread.").collective_predicate(), None);
}

#[test]
fn single_subject_sentences_keep_their_shape() {
    let s = first("Mira sells bread.");
    assert_eq!(s.segments.len(), 1);
    assert_eq!(said(&s, &s.segments[0].subject), "mira");
    assert_eq!(first("Mira sells bread together.").collective_predicate(), None);
    // A coordinated predicate still shares the subject, not the verb.
    let s = first("I went home and bought bread.");
    assert_eq!(s.segments.len(), 2);
    assert!(s.segments[1].elided_subject);
}
