//! One reading from outside (docs/lingua.md 22.28): the outermost [`super::analyze`] of a thread and all it asks of the
//! reader inside itself. What is kept for that length has the number of the call in its key, so the switches that are
//! set from outside, which do not change during a call, need no place in it; a switch the reader turns itself does.

use std::cell::{Cell, RefCell};

use crate::english::{Analysis, LanguageContext};
use crate::kept::{kept, Store};

/// Which reader was asked, the number of the call, the listener, the line, and the switches the reader turns itself: the depths of constructions, cuts,
/// compositions and inner clauses, and whether the composer words by the grammar, the recipient goes after "to", the
/// wordings of entries are compared and a clause may leave a phrase out.
type Asked = (&'static str, u64, usize, String, [usize; 4], [bool; 4]);
/// A reading with the fallbacks counted while it was made.
type Read = (Analysis, Vec<(&'static str, u32)>);

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static NUMBER: Cell<u64> = const { Cell::new(0) };
    /// The listeners of the call: a context's place here is its identity, and the reader builds new ones inside a call.
    static LISTENERS: RefCell<Vec<LanguageContext>> = const { RefCell::new(Vec::new()) };
    static READINGS: RefCell<Store<Asked, Read>> = const { RefCell::new(Store::new(512)) };
}

/// Held for as long as a reading lasts.
pub(in crate::english) struct Call;

/// Enters a reading; the outermost one gets a number of its own.
pub(in crate::english) fn enter() -> Call {
    if DEPTH.with(|d| d.replace(d.get() + 1)) == 0 {
        NUMBER.with(|n| n.set(n.get() + 1));
        LISTENERS.with_borrow_mut(Vec::clear);
    }
    Call
}

impl Drop for Call {
    fn drop(&mut self) {
        DEPTH.with(|d| d.set(d.get() - 1));
    }
}

/// The number of the reading this thread is inside, or none outside one.
pub(in crate::english) fn number() -> Option<u64> {
    (DEPTH.with(Cell::get) > 0).then(|| NUMBER.with(Cell::get))
}

/// The reading `read` gives of `text`, made once in a call for the same listener and the same switches. It is made anew
/// where making it does more than give it: inside a try at a slip, which counts its readings, with one account for a
/// whole turn, which each search debits, with the graph of the world's concepts, which holds what it asked, and under a
/// composer set up from outside a reading.
pub(super) fn once(reader: &'static str, text: &str, cx: &LanguageContext, read: impl FnOnce() -> Analysis) -> Analysis {
    let apart = super::respell::trying()
        || crate::english::graph::turn_account()
        || crate::english::worldread::worldgraph_enabled()
        || !crate::english::constructions::composer_bare();
    let Some(call) = number().filter(|_| !apart) else { return read() };
    let listener = LISTENERS.with_borrow_mut(|all| match all.iter().position(|held| held == cx) {
        Some(at) => at,
        None => {
            all.push(cx.clone());
            all.len() - 1
        }
    });
    let depths = [usize::from(super::lines::depth()), usize::from(super::edge::depth()), crate::english::composition::level(), crate::english::graph::bind::loose::clause_depth()];
    let turned = [crate::english::realize::from_grammar(), crate::english::constructions::recipient_after_to(), crate::english::worldread::entries_open(), crate::english::graph::bind::loose::loose()];
    let (a, counts) = kept(&READINGS, &(reader, call, listener, text.to_string(), depths, turned), || super::first::counted_apart(read));
    super::first::count_again(&counts);
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::graph::bind::loose::loosely;
    use crate::english::read::analyze;

    #[test]
    fn a_line_read_strictly_and_loosely_in_one_call_keeps_each_reading_apart() {
        let cx = LanguageContext::everything();
        let line = "Do you like cats?";
        let (strict, loose) = (analyze(line, &cx), loosely(|| analyze(line, &cx)));
        assert_ne!(strict, loose, "the line tells the two passes apart");
        let _call = enter();
        assert_eq!(analyze(line, &cx), strict);
        assert_eq!(loosely(|| analyze(line, &cx)), loose);
        assert_eq!(analyze(line, &cx), strict);
    }
}
