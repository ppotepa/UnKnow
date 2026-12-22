//! The rules of a language made of constructions with exchangeable parts (docs/lingua.md 22.24): a part is written once and its
//! phrases stand for concepts of the legend; a construction has a slot or says why it is a formula; and none hands its line to an
//! older reader without a reason.

use super::{diag, text_of};
use crate::diag::Cursor;
use crate::legend::Legend;
use crate::parts::alternatives;
use crate::schema::{Block, Item};
use crate::{Diag, Package};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn check(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let shared = library(p, legend, out);
    let library: BTreeSet<&str> = p.manifest.parts.iter().map(String::as_str).collect();
    for grammar in &p.grammars {
        for (rel, file) in grammar.files.iter().filter(|(rel, _)| !library.contains(rel.as_str())) {
            let mut cursor = Cursor::new(text_of(p, rel));
            for item in &file.items {
                match item {
                    Item::Rule(_) | Item::Part(_) => {
                        let Some((name, alts)) = alternatives(item) else { continue };
                        let line = cursor.next(Some("name"), name).max(1);
                        if let Item::Part(part) = item {
                            phrases(p, rel, line, part, legend, out);
                        }
                        if let Some(other) = shared.get(&set(&alts)) {
                            out.push(diag(p, rel, line, format!("rule {name} is the shared part {other} written again")));
                        }
                    }
                    Item::Template(block) => {
                        cursor.next(Some("name"), &block.name);
                    }
                    Item::Construction(block) => {
                        let line = cursor.next(Some("name"), &block.name).max(1);
                        shape(p, rel, line, block, out);
                    }
                }
            }
        }
    }
}

/// The alternatives of a rule whatever their order.
fn set<'a>(alts: &[&'a str]) -> BTreeSet<&'a str> {
    alts.iter().copied().collect()
}

/// The files of shared parts: rules and parts only, each name once, no two with the same alternatives. Gives the parts by their
/// alternatives.
fn library<'a>(p: &'a Package, legend: &Legend, out: &mut Vec<Diag>) -> BTreeMap<BTreeSet<&'a str>, &'a str> {
    let mut by_alts: BTreeMap<BTreeSet<&str>, &str> = BTreeMap::new();
    let mut names: BTreeSet<&str> = BTreeSet::new();
    for (rel, file) in &p.parts {
        let mut cursor = Cursor::new(text_of(p, rel));
        if file.header.is_some() {
            out.push(diag(p, rel, 1, "a file of parts has no header".to_string()));
        }
        for item in &file.items {
            let Some((name, alts)) = alternatives(item) else {
                out.push(diag(p, rel, 1, "a file of parts holds rules and parts only".to_string()));
                continue;
            };
            let line = cursor.next(Some("name"), name).max(1);
            if !names.insert(name) {
                out.push(diag(p, rel, line, format!("part {name} is declared twice")));
            }
            if let Item::Part(part) = item {
                phrases(p, rel, line, part, legend, out);
            }
            if let Some(other) = by_alts.insert(set(&alts), name) {
                out.push(diag(p, rel, line, format!("part {name} has the alternatives of part {other}")));
            }
        }
    }
    by_alts
}

/// The phrases of a part: literal words, each phrase once, a concept of the legend each.
fn phrases(p: &Package, rel: &str, line: u32, part: &crate::schema::Part, legend: &Legend, out: &mut Vec<Diag>) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for alt in &part.alts {
        let literal = |w: &str| w.len() > 2 && w.starts_with('"') && w.ends_with('"');
        if alt.say.split_whitespace().next().is_none() || !alt.say.split_whitespace().all(literal) {
            out.push(diag(p, rel, line, format!("part {}: {:?} is not literal words", part.name, alt.say)));
        }
        if !seen.insert(alt.say.as_str()) {
            out.push(diag(p, rel, line, format!("part {}: {:?} is given twice", part.name, alt.say)));
        }
        if legend.index(&alt.gives).is_none() {
            out.push(diag(p, rel, line, format!("part {}: {} is no concept of the legend", part.name, alt.gives)));
        }
    }
}

/// Whether some item of the `seq` can be exchanged: anything but a literal word, the end of the line and "please".
fn has_slot(seq: &str) -> bool {
    seq.split_whitespace().any(|item| {
        let name = &item[..item.find(['(', ':', '?', '*']).unwrap_or(item.len())];
        !item.starts_with('"') && !matches!(name, "END" | "PLEASE")
    })
}

/// One construction: a slot or the reason it is a formula, a meaning of its own or the reason it has none.
fn shape(p: &Package, rel: &str, line: u32, block: &Block, out: &mut Vec<Diag>) {
    let blank = |why: &Option<String>| why.as_deref().is_none_or(|w| w.trim().is_empty());
    if block.seq.as_deref().is_some_and(|seq| !has_slot(seq)) && blank(&block.formula) {
        out.push(diag(p, rel, line, format!("construction {} has no slot and no `formula` that says why", block.name)));
    }
    if block.means.as_deref().is_some_and(|m| m.trim_start().starts_with("as ")) && blank(&block.older) {
        out.push(diag(p, rel, line, format!("construction {} is read as another line and has no `older` that says why", block.name)));
    }
}

#[cfg(test)]
#[path = "parts_tests.rs"]
mod tests;
