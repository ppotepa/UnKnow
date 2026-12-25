//! The searches of the chart under this thread's budget (and, inside a turn, under the turn's one account), each
//! noting a cut search for the watch. The readers of one line ask the chart for the same words again and again, and so
//! do the listeners of one line, and a town says the same lines day after day: what a search found is kept, some thousands
//! of them, with the work it did, so an answer from memory debits the account of the turn as the search itself did. The
//! reader is `graph/mod.rs`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::rc::Rc;

use grammar::{Exhausted, ExpectationSearch, Grammar, ParseAlternatives, SearchBudget, SearchWork, Searched, Token};

use super::classes::Word;
use super::search::{budget, note, spend, Note};
use super::{said_of, tokens};
use crate::kept::{keeping, Keeping};

/// How many searches of each kind a thread keeps; a full store is emptied.
const KEPT: usize = 4096;

/// The finished searches: the grammar ([`Grammar::print`]) and the words asked, with what was found.
type Memory<T> = RefCell<BTreeMap<(u64, Vec<Token>), Rc<T>>>;

/// The result of a search: what it cost, and why it stopped if it did.
trait Found: PartialEq + Debug {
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
    static FIRST: Memory<Searched> = const { RefCell::new(BTreeMap::new()) };
    /// The first-only searches that list no expectation and no open slot ([`run_parses`]).
    static BARE: Memory<Searched> = const { RefCell::new(BTreeMap::new()) };
    static ALL: Memory<ParseAlternatives> = const { RefCell::new(BTreeMap::new()) };
    /// The looks at the shapes read first ([`look_noted`]).
    static SHAPES: Memory<ParseAlternatives> = const { RefCell::new(BTreeMap::new()) };
}

/// The search of these tokens, from memory where the same was asked before. The same grammar and tokens always give the
/// same result with the same work, so what is kept of a finished search answers for every budget that covers its work; a
/// search that was cut is not kept. Nothing but the time depends on the memory.
fn once<T: Found>(memory: &'static std::thread::LocalKey<Memory<T>>, g: &Grammar, tokens: Vec<Token>, search: impl Fn(&[Token], &SearchBudget) -> T) -> Rc<T> {
    let budget = budget();
    let keeping = keeping();
    if keeping == Keeping::Off {
        return Rc::new(search(&tokens, &budget));
    }
    let key = (g.print(), tokens);
    let kept = memory.with_borrow(|kept| kept.get(&key).filter(|k| covers(&budget, &k.cost().0)).cloned());
    if let Some(found) = kept {
        if keeping == Keeping::Checked {
            let again = search(&key.1, &budget);
            assert!(again == *found, "a kept search differs from the search made again: {key:?}");
        }
        return found;
    }
    let found = Rc::new(search(&key.1, &budget));
    if found.cost().1.is_none() {
        memory.with_borrow_mut(|kept| {
            if kept.len() >= KEPT {
                kept.clear();
            }
            kept.insert(key, Rc::clone(&found));
        });
    }
    found
}

/// The first-only parse of a line under this thread's budget. A search that was cut is noted and gives no parses.
pub(super) fn run(g: &Grammar, text: &str, words: &[Word]) -> Rc<Searched> {
    let found = once(&FIRST, g, tokens(g, words), |tokens, budget| g.parse_searched(tokens, budget));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: text.to_string(), cause, work: found.work });
    }
    found
}

/// [`run`] for a caller that reads the parses alone: what is expected and open is not listed. A whole search of the
/// same words that is kept answers too.
pub(super) fn run_parses(g: &Grammar, text: &str, words: &[Word]) -> Rc<Searched> {
    let asked = tokens(g, words);
    let budget = budget();
    let key = (g.print(), asked);
    // the checked setting searches again in `once`, so the whole search answers only where nothing is compared
    let whole = match keeping() {
        Keeping::On => FIRST.with_borrow(|kept| kept.get(&key).filter(|k| covers(&budget, &k.work)).cloned()),
        _ => None,
    };
    let found = whole.unwrap_or_else(|| once(&BARE, g, key.1, |tokens, budget| g.parse_searched_bare(tokens, budget)));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: text.to_string(), cause, work: found.work });
    }
    found
}

/// Every minimum-cost derivation of a line under this thread's budget; a search that was cut is noted.
pub(super) fn run_alternatives(g: &Grammar, text: &str, words: &[Word]) -> Rc<ParseAlternatives> {
    let found = once(&ALL, g, tokens(g, words), |tokens, budget| g.parse_alternatives_within(tokens, budget));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: text.to_string(), cause, work: found.work });
    }
    found
}

/// Every minimum-cost derivation of the constructions `wanted` names, for a look that spends and notes nothing: none
/// when no such construction reads the line whole, and then the derivations are not listed. `wanted` must depend on the
/// grammar alone, and be the same at every call: what is kept is kept by the grammar and the words.
pub(super) fn look_noted(g: &Grammar, words: &[Word], wanted: impl Fn(usize) -> bool) -> Rc<ParseAlternatives> {
    once(&SHAPES, g, tokens(g, words), |tokens, budget| {
        let mut found = g.parse_alternatives_where(tokens, budget, &wanted);
        found.parses.retain(|p| wanted(p.construction));
        found
    })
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
    let found = once(&FIRST, g, tokens.to_vec(), |tokens, budget| g.parse_searched(tokens, budget));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: words_line(words), cause, work: found.work });
    }
    Rc::unwrap_or_clone(found)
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
    let found = once(&ALL, g, tokens.to_vec(), |tokens, budget| g.parse_alternatives_within(tokens, budget));
    spend(found.work, found.cause);
    if let Some(cause) = found.cause {
        note(Note::Incomplete { line: words_line(words), cause, work: found.work });
    }
    Rc::unwrap_or_clone(found)
}
