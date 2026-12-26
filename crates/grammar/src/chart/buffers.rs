//! The memory of one chart: the sets of items, the ways back, the tables that find an item, and the memo of the least
//! penalties. A thread keeps it from one search to the next, so a search allocates little. Nothing in it outlives its
//! search but its room: every table is emptied before it is used again, and nothing here is ever walked in the order of
//! a hash.

use super::{Item, Link, Memo};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

/// A fixed hash of whole numbers (the multiply and rotate of the compiler's own tables).
#[derive(Default)]
pub(super) struct Mix(u64);

impl Mix {
    fn mix(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for Mix {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.mix(u64::from(*b)));
    }

    fn write_usize(&mut self, n: usize) {
        self.mix(n as u64);
    }

    fn finish(&self) -> u64 {
        // the table takes its bucket from the low bits, the multiply leaves the mixed ones high
        self.0.rotate_left(26)
    }
}

type Fixed = BuildHasherDefault<Mix>;

#[derive(Default)]
pub(super) struct Buffers {
    /// One set per token position and one after the last token.
    pub(super) sets: Vec<Vec<Item>>,
    /// The ways of all items, each with the next way of its item.
    pub(super) ways: Vec<Link>,
    /// Where an item stands in its set, by `(set, production, dot, origin)`.
    pub(super) index: HashMap<(usize, usize, usize, usize), usize, Fixed>,
    /// For each finished set, its items that wait for a rule, as `(rule, item)` in that order.
    pub(super) waiting: Vec<Vec<(usize, usize)>>,
    /// The memo of the least penalties, the sets one after another, each from its place in `bases`.
    pub(super) memo: Vec<Memo>,
    pub(super) bases: Vec<usize>,
    /// The terminals each token can be read as, one row of bits per token.
    pub(super) starts: Vec<u64>,
    /// The terminals the rest of the line from each token on can be read as, one row of bits per token.
    pub(super) held: Vec<u64>,
    /// The `(set, rule, whole)` predicted, with how many productions were tried.
    pub(super) predicted: HashMap<(usize, usize, bool), usize, Fixed>,
    /// The `(set, rule)` pairs whose parents the walk for the open slots has followed.
    pub(super) followed: HashSet<(usize, usize), Fixed>,
    spare_sets: Vec<Vec<Item>>,
    spare_waiting: Vec<Vec<(usize, usize)>>,
}

thread_local! {
    static KEPT: RefCell<Option<Buffers>> = const { RefCell::new(None) };
}

/// Exactly `n` empty lists, the room of the lists of the last search kept.
fn resized<T>(lists: &mut Vec<Vec<T>>, spare: &mut Vec<Vec<T>>, n: usize) {
    lists.iter_mut().for_each(Vec::clear);
    while lists.len() > n {
        spare.extend(lists.pop());
    }
    while lists.len() < n {
        lists.push(spare.pop().unwrap_or_default());
    }
}

impl Buffers {
    /// The buffers of this thread, empty, with `n` sets.
    pub(super) fn take(n: usize) -> Buffers {
        let mut b = KEPT.with(|k| k.borrow_mut().take()).unwrap_or_default();
        resized(&mut b.sets, &mut b.spare_sets, n);
        resized(&mut b.waiting, &mut b.spare_waiting, n);
        b.ways.clear();
        b.index.clear();
        b.memo.clear();
        b.bases.clear();
        b.starts.clear();
        b.held.clear();
        b.followed.clear();
        b.predicted.clear();
        b
    }

    pub(super) fn give_back(self) {
        // a thread that is ending has no store to give back to
        let _ = KEPT.try_with(|k| *k.borrow_mut() = Some(self));
    }
}
