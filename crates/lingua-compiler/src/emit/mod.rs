//! The texts of the engine, written from a loaded package (docs/lingua.md 22.22): the grammar texts, the recipe
//! text of the dialogue, `classes.tsv`, `families.txt` and the section tables. The engine cannot tell them from the
//! hand-written files they replace. The Rust tables are written by `tables`.

mod grammar;
mod lines;
mod meaning;
mod tables;

#[cfg(test)]
mod tests;

pub use tables::{tables, Tables};

use crate::{Diag, Package};

/// Every text the package emits as `(name, text)`: the grammars in manifest order, then each distinct `recipes` name
/// in first-use order, then `classes.tsv`, `families.txt`, and the section tables in manifest order.
///
/// An error is a construction whose recipe has no head in a grammar that names a recipe text: the text could not say it.
pub fn texts(p: &Package) -> Result<Vec<(String, String)>, Vec<Diag>> {
    let mut out: Vec<(String, String)> = Vec::new();
    for g in &p.grammars {
        out.push((g.emit.clone(), grammar::text(g)));
    }

    let mut diags: Vec<Diag> = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for g in &p.grammars {
        let Some(name) = g.recipes.as_deref() else { continue };
        if seen.contains(&name) {
            continue;
        }
        seen.push(name);
        match meaning::text(p, name) {
            Ok(text) => out.push((name.to_string(), text)),
            Err(mut found) => diags.append(&mut found),
        }
    }

    out.push(("classes.tsv".to_string(), lines::classes(&p.function.1)));
    out.push(("families.txt".to_string(), lines::families(&p.families.1)));
    for (name, _, sections) in &p.sections {
        out.push((name.clone(), lines::sections(sections)));
    }

    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}
