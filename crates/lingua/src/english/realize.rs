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
pub(super) use self::composer::realize_with;
#[cfg(test)]
pub(super) use self::composer::realize_by;
pub(super) use self::composer::realize_composed;
pub(super) use self::composer::realize;
mod old;
pub use self::old::old_realizer_calls;
use self::old::realize_inner;
use self::old::greeting_for;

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

/// Which cultural variant of a greeting and of an item word the speaker uses (organic speech,
/// packet K1b). The default, all zeros, is the plain wording.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Variation {
    /// 0 the usual greeting; 1 "greetings"; 2 "hello"; 3 "hey".
    pub greeting: u8,
    /// Even: the usual word; odd: a synonym of the lexicon where there is one (flour, timber).
    pub item: u8,
    /// The speaker's own turns of phrase (packet OD); the default is the plain wording. Only the composer words them.
    pub idiom: super::constructions::Idiom,
    /// The speaker's language profile (6L3, 6L4); the default is the full speaker, which changes no line.
    pub profile: crate::mcl::profile::Profile,
}

impl Variation {
    /// Whether the concept has a second word that an odd item variant would use.
    pub fn item_varies(c: crate::concepts::Concept) -> bool {
        item_synonym(c).is_some()
    }
}

/// A second word for a concept, one the analyser reads back as the same concept.
fn item_synonym(c: Concept) -> Option<&'static str> {
    match c {
        Concept::Wood => Some("timber"),
        _ => None,
    }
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

/// How many surface forms a statement, greeting or request has (form 0 is the plain wording).
pub const PHRASES: u32 = 12;

thread_local! {
    static OLD_CALLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod variation_tests;

