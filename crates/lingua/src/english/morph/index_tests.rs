//! The index of forms against the forms the lexicon gives: every form of every row is found, and nothing else is.

use super::{span, BY_CONCEPT, BY_LEMMA, FORM_INDEX};
use crate::english::entry::ENTRIES;
use crate::english::morph::{analyse, forms, Analysis};

#[test]
fn every_form_of_every_row_is_found_with_its_features() {
    let mut pairs = 0usize;
    for e in ENTRIES.iter() {
        for (spelling, features) in forms(e) {
            pairs += 1;
            let want = Analysis { lemma: e.lemma, cat: e.cat, features };
            assert!(analyse(&spelling).contains(&want), "{spelling:?} is not read as {want:?}");
            // The old scan looked only at rows whose lemma starts like the spelling (all but two letters) or that list
            // the spelling: the index must not give a reading that scan would not have found.
            let keep = e.lemma.len().saturating_sub(2);
            let near = spelling.get(..keep) == Some(&e.lemma[..keep]);
            let listed = e.irregular.is_some_and(|s| s.contains(&spelling.as_str()));
            assert!(near || listed, "{spelling:?} of {:?} would have been missed by the scan", e.lemma);
        }
    }
    assert_eq!(FORM_INDEX.len(), pairs, "one row of the index for each pair of row and form");
}

#[test]
fn the_index_is_sorted_and_points_into_the_table() {
    for w in FORM_INDEX.windows(2) {
        assert!((w[0].0.as_bytes(), w[0].1, w[0].2) < (w[1].0.as_bytes(), w[1].1, w[1].2), "{:?} before {:?}", w[0], w[1]);
    }
    assert!(FORM_INDEX.iter().all(|r| (r.1 as usize) < ENTRIES.len()));
    assert!(BY_LEMMA.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
    assert!(BY_CONCEPT.windows(2).all(|w| (w[0].0, w[0].1) < (w[1].0, w[1].1)));
}

#[test]
fn the_lemma_and_concept_tables_hold_every_row_once() {
    assert_eq!(BY_LEMMA.len(), ENTRIES.len());
    for (row, e) in ENTRIES.iter().enumerate() {
        assert!(span(BY_LEMMA, e.lemma, |r| r.0).iter().any(|r| r.1 as usize == row), "{} is not in BY_LEMMA", e.lemma);
    }
    assert_eq!(BY_CONCEPT.len(), ENTRIES.iter().filter(|e| e.concept.is_some()).count());
}

#[test]
fn a_spelling_nobody_has_gives_nothing() {
    assert!(analyse("zzzzqq").is_empty());
    assert!(span(BY_LEMMA, "zzzzqq", |r| r.0).is_empty());
}
