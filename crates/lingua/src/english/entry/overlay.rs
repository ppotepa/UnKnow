//! A verb the lexicon and the valencies have, and whose event the table of entries does not name, given its event by data
//! (O07.02): `languages/en/verbs.txt`, one row to a line.
//!
//! ```text
//! verb LEMMA concept CONCEPT      CONCEPT is the name of an event of the legend; a `#` starts a comment
//! ```
//!
//! The row changes one thing of the entry of the verb: its concept. The forms, the class, the register and the level stay
//! those of the table, and the valency stays that of `frames`, so no Rust names the verb. The file is checked when it is
//! read, and a row that fails the checks stops the program with its line: the lemma must be a verb of the table that has no
//! concept yet, must have a valency, and must name an event of the legend, and no lemma is given twice.

use super::{Entry, ENTRIES};
use crate::english::frames;
use crate::english::morph::Cat;
use crate::mcl::legend::{self, Class};
use std::sync::OnceLock;

const DATA: &str = include_str!("../../../../../languages/en/verbs.txt");

/// Why a row of the overlay is refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Error {
    /// The line of the file, from 1.
    pub line: usize,
    pub what: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "languages/en/verbs.txt:{}: {}", self.line, self.what)
    }
}

/// The entries of the rows of a text, each the entry of the table with the concept the row names.
pub fn parse(text: &str) -> Result<Vec<Entry>, Error> {
    let mut out: Vec<Entry> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let (line, row) = (i + 1, raw.split('#').next().unwrap_or("").trim());
        if row.is_empty() {
            continue;
        }
        let fail = |what: String| Error { line, what };
        let words: Vec<&str> = row.split_whitespace().collect();
        let [verb, lemma, concept, name] = words.as_slice() else {
            return Err(fail(format!("a row is `verb LEMMA concept CONCEPT`, not `{row}`")));
        };
        if *verb != "verb" || *concept != "concept" {
            return Err(fail(format!("a row is `verb LEMMA concept CONCEPT`, not `{row}`")));
        }
        let Some(base) = ENTRIES.iter().find(|e| e.lemma == *lemma && e.cat == Cat::Verb) else {
            return Err(fail(format!("`{lemma}` is no verb of the table of entries")));
        };
        if base.concept.is_some() {
            return Err(fail(format!("`{lemma}` has a concept already")));
        }
        if frames::valency(lemma).is_none() {
            return Err(fail(format!("`{lemma}` has no valency")));
        }
        let Some(event) = legend::concept(name) else {
            return Err(fail(format!("`{name}` is no concept of the legend")));
        };
        if legend::get(event).map(|e| e.class) != Some(Class::Event) {
            return Err(fail(format!("`{name}` is no event")));
        }
        if out.iter().any(|e| e.lemma == *lemma) {
            return Err(fail(format!("`{lemma}` is given twice")));
        }
        out.push(Entry { concept: Some(event), ..*base });
    }
    Ok(out)
}

/// The entries of `languages/en/verbs.txt`, read once.
fn rows() -> &'static [Entry] {
    static ROWS: OnceLock<Vec<Entry>> = OnceLock::new();
    ROWS.get_or_init(|| parse(DATA).unwrap_or_else(|e| panic!("checked English verb overlay: {e}")))
}

/// The entry that stands for `base` in the lexicon: the overlay's, when the file gives the verb a concept, else `base`.
pub(super) fn of(base: &'static Entry) -> &'static Entry {
    if base.cat != Cat::Verb || base.concept.is_some() {
        return base;
    }
    rows().iter().find(|e| e.lemma == base.lemma).unwrap_or(base)
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod more_tests;
