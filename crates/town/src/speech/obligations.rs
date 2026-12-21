//! What is owed between two people, read from the live records of a chat (packet P33a, commit 1).
//!
//! Two records hold the debts of a talk. `Chat.loans` holds a thing the resident lent to the other person;
//! `Chat.promised` holds a promise the other person said to the resident. [`Chat::between`] copies the
//! records of exactly two people, in both directions, with the state that `settle_days` and
//! `Promised::fulfilled` give them. It reads only: it words nothing, decides nothing, writes nothing and
//! settles nothing. Nothing calls it yet (P33 wires it in).
//!
//! What the records prove, kind by kind:
//! - A promise said is not goods delivered. `Promised` proves only that `speaker` said it. It is kept
//!   when `delivered` was set by `note_delivery` (a handover on or before the due day), or when the ledger
//!   holds a move from `speaker` to `me` after `mark` that carries an accepted kind. The ledger scan has no
//!   due-day limit.
//! - A loan is goods still the lender's. A handed `Give` moves only the thing's place (`move_to` changes
//!   `at`), not its `owner`. The record proves the thing left the lender once. It proves nothing about the
//!   return: the return is read as `at == Held(lender)` on the settling day.
//! - A gift leaves nothing owed. A sale for no coins goes to `read_gift` and writes no record.
//! - No field tells a visitor's promise from a resident's. `speaker` is always the other party who spoke to
//!   the resident (`respond_one`, where `asker` is `ctx.owner`) and `me` is the resident. A promise the
//!   resident makes is not recorded. The direction is fixed by construction: `by` is `speaker`, `to` is `me`.
//! - A coin promise is never recorded: `apply` returns before it when no thing or item maps the concept, and
//!   concepts.rs maps no row to coin. A coin loan is never recorded either: `kind_of` gives coin no kind, so
//!   `borrow` answers `no_have` and no `Lend` is made.
//! - Nothing ends a loan early or takes a promise back. The two vectors change only by `push` in `apply`
//!   and by the take-and-keep of `settle_days`. So no `Withdrawn` or `Repaid` state is added.
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use lingua::concepts::Concept as English;
use lingua::mcl::Concept;
use world::things::{At, ThingId};

use super::Chat;
use crate::living::Living;

/// What a record makes somebody owe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OwedKind {
    /// A promise of goods. The record says it was said; see the module note for what keeps it.
    Goods,
    /// A promise of coins. No live record has this kind now (see the module note).
    Coins,
    /// A loan: the borrower owes the thing back to the lender.
    Return,
}

/// Where a debt stands at the moment of reading.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OwedState {
    /// Not yet due, and not kept.
    Open,
    /// The last day it can be kept.
    Due,
    /// The day has passed and the record is still listed: `settle_days` has not run yet.
    Overdue,
    /// Kept: a promise the ledger or a noted handover shows delivered, or a loan whose thing the lender holds.
    Kept,
    /// Broken, as `settle_days` counts it. `between` never returns it: `settle_days` removes the record and
    /// only the counter `promises_broken` or `loans_overdue` stays.
    Broken,
}

/// The record a debt comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Source {
    /// A line of `Chat.loans`, named by the thing lent.
    Loan(ThingId),
    /// A line of `Chat.promised`, named by its id.
    Promise(u32),
}

/// One debt between two people, as a copy. `by` owes it and `to` is owed it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Owed {
    pub kind: OwedKind,
    /// The mcl concept of the thing: both records keep the mcl concept, not the English one.
    pub what: Option<Concept>,
    /// Not kept by either record: `Promised` drops the quantity of the promise, and `Loan` names one thing.
    pub qty: Option<u16>,
    /// Not kept by either record; no live record carries coins (see the module note).
    pub coins: Option<u32>,
    pub by: PersonId,
    pub to: PersonId,
    pub due_day: u32,
    pub state: OwedState,
    pub source: Source,
}

/// The state of a debt, from its settling rule. `done` is `Promised::fulfilled` for a promise, and "the thing
/// is held by the lender" for a loan. A record still listed with a due day on or after today is open, which is the
/// same test as `attention.rs` uses for an unfinished debt.
fn state_of(done: bool, due_day: u32, today: u32) -> OwedState {
    if done {
        OwedState::Kept
    } else if due_day > today {
        OwedState::Open
    } else if due_day == today {
        OwedState::Due
    } else {
        OwedState::Overdue
    }
}

impl Chat {
    /// Every live promise and loan between `me` and `other`, in both directions, ordered by due day and then by
    /// the order made. A debt of a third person is never in the result. Reads only.
    ///
    /// `living` is what the states need: the ledger (for a promise) and the things (for a loan). It is an
    /// addition to the packet's signature, which had no way to reach them.
    pub(super) fn between(&self, me: PersonId, other: PersonId, now: GameTime, living: Option<&Living>) -> Vec<Owed> {
        let today = now.day() as u32;
        let pair = |a: PersonId, b: PersonId| (a == me && b == other) || (a == other && b == me);
        let mut out: Vec<Owed> = Vec::new();
        // Loans come first in the vector, in the order made.
        for l in self.loans.iter().filter(|l| pair(l.lender, l.borrower)) {
            let back = living.and_then(|v| v.things.get(l.thing)).is_some_and(|t| t.at == At::Held(l.lender));
            out.push(Owed {
                kind: OwedKind::Return,
                what: Some(l.item),
                qty: None,
                coins: None,
                by: l.borrower,
                to: l.lender,
                due_day: l.due_day,
                state: state_of(back, l.due_day, today),
                source: Source::Loan(l.thing),
            });
        }
        // Promises follow, in the order made (their ids rise with the order).
        for p in self.promised.iter().filter(|p| pair(p.speaker, p.me)) {
            let kind = if p.item == English::Coin.mcl() { OwedKind::Coins } else { OwedKind::Goods };
            out.push(Owed {
                kind,
                what: Some(p.item),
                qty: None,
                coins: None,
                by: p.speaker,
                to: p.me,
                due_day: p.due_day,
                state: state_of(p.fulfilled(living), p.due_day, today),
                source: Source::Promise(p.id),
            });
        }
        // A stable sort keeps the order made within one due day, and a loan before a promise on the same day:
        // the two vectors share no clock, so that tie is a choice (see the report).
        out.sort_by_key(|o| o.due_day);
        out
    }
}
