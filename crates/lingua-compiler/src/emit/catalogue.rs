//! `lingua-constructions.tsv`: the catalogue of constructions as the table the engine and the documents read.

use crate::Package;

/// The header line: the seven columns of a row; the id is not written.
const HEADER: &str = "level\tarea\tconstruction\texample\tread\twritten\tcomposed";

/// The text of the catalogue: the header line, then one line for each row of every part, in manifest order. A mark
/// that is left out is an empty cell. The text is the catalogue as one table, one row a line, as the engine reads it.
pub(super) fn text(p: &Package) -> String {
    let mut out = String::new();
    out.push_str(HEADER);
    out.push('\n');
    for (_, part) in &p.catalogue {
        for row in &part.rows {
            let mut cells: Vec<&str> = vec![row.level.as_str(), row.area.as_str(), row.name.as_str(), row.example.as_str()];
            cells.extend([&row.read, &row.written, &row.composed].into_iter().map(|mark| mark.as_deref().unwrap_or("")));
            out.push_str(&cells.join("\t"));
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
#[path = "catalogue_tests.rs"]
mod tests;
