//! The plain-text dumps of the English lexicon and of its inflection: one string each, for
//! `lingua-bench --dump`, which compares them byte for byte before and after the data moves.
//!
//! Three dumps: [`forms`] (every word of the lexicon tables, the general classes and the world packs
//! with the forms the writer makes, and how the reader reads each form back), [`tables`] (every row of
//! the tables with all fields) and [`lookups`] (what the readers give each spelling).
//!
//! Each line ends in a newline. A field is a plain word as it is, anything else in `{:?}`. The order
//! is the order of the tables, and spellings are in the order first seen; no hash map is iterated,
//! so two calls give the same bytes.

mod listing;
mod spellings;
mod words;

/// The word lines of the forms dump, then one read line for each distinct form.
pub fn forms() -> String {
    let (lines, reads) = words::forms_lines();
    join(lines.into_iter().chain(reads))
}

/// One line for each row of the tables and each word of the public lists.
pub fn tables() -> String {
    join(listing::table_lines())
}

/// One line for each spelling of the forms dump and of the public lists of spellings: the
/// lexicon's reading, its entries, and the general table's reading.
pub fn lookups() -> String {
    join(spellings::lookup_lines())
}

/// A text field: a plain word as it is, anything else in `{:?}`.
fn field(s: &str) -> String {
    if !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '\'') {
        s.to_string()
    } else {
        format!("{s:?}")
    }
}

fn join<I: IntoIterator<Item = String>>(lines: I) -> String {
    let mut s = String::new();
    for l in lines {
        s.push_str(&l);
        s.push('\n');
    }
    s
}
