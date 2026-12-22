//! The shapes read first (`first: true`): such a construction is the author's word on what a line is, so it must mean something.

use super::{diag, text_of};
use crate::diag::Cursor;
use crate::schema::Item;
use crate::{Diag, Package};

/// A construction that is read first and has no meaning (no recipe, and a `means` that is empty or `none`) is a problem: it would
/// take a line and give nothing for it.
pub(super) fn check(p: &Package, out: &mut Vec<Diag>) {
    for grammar in &p.grammars {
        for (rel, file) in &grammar.files {
            let mut cursor = Cursor::new(text_of(p, rel));
            for item in &file.items {
                let block = match item {
                    Item::Rule(rule) => {
                        cursor.next(Some("name"), &rule.name);
                        continue;
                    }
                    Item::Part(part) => {
                        cursor.next(Some("name"), &part.name);
                        continue;
                    }
                    Item::Template(block) | Item::Construction(block) => block,
                };
                let line = cursor.next(Some("name"), &block.name).max(1);
                let says = block.meaning.is_some() || block.means.as_deref().is_some_and(|m| !matches!(m.trim(), "" | "none"));
                if block.first && !says {
                    out.push(diag(p, rel, line, format!("construction {} is read first and has no meaning", block.name)));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "first_tests.rs"]
mod tests;
