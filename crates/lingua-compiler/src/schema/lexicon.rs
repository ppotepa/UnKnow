//! Words, the complements of verbs, and function words.

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Cat {
    Noun,
    Verb,
    Adj,
    Adv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum Register {
    #[default]
    Neutral,
    Formal,
    Informal,
    Slang,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Level {
    A1,
    A2,
    B1,
    B2,
    C1,
    C2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum VerbClass {
    Transfer,
    Motion,
    Communication,
    Cognition,
    Perception,
    Creation,
    Change,
    Possession,
    Emotion,
    Consumption,
    Contact,
    Labour,
    Social,
    Stative,
}

/// A role a complement fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Role {
    Agent,
    Patient,
    Theme,
    Recipient,
    Source,
    Goal,
    Place,
    Time,
    Instrument,
    Cause,
    Purpose,
    Amount,
    Quality,
    Topic,
    Until,
    Beneficiary,
    Side,
}

/// A complement after a verb.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Comp {
    Np,
    Np2,
    PpTo,
    PpFor,
    PpAbout,
    PpFrom,
    PpWith,
    PpAgainst,
    PpAlongside,
    PpAt,
    PpIn,
    PpOn,
    PpOver,
    PpOf,
    PpAfter,
    PpLike,
    That,
    Wh,
    ToInf,
    Ing,
    BareInf,
    Adj,
    /// A particle, in lower case: `Particle("away")`.
    Particle(String),
}

/// The form a variant spelling stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Form {
    Base,
    Third,
    Past,
    Participle,
    Ing,
    Plural,
}

/// One part of the lexicon: `Lexicon(words: [ ... ])`, one word to a line.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lexicon {
    pub words: Vec<Word>,
}

/// A word of the lexicon. A word with two categories has two rows; (lemma, cat) is given once.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    /// Lower case; letters, a space, `-` and `'`.
    pub lemma: String,
    pub cat: Cat,
    /// The name of the legend concept of the same meaning.
    #[serde(default)]
    pub concept: Option<String>,
    /// The forms that the rules of the language do not give. A verb: the third person, the past, the participle, the
    /// -ing form (`past` and `part` come together).
    #[serde(default)]
    pub third: Option<String>,
    #[serde(default)]
    pub past: Option<String>,
    #[serde(default)]
    pub part: Option<String>,
    #[serde(default)]
    pub ing: Option<String>,
    /// A noun: its plural.
    #[serde(default)]
    pub plural: Option<String>,
    /// An adjective: both together.
    #[serde(default)]
    pub comparative: Option<String>,
    #[serde(default)]
    pub superlative: Option<String>,
    /// Other spellings of a form that are read and not said: `(Past, "learnt")`, `(Plural, "persons")`.
    #[serde(default)]
    pub variants: Vec<(Form, String)>,
    /// A noun with one form for both numbers.
    #[serde(default)]
    pub mass: bool,
    /// The word gives forms and has no row in the word table yet ("many", "much").
    #[serde(default)]
    pub forms_only: bool,
    /// The class of a verb that has a valency.
    #[serde(default)]
    pub class: Option<VerbClass>,
    #[serde(default)]
    pub register: Register,
    /// Set for a word that names a concept of the game: the word is then a row of `LEX` (`core_words.rs`).
    #[serde(default)]
    pub game: Option<Game>,
    pub level: Level,
}

/// What a word of the lexicon is as a word of the game (`lingua::english::lexicon::Lex`) beyond its own row. A noun is
/// a verb or not by its category, a mass noun by the row's `mass`, and the forms are those the engine makes from the row
/// and the rules of the package.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Game {
    /// The concept of the game (`lingua::concepts::Concept`), given only where its name is not the row's `concept`: the
    /// name that the `english` join of the legend gives that concept. Without it the row's `concept` is the concept of the game.
    #[serde(default)]
    pub concept: Option<String>,
    /// The place of the word in `LEX`: rows are sorted by it, and the first word of a concept is the one said. Unique;
    /// gaps are allowed.
    pub order: u32,
    /// Other spellings of the first form.
    #[serde(default)]
    pub alt: Vec<String>,
    /// Other spellings of the plural.
    #[serde(default)]
    pub alt_pl: Vec<String>,
    /// The wider concept of the game.
    #[serde(default)]
    pub gen: Option<String>,
    #[serde(default)]
    pub person: bool,
    /// The forms of `LEX` where the engine's own would differ: a noun's two, a verb's five. Empty for every word whose
    /// forms follow from the row.
    #[serde(default)]
    pub forms: Vec<String>,
}

/// `Overlay(verbs: [ ... ])`: verbs of the lexicon that have a valency and no concept there, each with the event it names.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Overlay {
    pub verbs: Vec<OverlayVerb>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlayVerb {
    pub lemma: String,
    pub concept: String,
}

/// One part of the valency: `Valency(verbs: [ ... ])`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Valency {
    pub verbs: Vec<VerbValency>,
}

/// The complements one verb takes. Each lemma is given once.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerbValency {
    pub lemma: String,
    pub class: VerbClass,
    pub patterns: Vec<Pattern>,
}

/// One pattern: the complements, the role of each in the same order, and a sentence that ends in a full stop.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pattern {
    #[serde(default)]
    pub comps: Vec<Comp>,
    #[serde(default)]
    pub roles: Vec<Role>,
    /// The event the pattern names itself, where a verb of two words means another deed ("give up").
    #[serde(default)]
    pub concept: Option<String>,
    pub example: String,
}

/// `FunctionWords(rows: [ ... ])`: the function words and the verbs not said without an object.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionWords {
    pub rows: Vec<FunctionWord>,
}

/// One row per word and class.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FunctionWord {
    pub word: String,
    /// A token class of the grammar: `WH`.
    pub class: String,
    #[serde(default)]
    pub features: Vec<String>,
    /// The lemma the class gives, where it has one.
    #[serde(default)]
    pub gives: Option<String>,
}
