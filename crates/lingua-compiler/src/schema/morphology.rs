//! The rules by which a language makes the forms of a regular word (docs/lingua.md 22.22): how its letters count,
//! named classes of words, and one ordered list of rules for each form. The first rule that holds gives the form.
//! The engine's interpreter is `grammar::morph`; a word with a form of its own in the lexicon is looked up before
//! the rules.

use serde::Deserialize;

/// `Morphology(letters: (...), classes: [ ... ], paradigms: [ ... ])`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Morphology {
    pub letters: Letters,
    #[serde(default)]
    pub classes: Vec<WordClass>,
    pub paradigms: Vec<Paradigm>,
}

/// How the letters count. ASCII lower case.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Letters {
    /// `"aeiouy"`
    pub vowels: String,
    /// (letter, the letter before it): no vowel there. `[("u", "q")]`
    #[serde(default)]
    pub not_after: Vec<(String, String)>,
    /// A vowel only when it is not the first letter: `"y"`.
    #[serde(default)]
    pub not_first: String,
    /// A final letter after a consonant that adds no syllable: `"e"`.
    #[serde(default)]
    pub silent_final: String,
    /// ... unless the letter before it is one of these, itself after a consonant: `"l"` ("table").
    #[serde(default)]
    pub silent_kept_after: String,
    /// Final consonants never doubled: `"wxy"`.
    #[serde(default)]
    pub never_doubled: String,
}

/// A named list of words a rule may ask about. A name that starts with `@` is made by the compiler from the lexicon
/// (`@mass`, `@plural_forms`) and is not written here.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WordClass {
    pub name: String,
    pub words: Vec<String>,
}

/// The rules of one form: `verb.third`, `verb.past`, `verb.part`, `verb.ing`, `noun.plural`, `adj.comparative`,
/// `adj.superlative`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paradigm {
    pub name: String,
    pub rules: Vec<Rule>,
}

/// `(when: EndsWithAny(["s", "x"]), then: Append("es"), example: ("pass", "passes"))`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub when: Cond,
    pub then: Op,
    /// A word this rule (and no earlier one) takes, and the form it gives; the form is empty for `Nothing`.
    pub example: (String, String),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Cond {
    Always,
    /// The word is this text.
    Is(String),
    EndsWith(String),
    EndsWithAny(Vec<String>),
    /// The word is in the class of that name.
    InClass(String),
    /// The word ends with a word of the class.
    EndsWithClass(String),
    /// Ends with the text, and the letter before it is a consonant.
    ConsonantBefore(String),
    /// Ends consonant, vowel, consonant; the last is not one of `never_doubled`.
    Cvc,
    Syllables(u8),
    Not(Box<Cond>),
    All(Vec<Cond>),
    Any(Vec<Cond>),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Op {
    /// The word as it is.
    Keep,
    Append(String),
    /// Drop that many final letters, then add the text: `Replace(1, "ies")`.
    Replace(u8, String),
    /// Repeat the last letter, then add the text.
    Double(String),
    /// The word has no such form.
    Nothing,
}
