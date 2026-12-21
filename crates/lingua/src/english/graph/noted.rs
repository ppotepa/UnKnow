//! The searches of the chart under this thread's budget (and, inside a turn, under the turn's one account), each
//! noting a cut search for the watch. The reader is `graph/mod.rs`.

use grammar::{ExpectationSearch, Grammar, ParseAlternatives, Searched, Token};

use super::classes::Word;
use super::search::{budget, note, spend, Note};
use super::{said_of, tokens};

/// The first-only parse of a line under this thread's budget. A search that was cut is noted and gives no parses.
pub(super) fn run(g: &Grammar, text: &str, words: &[Word]) -> Searched {
    let found = g.parse_searched(&tokens(g, words), &budget());
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: text.to_string(), cause, work: found.work });
    }
    found
}

/// Every minimum-cost derivation of a line under this thread's budget; a search that was cut is noted.
pub(super) fn run_alternatives(g: &Grammar, text: &str, words: &[Word]) -> ParseAlternatives {
    let found = g.parse_alternatives_within(&tokens(g, words), &budget());
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: text.to_string(), cause, work: found.work });
    }
    found
}

/// The words of a line as written, without the end of the line: the line a note gives when the caller holds words
/// and no text.
fn words_line(words: &[Word]) -> String {
    said_of(words).join(" ")
}

/// The first-only parse of a line's tokens under this thread's budget, for a caller that holds words and their tokens
/// (the composition and dialogue readers). A search that was cut is noted, and its outcome has no parses, as
/// `Grammar::parse` gives it: the caller reads `cause` when it must give no answer of its own.
pub(in crate::english) fn parse_noted(g: &Grammar, words: &[Word], tokens: &[Token]) -> Searched {
    let found = g.parse_searched(tokens, &budget());
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: words_line(words), cause, work: found.work });
    }
    found
}

/// The expectation search of a line's tokens under this thread's budget, for the composition reader. A chart that
/// was cut is noted as `parse_noted` notes a cut parse; `exhausted` then tells the caller to give no expectation.
pub(in crate::english) fn expectation_noted(g: &Grammar, words: &[Word], tokens: &[Token]) -> ExpectationSearch {
    let found = g.expectation_search_within(tokens, &budget());
    spend(found.work, found.exhausted);
    if let Some(cause) = found.exhausted {
        note(Note::Incomplete { line: words_line(words), cause, work: found.work });
    }
    found
}

/// Every minimum-cost derivation of a line's tokens under this thread's budget; a search that was cut is noted, and
/// `incomplete` says so to the caller, as `Grammar::parse_alternatives` does.
pub(in crate::english) fn alternatives_noted(g: &Grammar, words: &[Word], tokens: &[Token]) -> ParseAlternatives {
    let found = g.parse_alternatives_within(tokens, &budget());
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: words_line(words), cause, work: found.work });
    }
    found
}
