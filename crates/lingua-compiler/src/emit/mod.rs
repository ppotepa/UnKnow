//! The texts of the engine, written from a loaded package (docs/lingua.md 22.22): the grammar texts, the recipe
//! text of the dialogue, `classes.tsv`, `families.txt` and the section tables. The engine cannot tell them from the
//! hand-written files they replace. The Rust tables are written by `tables`.

mod acts;
mod catalogue;
mod general;
mod grammar;
mod index;
mod irregular;
mod lines;
mod meaning;
mod morph;
mod tables;
mod variation;
mod ui;

#[cfg(test)]
mod tests;

pub use tables::{tables, Tables};

use crate::{Diag, Legend, Package};

/// Every Rust table of the package beside `entries.rs` and `valency.rs`, as `(file name, text)`: `irregular.rs` always;
/// `morph_rules.rs`, `general_classes.rs`, `core_words.rs`, `word_lists.rs`, `variation.rs` and `acts.rs` when the manifest names their data (`core_words.rs`: when a lexicon row has `game`).
pub fn rust(p: &Package, legend: &Legend) -> Result<Vec<(String, String)>, Vec<Diag>> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut diags: Vec<Diag> = Vec::new();
    let mut add = |name: &str, made: Result<String, Vec<Diag>>| match made {
        Ok(text) => out.push((name.to_string(), text)),
        Err(mut found) => diags.append(&mut found),
    };
    add("irregular.rs", irregular::text(p));
    if p.morphology.is_some() {
        add("morph_rules.rs", morph::text(p));
        add("form_index.rs", index::text(p));
    }
    if !p.general.is_empty() {
        add("general_classes.rs", general::classes(p, legend));
    }
    if p.lexicon.iter().any(|(_, part)| part.words.iter().any(|word| word.game.is_some())) {
        add("core_words.rs", general::core(p));
    }
    if !p.lists.is_empty() {
        add("word_lists.rs", general::lists(p));
    }
    if p.variation.is_some() {
        add("variation.rs", variation::text(p));
    }
    if let Some((_, ui)) = &p.ui {
        out.push(("ui_lines.rs".to_string(), ui::text(ui)));
    }
    if let Some((_, acts)) = &p.acts {
        out.push(("acts.rs".to_string(), acts::text(acts)));
    }
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

/// Every text the package emits as `(name, text)`: the grammars in manifest order, then each distinct `recipes` name
/// in first-use order, then `classes.tsv`, `families.txt`, the section tables in manifest order, and
/// `lingua-constructions.tsv` when the manifest names a catalogue.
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
    if !p.catalogue.is_empty() {
        out.push(("lingua-constructions.tsv".to_string(), catalogue::text(p)));
    }

    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}
