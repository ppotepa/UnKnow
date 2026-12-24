//! Realization: from a speech plan to text, within a person's own words.
//!
//! The text is composed from parts (subject, verb group, objects, places,
//! times, reasons), never taken from a table of whole lines. A concept the
//! speaker cannot say is replaced by a known, more general one; when there is
//! none, the role it filled is reported as lost.

use super::lexicon::{self as lex, Form};
use super::*;

mod phrases;
mod questions;
mod statements;
mod wording;
use self::wording::social_wording;
use self::wording::cue_text;
#[cfg(test)]
pub use self::wording::marker_count;
#[cfg(test)]
pub(super) use self::wording::canon;
use self::wording::dress;
mod composer;
use self::composer::gap_kind;
use self::composer::note_composer;
pub use self::composer::composer_stats;
pub use self::composer::set_composer;
pub use self::composer::composer_on;
pub use self::composer::set_from_grammar;
pub use self::composer::from_grammar;
pub(super) use self::composer::composed;
pub(super) use self::composer::short_answer;
pub(super) use self::composer::hesitated;
pub(super) use self::composer::after_opener;
pub(super) use self::composer::realize_with;
pub(super) use self::composer::realize_by;
pub(super) use self::composer::realize_composed;
pub(super) use self::composer::realize;
mod old;
pub use self::old::old_realizer_calls;
use self::old::realize_inner;
use self::old::greeting_for;
#[cfg(test)]
pub(in crate::english) use self::old::pruned;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Per {
    First,
    Second,
    Third,
    Plural,
}

struct Subj {
    text: String,
    per: Per,
}

pub use crate::voice::{PHRASES, Variation};

impl Variation {
    /// Whether the concept has a second word that an odd item variant would use.
    pub fn item_varies(c: crate::concepts::Concept) -> bool {
        item_synonym(c).is_some()
    }
}

/// A second word for a concept, one the analyser reads back as the same concept.
fn item_synonym(c: Concept) -> Option<&'static str> {
    crate::voice::ITEM_SYNONYMS.iter().find(|(concept, _, _)| *concept == c).map(|&(_, _, word)| word)
}

struct R<'a> {
    var: Variation,
    cx: &'a LanguageContext,
    used: Vec<Concept>,
    lost: Vec<Role>,
    curt: bool,
}

/// Who carries the quantity and owner of a clause.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holder {
    Thing,
    Agent,
    Nobody,
}

fn holder(c: &Content) -> Holder {
    if matches!(c.thing, Arg::Thing { .. }) {
        Holder::Thing
    } else if matches!(c.agent, Arg::Thing { .. }) {
        Holder::Agent
    } else {
        Holder::Nobody
    }
}

fn real_arg(a: &Arg) -> bool {
    !matches!(a, Arg::None | Arg::Unknown | Arg::Asked)
}

const DITRANSITIVE: [Concept; 5] = [Concept::Give, Concept::Tell, Concept::Bring, Concept::Sell, Concept::Lend];
const SOURCE: [Concept; 4] = [Concept::Borrow, Concept::Buy, Concept::Take, Concept::Steal];

fn starts_with_vowel(s: &str) -> bool {
    s.chars().next().is_some_and(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
}

fn cap_first(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().chain(ch).collect(),
        None => String::new(),
    }
}

thread_local! {
    static OLD_CALLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod variation_tests;

