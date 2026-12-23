//! The legend of version 2: 528 concepts in 13 classes (docs/mcl-legend.tsv); the first 232 are version 1.

use super::{Concept, Role};

pub use super::table::CONCEPTS;

/// A concept's class.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Class { Event, Thing, Trade, Place, Feeling, Time, Quality, Person, Skill, Material, Need, Animal, Relation }

/// One row of the legend.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: &'static str,
    pub class: Class,
    /// Roles needed (`:p` types the absent one as a proposition), then in brackets roles allowed besides; `a|b` needs one of the two.
    pub signature: &'static str,
    /// The codes of the rest of the game the concept joins (documentation).
    pub joins: &'static str,
}

/// The concept of a name.
pub fn concept(name: &str) -> Option<Concept> {
    CONCEPTS.iter().position(|e| e.name == name).map(|i| Concept(i as u16))
}

/// The row of a concept. Panics on an index outside the legend; see [`get`].
pub fn entry(c: Concept) -> &'static Entry {
    &CONCEPTS[c.0 as usize]
}

/// The row of a concept, if the index is inside the legend.
pub fn get(c: Concept) -> Option<&'static Entry> {
    CONCEPTS.get(c.0 as usize)
}

/// A concept's name, or `?` outside the legend.
pub fn name_of(c: Concept) -> &'static str {
    get(c).map_or("?", |e| e.name)
}

/// What an event's concept needs and may take.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Signature {
    /// Each entry is one need; its roles are alternatives (`a|b`).
    pub needs: Vec<Vec<Role>>,
    /// Roles allowed besides. `time` and `place` are allowed on every event (lingua.md 15, item 2).
    pub may: Vec<Role>,
    /// Needs written `role:p` (or `first|second:p`, the first alternative is the one built): when absent they are an empty proposition (`Say`, `Promise`), not an unknown entity.
    pub proposition: Vec<Role>,
}

/// The parsed signature of a concept.
pub fn signature(c: Concept) -> Signature {
    let sig = get(c).map_or("", |e| e.signature);
    let (needs_part, may_part) = split_signature(sig);
    let needs = needs_part
        .split_whitespace()
        .map(|tok| plain(tok).split('|').filter_map(Role::from_name).collect::<Vec<_>>())
        .filter(|v| !v.is_empty())
        .collect();
    // A role allowed besides may carry the type marker too (`[topic:p]`): it only says what the role holds.
    let may = may_part.split_whitespace().map(plain).filter_map(Role::from_name).collect();
    let proposition = needs_part
        .split_whitespace()
        .filter_map(|tok| tok.strip_suffix(PROPOSITION)?.split('|').next().and_then(Role::from_name))
        .collect();
    Signature { needs, may, proposition }
}

/// The needs as written, one `a|b` word each, for error messages.
pub(super) fn need_words(c: Concept) -> Vec<&'static str> {
    let sig = get(c).map_or("", |e| e.signature);
    split_signature(sig).0.split_whitespace().filter(|t| *t != "-").map(plain).collect()
}

/// The marker after a role name that types its absence as a proposition.
const PROPOSITION: &str = ":p";

/// A need word without its type marker.
fn plain(word: &str) -> &str {
    word.strip_suffix(PROPOSITION).unwrap_or(word)
}

fn split_signature(sig: &'static str) -> (&'static str, &'static str) {
    match sig.find('[') {
        Some(i) => (&sig[..i], sig[i + 1..].trim_end_matches(']')),
        None => (sig, ""),
    }
}
