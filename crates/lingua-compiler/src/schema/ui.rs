//! The lines the game writes itself (notices, offers, waiting lines) and the names of its items, as one table.

use serde::Deserialize;

/// `Ui(lines: [ ... ], items: [ ... ])`: one template for each line variant of the engine, and the display name of
/// each item concept.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    pub lines: Vec<UiLine>,
    /// (concept, display name): the phrase the game says for an item of that concept.
    #[serde(default)]
    pub items: Vec<(String, String)>,
}

/// One line variant: its name, the names of its slots, and the template with `{slot}` marks.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiLine {
    pub variant: String,
    #[serde(default)]
    pub slots: Vec<String>,
    pub template: String,
}
