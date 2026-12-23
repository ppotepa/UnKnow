//! The wording of the acts and the set words the speaker says, as data (docs/lingua.md 8.1).

use super::Level;
use serde::Deserialize;

/// `Acts(shapes: [..], joined: [..], words: [..], registers: [..], lists: [..], pairs: [..])`. Every list keeps the order of
/// the file. The kinds, the modals and the acts are written as their names, which the checks know.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Acts {
    /// One row for each act.
    pub shapes: Vec<ActShape>,
    /// The joined constructions.
    #[serde(default)]
    pub joined: Vec<JoinedAct>,
    /// A set wording each.
    #[serde(default)]
    pub words: Vec<Said>,
    /// A wording for each register.
    #[serde(default)]
    pub registers: Vec<ByRegister>,
    /// Words said together, in order.
    #[serde(default)]
    pub lists: Vec<SaidList>,
    /// A name of the legend and the words that say it.
    #[serde(default)]
    pub pairs: Vec<SaidPairs>,
}

/// What an act does with its proposition.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActShape {
    pub act: String,
    pub id: String,
    pub level: Level,
    pub example: String,
    /// Statement, YesNo, Wh, Command or Formula.
    pub kind: String,
    #[serde(default)]
    pub lead: String,
    #[serde(default)]
    pub bare: String,
    #[serde(default)]
    pub modal: Option<String>,
    #[serde(default)]
    pub future: bool,
    #[serde(default)]
    pub negate: bool,
    #[serde(default)]
    pub we: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JoinedAct {
    pub act: String,
    pub id: String,
    pub level: Level,
    pub example: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ByRegister {
    pub name: String,
    pub plain: String,
    pub warm: String,
    pub polite: String,
    pub curt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidList {
    pub name: String,
    pub words: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidPairs {
    pub name: String,
    pub rows: Vec<(String, String)>,
}
