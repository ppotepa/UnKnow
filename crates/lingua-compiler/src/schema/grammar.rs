//! Grammars: rules, templates and constructions, with what a construction means.
//!
//! `seq`, the alternatives of a rule, the head of a recipe, `read` and `value` are written in the syntax of the
//! engine (crates/grammar/src/lib.rs, docs/lingua.md 22.22); the package gives them their places.

use super::lexicon::Level;
use serde::Deserialize;

/// One RON file of a grammar: `GrammarFile(header: (...), items: [ ... ])`. Only the first file of a grammar has a header.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrammarFile {
    #[serde(default)]
    pub header: Option<Header>,
    pub items: Vec<Item>,
}

/// The token classes, the features (at most 64) and the classes an unknown word may stand for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub classes: Vec<String>,
    pub features: Vec<String>,
    #[serde(default)]
    pub open: Vec<String>,
}

/// The items of a grammar, in the order of the text.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Item {
    Rule(Rule),
    Part(Part),
    Template(Block),
    Construction(Block),
}

/// `rule NAME := alt | alt`: each alternative is a sequence of items of the engine.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub name: String,
    pub alts: Vec<String>,
}

/// A rule whose every alternative is literal words that stand for a concept of the legend: a part of a construction that
/// carries its own meaning ("just arrived": `New`). It is read as a rule, and `Part(CLASS)` in a `bind` gives the concept.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub name: String,
    pub alts: Vec<Phrase>,
}

/// One alternative of a part: the literal words (`"\"just\" \"arrived\""`) and the concept they stand for.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phrase {
    pub say: String,
    pub gives: String,
}

/// A template or a construction. A template has `params`; a construction may be made from a template.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub name: String,
    /// The parameters of a template: `["AUX", "VF"]`.
    #[serde(default)]
    pub params: Vec<String>,
    /// The template a construction is made from.
    #[serde(default)]
    pub template: Option<TemplateUse>,
    #[serde(default)]
    pub seq: Option<String>,
    /// Agreements between two slots: `S.h ~ x : 1s 2s 3s`, paths joined by `.`, then the features compared.
    #[serde(default)]
    pub agree: Vec<String>,
    /// The tag of the older route: `clause tell`, `none`, `as <line>`, or a dialogue tag.
    #[serde(default)]
    pub means: Option<String>,
    #[serde(default)]
    pub meaning: Option<Recipe>,
    #[serde(default)]
    pub level: Option<Level>,
    /// The ids of the catalogue rows this construction reads, in catalogue order. A template has none.
    #[serde(default)]
    pub covers: Vec<String>,
    /// The way the construction works. `None` means input, as every construction is today.
    #[serde(default)]
    pub direction: Option<BlockDirection>,
    #[serde(default)]
    pub penalty: Option<u32>,
    /// A shape read before the older readers: a line the construction covers whole is read by it, whatever an older reader makes of
    /// the same words (`graph::shape`, docs/lingua.md 22.22). Only a construction of a narrow shape says so.
    #[serde(default)]
    pub first: bool,
    /// The label of a word the reader has no concept for ("dream" of `Do you dream?`): the reading reports it as unknown, so the
    /// hearer can ask about it. Only a construction that is read first says so.
    #[serde(default)]
    pub reports: Option<String>,
    #[serde(default)]
    pub examples: Vec<String>,
    /// Why no word of the line can be exchanged for another: a construction with no slot is a formula and says so.
    #[serde(default)]
    pub formula: Option<String>,
    /// Why the construction still hands its line to an older reader (`means: "as <line>"`) instead of saying what it means.
    #[serde(default)]
    pub older: Option<String>,
}

/// The way a construction of a block works: it reads what is said, writes what is meant, or does both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum BlockDirection {
    Input,
    Output,
    Both,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TemplateUse {
    pub name: String,
    pub args: Vec<String>,
}

/// What a construction means. `head` is the text after `meaning`: `AskIf Go t=@x a=ong`.
/// A recipe with no head holds a direction only.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    #[serde(default)]
    pub head: Option<String>,
    /// Labels the recipe does not read.
    #[serde(default)]
    pub ignore: Vec<String>,
    #[serde(default)]
    pub bind: Vec<Bind>,
    #[serde(default)]
    pub fixed: Vec<Fixed>,
    #[serde(default)]
    pub require: Vec<Require>,
    #[serde(default)]
    pub direction: Option<Direction>,
}

/// `bind ROLE <- FROM : READ [opt]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bind {
    pub role: String,
    /// The capture path: `a`, `S.h`.
    pub from: String,
    /// `Ref`, `Ref(Place)`, `Word(C)`, `Lot`, `Anaphor`, `Coins`, `Count`, `Name`, `Poss`, or legend classes joined by `|`.
    pub read: String,
    #[serde(default)]
    pub opt: bool,
}

/// `fixed ROLE = VALUE`: `unknown`, `speaker`, `addressee`, `asked`, or `desc CONCEPT [given]`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fixed {
    pub role: String,
    pub value: String,
}

/// `require AT = "a"|"b" [opt]`: a word the capture must be.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Require {
    pub at: String,
    pub words: Vec<String>,
    #[serde(default)]
    pub opt: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Direction {
    Input,
    Output,
    Both,
    /// Read with a loss, and why.
    Lossy(String),
}
