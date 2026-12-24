//! The searches of the chart under this thread's budget (and, inside a turn, under the turn's one account), each
//! noting a cut search for the watch. The readers of one line ask the chart for the same words again and again, and so do
//! the listeners of one line: what a search found is kept for the last few lines, with the work it did, so an answer from
//! memory debits the account of the turn as the search itself did. The reader is `graph/mod.rs`.

use std::cell::RefCell;
use std::collections::VecDeque;

use grammar::{Exhausted, ExpectationSearch, Grammar, ParseAlternatives, SearchBudget, SearchWork, Searched, Token};

use super::classes::Word;
use super::search::{budget, note, spend, Note};
use super::{said_of, tokens};

/// How many searches of each kind a thread keeps.
const KEPT: usize = 48;

/// The last searches, the newest last: the grammar ([`Grammar::print`]) and the words asked, with what was found.
type Memory<T> = RefCell<VecDeque<(u64, Vec<Token>, T)>>;

/// The result of a search: what it cost, and why it stopped if it did.
trait Found: Clone {
    fn cost(&self) -> (SearchWork, Option<Exhausted>);
}

impl Found for Searched {
    fn cost(&self) -> (SearchWork, Option<Exhausted>) {
        (self.work, self.cause)
    }
}

impl Found for ParseAlternatives {
    fn cost(&self) -> (SearchWork, Option<Exhausted>) {
        (self.work, self.cause)
    }
}

/// Whether a search with this budget would have finished with the work done.
fn covers(b: &SearchBudget, w: &SearchWork) -> bool {
    b.insertions >= w.insertions && b.edge_visits >= w.edge_visits && b.derivations >= w.derivations && b.peak_items >= w.peak_items
}

thread_local! {
    static FIRST: Memory<Searched> = const { RefCell::new(VecDeque::new()) };
    static ALL: Memory<ParseAlternatives> = const { RefCell::new(VecDeque::new()) };
}

/// The search of these tokens, from memory where the same was just asked. The same grammar and tokens always give the same
/// result with the same work, so what is kept of a finished search answers for every budget that covers its work; a search
/// that was cut is not kept. Nothing but the time depends on the memory.
fn once<T: Found>(memory: &'static std::thread::LocalKey<Memory<T>>, g: &Grammar, tokens: &[Token], search: impl FnOnce(&SearchBudget) -> T) -> T {
    let (grammar, budget) = (g.print(), budget());
    let kept = memory.with_borrow(|kept| kept.iter().rev().find(|k| k.0 == grammar && k.1 == tokens).filter(|k| covers(&budget, &k.2.cost().0)).map(|k| k.2.clone()));
    if let Some(found) = kept {
        return found;
    }
    let found = search(&budget);
    if found.cost().1.is_none() {
        memory.with_borrow_mut(|kept| {
            if kept.len() == KEPT {
                kept.pop_front();
            }
            kept.push_back((grammar, tokens.to_vec(), found.clone()));
        });
    }
    found
}

/// The first-only parse of a line under this thread's budget. A search that was cut is noted and gives no parses.
pub(super) fn run(g: &Grammar, text: &str, words: &[Word]) -> Searched {
    let tokens = tokens(g, words);
    let found = once(&FIRST, g, &tokens, |budget| g.parse_searched(&tokens, budget));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: text.to_string(), cause, work: found.work });
    }
    found
}

/// Every minimum-cost derivation of a line under this thread's budget; a search that was cut is noted.
pub(super) fn run_alternatives(g: &Grammar, text: &str, words: &[Word]) -> ParseAlternatives {
    let tokens = tokens(g, words);
    let found = once(&ALL, g, &tokens, |budget| g.parse_alternatives_within(&tokens, budget));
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
    let found = once(&FIRST, g, tokens, |budget| g.parse_searched(tokens, budget));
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
    let found = once(&ALL, g, tokens, |budget| g.parse_alternatives_within(tokens, budget));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: words_line(words), cause, work: found.work });
    }
    found
}
