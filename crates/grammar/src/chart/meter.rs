//! The deterministic meter of one chart search (B03D): integer counters of the work done and the integer
//! budgets they are held to. There is no clock and nothing here depends on the machine: the same grammar, the
//! same tokens and the same budgets always stop at the same place, with the same cause.
//!
//! A counter that would pass its budget is not advanced: the search halts and keeps the cause of the first
//! reason it was incomplete. A budget of `n` allows exactly `n` units of work, so a search whose work is `n` completes and
//! the same search under a budget of `n - 1` stops.

use crate::{Exhausted, SearchBudget, SearchWork};

/// One unit of metered work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Charge {
    /// A new item enters the chart.
    Insertion,
    /// A candidate edge is looked at: a try to add an item (new or already there), a parent looked at while
    /// completing an item, a reading looked at while scanning a token.
    Edge,
    /// A partial derivation is built while tied derivations are enumerated.
    Derivation,
}

/// The counters, the budgets and the cause of the stop, if the search has stopped.
#[derive(Clone, Copy, Debug)]
pub(super) struct Meter {
    budget: SearchBudget,
    work: SearchWork,
    /// Partial derivations alive now (built and not yet dropped); with the items of the chart they are what
    /// the search retains.
    live: u64,
    /// The first reason the search is incomplete, a budget or a cap of the enumeration.
    cause: Option<Exhausted>,
    /// A budget ran out: nothing more is counted and the search ends. A cap of the enumeration only notes its
    /// cause and the rest of the enumeration goes on, as it always did.
    halted: bool,
}

impl Meter {
    pub(super) fn new(budget: SearchBudget) -> Meter {
        Meter { budget, work: SearchWork::default(), live: 0, cause: None, halted: false }
    }

    /// The first reason the search is incomplete, or none while it is whole.
    pub(super) fn cause(&self) -> Option<Exhausted> {
        self.cause
    }

    /// True once a budget ran out: the search must end now.
    pub(super) fn halted(&self) -> bool {
        self.halted
    }

    pub(super) fn work(&self) -> SearchWork {
        self.work
    }

    /// Notes that the enumeration met a cap (not a budget): the result is incomplete, the first cause stays,
    /// and the enumeration goes on.
    pub(super) fn stop(&mut self, cause: Exhausted) {
        self.cause.get_or_insert(cause);
    }

    /// A budget ran out: the search halts, and the cause is the first one met.
    fn exhaust(&mut self, cause: Exhausted) {
        self.cause.get_or_insert(cause);
        self.halted = true;
    }

    /// Counts one unit; false (and the search halted) when it would pass its budget or the search has halted.
    pub(super) fn charge(&mut self, kind: Charge) -> bool {
        if self.halted {
            return false;
        }
        let (count, limit, cause) = match kind {
            Charge::Insertion => (&mut self.work.insertions, self.budget.insertions, Exhausted::Insertions),
            Charge::Edge => (&mut self.work.edge_visits, self.budget.edge_visits, Exhausted::EdgeVisits),
            Charge::Derivation => (&mut self.work.derivations, self.budget.derivations, Exhausted::Derivations),
        };
        if *count >= limit {
            self.exhaust(cause);
            return false;
        }
        *count += 1;
        match kind {
            Charge::Insertion => self.peak(),
            Charge::Edge => true,
            Charge::Derivation => {
                self.live += 1;
                self.peak()
            }
        }
    }

    /// Counts `n` candidate edges at once, as `n` calls of [`Meter::charge`] with `Charge::Edge` would.
    pub(super) fn charge_edges(&mut self, n: usize) -> bool {
        if n == 0 {
            return true;
        }
        if self.halted {
            return false;
        }
        let n = n as u64;
        if n > self.budget.edge_visits.saturating_sub(self.work.edge_visits) {
            self.work.edge_visits = self.work.edge_visits.max(self.budget.edge_visits);
            self.exhaust(Exhausted::EdgeVisits);
            return false;
        }
        self.work.edge_visits += n;
        true
    }

    /// Partial derivations that were counted when made and are dropped now.
    pub(super) fn release(&mut self, n: usize) {
        self.live = self.live.saturating_sub(n as u64);
    }

    /// A derivation made without a charge (the empty one that starts a path) is alive from now on.
    pub(super) fn keep_free(&mut self) -> bool {
        if self.halted {
            return false;
        }
        self.live += 1;
        self.peak()
    }

    /// The most items and partial derivations retained at one time, held to its budget.
    fn peak(&mut self) -> bool {
        let now = self.work.insertions.saturating_add(self.live);
        if now > self.work.peak_items {
            if now > self.budget.peak_items {
                self.exhaust(Exhausted::PeakItems);
                return false;
            }
            self.work.peak_items = now;
        }
        true
    }
}
