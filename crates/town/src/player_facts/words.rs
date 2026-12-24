//! The closed sets `read` matches a line's typed parts against: states, places of the land, relatives.
use lingua::concepts::Concept;
use lingua::marks::Quality;
use lingua::say::Arg;

use super::place_ok;

/// The states a person can say they are, with the quality each is said as. A fact of kind `State` keeps the word.
pub(super) const STATES: &[(&str, Quality)] = &[
    ("tired", Quality::Tired),
    ("hungry", Quality::Hungry),
    ("cold", Quality::Cold),
    ("sick", Quality::Ill),
    ("sad", Quality::Sad),
    ("angry", Quality::Angry),
    ("poor", Quality::Poor),
    ("scared", Quality::Afraid),
    ("fine", Quality::Fine),
    ("well", Quality::Well),
    ("busy", Quality::Busy),
    ("ready", Quality::Ready),
    ("old", Quality::Old),
    ("young", Quality::Young),
];

/// The landmarks and regions a visitor can say they are from, with the word each is kept in (K1).
pub(super) const PLACE_WORDS: &[(Concept, &str)] = &[
    (Concept::North, "north"),
    (Concept::South, "south"),
    (Concept::East, "east"),
    (Concept::West, "west"),
    (Concept::Coast, "coast"),
    (Concept::River, "river"),
    (Concept::Forest, "forest"),
    (Concept::Mountains, "mountains"),
    (Concept::Sea, "sea"),
    (Concept::Town, "town"),
];

/// The place a line names: a place name, or one of `PLACE_WORDS` ("the north", "the coast"), as the word it is kept in.
pub(super) fn place_word(a: &Arg) -> Option<String> {
    match a {
        Arg::Name(n) if place_ok(n) => Some(n.trim().to_string()),
        Arg::Thing { concept, .. } => PLACE_WORDS.iter().find(|(c, _)| c == concept).map(|(_, w)| (*w).to_string()),
        _ => None,
    }
}

pub(super) fn state_word(q: Quality) -> Option<&'static str> {
    STATES.iter().find(|(_, s)| *s == q).map(|(w, _)| *w)
}

pub(super) fn state_quality(word: &str) -> Option<Quality> {
    STATES.iter().find(|(w, _)| *w == word).map(|(_, q)| *q)
}

/// The relatives a person can say they have.
pub(super) const KIN: &[Concept] = &[Concept::Child, Concept::Brother, Concept::Spouse, Concept::Sibling, Concept::Wife, Concept::Husband, Concept::Father, Concept::Mother, Concept::Sister, Concept::Son, Concept::Daughter];

pub(super) fn kin_of(a: &Arg) -> Option<Concept> {
    match a {
        Arg::Thing { concept, .. } if KIN.contains(concept) => Some(*concept),
        _ => None,
    }
}
