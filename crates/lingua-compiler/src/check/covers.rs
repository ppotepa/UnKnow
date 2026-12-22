//! The covers of the constructions: each id a construction lists is a row of the catalogue, given once, and a block
//! with params (a template) lists none.

use super::{diag, text_of};
use crate::diag::Cursor;
use crate::schema::{Block, Item};
use crate::{Diag, Package};
use std::collections::BTreeSet;

/// Every problem of the covers, with the file and the line of the id, or of the block's name when the id is not found.
pub(super) fn check(p: &Package, out: &mut Vec<Diag>) {
    let named = !p.manifest.catalogue.is_empty();
    let rows: BTreeSet<&str> = p.catalogue.iter().flat_map(|(_, part)| part.rows.iter().map(|row| row.id.as_str())).collect();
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
                let line = match cursor.next(Some("name"), &block.name) {
                    0 => 1,
                    found => found,
                };
                covers(p, rel, block, line, &cursor, named, &rows, out);
            }
        }
    }
}

/// The covers of one block. `cursor` stands at the block's name; the ids are searched from there, in order.
#[allow(clippy::too_many_arguments)]
fn covers(p: &Package, rel: &str, block: &Block, line: u32, cursor: &Cursor<'_>, named: bool, rows: &BTreeSet<&str>, out: &mut Vec<Diag>) {
    if block.covers.is_empty() {
        return;
    }
    let name = block.name.as_str();
    if !block.params.is_empty() {
        out.push(diag(p, rel, line, format!("template {name} has params, so it covers no row")));
    }
    let mut at = cursor.clone();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for id in &block.covers {
        let id_line = match at.next(None, id) {
            0 => line,
            found => found,
        };
        if !seen.insert(id.as_str()) {
            out.push(diag(p, rel, id_line, format!("construction {name} covers {id} twice")));
        }
        if !named {
            out.push(diag(p, rel, id_line, format!("construction {name} covers {id}, but the package names no catalogue")));
        } else if !rows.contains(id.as_str()) {
            out.push(diag(p, rel, id_line, format!("construction {name} covers {id}, which is no row of the catalogue")));
        }
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
pub(super) mod tests;
