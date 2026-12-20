//! A compound subject on the reading side (decision 310): "X and Y V ..." is read as two clauses joined
//! by "and", one subject each, sharing the verb group and the rest; a collective predicate ("together")
//! is refused with a typed gap; a line of one subject is read as it was.

use super::*;
use crate::mcl::Op;
use crate::plan::Gap;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// The cutting of the line into two clauses.
fn cut(text: &str) -> Segmentation {
    let cx = cx();
    Ctx::new(text, &cx).segs.into_iter().find(|s| s.segments.len() == 2).expect("a cutting of two clauses")
}

fn said(words: Vec<String>) -> String {
    words.join(" ")
}

#[test]
fn a_compound_subject_gives_two_clauses_with_one_subject_each_and_no_leftover_and() {
    let s = cut("Mira and Tom sell bread.");
    let (a, b) = (&s.segments[0], &s.segments[1]);
    assert_eq!(s.words[a.subject.clone().expect("a subject")].join(" "), "Mira");
    assert_eq!(s.words[b.subject.clone().expect("a subject")].join(" "), "Tom");
    assert_eq!(said(own_words(&s, 0)), "Mira sell bread");
    assert_eq!(said(own_words(&s, 1)), "Tom sell bread");
    // The object is the same words in both; the "and" is no clause's own.
    for i in 0..2 {
        assert!(!own_words(&s, i).iter().any(|w| w == "and"), "{:?}", own_words(&s, i));
    }
    assert!(shares_verb(&s, 0) && shares_verb(&s, 1));
}

#[test]
fn a_compound_subject_is_read_as_the_two_clauses_joined_by_and() {
    let b = kinds("The baker and the smith sell bread.", &cx()).expect("a reading");
    assert_eq!(b.kind, "joined");
    let content = b.reading.utt.content.as_ref().expect("a content");
    let link = content.link.as_ref().expect("a joining");
    assert_eq!(link.op, Op::And);
    assert_eq!(link.others.len(), 1);
    // One subject each, the same thing sold.
    assert_ne!(content.agent, link.others[0].agent);
    assert_eq!(content.pred, link.others[0].pred);
    assert_eq!(content.thing, link.others[0].thing);
}

#[test]
fn a_collective_predicate_is_a_typed_gap_over_the_word() {
    let gap = collective_gap("Mira and Tom sell bread together.", &cx()).expect("a gap");
    // Mira(0) and(1) Tom(2) sell(3) bread(4) together(5)
    assert_eq!(gap, Gap::Unsupported(5..6));
    // The distributive line has none.
    assert_eq!(collective_gap("Mira and Tom sell bread.", &cx()), None);
}

#[test]
fn a_collective_predicate_is_not_read_as_two_clauses() {
    if let Some(b) = kinds("The baker and the smith sell bread together.", &cx()) {
        assert_ne!(b.kind, "joined");
    }
}

#[test]
fn a_line_of_one_subject_is_cut_and_read_as_before() {
    let cx = cx();
    let ctx = Ctx::new("The baker sells bread.", &cx);
    assert!(ctx.segs.iter().all(|s| s.segments.len() == 1));
    let s = &ctx.segs[0];
    assert_eq!(said(own_words(s, 0)), "The baker sells bread");
    assert!(!shares_verb(s, 0));
    assert_eq!(collective_gap("The baker sells bread together.", &cx), None);
    // A coordinated predicate still shares the subject, not the verb group, and borrows no words.
    let s = cut("I went home and bought bread.");
    assert!(!shares_verb(&s, 0) && !shares_verb(&s, 1));
    assert_eq!(said(own_words(&s, 0)), "I went home");
}

#[test]
fn a_compound_subject_counts_its_words_once_against_the_limit() {
    // Twenty-four words read (cut in two), the twenty-fifth is past the limit: the cut adds no word.
    let line = |n: usize| format!("Mira and Tom sell bread{}.", " today".repeat(n));
    assert_eq!(crate::english::graph::over_limit(&line(19)), None);
    assert!(crate::english::graph::over_limit(&line(20)).is_some());
    let over = crate::english::read::analyze(&line(20), &cx());
    assert!(over.readings.is_empty());
    assert!(over.unsupported.is_some());
}
