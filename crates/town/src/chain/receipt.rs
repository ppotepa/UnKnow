//! What reached a person and what was paid to them (card B06B). Two small records the chain writes while it runs, so that a
//! resident can be asked what it was told and whether it was paid without the answer reading the leader's books:
//!
//! - an [`Issue`] is written when an order or a hire reaches its receiver (`Chain::receive`), with the person who held the
//!   office that morning. The office may change hands afterwards; the issuer stays who it was.
//! - a [`Receipt`] is written for a wage only after the ledger has really paid it, and it points at the ledger entry. A wage
//!   that is owed, refused or taken back leaves no receipt.
//!
//! Nothing here moves a coin or a good. Both records are derived: the same replay of the same inputs writes them again, so they
//! are in no hash and in no save of their own. The authority is the ledger (its `Pay` entry is in the saved, hashed ledger);
//! [`Receipt::backed_by`] says whether the entry a receipt names is still that payment. Both lists are capped by the chain
//! (`chain::KEPT_DAYS`), oldest first.

use crate::ledger::{Account, Entry, Ledger};
use crate::treasury::{COMMON, WHY_WAGE};
use kernel::PersonId;

/// An order or a hire that reached the person it names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Issue {
    pub day: u32,
    pub task: u32,
    /// The receiver.
    pub to: PersonId,
    /// The leader who held the office when the decree was made.
    pub by: PersonId,
    /// A hire (with a wage) and not an order.
    pub hired: bool,
}

/// A wage that was paid: from the common stores to `payee`, for `task`, written once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Receipt {
    pub task: u32,
    pub payee: PersonId,
    pub coins: u32,
    /// The calendar day of the morning that paid it.
    pub day: u32,
    /// The position of the payment in `Ledger::entries`.
    pub entry: usize,
}

impl Receipt {
    /// Whether the ledger entry the receipt names is the wage it says: from the common stores, to the payee, of that many coins.
    pub fn backed_by(&self, ledger: &Ledger) -> bool {
        match ledger.entries().get(self.entry) {
            Some(Entry::Pay { from, to, coins, why }) => {
                *from == Account::Place(COMMON) && *to == Account::Person(self.payee) && *coins == self.coins && *why == WHY_WAGE
            }
            _ => false,
        }
    }
}

/// The receipts of one morning: for each wage that was owed before the treasury ran (`owing`: task, payee, coins) and is no
/// longer owed after it (`owed_now`), the wage payment the ledger wrote from entry `from` on. A wage whose payment is not in the
/// ledger gets no receipt, and one entry is never named by two receipts (two equal wages to one hand are two entries).
pub(super) fn written(owing: &[(u32, PersonId, u32)], owed_now: &[(u32, PersonId, u32)], ledger: &Ledger, from: usize, day: u32) -> Vec<Receipt> {
    let entries = ledger.entries();
    let mut used: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for &(task, payee, coins) in owing {
        if owed_now.iter().any(|o| o.0 == task) {
            continue;
        }
        let probe = Receipt { task, payee, coins, day, entry: 0 };
        let at = (from..entries.len()).find(|&i| !used.contains(&i) && (Receipt { entry: i, ..probe }).backed_by(ledger));
        if let Some(entry) = at {
            used.push(entry);
            out.push(Receipt { entry, ..probe });
        }
    }
    out
}
