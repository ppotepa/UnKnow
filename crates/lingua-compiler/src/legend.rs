//! The legend of MCL (`docs/mcl-legend.tsv`) as the compiler needs it: the names of the concepts and the events among them.

use crate::diag::Diag;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// The concept names in row order (the position of a name is its `Concept` number) and the events among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Legend {
    pub names: Vec<String>,
    pub events: BTreeSet<String>,
    /// The concept of the game (`lingua::concepts::Concept`) that the `english` join of a concept names, where it has one.
    pub english: BTreeMap<String, String>,
}

impl Legend {
    /// Reads the file. The first row is the header; each other row is `concept`, `class`, `signature`, `joins`,
    /// with a name given once and a class in lower-case letters, as `crates/lingua/build.rs` requires.
    pub fn read(path: &Path) -> Result<Legend, Vec<Diag>> {
        let file = path.to_string_lossy().replace('\\', "/");
        match fs::read_to_string(path) {
            Ok(text) => Legend::from_text(&file, &text),
            Err(error) => Err(vec![Diag::new(file, 0, format!("cannot read the legend: {error}"))]),
        }
    }

    /// The legend of a text; `file` names it in a report.
    pub fn from_text(file: &str, text: &str) -> Result<Legend, Vec<Diag>> {
        let mut names: Vec<String> = Vec::new();
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut events: BTreeSet<String> = BTreeSet::new();
        let mut english: BTreeMap<String, String> = BTreeMap::new();
        let mut diags: Vec<Diag> = Vec::new();
        for (index, row) in text.lines().enumerate().skip(1) {
            let line = index as u32 + 1;
            let fields: Vec<&str> = row.split('\t').collect();
            let [name, class, _signature, joins] = fields.as_slice() else {
                diags.push(Diag::new(file, line, "expected concept, class, signature and joins"));
                continue;
            };
            if name.is_empty() || !seen.insert(*name) {
                diags.push(Diag::new(file, line, format!("missing or duplicate concept {name}")));
                continue;
            }
            if class.is_empty() || !class.bytes().all(|c| c.is_ascii_lowercase()) {
                diags.push(Diag::new(file, line, format!("{name}: invalid class {class}")));
            }
            if *class == "event" {
                events.insert((*name).to_string());
            }
            if let Some(game) = joins.split(';').find_map(|join| join.trim().strip_prefix("english ")) {
                english.insert((*name).to_string(), game.split_whitespace().next().unwrap_or("").to_string());
            }
            names.push((*name).to_string());
        }
        if diags.is_empty() {
            Ok(Legend { names, events, english })
        } else {
            Err(diags)
        }
    }

    /// The `Concept` number of a name.
    pub fn index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|known| known == name)
    }
}
