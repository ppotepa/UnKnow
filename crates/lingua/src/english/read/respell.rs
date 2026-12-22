//! A slip of the hand is read (decision 374): a line the reader could not read whole, with a word nobody knows, is read once
//! more with that word written as a known form one slip away. The candidates are made from the typed word (a letter dropped,
//! added or swapped, then a letter changed) and each is looked up in the sorted form index, so the lexicon is never scanned.
//! The reader and the meaning choose among them; the word read is kept as a mark and never said back.

use std::cell::Cell;

use super::*;
use crate::english::morph::index::{span, FORM_INDEX};
use crate::english::peel::{Mark, Sort};

thread_local! {
    static OFF: Cell<bool> = const { Cell::new(false) };
}

/// The switch of this layer (this thread): on by default. A test of the older repair, which asks about a word the reader could
/// not read, turns it off so that the word stays unread.
pub fn set_respell(on: bool) {
    OFF.with(|c| c.set(!on));
}

/// The most words of a line tried, and the most candidates of a rank for one word.
const MAX_WORDS: usize = 2;
const MAX_CANDIDATES: usize = 8;
/// The shortest known form that a slip is respelled to.
const MIN_FORM: usize = 4;
/// The shortest word taken for a slip.
const MIN_WORD: usize = 3;

/// A word of the line: its bytes and its text.
struct Word<'t> {
    span: (usize, usize),
    text: &'t str,
}

/// Puts the word of `text` between two bytes in `out` when it is of letters only and no part of a longer token.
fn flush<'t>(text: &'t str, from: usize, to: usize, out: &mut Vec<Word<'t>>) {
    let w = &text[from..to];
    let edge = |at: usize, back: bool| {
        let c = if back { text[..at].chars().next_back() } else { text[at..].chars().next() };
        c.is_some_and(|c| c.is_alphanumeric() || matches!(c, '\'' | '\u{2019}' | '-'))
    };
    if w.chars().all(char::is_alphabetic) && !edge(from, true) && !edge(to, false) {
        out.push(Word { span: (from, to), text: w });
    }
}

/// The words of letters only: a digit, an apostrophe or a hyphen in a word leaves it out.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        let part = c.is_alphanumeric() || matches!(c, '\'' | '\u{2019}' | '-');
        match (part, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                flush(text, s, i, &mut out);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        flush(text, s, text.len(), &mut out);
    }
    out
}

/// Whether the spelling is a form the reader knows: the lexicon's forms, its function words or a word of the world's files.
fn is_form(low: &str) -> bool {
    let hit = lex::lookup(low);
    !span(FORM_INDEX, low, |r| r.0).is_empty()
        || hit.noun.is_some()
        || hit.verb.is_some()
        || lex::is_function(low)
        || !worldgraph::graph().words.find(low).is_empty()
        || super::super::composition::grammar_has_word(low)
}

/// Whether a form, or a name the listener can place, knows the word.
fn known(word: &str, cx: &LanguageContext) -> bool {
    let low = word.to_lowercase();
    is_form(&low) || super::names_in_reach(cx).iter().any(|n| n.to_lowercase() == low)
}

/// Whether the spelling is a known form of four letters or more.
fn form(spelling: &str) -> bool {
    spelling.chars().count() >= MIN_FORM && is_form(spelling)
}

