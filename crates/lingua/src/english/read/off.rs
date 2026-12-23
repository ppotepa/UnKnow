//! The older readers one by one switched off (docs/lingua.md 22.24): with the constructions first, those of [`GONE`] read no line,
//! because every line they read in the last measured round has a row. Their code goes when the next round shows no loss.
//! `UKNOWN_READERS_OFF` ("recall,peel", or "none") or [`set_readers_off`] names others, to measure with and without them.

use std::cell::Cell;

/// The older readers, by the names the trace gives them.
const READERS: [&str; 9] = ["recall", "reference", "lead", "class", "peel", "respelled", "about", "worldread", "plain"];

/// The readers that are off unless something else is asked for. `lead` (a lead-in taken off) and `worldread` (a thing told by what it
/// is, "someone who shapes clay") do what no row does, and stay.
const GONE: &str = "recall,class,respelled,about";

thread_local! {
    /// The readers named to be off, or none when nothing was named.
    static NAMED: Cell<Option<u16>> = Cell::new(std::env::var("UKNOWN_READERS_OFF").ok().map(|names| set_of(&names)));
}

fn set_of(names: &str) -> u16 {
    names.split(',').filter_map(|n| READERS.iter().position(|r| *r == n.trim())).fold(0, |set, i| set | 1 << i)
}

/// Switches off, for this thread, the readers named in `names` (with commas between them) and switches on every other; with
/// none given the readers of [`GONE`] are off again.
pub fn set_readers_off(names: Option<&str>) {
    NAMED.with(|o| o.set(names.map(set_of)));
}

/// Whether the reader of this name is off. Without the constructions first every reader reads, unless it is named.
pub(super) fn off(name: &str) -> bool {
    let set = NAMED.with(Cell::get).unwrap_or_else(|| if super::first::graph_first() { set_of(GONE) } else { 0 });
    READERS.iter().position(|r| *r == name).is_some_and(|i| set & (1 << i) != 0)
}

/// What the plain reader leaves of a line when it is off: the words it does not know and no reading.
pub(super) fn unread(mut a: super::Analysis, text: &str) -> super::Analysis {
    if !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none() {
        a.unsupported = Some((0, text.trim_end().len()));
    }
    a.readings.clear();
    a.sentences.clear();
    a.alternatives.clear();
    a.seq = Default::default();
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::{read::analyze, LanguageContext};

    #[test]
    fn a_reader_that_is_off_reads_nothing_and_a_row_still_does() {
        let cx = LanguageContext::everything();
        set_readers_off(Some("plain, recall,no such reader"));
        assert!(off("plain") && off("recall") && !off("peel"));
        let row = analyze("Do you have bread?", &cx);
        set_readers_off(Some(""));
        assert!(!off("plain") && !off("recall"));
        set_readers_off(None);
        assert!(off("recall") && !off("plain"));
        assert!(!row.readings.is_empty(), "a line with a row needs no older reader");
    }
}
