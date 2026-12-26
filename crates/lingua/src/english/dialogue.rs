//! Context-sensitive dialogue forms. The caller supplies any conversational referents.

use super::{graph::{self, classes::{classify, Word}}, lexicon, token::tokenize, Act, Concept};
use crate::mcl::legend::{self, Class};
use crate::mcl::Aspect;
use crate::mcl::Message;
use grammar::{Grammar, Parse};
use std::cell::Cell;
use std::sync::OnceLock;

mod loaded;
mod meaning;
mod recipes;
mod supply;
pub(in crate::english) use supply::supplied;
use self::meaning::meaning;
pub(super) use self::loaded::{install, is_loaded, prepare};
pub(super) use self::recipes::turns_with_recipes;

thread_local! {
    /// Whether this thread's dialogue read gives the message of a recipe beside the form (on by default).
    static MESSAGES: Cell<bool> = const { Cell::new(true) };
}

/// The switch of this thread: with it on, [`meant`] gives each candidate the message of its recipe
/// (`turns-meaning.txt` of the package) and the graph reader takes the dialogue's own reading
/// (`graph::bind::dialogue_read`). The forms are the same either way.
pub fn set_message(on: bool) {
    MESSAGES.with(|m| m.set(on));
}

/// Whether the dialogue read gives messages (it does, by default).
pub fn message_on() -> bool {
    MESSAGES.with(|m| m.get())
}

pub use crate::asked::{Alias, Condition, Detail, Form, Goods, Held, Hours, Kin, Notice, Payment, Personal, Residence, Route, Story, Work};

impl Alias {
    pub fn surface(self) -> &'static str {
        match self {
            Self::Detail(detail) => detail.question(),
            Self::PreviousAnswer => "What did you say?",
            Self::Thanks => "Thank you.",
            Self::Tired => "Are you tired?",
            Self::Help => "Who needs help?",
            Self::Clock => "What time is it?",
            Self::Calendar => "What day is it?",
        }
    }
}

impl Detail {
    pub fn word(self) -> &'static str {
        match self {
            Self::Name => "name", Self::Age => "age",
            Self::Profession => "profession", Self::Occupation => "occupation",
        }
    }

    pub fn question(self) -> &'static str {
        match self {
            Self::Name => "What is your name?",
            Self::Age => "How old are you?",
            Self::Profession | Self::Occupation => "What is your profession?",
        }
    }
}

pub use crate::turn_parts::Candidate;

/// The dialogue grammar as the build writes it: the package emits it as one text (`turns.txt`), so there is one part.
pub(crate) const TURNS_TEXT: [&str; 1] = [include_str!(concat!(env!("OUT_DIR"), "/en/turns.txt"))];

/// The dialogue grammar this thread reads with: the one [`pack::load`](super::pack::load) gave, else the compiled-in one.
pub(super) fn grammar() -> &'static Grammar {
    if let Some(loaded) = loaded::get() {
        return loaded.grammar();
    }
    static TURNS: OnceLock<Grammar> = OnceLock::new();
    TURNS.get_or_init(|| Grammar::compile(&TURNS_TEXT.concat())
        .expect("checked English dialogue grammar"))
}

/// Whether the dialogue grammar is itself written with the word.
pub(super) fn grammar_has_word(word: &str) -> bool {
    grammar().has_literal(word)
}

/// Parse a whole addressed turn. A quoted or coordinated sentence cannot
/// masquerade as an invitation or commitment when punctuation is discarded.
pub fn candidates(text: &str) -> Vec<Candidate> {
    let Some((words, unfinished)) = prepared(text) else { return Vec::new() };
    candidates_of(&words, unfinished)
}

/// [`candidates`], each with the message of its construction's recipe: none for a construction with no recipe, a tree that
/// is not its shape, or the switch off ([`set_message`]). The forms are those of `candidates`.
pub fn meant(text: &str) -> Vec<(Candidate, Option<Message>)> {
    let Some((words, unfinished)) = prepared(text) else { return Vec::new() };
    let g = grammar();
    let parses = graph::parse_noted(g, &words, &graph::tokens(g, &words)).outcome.parses;
    meant_from_parses(g, &words, parses, unfinished, Some(text))
}

/// The words of a whole addressed turn, and whether it trails off; none for a line that is not one turn or is too long.
fn prepared(text: &str) -> Option<(Vec<Word>, bool)> {
    let text = text.trim();
    let unfinished = text.strip_suffix("...").or_else(|| text.strip_suffix('…'));
    let line = unfinished.unwrap_or(text);
    let words = classify(line);
    if words.len() > graph::MAX_WORDS + 1 || !single_turn(line, &words) {
        return None;
    }
    Some((words, unfinished.is_some()))
}

pub(super) fn candidates_of(words: &[Word], unfinished: bool) -> Vec<Candidate> {
    let g = grammar();
    let parses = graph::parse_noted(g, words, &graph::tokens(g, words)).outcome.parses;
    candidates_from_parses(g, words, parses, unfinished)
}

pub(super) fn child_candidates(words: &[Word]) -> Option<Vec<Candidate>> {
    let g = grammar();
    let alternatives = graph::alternatives_noted(g, words, &graph::tokens(g, words));
    (!alternatives.incomplete).then(|| candidates_from_parses(g, words, alternatives.parses, false))
}

