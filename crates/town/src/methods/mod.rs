//! How a thing could be had, and what would follow (packet P25; docs/lingua.md 22.4, brief 6.2).
//!
//! Two bounded searches over what one resident knows. They read; they never write, reserve, offer or promise.
//! `how` searches backwards from a goal to the methods that could reach it; `after` (added with the forward
//! search) says what a supposed step would change, in a small value of its own.
//!
//! What a result may say: stock elsewhere is what the resident believes of it (`Standing::Believed`) or unknown,
//! never the true stock of a place it does not stand in; coins are enough, not enough or unknown, never a number;
//! a trade's name proves nothing about stock or skill. A step that only finds something out (`What::Ask`) is
//! never `Holds`, so a method that rests on asking is never complete.
#![allow(dead_code)]

use kernel::{PersonId, PlaceId};
use lingua::english::Concept;
use world::things::Kind;

use crate::answers::exchange::Standing;
use crate::ledger::Recipe;

mod how;
pub(crate) use how::how;
mod after;
pub(crate) use after::{after, follow, Assumed, Coins, Qty, Whereabouts};

/// How deep a goal may stand inside another goal's method.
pub(crate) const MAX_DEPTH: u8 = 3;
/// How many goals one search may open in all.
pub(crate) const MAX_EXPANSIONS: u32 = 32;
/// How many methods are kept for one goal.
pub(crate) const MAX_ALTERNATIVES: usize = 4;

/// What is wanted. Other goals are left for later.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Goal {
    Have { concept: Concept, qty: u16 },
}

/// Why a step does not hold, or cannot be told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Why {
    /// The resident has no coins of its own, or a price it was quoted is above them.
    NoCoins,
    /// There are coins and no price is known to compare them with.
    PriceUnknown,
    /// The resident believes the stock is gone, or too small.
    NoStock,
    /// The giver or lender has not been asked; the answer is theirs.
    NotAsked,
    /// Nothing the engine can do for this resident makes it.
    NotMyWork,
    NoOven,
    /// Nothing known gives the thing.
    NoSource,
    /// The word names no kind of thing the town has.
    NoKind,
    /// The same goal stands further up.
    Cycle,
    TooDeep,
    OutOfBudget,
}

/// Whether a step holds now, given what the resident knows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Holds,
    Blocked(Why),
    Unknown(Why),
}

/// Where goods come from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Source {
    Person(PersonId),
    Place(PlaceId),
}

/// What a step is. Each says which function of the engine would carry it out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum What {
    /// The resident has these (`reply::own_things`: carried or owned, and the stock of its workplace while it stands in it).
    Holds { kind: Kind, qty: u16 },
    /// The source has them, as far as the resident believes (`motive::person_key` and `motive::place_key` beliefs).
    Stock { from: Source, kind: Kind },
    /// A sale, `reply::Deed::Sell` through `Chat::apply` (`reply::sell_from_place` or `Ledger::sell`).
    Buy { from: Source, kind: Kind, qty: u16 },
    /// Finds out whether `whom` would give or lend; it never counts as having the thing. The engine's ends are
    /// `reply::bring` (a free `Deed::Sell`) and `reply::borrow` (`Deed::Lend`).
    Ask { whom: PersonId, kind: Kind },
    /// What was given or lent arrives.
    Receive { from: PersonId, kind: Kind, qty: u16 },
    /// A run of a recipe, `Ledger::make`, as `Living::saw_planks` and `Living::cook_once` call it.
    Make { recipe: Recipe, runs: u16 },
    /// The place where the recipe needs an oven (`Ledger::make` refuses `Bake` without one).
    Facility,
    /// A tool the recipe wears; it is a goal of its own.
    Tool { kind: Kind },
    /// A need of a recipe, a goal of its own: the sub-search is in `Method::inputs`.
    Input { kind: Kind, qty: u16 },
}

/// One step of a method; all of a method's steps must hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Step {
    pub what: What,
    pub state: State,
    pub standing: Standing,
}

impl Step {
    /// The step only finds something out.
    pub(crate) fn finds_out(&self) -> bool {
        matches!(self.what, What::Ask { .. })
    }
}

/// The order of the routes: the tie-break after the counts.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Route {
    Held,
    Bought,
    Given,
    Made,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Method {
    pub route: Route,
    pub steps: Vec<Step>,
    /// The searches of the inputs and tools of a recipe, in the order of its steps.
    pub inputs: Vec<Search>,
}

impl Method {
    pub(crate) fn blocked(&self) -> usize {
        self.steps.iter().filter(|s| matches!(s.state, State::Blocked(_))).count()
    }

    pub(crate) fn unknown(&self) -> usize {
        self.steps.iter().filter(|s| matches!(s.state, State::Unknown(_))).count()
    }

    /// Every step holds, and none only finds something out.
    pub(crate) fn complete(&self) -> bool {
        self.steps.iter().all(|s| s.state == State::Holds && !s.finds_out())
    }

    /// The best reason this method falls short: the first blocked step, else the first unknown one.
    pub(crate) fn reason(&self) -> Option<State> {
        self.steps.iter().map(|s| s.state).find(|s| matches!(s, State::Blocked(_)))
            .or_else(|| self.steps.iter().map(|s| s.state).find(|s| matches!(s, State::Unknown(_))))
    }
}

/// The result of a search for one goal.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Search {
    pub goal: Goal,
    /// Best first: fewest blocked steps, then fewest unknown, then fewest steps, then the order of `Route`.
    pub methods: Vec<Method>,
    /// A limit was reached here or below: more could exist.
    pub cut: bool,
    /// Why no method was tried at all, when none was.
    pub refused: Option<Why>,
}
