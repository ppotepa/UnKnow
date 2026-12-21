//! The wording a speaker varies, as data: greetings, fillers, item synonyms and safe synonyms (docs/lingua.md 22.22).

use serde::Deserialize;

/// `Wording(greetings: [...], openers: [...], hedges: [...], item_synonyms: [...], safe_synonyms: [...])`. Every list
/// keeps the order of the file: a speaker's idiom is an index into it, and a random draw is taken over its length.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wording {
    /// The greetings a speaker may prefer, as numbered from 1: "greetings", "hello", "hey" (0 is the usual greeting
    /// of the part of the day, which is not in the list).
    pub greetings: Vec<String>,
    /// The fillers before a statement, the first of them empty: no filler.
    pub openers: Vec<String>,
    /// The ways to hedge, the plain one first. Only the number of them is read here.
    pub hedges: Vec<String>,
    /// A second word for an item that an odd item variant of a speaker says.
    pub item_synonyms: Vec<ItemSynonym>,
    /// A noun that some speakers say by one of its alternatives, words of the same concept.
    pub safe_synonyms: Vec<SafeSynonym>,
}

/// `(primary: "inn", alternatives: ["tavern"])`: the list keeps its order and is never empty; a draw is taken over it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SafeSynonym {
    pub primary: String,
    pub alternatives: Vec<String>,
}

/// `(concept: "Wood", lemma: "wood", word: "timber")`: the word says the concept as the lemma does.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemSynonym {
    pub concept: String,
    pub lemma: String,
    pub word: String,
}
