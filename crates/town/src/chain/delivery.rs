//! What an errand asked for and what actually moved (card B01D). One [`Delivery`] is written for each time a hand tried an
//! errand, with the good, the quantity asked and the quantity that moved kept apart, the place that gave and the place that
//! gained, where the lack came from, and the stretch of the ledger the move was written in. Nothing here moves goods or coins;
//! the chain writes it after the move and readers (the G7 trial, the tests) only read it.
//!
//! A partial move closes the errand and the task, as an errand always has: a hand that carried what the stores could spare has
//! done the errand, and the quantity that moved is never asked for again. The shortfall is not hidden: `short` says how much of
//! the request did not move, and the lack stays in the town, so the leader reads it again from the town's own measure and may
//! publish a new task. A move of nothing closes nothing: the errand waits and the next try is a new record.
//!
//! The records are derived state: the same replay of the same inputs writes them again. They are not hashed (the hash covers
//! the simulation, the minds, the goods and the ledger, and the ledger already holds every move) and not saved. Nothing saves a
//! `Chain`: the headless save keeps only the flags (`leader=`, `leader-change=`, `council=`, `save/options.rs`) and replay makes a
//! new one and runs every morning again; the game (`app-game`) has no save and keeps its chain in memory; the speech layer's copy
//! is for answers and is in no hash. `Errand::lack` and `lack_from` only label a record: the goods and the place of an errand come
//! from `lacks` (as before), so no later decision reads them. The records are capped (`chain::KEPT_DAYS`), oldest dropped first.

use kernel::{PersonId, PlaceId};
use world::things::Kind;

/// Where the lack an errand answers came from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LackFrom {
    /// A worker idle for want of it named the good and the place.
    Named,
    /// Nobody named it: a Food alert of the town (the hungry share or a telling) takes the default, grain for the tavern. The
    /// alert says nothing of where the want is or of whom it is for; the delivery is the town's, not the teller's.
    Generic,
}

/// One try of an errand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Delivery {
    pub task: u32,
    pub day: u32,
    pub hand: PersonId,
    /// The good and the place that was to gain it (the beneficiary is that place's own stock); None for a deed with no goods.
    pub goods: Option<(Kind, PlaceId)>,
    /// How much was asked for.
    pub requested: u16,
    /// How much moved (0 when no place could spare any, or the destination was missing).
    pub moved: u16,
    /// The place that gave, when anything moved.
    pub from: Option<PlaceId>,
    /// Where the lack came from; None for a deed with no goods.
    pub lack: Option<LackFrom>,
    /// The ledger entries this try wrote: `[from, to)` of `Ledger::entries`.
    pub entries: (usize, usize),
}

impl Delivery {
    /// How much of the request did not move.
    pub fn short(&self) -> u16 {
        self.requested.saturating_sub(self.moved)
    }

    /// Something moved, but less than was asked.
    pub fn partial(&self) -> bool {
        self.moved > 0 && self.moved < self.requested
    }

    /// Whether the try closed the errand: goods moved, or there were none to move.
    pub fn landed(&self) -> bool {
        self.goods.is_none() || self.moved > 0
    }
}
