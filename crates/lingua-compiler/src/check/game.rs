//! The checks of the words of the game: the lexicon rows that have `game` and so are rows of `LEX`.

use super::{at_least_one, diag, text_of};
use crate::diag::Cursor;
use crate::schema::Cat;
use crate::{Diag, Legend, Package};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn check(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let concepts: BTreeSet<&str> = p
        .lexicon
        .iter()
        .flat_map(|(_, part)| part.words.iter())
        .filter_map(|word| word.game.as_ref().and_then(|game| game.concept.as_deref().or(word.concept.as_deref())))
        .collect();
    let mut orders: BTreeMap<u32, &str> = BTreeMap::new();
    for (rel, part) in &p.lexicon {
        let mut cursor = Cursor::new(text_of(p, rel));
        for word in &part.words {
            let line = at_least_one(cursor.next(Some("lemma"), &word.lemma));
            let Some(game) = &word.game else { continue };
            let Some(concept) = game.concept.as_deref().or(word.concept.as_deref()) else {
                out.push(diag(p, rel, line, format!("{}: a word of the game has no concept", word.lemma)));
                continue;
            };
            let name = format!("{} ({concept})", word.lemma);
            if let (Some(own), Some(named)) = (&word.concept, &game.concept) {
                if own == named {
                    out.push(diag(p, rel, line, format!("{name}: the concept of the game repeats the concept of the row")));
                } else if legend.english.get(own) != Some(named) {
                    out.push(diag(p, rel, line, format!("{name}: names another concept than its row ({own})")));
                }
            }
            let (wanted, kind) = match word.cat {
                Cat::Noun => (2, "noun"),
                Cat::Verb => (5, "verb"),
                _ => {
                    out.push(diag(p, rel, line, format!("{name}: a word of the game is a noun or a verb")));
                    continue;
                }
            };
            if let Some(first) = orders.insert(game.order, word.lemma.as_str()) {
                out.push(diag(p, rel, line, format!("{name}: order {} is also the order of {first}", game.order)));
            }
            if !is_name(concept) {
                out.push(diag(p, rel, line, format!("{name}: {concept:?} is not the name of a concept")));
            }
            if let Some(gen) = &game.gen {
                if !concepts.contains(gen.as_str()) {
                    out.push(diag(p, rel, line, format!("{name}: gen {gen} is not the concept of a word of the game")));
                }
            }
            if !game.forms.is_empty() && game.forms.len() != wanted {
                out.push(diag(p, rel, line, format!("{name}: a {kind} has {wanted} forms, not {}", game.forms.len())));
            }
            if game.forms.iter().chain(&game.alt).chain(&game.alt_pl).any(|form| form.is_empty()) {
                out.push(diag(p, rel, line, format!("{name}: a form is empty")));
            }
        }
    }
}

/// A concept of the game is written as a Rust name: an upper case letter, then letters and digits.
fn is_name(text: &str) -> bool {
    text.bytes().next().is_some_and(|b| b.is_ascii_uppercase()) && text.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
#[path = "game_tests.rs"]
mod tests;
