//! One reading from outside (docs/lingua.md 22.28): the outermost [`super::analyze`] of a thread and all it asks of the
//! reader inside itself. What is kept for that length has the number of the call in its key, so the switches that are
//! set from outside, which do not change during a call, need no place in it; a switch the reader turns itself does.

use std::cell::Cell;

thread_local! {
    static DEPTH: Cell<u32> = const { Cell::new(0) };
    static NUMBER: Cell<u64> = const { Cell::new(0) };
}

/// Held for as long as a reading lasts.
pub(in crate::english) struct Call;

/// Enters a reading; the outermost one gets a number of its own.
pub(in crate::english) fn enter() -> Call {
    if DEPTH.with(|d| d.replace(d.get() + 1)) == 0 {
        NUMBER.with(|n| n.set(n.get() + 1));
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
