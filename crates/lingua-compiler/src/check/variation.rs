//! The checks of the wording a speaker varies: each synonym says the same concept as its primary word, and the
//! lists keep the sizes that the random draws of a speaker's idiom were made over.

use super::{at_least_one, diag, text_of};
use crate::diag::Cursor;
use crate::schema::{Cat, Wording};
use crate::{Diag, Legend, Package};
use std::collections::BTreeMap;

/// The wordings of an idiom, in the order of `Idiom`: opener, yes, no, thanks, farewell, hedge. A speaker's idiom is
/// drawn over these sizes (`town::idiolect`), so a change of one is a change of the game and is made here on purpose.
pub(crate) const RECORDED_IDIOM_SIZES: [usize; 6] = [5, 5, 5, 5, 6, 2];

/// The lists of the lexicon that the idiom reads for yes, no, thanks and farewell, in the order of `Idiom`.
const IDIOM_LISTS: [&str; 4] = ["VOICE_YES", "VOICE_NO", "VOICE_THANKS", "VOICE_FAREWELLS"];

/// How many wordings each place of an idiom has, from the lists of the package; the name of a list that no file gives
/// is the error.
pub(crate) fn idiom_sizes(p: &Package, w: &Wording) -> Result<[usize; 6], String> {
    let mut sizes = [w.openers.len(), 0, 0, 0, 0, w.hedges.len()];
    for (slot, name) in IDIOM_LISTS.iter().enumerate() {
        let found = p.lists.iter().flat_map(|(_, lists)| &lists.words).find(|list| list.name == *name);
        match found {
            Some(list) => sizes[slot + 1] = list.words.len(),
            None => return Err(format!("the idiom reads the list {name}, which no file gives")),
        }
    }
    Ok(sizes)
}

pub(super) fn check(p: &Package, legend: &Legend, out: &mut Vec<Diag>) {
    let Some((rel, wording)) = &p.variation else { return };
    let mut cursor = Cursor::new(text_of(p, rel));

    let line = at_least_one(cursor.next_raw("greetings:"));
    if wording.greetings.iter().any(String::is_empty) {
        out.push(diag(p, rel, line, "a greeting is empty".to_string()));
    }
    let line = at_least_one(cursor.next_raw("openers:"));
    if wording.openers.first().is_none_or(|first| !first.is_empty()) || wording.openers[1..].iter().any(String::is_empty) {
        out.push(diag(p, rel, line, "the first opener is empty (no filler) and the others are words".to_string()));
    }
    let line = at_least_one(cursor.next_raw("hedges:"));
    match idiom_sizes(p, wording) {
        Ok(sizes) if sizes == RECORDED_IDIOM_SIZES => {}
        Ok(sizes) => out.push(diag(
            p,
            rel,
            line,
            format!("the wordings of an idiom number {sizes:?}, recorded as {RECORDED_IDIOM_SIZES:?}: a speaker's idiom is drawn over them"),
        )),
        Err(message) => out.push(diag(p, rel, line, message)),
    }

    // The concept of each noun of the lexicon (a noun with two rows keeps the first that has a concept).
    let mut nouns: BTreeMap<&str, &str> = BTreeMap::new();
    for (_, part) in &p.lexicon {
        for word in part.words.iter().filter(|w| w.cat == Cat::Noun) {
            if let Some(concept) = &word.concept {
                nouns.entry(word.lemma.as_str()).or_insert(concept.as_str());
            }
        }
    }
    let line = at_least_one(cursor.next_raw("item_synonyms:"));
    for row in &wording.item_synonyms {
        let at = at_least_one(cursor.next(Some("concept"), &row.concept)).max(line);
        if legend.index(&row.concept).is_none() {
            out.push(diag(p, rel, at, format!("item synonym: unknown concept {}", row.concept)));
        }
        for word in [&row.lemma, &row.word] {
            if nouns.get(word.as_str()) != Some(&row.concept.as_str()) {
                out.push(diag(p, rel, at, format!("item synonym: {word} is not a noun of the lexicon with the concept {}", row.concept)));
            }
        }
    }
    cursor.next_raw("safe_synonyms:");
    for row in &wording.safe_synonyms {
        let primary = row.primary.as_str();
        let at = at_least_one(cursor.next(None, &row.primary));
        if row.alternatives.is_empty() {
            out.push(diag(p, rel, at, format!("safe synonym {primary}: no alternative is given")));
        }
        let a = nouns.get(primary);
        for alt in &row.alternatives {
            let b = nouns.get(alt.as_str());
            if a.is_none() || a != b {
                out.push(diag(p, rel, at, format!("safe synonym {primary} / {alt}: both must be nouns of the lexicon with one concept (found {a:?} and {b:?})")));
            }
        }
    }
}

#[cfg(test)]
#[path = "variation_tests.rs"]
mod tests;
