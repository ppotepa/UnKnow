//! A slip of the hand is read (decision 374): a line the reader could not read whole, with a word nobody knows, is read once
//! more with that word written as a known form one slip away. The candidates are made from the typed word (a letter dropped,
//! added or swapped, then a letter changed) and each is looked up in the sorted form index, so the lexicon is never scanned.
//! The reader and the meaning choose among them; the word read is kept as a mark and never said back.

use std::cell::{Cell, OnceCell, RefCell};

use super::*;
use crate::kept::{kept, Store};
use crate::english::morph::index::{span, FORM_INDEX};
use crate::english::peel::{Mark, Sort};

/// The most words of a line tried, and the most candidates of a rank for one word.
const MAX_WORDS: usize = 2;
const MAX_CANDIDATES: usize = 8;
/// The shortest known form that a slip is respelled to.
const MIN_FORM: usize = 4;
/// The shortest word taken for a slip.
const MIN_WORD: usize = 3;
/// The shortest word in which one changed letter is taken for a slip.
const MIN_CHANGED: usize = 5;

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
        || literal(low)
}

/// Whether a reader matches the word literally: every grammar the package compiles (the chart, the family questions, the
/// turns, the compositions) and the rows of the paraphrase classes. Such a word is known, whatever the lexicon says.
fn literal(low: &str) -> bool {
    let e = super::super::dialogue::grammar_has_word;
    super::super::graph::grammar_has_word(low)
        || super::super::questions::grammar_has_word(low)
        || e(low)
        || super::super::composition::grammar_has_word(low)
        || super::super::intents::has_word(low)
}

/// Whether a form, or a name the listener can place (the two who talk, a name told in the talk), knows the word.
fn known(word: &str, cx: &LanguageContext) -> bool {
    let low = word.to_lowercase();
    let told = cx.referents.iter().filter_map(|r| r.name.as_deref()).chain(cx.mentions.iter().filter_map(|m| m.name.as_deref()));
    // a name is a name in any case, and so is each word of it: it is never a slip
    is_form(&low) || super::names_in_reach(cx).into_iter().chain(told.flat_map(str::split_whitespace)).any(|n| n.to_lowercase() == low)
}

/// Whether the spelling is a known form of four letters or more.
fn form(spelling: &str) -> bool {
    spelling.chars().count() >= MIN_FORM && is_form(spelling)
}

thread_local! {
    /// The ranks of the words tried in a reading, by the number of the call and the word.
    static RANKS: RefCell<Store<(u64, String), [Vec<String>; 2]>> = const { RefCell::new(Store::new(256)) };
}

/// The ranks of `typed`, made once in a call: each asks the lexicon, the world's words and every grammar about some
/// hundreds of spellings, and none of those changes during a reading.
fn ranks(typed: &str) -> [Vec<String>; 2] {
    let Some(call) = super::call::number() else { return ranked(typed) };
    kept(&RANKS, &(call, typed.to_string()), || ranked(typed))
}

