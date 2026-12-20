//! A compound subject in the frame readers (decision 310): "X and Y V ..." is two clauses, one subject each,
//! so no single clause is made of it, and the clauses of each part are its own words.

use super::direct::seg_clauses;
use super::*;

fn cut(text: &str) -> crate::english::segment::Segmentation {
    let toks = tokenize(text);
    let words: Vec<String> = toks.iter().map(|t| if t.cap { t.orig.clone() } else { t.t.clone() }).collect();
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    segment(&refs).into_iter().find(|s| s.segments.len() == 2).expect("a cutting of two clauses")
}

#[test]
fn each_clause_of_a_compound_subject_has_its_own_subject_and_the_shared_rest() {
    let s = cut("Mira and Tom sell bread.");
    let (a, b) = (seg_clauses(&s, 0), seg_clauses(&s, 1));
    assert!(!a.is_empty() && !b.is_empty());
    assert!(a.iter().all(|c| c.before == ["Mira"] && c.after == ["bread"]));
    assert!(b.iter().all(|c| c.before == ["Tom"] && c.after == ["bread"]));
}

#[test]
fn a_compound_subject_is_no_single_clause() {
    assert!(clauses_of("Mira and Tom sell bread.").is_empty());
    assert!(!clauses_of("Mira sells bread.").is_empty());
}
