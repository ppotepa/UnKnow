//! One lexicon entry type: lemma, category, paradigm exceptions, verb class, register and level.
//!
//! The table is data. Forms come from [`super::morph`]; the complements a verb takes come from
//! [`super::frames`]. A concept is set where the MCL legend has a word of the same meaning.

use super::frames::VerbClass;
use super::morph::Cat;
use crate::mcl::Concept;

/// How formal a word is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Register {
    Neutral,
    Formal,
    Informal,
    Slang,
}

/// The level of a learner at which a word is met.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Level {
    A1,
    A2,
    B1,
    B2,
    C1,
    C2,
}

/// A word of the lexicon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub lemma: &'static str,
    pub cat: Cat,
    /// The MCL concept of the same meaning, where the legend has one.
    pub concept: Option<Concept>,
    /// The forms that rules do not give: verbs past, participle, variants; nouns plural, variants;
    /// adjectives comparative, superlative.
    pub irregular: Option<&'static [&'static str]>,
    /// The class of a verb that has a valency.
    pub class: Option<VerbClass>,
    pub register: Register,
    pub level: Level,
}

mod overlay;
mod rows_a;
mod rows_b;

/// Every entry: the present lexicon, every verb of the valency, every irregular word, the nouns of
/// the legend and common adjectives and adverbs.
#[allow(clippy::large_const_arrays)]
pub const ENTRIES: [Entry; 1028] = join(rows_a::ROWS, rows_b::ROWS);

/// Joins the parts of the table in order; the length is checked at compile time.
const fn join<const A: usize, const B: usize, const N: usize>(a: [Entry; A], b: [Entry; B]) -> [Entry; N] {
    assert!(A + B == N);
    let mut out = [a[0]; N];
    let mut at = 0;
    let mut i = 0;
    while i < A { out[at] = a[i]; at += 1; i += 1; }
    let mut i = 0;
    while i < B { out[at] = b[i]; at += 1; i += 1; }
    out
}

/// The entries of a lemma, one for each category it has. A verb the table gives no concept, and `languages/en/verbs.txt` gives
/// one, has the overlay's entry in the place of the table's (O07.02, [`overlay`]); [`ENTRIES`] itself stays as written.
pub fn entries_for(lemma: &str) -> impl Iterator<Item = &'static Entry> + '_ {
    ENTRIES.iter().filter(move |e| e.lemma == lemma).map(overlay::of)
}