/// The known forms one slip from `typed`: first those with a letter dropped, added or two neighbours swapped, then those with a
/// letter changed. Each rank is in the order of the index, and holds at most [`MAX_CANDIDATES`].
fn ranks(typed: &str) -> [Vec<String>; 2] {
    let letters: Vec<char> = typed.chars().collect();
    let (first, rest) = (letters.first().is_some_and(|c| c.is_uppercase()), typed.to_lowercase().chars().collect::<Vec<_>>());
    let n = rest.len();
    let put = |v: Vec<char>| v.into_iter().collect::<String>();
    let mut dropped_added_swapped = Vec::new();
    let mut changed = Vec::new();
    for at in 0..=n {
        for c in 'a'..='z' {
            let mut v = rest.clone();
            v.insert(at, c);
            dropped_added_swapped.push(put(v));
        }
    }
    for at in 0..n {
        let mut v = rest.clone();
        v.remove(at);
        dropped_added_swapped.push(put(v));
        for c in 'a'..='z' {
            if c != rest[at] {
                let mut v = rest.clone();
                v[at] = c;
                changed.push(put(v));
            }
        }
    }
    for at in 0..n.saturating_sub(1) {
        if rest[at] != rest[at + 1] {
            let mut v = rest.clone();
            v.swap(at, at + 1);
            dropped_added_swapped.push(put(v));
        }
    }
    let keep = |mut c: Vec<String>| {
        c.sort();
        c.dedup();
        c.retain(|s| *s != typed.to_lowercase() && form(s));
        c.truncate(MAX_CANDIDATES);
        c.into_iter()
            .map(|s| if first { s.chars().enumerate().map(|(i, c)| if i == 0 { c.to_uppercase().next().unwrap_or(c) } else { c }).collect() } else { s })
            .collect::<Vec<String>>()
    };
    [keep(dropped_added_swapped), keep(changed)]
}

/// The line read whole by a reader, as a reading that a deed may rest on.
fn whole(a: &Analysis) -> bool {
    clean(a) && a.readings.first().is_some_and(|r| r.confidence >= 50)
}

/// The line with its words of a slip read as the known forms they are one slip from, or none: the line reads whole as typed,
/// no word of it is a slip, or the candidates of the first rank that reads give readings that differ in meaning.
/// The analysis stands for the line as typed; each respelled word is a [`Kind::Slip`] mark with its span and the word read.
pub(super) fn slip(text: &str, direct: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    // A line that reads whole is not respelled, but for one that opens with a capitalised word nobody knows: the reader takes it for
    // a name ("Wher is the forge?"), and a name does not open a question word's place. Only that word is tried, and only to a
    // reading that asks with a question word.
    if OFF.with(Cell::get) {
        return None;
    }
    let named = whole(direct);
    let first_letter = text.char_indices().find(|(_, c)| c.is_alphabetic()).map(|(i, _)| i);
    let slips: Vec<Word<'_>> = words(text)
        .into_iter()
        .filter(|w| {
            let inner_capital = w.text.chars().enumerate().any(|(i, c)| c.is_uppercase() && (i > 0 || Some(w.span.0) != first_letter));
            w.text.chars().count() >= MIN_WORD && !inner_capital && (named || direct.unknown.contains(&w.span)) && !known(w.text, cx)
        })
        .take(MAX_WORDS)
        .collect();
    let slips = if named { slips.into_iter().filter(|w| Some(w.span.0) == first_letter).collect() } else { slips };
    let target = slips.first()?;
    for rank in ranks(target.text) {
        let mut found: Vec<(String, Analysis)> = Vec::new();
        for cand in rank {
            let line = format!("{}{}{}", &text[..target.span.0], cand, &text[target.span.1..]);
            let (a, _) = read_line(&line, cx);
            if named && !(whole(&a) && a.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskWh(_)))) {
                continue;
            }
            if whole(&a) {
                found.push((cand, a));
            } else if slips.len() > 1 && !named {
                // the other word of the line may be a slip too: the same try on the line with this word mended
                if let Some(a) = slip(&line, &a, cx).filter(whole) {
                    found.push((cand, a));
                }
            }
        }
        let Some((word, mut a)) = found.first().cloned() else { continue };
        let meaning = |a: &Analysis| a.readings.first().map(|r| format!("{:?}", r.utt));
        if found.iter().any(|(_, b)| meaning(b) != meaning(&a)) {
            return None;
        }
        // the places of the line as typed: what the reading marked after the word moves by the change of its length
        let delta = word.len() as isize - (target.span.1 - target.span.0) as isize;
        for m in &mut a.marks {
            if m.span.0 >= target.span.1 {
                m.span = ((m.span.0 as isize - delta) as usize, (m.span.1 as isize - delta) as usize);
            }
        }
        stand_for(text, &mut a);
        a.marks.push(Mark { kind: Kind::Slip, text: word, span: target.span, grade: None, sort: Sort::Filler });
        a.marks.sort_by_key(|m| m.span);
        return Some(a);
    }
    None
}

#[cfg(test)]
#[path = "respell_tests.rs"]
mod tests;
