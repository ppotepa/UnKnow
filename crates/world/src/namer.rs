//! Names for the game's own codes, so that claims can be written for people (what was `lingua::Names`, docs/lingua.md 13.9, step 4L1h3).

use kernel::{PersonId, PlaceId};

/// Short lower-case words for the things a claim refers to by code. The game
/// implements this with its own names; each answer is a short word or phrase.
pub trait Namer {
    /// The name of a person.
    fn person(&self, p: PersonId) -> String;
    /// The name of a place.
    fn place(&self, p: PlaceId) -> String;
    /// The word for a kind of people.
    fn kind(&self, k: u8) -> String;
    /// The word for a kind of beast.
    fn beast(&self, b: u8) -> String;
    /// The word for an item.
    fn item(&self, i: u8) -> String;
    /// The word for a feeling.
    fn feeling(&self, f: u8) -> String;
}

/// A plain implementation for tests: "person 12", "place 4", "kind 3",
/// "beast 0", "item 2", "feeling 1".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct PlainNamer;

impl Namer for PlainNamer {
    fn person(&self, p: PersonId) -> String {
        format!("person {}", p.0)
    }
    fn place(&self, p: PlaceId) -> String {
        format!("place {}", p.0)
    }
    fn kind(&self, k: u8) -> String {
        format!("kind {k}")
    }
    fn beast(&self, b: u8) -> String {
        format!("beast {b}")
    }
    fn item(&self, i: u8) -> String {
        format!("item {i}")
    }
    fn feeling(&self, f: u8) -> String {
        format!("feeling {f}")
    }
}