fn candidates_from_parses(g: &Grammar, words: &[Word], parses: Vec<Parse>, unfinished: bool) -> Vec<Candidate> {
    meant_from_parses(g, words, parses, unfinished, None).into_iter().map(|(candidate, _)| candidate).collect()
}

fn meant_from_parses(g: &Grammar, words: &[Word], parses: Vec<Parse>, unfinished: bool, source: Option<&str>) -> Vec<(Candidate, Option<Message>)> {
    parses.into_iter().enumerate().filter_map(|(index, parse)| {
        let spec = &g.constructions()[parse.construction].means;
        if unfinished && spec != "rephrase" {
            if let Some(text) = source {
                let end = text.trim_end().len();
                let start = text.len() - text.trim_start().len();
                // Both spellings recognized by prepared occupy three bytes.
                crate::diagnostics::reject(text, "dialogue", index, (start, end), "unfinished", (end - 3, end));
            }
            return None;
        }
        let (form, message) = meaning(spec, &parse, words)?;
        Some((Candidate { form, parse }, message))
    }).collect()
}

pub(super) fn single_turn(text: &str, words: &[Word]) -> bool {
    let mut end = 0;
    for w in words {
        let (s, e) = w.span;
        // Expanded contractions share a source span.
        if s >= end && !text[end..s].chars().all(|c| c.is_whitespace() || c == ',') {
            return false;
        }
        end = e;
    }
    text[end..].chars().all(char::is_whitespace)
}

pub fn construction(text: &str) -> Option<Form> {
    choose(candidates(text)).map(|c| c.form)
}

/// One unknown word, precisely at a predicted slot. Reparse each possible
/// extension so a word expected by a different path cannot license a repair.
pub fn suggest(text: &str, span: (usize, usize)) -> Option<Detail> {
    let words = classify(text);
    let [prefix @ .., w, end] = words.as_slice() else { return None };
    if w.span != span || !graph::classes::has(end, "END") || words.len() > graph::MAX_WORDS + 1
        || !single_turn(text, &words) { return None; }
    let g = grammar();
    // A search cut short by the budget gives no suggestion.
    let found = graph::parse_noted(g, prefix, &graph::tokens(g, prefix));
    if found.cause.is_some() { return None; }
    let chart = found.outcome;
    if chart.furthest != prefix.len() || !chart.open.iter().any(|o| o.label.as_deref() == Some("detail")) {
        return None;
    }
    let mut found = None;
    for symbol in chart.expected {
        let Some(word) = symbol.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else { continue };
        if !graph::near(&w.text, word) { continue; }
        let fixed = format!("{}{word}{}", text.get(..span.0)?, text.get(span.1..)?);
        if let Some(Form::Detail(d)) = construction(&fixed) {
            if found.replace(d).is_some() { return None; }
        }
    }
    found
}

/// Equivalent paths in an optional subgraph agree. File order cannot
/// turn equally supported but incompatible readings into a commitment.
pub fn choose(candidates: Vec<Candidate>) -> Option<Candidate> {
    let mut candidates = candidates.into_iter();
    let best = candidates.next()?;
    let tie = candidates.take_while(|c| c.parse.penalty == best.parse.penalty).any(|c| c.form != best.form);
    (!tie).then_some(best)
}

/// Open paths after a prefix. A partial construction is never a full reading.
pub fn expect(prefix: &str) -> Vec<String> {
    let mut words = classify(prefix);
    if words.last().is_some_and(|w| w.text.is_empty()) { words.pop(); }
    if words.is_empty() || words.len() > graph::MAX_WORDS || !single_turn(prefix, &words) {
        return Vec::new();
    }
    let g = grammar();
    // A search cut short by the budget gives no open paths.
    let found = graph::parse_noted(g, &words, &graph::tokens(g, &words));
    if found.cause.is_some() { return Vec::new(); }
    let chart = found.outcome;
    if chart.furthest != words.len() { return Vec::new(); }
    let mut slots: Vec<_> = chart.open.iter().map(|o| {
        let name = &g.constructions()[o.construction].name;
        match &o.label {
            Some(role) => format!("{name}.{role}={}", o.slot_sym),
            None => format!("{name}={}", o.slot_sym),
        }
    }).collect();
    slots.sort_unstable();
    slots.dedup();
    slots
}

/// Whether a past question is about the speaker's own earlier act of asking.
/// This recognises a shape for which a more precise reader may still abstain.
pub fn personal_ask(text: &str) -> bool {
    let text = text.trim();
    let body = text.strip_suffix('?').unwrap_or(text);
    if !body.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '\'' | '’' | '-' | ':')) {
        return false;
    }
    let tokens = tokenize(body);
    let words: Vec<_> = tokens.iter().map(|tok| tok.t.as_str()).collect();
    let tail = match words.as_slice() {
        ["what" | "when", "did", "i", "ask", tail @ ..]
        | ["what" | "when", "did", "i", "last", "ask", tail @ ..]
        | ["what" | "when", "have", "i", "asked", tail @ ..]
        | ["did", "i", "ask", tail @ ..]
        | ["did", "i", "last", "ask", tail @ ..]
        | ["have", "i", "asked", tail @ ..] => tail,
        _ => return false,
    };
    // This guard only prevents an unresolved question becoming a request.
    // Leave coordinated questions and reported clauses to their own reader.
    !tail.iter().any(|w| matches!(*w, "but" | "if" | "whether" | "did" | "do" | "does" | "was" | "were" | "is" | "are"))
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod meaning_tests;
