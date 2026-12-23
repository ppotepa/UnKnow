//! The schema of a language package: what the RON files of `languages/<code>/` hold (docs/lingua.md 22.22).
//!
//! Every file is read with the extensions `implicit_some` and `unwrap_variant_newtypes`, so an optional field is written
//! as its value and an item of a grammar as `Rule(name: ..)`. A list keeps
//! the order of the file, and the order has meaning: the first word of a concept is the one said, and of two
//! constructions that tie on cost the earlier one wins. A field left out takes its default.

use serde::Deserialize;

pub mod acts;
pub mod general;
pub mod grammar;
pub mod lexicon;
pub mod morphology;
pub mod tables;
pub mod variation;
pub mod ui;

pub use acts::{ActShape, Acts, ByRegister, JoinedAct, Said, SaidList, SaidPairs};
pub use general::{Catalogue, CatalogueRow, General, GeneralClass, Lists, OwnWord, PairList, WordList};
pub use grammar::{Bind, Block, Direction, Fixed, GrammarFile, Header, Item, Part, Phrase, Recipe, Require, Rule, TemplateUse};
pub use lexicon::{Cat, Comp, Form, FunctionWord, FunctionWords, Game, Level, Lexicon, Overlay, OverlayVerb, Pattern, Register, Role, Valency, VerbClass, VerbValency, Word};
pub use morphology::Morphology;
pub use tables::{Families, FamilyItem, FamilyRole, Section, Sections};
pub use variation::{ItemSynonym, Wording};
pub use ui::{Ui, UiLine};

/// `manifest.ron`: the files of the package, in the order they are read, and the name each text is emitted under.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The language code: `en`.
    pub language: String,
    /// The MCL legend, relative to the package folder.
    pub legend: String,
    /// The parts of the lexicon; `ENTRIES` is their rows in this order.
    pub lexicon: Vec<String>,
    /// The verbs given a concept beside the lexicon (`VERB_OVERLAY`).
    pub overlay: String,
    /// The parts of the valency; `VALENCY` is their rows in this order.
    pub valency: Vec<String>,
    /// The function words and their token classes (emitted as `classes.tsv`).
    pub function: String,
    /// The files of parts every grammar may use: rules and parts, no header, no construction. Each grammar takes the ones it
    /// names, directly or through another part.
    #[serde(default)]
    pub parts: Vec<String>,
    /// The grammars, each emitted as one text of the engine.
    pub grammars: Vec<GrammarEntry>,
    /// The families of events (emitted as `families.txt`).
    pub families: String,
    /// Tables kept as sections of lines (emitted under their own names).
    pub sections: Vec<SectionsEntry>,
    /// The rules of regular forms (emitted as `morph_rules.rs`).
    #[serde(default)]
    pub morphology: Option<String>,
    /// The parts of the general words; `CLASSES` is their classes in this order (emitted as `general_classes.rs`).
    #[serde(default)]
    pub general: Vec<String>,
    /// The named word lists of the lexicon, in files (emitted as `word_lists.rs`).
    #[serde(default)]
    pub lists: Vec<String>,
    /// The parts of the catalogue of constructions, in order (emitted as `lingua-constructions.tsv`).
    #[serde(default)]
    pub catalogue: Vec<String>,
    /// The wording a speaker varies (emitted as `variation.rs`).
    #[serde(default)]
    pub variation: Option<String>,
    /// The lines the game writes itself and the names of its items (emitted as `ui_lines.rs`).
    #[serde(default)]
    pub ui: Option<String>,
    /// The rows of the acts and the set words the speaker says (emitted as `acts.rs`).
    #[serde(default)]
    pub acts: Option<String>,
}

/// One grammar text of the engine and the RON files it is made of, in order. The header is in the first file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrammarEntry {
    /// The name of the emitted text: `grammar.txt`.
    pub emit: String,
    pub files: Vec<String>,
    /// Where the meaning of the constructions goes. `None`: inside each block of the text. A name: the text holds
    /// no meaning, and the recipes are emitted as `recipe NAME` blocks into the text of that name, in construction order.
    #[serde(default)]
    pub recipes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionsEntry {
    pub emit: String,
    pub file: String,
}
