//! Kept results (decision 486, docs/lingua.md 22.28): a step that depends on nothing but its input is computed once
//! for that input on a thread.
//!
//! The key of a store is the whole input of the step: its arguments, the grammar it reads with and every switch it
//! reads. Nothing but the time depends on a store. It is in no hash and no save, it holds a bounded number of
//! results and is emptied when it is full. With the setting [`Keeping::Checked`] every answer from a store is
//! computed again, and a difference stops the run: that is how a key is shown to be whole.
//!
//! The setting of a thread starts from the environment variable `UKNOWN_KEPT` (`off` or `checked`; anything else,
//! or no variable, is `on`), as the reader's other laboratory switches do.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::thread::LocalKey;

/// How the stores of a thread are used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keeping {
    /// Every step is computed; nothing is kept.
    Off,
    /// A step asked again with the same input is answered from its store.
    On,
    /// As `On`, and every answer from a store is computed again and compared.
    Checked,
}

thread_local! {
    static KEEPING: Cell<Keeping> = Cell::new(match std::env::var("UKNOWN_KEPT").as_deref() {
        Ok("off") => Keeping::Off,
        Ok("checked") => Keeping::Checked,
        _ => Keeping::On,
    });
    static COUNTS: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
}

/// From now on this thread uses its stores so.
pub fn set_keeping(keeping: Keeping) {
    KEEPING.with(|k| k.set(keeping));
}

/// How this thread uses its stores.
pub fn keeping() -> Keeping {
    KEEPING.with(|k| k.get())
}

/// How many answers this thread took from its stores, and how many steps it computed for them. For reports only.
pub fn counts() -> (u64, u64) {
    COUNTS.with(|c| c.get())
}

/// One store of a thread: results by their whole input.
pub struct Store<K, V> {
    held: BTreeMap<K, V>,
    most: usize,
}

impl<K, V> Store<K, V> {
    /// An empty store that holds at most `most` results.
    pub const fn new(most: usize) -> Self {
        Store { held: BTreeMap::new(), most }
    }

    /// How many results it holds.
    pub fn len(&self) -> usize {
        self.held.len()
    }

    /// Whether it holds none.
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }
}

/// The result of `compute` for `key`: from `store` when the same was asked before on this thread, else computed and
/// put there. The store is not borrowed while `compute` runs, so a step may ask the same store again inside itself.
pub fn kept<K, V>(store: &'static LocalKey<RefCell<Store<K, V>>>, key: &K, compute: impl FnOnce() -> V) -> V
where
    K: Ord + Clone + Debug,
    V: Clone + PartialEq + Debug,
{
    let keeping = keeping();
    if keeping == Keeping::Off {
        return compute();
    }
    if let Some(held) = store.with_borrow(|s| s.held.get(key).cloned()) {
        COUNTS.with(|c| c.set((c.get().0 + 1, c.get().1)));
        if keeping == Keeping::Checked {
            let again = compute();
            assert!(again == held, "a kept result differs from the step computed again, so its key is not its whole input: {key:?}\n kept: {held:?}\n now:  {again:?}");
        }
        return held;
    }
    let made = compute();
    COUNTS.with(|c| c.set((c.get().0, c.get().1 + 1)));
    store.with_borrow_mut(|s| {
        if s.held.len() >= s.most {
            s.held.clear();
        }
        s.held.insert(key.clone(), made.clone());
    });
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static SQUARES: RefCell<Store<u32, u32>> = const { RefCell::new(Store::new(2)) };
        static RUNS: Cell<u32> = const { Cell::new(0) };
        static SHIFT: Cell<u32> = const { Cell::new(0) };
    }

    fn square(n: u32) -> u32 {
        kept(&SQUARES, &n, || {
            RUNS.with(|r| r.set(r.get() + 1));
            n * n + SHIFT.with(|s| s.get())
        })
    }

    #[test]
    fn a_step_asked_again_is_computed_once_and_a_full_store_is_emptied() {
        set_keeping(Keeping::On);
        assert_eq!((square(3), square(3), RUNS.with(|r| r.get())), (9, 9, 1));
        assert_eq!((square(4), square(5)), (16, 25));
        assert_eq!(SQUARES.with_borrow(Store::len), 1, "the third result emptied the store of two");
        assert_eq!((square(3), RUNS.with(|r| r.get())), (9, 4));
    }

    #[test]
    fn with_the_stores_off_every_step_is_computed() {
        set_keeping(Keeping::Off);
        assert_eq!((square(3), square(3), RUNS.with(|r| r.get())), (9, 9, 2));
        assert!(SQUARES.with_borrow(Store::is_empty));
    }

    #[test]
    #[should_panic(expected = "its key is not its whole input")]
    fn a_checked_store_stops_on_a_step_that_reads_more_than_its_key() {
        set_keeping(Keeping::Checked);
        assert_eq!(square(3), 9);
        SHIFT.with(|s| s.set(1));
        square(3);
    }
}
