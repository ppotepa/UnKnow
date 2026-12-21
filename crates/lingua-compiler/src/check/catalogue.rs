//! The checks of the catalogue of constructions: ids, levels and marks, and the three texts of a row.

use super::{at_least_one, diag, text_of};
use crate::diag::Cursor;
use crate::{Diag, Package};
use std::collections::BTreeSet;

/// The levels the catalogue has: the six of the scale and the families (`FAM`). The data has no other.
const LEVELS: [&str; 7] = ["A1", "A2", "B1", "B2", "C1", "C2", "FAM"];

/// The marks: `yes` or `no`, as the document writes them. The data has no other.
const MARKS: [&str; 2] = ["yes", "no"];

/// Every problem of the catalogue, with the file and line of the row's `id`. Ids are unique over all parts.
pub(super) fn check(p: &Package, out: &mut Vec<Diag>) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for (rel, part) in &p.catalogue {
        let mut cursor = Cursor::new(text_of(p, rel));
        for row in &part.rows {
            let line = at_least_one(cursor.next(Some("id"), &row.id));
            if !seen.insert(row.id.as_str()) {
                out.push(diag(p, rel, line, format!("id {} is given more than once", row.id)));
            }
            if !id_is_well_formed(&row.id) {
                out.push(diag(p, rel, line, format!("id {} has a character other than a-z, 0-9, '.' and '-'", row.id)));
            }
            if !LEVELS.contains(&row.level.as_str()) {
                out.push(diag(p, rel, line, format!("level {} is not A1, A2, B1, B2, C1, C2 or FAM", row.level)));
            }
            for (column, mark) in [("read", &row.read), ("written", &row.written), ("composed", &row.composed)] {
                if let Some(value) = mark {
                    if !MARKS.contains(&value.as_str()) {
                        out.push(diag(p, rel, line, format!("{column} mark {value} is not yes or no")));
                    }
                }
            }
            for (column, value) in [("area", &row.area), ("name", &row.name), ("example", &row.example)] {
                if value.trim().is_empty() {
                    out.push(diag(p, rel, line, format!("{column} of {} is empty", row.id)));
                }
                if value.chars().any(|c| c == '\t' || c == '\n' || c == '\r') {
                    out.push(diag(p, rel, line, format!("{column} of {} holds a tab or a line break", row.id)));
                }
            }
        }
    }
}

/// A lower-case id: letters, digits, `.` and `-`, not empty.
fn id_is_well_formed(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
}

#[cfg(test)]
#[path = "catalogue_tests.rs"]
mod tests;
