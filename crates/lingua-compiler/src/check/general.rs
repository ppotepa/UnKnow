//! The checks of the general words, the words of the concepts, and the word lists.

use super::{at_least_one, diag, lemma_ok, text_of};
use crate::diag::Cursor;
use crate::schema::Cat;
use crate::{Diag, Legend, Package};
use std::collections::BTreeSet;

pub(super) fn check(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    classes(p, legend, out);
    core(p, out);
    lists(p, out);
}

/// Class names are unique; concepts are in the legend; words are lower case; own forms fit the part of speech.
fn classes(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let known: BTreeSet<&str> = legend.names.iter().map(String::as_str).collect();
    let mut names: BTreeSet<&str> = BTreeSet::new();
    for (rel, part) in &p.general {
        let mut cursor = Cursor::new(text_of(p, rel));
        for class in &part.classes {
            let line = at_least_one(cursor.next(Some("name"), &class.name));
            if !names.insert(class.name.as_str()) {
                out.push(diag(p, rel, line, format!("class {} is written twice", class.name)));
            }
            if !known.contains(class.concept.as_str()) {
                out.push(diag(p, rel, line, format!("class {}: unknown concept {}", class.name, class.concept)));
            }
            for word in &class.plain {
                if !lemma_ok(word) {
                    out.push(diag(p, rel, line, format!("class {}: {word:?} is not a lower case word", class.name)));
                }
            }
            for own in &class.own {
                let at = at_least_one(cursor.clone().next(Some("word"), &own.word)).max(line);
                if !lemma_ok(&own.word) {
                    out.push(diag(p, rel, at, format!("{:?} is not a lower case word", own.word)));
                }
                if let Some(concept) = &own.concept {
                    if !known.contains(concept.as_str()) {
                        out.push(diag(p, rel, at, format!("{}: unknown concept {concept}", own.word)));
                    }
                }
                if let Some(bad) = own.forms.iter().find(|form| !lemma_ok(form)) {
                    out.push(diag(p, rel, at, format!("{}: {bad:?} is not a lower case word", own.word)));
                }
                let fits = match class.cat {
                    Cat::Verb | Cat::Adj => own.forms.is_empty() || own.forms.len() == 2,
                    Cat::Adv => own.forms.is_empty(),
                    Cat::Noun => true,
                };
                if !fits {
                    let message = format!("{}: a {:?} has no {} forms", own.word, class.cat, own.forms.len());
                    out.push(diag(p, rel, at, message));
                }
            }
        }
    }
}

/// A noun has two forms and a verb five, none of them empty.
fn core(p: &Package, out: &mut Vec<Diag>) {
    for (rel, part) in &p.core {
        let mut cursor = Cursor::new(text_of(p, rel));
        for row in &part.rows {
            let line = at_least_one(cursor.next(Some("concept"), &row.concept));
            let wanted = if row.verb { 5 } else { 2 };
            if row.forms.len() != wanted {
                let kind = if row.verb { "verb" } else { "noun" };
                out.push(diag(p, rel, line, format!("{}: a {kind} has {wanted} forms, not {}", row.concept, row.forms.len())));
            }
            if row.forms.iter().chain(&row.alt).chain(&row.alt_pl).any(|form| form.is_empty()) {
                out.push(diag(p, rel, line, format!("{}: a form is empty", row.concept)));
            }
        }
    }
}

/// List names are unique over all the files and upper case with `_`; a list has an item. A name written twice is
/// reported at the file and line of its second writing.
fn lists(p: &Package, out: &mut Vec<Diag>) {
    let mut names: BTreeSet<&str> = BTreeSet::new();
    for (rel, lists) in &p.lists {
        let cursor = Cursor::new(text_of(p, rel));
        let named = lists.words.iter().map(|list| (&list.name, list.words.len())).chain(lists.pairs.iter().map(|list| (&list.name, list.rows.len())));
        for (name, items) in named {
            let line = at_least_one(cursor.clone().next(Some("name"), name));
            if !names.insert(name.as_str()) {
                out.push(diag(p, rel, line, format!("list {name} is written twice")));
            }
            if name.is_empty() || !name.bytes().all(|b| b.is_ascii_uppercase() || b == b'_') {
                out.push(diag(p, rel, line, format!("list name {name} is not upper case with _")));
            }
            if items == 0 {
                out.push(diag(p, rel, line, format!("list {name} has no item")));
            }
        }
    }
}

#[cfg(test)]
#[path = "general_tests.rs"]
mod tests;
