//! The checks of the table of the game's own lines: one template for each variant, the marks of a template are its
//! slots, and each item names a concept the lexicon has a noun for.

use super::{at_least_one, diag, text_of};
use crate::diag::Cursor;
use crate::schema::Cat;
use crate::{Diag, Legend, Package};
use std::collections::BTreeSet;

/// The slot names a template marks with `{name}`, or the first malformed mark.
fn marks(template: &str) -> Result<BTreeSet<&str>, String> {
    let mut found = BTreeSet::new();
    let mut rest = template;
    while let Some(open) = rest.find(['{', '}']) {
        if !rest[open..].starts_with('{') {
            return Err("a '}' without a '{'".to_string());
        }
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { return Err("a '{' without a '}'".to_string()) };
        let name = &after[..close];
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') {
            return Err(format!("the mark {{{name}}} is not a slot name"));
        }
        found.insert(name);
        rest = &after[close + 1..];
    }
    Ok(found)
}

pub(super) fn check(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let Some((rel, ui)) = &p.ui else { return };
    let mut cursor = Cursor::new(text_of(p, rel));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for line in &ui.lines {
        let at = at_least_one(cursor.next(Some("variant"), &line.variant));
        let name = line.variant.as_str();
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) || !name.as_bytes()[0].is_ascii_uppercase() {
            out.push(diag(p, rel, at, format!("variant {name:?} is not a name of letters and digits that starts with a capital")));
        }
        if !seen.insert(name) {
            out.push(diag(p, rel, at, format!("variant {name} has more than one template")));
        }
        let slots: BTreeSet<&str> = line.slots.iter().map(String::as_str).collect();
        if slots.len() != line.slots.len() {
            out.push(diag(p, rel, at, format!("variant {name} lists a slot twice")));
        }
        match marks(&line.template) {
            Ok(used) if used != slots => {
                out.push(diag(p, rel, at, format!("the marks of the template of {name} are {used:?}, its slots are {slots:?}")));
            }
            Ok(_) => {}
            Err(why) => out.push(diag(p, rel, at, format!("the template of {name} has {why}"))),
        }
    }
    let mut concepts: BTreeSet<&str> = BTreeSet::new();
    for (concept, name) in &ui.items {
        let at = at_least_one(cursor.clone().next(None, concept));
        if !concepts.insert(concept.as_str()) {
            out.push(diag(p, rel, at, format!("item concept {concept} is named twice")));
        }
        if !legend.names.iter().any(|known| known == concept) {
            out.push(diag(p, rel, at, format!("unknown concept {concept}")));
        }
        let noun = p.lexicon.iter().flat_map(|(_, part)| part.words.iter()).any(|w| w.cat == Cat::Noun && w.concept.as_deref() == Some(concept.as_str()));
        if !noun {
            out.push(diag(p, rel, at, format!("item concept {concept} has no noun in the lexicon")));
        }
        if name.trim().is_empty() {
            out.push(diag(p, rel, at, format!("the name of item {concept} is empty")));
        }
    }
}

#[cfg(test)]
#[path = "ui_tests.rs"]
mod tests;
