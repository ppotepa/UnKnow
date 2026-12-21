//! Families of events, and tables kept as sections of lines.

use super::lexicon::Register;
use serde::Deserialize;

/// `Families(items: [ ... ])`: the records of the families text, in order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Families {
    pub items: Vec<FamilyItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum FamilyItem {
    /// `projection NAME events E... requires k=v ...`
    Projection { name: String, events: Vec<String>, requires: Vec<(String, String)> },
    /// `family NAME role:kind[:loose] ...`
    Family { name: String, roles: Vec<FamilyRole> },
    /// `view NAME family FAMILY event CONCEPT mclrole=familyrole ...`; `map` holds (mcl role, family role).
    View { name: String, family: String, event: String, map: Vec<(String, String)> },
    /// `converse VIEW VIEW`
    Converse(String, String),
    /// `sense LEMMA view VIEW [register R]`
    Sense {
        lemma: String,
        view: String,
        #[serde(default)]
        register: Option<Register>,
    },
    /// `attach VIEW PREPOSITION kind role`
    Attach { view: String, prep: String, kind: String, role: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FamilyRole {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub loose: bool,
}

/// A table whose lines keep the syntax of their reader (the words of talk, the paraphrase classes):
/// `Sections(sections: [ (name: "open", lines: [ ... ]) ])`. A section is emitted as `[name]` and its lines.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sections {
    /// Lines before the first section.
    #[serde(default)]
    pub preamble: Vec<String>,
    pub sections: Vec<Section>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// The text between the brackets: `intent job always`.
    pub name: String,
    pub lines: Vec<String>,
}
