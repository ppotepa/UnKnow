//! What a resident can be taught, as data: a guess at a new form of question, and the facts a name for a known thing is made of.

use crate::concepts::Concept;
use crate::marks::Quality;

/// A guess at what a new form of question means.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hypothesis {
    /// The new word, in lower case.
    pub head: String,
    /// The form, as a rule of `intents::match_extra` takes it: `fancy {x}`.
    pub pattern: String,
    /// The line it is read as: `Do you want {x}?`.
    pub canonical: String,
    /// The canonical line with the noun group of the line put in: `Do you want a drink?`.
    pub line: String,
    /// The noun group of the line, as typed: `a drink`; the group the rule is taught with (`bind`).
    pub group: String,
}

/// One thing the namer knows of a thing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Attr {
    /// A quality it has in itself and is said before its noun: "red", "old".
    Quality(Quality),
    /// Whose it is, as the namer knows the owner: a name.
    Owner(String),
}

/// A thing as its namer knows it: its kind and the facts the namer has of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Known {
    pub kind: Concept,
    pub attrs: Vec<Attr>,
}

/// Why no name is made.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// No other thing of its kind is at hand: the kind word is enough, and a coined name would only shadow it.
    Unneeded,
    /// The kind is not one a new name hangs on, or not one this person can say.
    UnsupportedKind(Concept),
    /// No one fact and no two facts the namer has tell it from the others.
    Ambiguous,
    /// The words are a name taken already: a person, a place or a local name. Carries the phrase.
    Collides(String),
    /// A fact claimed of the thing is not one the namer has.
    Invented(Attr),
}