/// The known forms one slip from `typed`: first those with a letter dropped, added or two neighbours swapped, then those with a
/// letter changed. Each rank is in the order of the index, and holds at most [`MAX_CANDIDATES`].
fn ranked(typed: &str) -> [Vec<String>; 2] {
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
        // a first letter is never a slip, and a short word with one other letter is another word
        if at > 0 && n >= MIN_CHANGED {
            for c in 'a'..='z' {
                if c != rest[at] {
                    let mut v = rest.clone();
                    v[at] = c;
                    changed.push(put(v));
                }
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

/// The most readings of candidate lines one line may cost, over all its words and both ranks of each (a rank holds at most
/// [`MAX_CANDIDATES`]): the budget of a line of several words nobody knows.
pub(super) const MAX_READINGS: u32 = 24;

thread_local! {
    /// The readings left to the line being tried; none outside a try, where a reading of a candidate reaches no second try.
    static LEFT: Cell<Option<u32>> = const { Cell::new(None) };
    /// The readings the last try used.
    static USED: Cell<u32> = const { Cell::new(0) };
}

/// Whether a try is open: every reading of a candidate is counted against its budget.
pub(super) fn trying() -> bool {
    LEFT.with(Cell::get).is_some()
}

/// The readings of candidate lines the last try of this thread used.
/// The reading of the line with its slip mended, standing for the line as typed.
fn mended(text: &str, target: &Word<'_>, (word, mut a): (String, Analysis)) -> Analysis {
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
    a
}

#[cfg(test)]
pub(super) fn last_readings() -> u32 {
    USED.with(Cell::get)
}

/// The line read as typed except for its slips, in the order of the reader: a respelling that makes the line read whole, with
/// one best candidate, comes first; a line with no such respelling goes on to the readers after this one, and a word they
/// find to be a thing nobody knows is that unknown thing (the town's own words of "I don't have maps").
/// The reading of a candidate never reaches this function again, and one line costs at most [`MAX_READINGS`] readings.
pub(super) fn slip(text: &str, direct: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    if LEFT.with(Cell::get).is_some() {
        return None;
    }
    LEFT.with(|l| l.set(Some(MAX_READINGS)));
    let found = go(text, direct, cx);
    USED.with(|u| u.set(MAX_READINGS - LEFT.with(Cell::get).unwrap_or(0)));
    LEFT.with(|l| l.set(None));
    found
}

/// The reading of a candidate line, or none when the line has used its readings.
fn read_candidate(line: &str, cx: &LanguageContext) -> Option<Analysis> {
    let left = LEFT.with(Cell::get)?;
    if left == 0 {
        return None;
    }
    LEFT.with(|l| l.set(Some(left - 1)));
    Some(read_line(line, cx).0)
}

/// Whether a capitalised first word that the reader took for a name is no name: the line says it is a thing that is no person
/// ("Wher is the forge?"), which a name cannot be. A statement about a person ("Whit is my brother.") has no such clash.
fn name_clashes(direct: &Analysis, word: &str) -> bool {
    let Some(c) = direct.readings.first().and_then(|r| r.utt.content.as_ref()) else { return false };
    matches!(&c.agent, Arg::Name(n) if n.eq_ignore_ascii_case(word))
        && [&c.thing, &c.patient].iter().any(|a| matches!(a, Arg::Thing { concept, .. } if !lex::is_person(*concept)))
}

/// Whether the line opens with a slip that was read as a name no thing of the line can be ("Wher is the forge?"): the
/// word is unknown, a known form is one slip away, and the reading is left to [`slip`].
pub(super) fn opens_with_slip(text: &str, read: &Analysis, cx: &LanguageContext) -> bool {
    let Some(first) = words(text).into_iter().next().filter(|w| w.span.0 == 0 && w.text.chars().count() >= MIN_WORD) else { return false };
    name_clashes(read, first.text) && !known(first.text, cx) && ranks(first.text).iter().any(|r| !r.is_empty())
}

/// Whether the line asks what the word itself is ("What is a lair?"): a word asked about is never respelled.
fn asked_about(direct: &Analysis, target: &Word<'_>) -> bool {
    let flagged = direct.unknown.iter().any(|&(s, e)| s <= target.span.0 && target.span.1 <= e);
    flagged && direct.readings.first().is_some_and(|r| r.utt.act == Act::AskWh(Wh::What)
        && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && [&c.agent, &c.thing].into_iter().any(|x| *x == Arg::Unknown)))
}

/// The line with its words of a slip read as the known forms they are one slip from, or none: no word of it is a slip, or the
/// candidates of the first rank that reads give readings that differ in meaning.
/// The analysis stands for the line as typed; each respelled word is a [`Kind::Slip`] mark with its span and the word read.
fn go(text: &str, direct: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    // a word said alone is a name or a word asked about, with nothing around it to tell a slip by
    if text.split_whitespace().nth(1).is_none() {
        return None;
    }
    // A line that reads whole is respelled only where its first word is a capitalised word nobody knows that the reader took
    // for a name, and the line makes that name a thing that is no person ("Wher is the forge?"): that word alone is tried, and
    // only to a reading that asks with a question word.
    let named = whole(direct);
    let first_letter = text.char_indices().find(|(_, c)| c.is_alphabetic()).map(|(i, _)| i);
    // A line that flags no word is respelled past its first word only where one word of it is strange: a line of words nobody knows
    // ("zork blat quux.") is no line of slips.
    // Asked only where it decides something: it looks every word of the line up.
    let strange = OnceCell::new();
    let one_strange = || *strange.get_or_init(|| words(text).iter().filter(|w| !known(w.text, cx)).count() == 1);
    let slips: Vec<Word<'_>> = words(text)
        .into_iter()
        .filter(|w| {
            let inner_capital = w.text.chars().enumerate().any(|(i, c)| c.is_uppercase() && (i > 0 || Some(w.span.0) != first_letter));
            let opens = Some(w.span.0) == first_letter;
            // a line the reader cannot read whole may hold a word it neither flags as unknown nor reads as a name ("Waht do you sell?",
            // "I am lokking for work.")
            let wanted = if named { opens && name_clashes(direct, w.text) } else { direct.unknown.iter().any(|&(s, e)| s <= w.span.0 && w.span.1 <= e) || (direct.unknown.is_empty() && (opens || one_strange())) };
            w.text.chars().count() >= MIN_WORD && !inner_capital && wanted && !known(w.text, cx)
        })
        .take(MAX_WORDS)
        .collect();
    let target = slips.first()?;
    if asked_about(direct, target) {
        return None;
    }
    for rank in ranks(target.text) {
        let mut found: Vec<(String, Analysis)> = Vec::new();
        for cand in rank {
            let line = format!("{}{}{}", &text[..target.span.0], cand, &text[target.span.1..]);
            let Some(a) = read_candidate(&line, cx) else { break };
            if named && !(whole(&a) && a.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskWh(_)))) {
                continue;
            }
            if whole(&a) {
                found.push((cand, a));
            } else if slips.len() > 1 && !named {
                // the other word of the line may be a slip too: the same try on the line with this word mended
                if let Some(a) = go(&line, &a, cx).filter(whole) {
                    found.push((cand, a));
                }
            }
        }
        let Some((word, a)) = found.first().cloned() else { continue };
        let meaning = |a: &Analysis| a.readings.first().map(|r| format!("{:?}", r.utt));
        if found.iter().any(|(_, b)| meaning(b) != meaning(&a)) {
            // the rows read more lines than the older reader: where the forms differ, its word on which is a line is taken
            let line = |w: &str| format!("{}{w}{}", &text[..target.span.0], &text[target.span.1..]);
            found.retain(|(w, _)| whole(&analyze_plain(&line(w), cx)));
            match found.first().cloned() {
                Some(first) if found.iter().all(|(_, b)| meaning(b) == meaning(&first.1)) => return Some(mended(text, target, first)),
                _ => return None,
            }
        }
        return Some(mended(text, target, (word, a)));
    }
    None
}

#[cfg(test)]
#[path = "respell_tests.rs"]
mod tests;
