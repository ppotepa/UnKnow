//! The lookup lines: for each spelling of the forms dump and of the public lists of spellings, what the
//! lexicon's lookup gives, what its entries are, and what the general table gives.

use super::{field, words};
use crate::english::entry::entries_for;
use crate::english::general::after;
use crate::english::lexicon::{lookup, Hit, FUNCTION, ONES, QUALITY_WORDS, TIME_UNITS, UNITS};
use crate::english::say_number;
use std::collections::BTreeSet;

/// One line for each spelling: the spellings of the forms dump first, then the words of the public
/// lists of the lexicon that the forms dump does not give (qualities, units, times, the numbers of
/// `say_number`).
pub(super) fn lookup_lines() -> Vec<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut spellings: Vec<String> = Vec::new();
    let extra = QUALITY_WORDS
        .iter()
        .map(|(w, _)| w.to_string())
        .chain(UNITS.iter().map(|w| w.to_string()))
        .chain(TIME_UNITS.iter().map(|(w, _)| w.to_string()))
        .chain((0..=12).map(say_number))
        .chain(FUNCTION.iter().map(|w| w.to_string()))
        .chain(ONES.iter().map(|w| w.to_string()));
    for s in words::spellings().into_iter().chain(extra) {
        if seen.insert(s.clone()) {
            spellings.push(s);
        }
    }
    spellings
        .iter()
        .map(|s| {
            format!(
                "{}\t{:?} of lexicon::lookup\t{:?} of entries_for\t{:?} of general::after",
                field(s),
                lookup(s),
                entries_for(s).collect::<Vec<_>>(),
                after(Hit::default(), s)
            )
        })
        .collect()
}
