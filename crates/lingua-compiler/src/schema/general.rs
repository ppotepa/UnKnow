//! The tables of words kept beside the lexicon until they are one (docs/lingua.md 22.22): the classes of general
//! words, the words of the concepts of the game, and the named lists of the lexicon.

use serde::Deserialize;

use super::lexicon::Cat;

/// `General(classes: [ ... ])`: one part of the general words; the table is the parts in manifest order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct General {
    pub classes: Vec<GeneralClass>,
}

/// A class of words that share a concept.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneralClass {
    /// The name the tests report: "motion verb".
    pub name: String,
    pub cat: Cat,
    /// The legend concept of a word of the class with no nearer one.
    pub concept: String,
    /// The concept of the game the reader takes for a noun or verb of the class; none for adjectives and adverbs.
    #[serde(default)]
    pub reading: Option<String>,
    /// Words that take the class's concept and whose forms follow the rules.
    #[serde(default)]
    pub plain: Vec<String>,
    /// Words with a concept or forms of their own.
    #[serde(default)]
    pub own: Vec<OwnWord>,
}

/// `(word: "forgo", concept: "Avoid", forms: ["forwent", "forgone"])`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnWord {
    pub word: String,
    /// The legend concept; the class's when left out.
    #[serde(default)]
    pub concept: Option<String>,
    /// Past and participle of a verb, the plurals of a noun (the word itself for a mass noun), the comparative and
    /// superlative of an adjective.
    #[serde(default)]
    pub forms: Vec<String>,
}

/// `Core(rows: [ ... ])`: the words of the concepts of the game, in the order that decides which spelling is said.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Core {
    pub rows: Vec<CoreRow>,
}

/// `(concept: "Child", forms: ["child", "children"], alt: ["kid"], alt_pl: ["kids"], gen: "Person", person: true)`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoreRow {
    /// A concept of the game (`lingua::concepts::Concept`).
    pub concept: String,
    #[serde(default)]
    pub verb: bool,
    /// A noun: singular, plural. A verb: base, third person, past, participle, -ing form.
    pub forms: Vec<String>,
    /// Other spellings of the first form.
    #[serde(default)]
    pub alt: Vec<String>,
    /// Other spellings of the plural.
    #[serde(default)]
    pub alt_pl: Vec<String>,
    /// The wider concept.
    #[serde(default)]
    pub gen: Option<String>,
    #[serde(default)]
    pub mass: bool,
    #[serde(default)]
    pub person: bool,
}

/// `Lists(words: [(name: "FUNCTION", words: [...])], pairs: [(name: "QUALITY_WORDS", rows: [("hot", "Hot")])])`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lists {
    #[serde(default)]
    pub words: Vec<WordList>,
    #[serde(default)]
    pub pairs: Vec<PairList>,
}

/// A named list of words; the name is the name of the constant of the engine.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordList {
    pub name: String,
    pub words: Vec<String>,
}

/// A named list of (word, variant name).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairList {
    pub name: String,
    pub rows: Vec<(String, String)>,
}

/// `Catalogue(rows: [ ... ])`: what a learner meets at one level, and what the engine does with it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    pub rows: Vec<CatalogueRow>,
}

/// One row of the catalogue (`languages/en/catalogue/*.ron`), with an id.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogueRow {
    /// `level.area.name` in lower case; unique.
    pub id: String,
    pub level: String,
    pub area: String,
    pub name: String,
    pub example: String,
    /// The three marks, as written: `yes`, `no`.
    #[serde(default)]
    pub read: Option<String>,
    #[serde(default)]
    pub written: Option<String>,
    #[serde(default)]
    pub composed: Option<String>,
}
