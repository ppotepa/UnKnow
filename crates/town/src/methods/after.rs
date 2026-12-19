//! The forward search (packet P25 part 2): what a supposed step would change, in a small value of its own.
//! Nothing here reaches a mind, the ledger or the world; the value starts from what the resident believes of
//! itself and is only copied and changed. An effect the engine does not declare is `Unknown`, never a guess.

use kernel::{PersonId, PlaceId};
use world::things::Kind;

use crate::ledger::{Account, KINDS};
use crate::reply;
use crate::speech::Ground;

use super::{Method, State, Step, What};

/// Whether the resident has coins of its own. Never how many.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Coins {
    Empty,
    Some,
    Unknown,
}

/// A quantity of goods, or not known.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Qty {
    Known(u16),
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Whereabouts {
    At(PlaceId),
    Unknown,
}

/// What the resident supposes to hold, in goods ordered by kind. A kind not listed is not held.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Assumed {
    pub coins: Coins,
    pub goods: Vec<(Kind, Qty)>,
    pub place: Whereabouts,
}

impl Assumed {
    /// The resident's own holdings, purse and place now: what it can know of itself.
    pub(crate) fn believed(who: PersonId, g: &Ground) -> Assumed {
        let coins = match g.living.map(|l| l.ledger.coins(Account::Person(who))) {
            None => Coins::Unknown,
            Some(0) => Coins::Empty,
            Some(_) => Coins::Some,
        };
        let goods = KINDS
            .into_iter()
            .filter_map(|kind| {
                let n: u32 = reply::own_things(g, who, kind).iter().map(|&(_, q)| u32::from(q)).sum();
                (n > 0).then_some((kind, Qty::Known(u16::try_from(n).unwrap_or(u16::MAX))))
            })
            .collect();
        let place = g.stands.iter().find(|s| s.who == who).and_then(|s| s.place).map_or(Whereabouts::Unknown, Whereabouts::At);
        Assumed { coins, goods, place }
    }

    fn change(&mut self, kind: Kind, take: bool, n: u16) {
        let at = match self.goods.binary_search_by_key(&kind, |&(k, _)| k) {
            Ok(i) => i,
            Err(i) => {
                // a kind not listed is none held, which a taking cannot be declared from
                self.goods.insert(i, (kind, if take { Qty::Unknown } else { Qty::Known(0) }));
                i
            }
        };
        self.goods[at].1 = match (self.goods[at].1, take) {
            (Qty::Known(h), false) => Qty::Known(h.saturating_add(n)),
            (Qty::Known(h), true) if h >= n => Qty::Known(h - n),
            _ => Qty::Unknown,
        };
    }

    fn has(&self, kind: Kind, qty: u16) -> bool {
        self.goods.binary_search_by_key(&kind, |&(k, _)| k).ok()
            .is_some_and(|at| matches!(self.goods[at].1, Qty::Known(n) if n >= qty))
    }
}

/// What the step would change if it were carried out. A step that holds nothing (it is blocked) is refused by the
/// engine and changes nothing (`ledger::No`: "a refused operation changes nothing"). A step that only finds out
/// changes nothing either. What was given, lent or sold arrives as the engine's deed declares it: the goods and
/// the quantity said; the coins of a sale are no longer known to be there.
pub(crate) fn after(step: &Step, from: &Assumed) -> Assumed {
    let mut next = from.clone();
    if step.state != State::Holds {
        return next;
    }
    match step.what {
        What::Holds { .. } | What::Stock { .. } | What::Ask { .. } | What::Facility | What::Tool { .. } | What::Input { .. } => {}
        What::Buy { kind, qty, .. } => {
            // `Deed::Sell` moves the goods and the coins together; which coins are left is not declared.
            next.coins = if from.coins == Coins::Empty { Coins::Empty } else { Coins::Unknown };
            next.change(kind, false, qty);
        }
        What::Receive { kind, qty, .. } => next.change(kind, false, qty),
        What::Make { recipe, runs } => {
            // `Ledger::make` consumes the inputs of the table, `runs` times, and yields its outputs. The tool is
            // worn, not used up, and its condition is not modelled here.
            let info = recipe.info();
            if !info.inputs.iter().all(|&(kind, n)| from.has(kind, n.saturating_mul(runs)))
                || info.tool.is_some_and(|kind| !from.has(kind, 1)) {
                return next;
            }
            for &(kind, n) in info.inputs {
                next.change(kind, true, n.saturating_mul(runs));
            }
            for &(kind, n) in info.outputs {
                next.change(kind, false, n.saturating_mul(runs));
            }
        }
    }
    next
}

/// What a whole method would leave: the best method of each input first (what a recipe needs is first made or
/// had), then the method's own steps in order. The `Input` and `Tool` steps themselves add nothing; their
/// searches did.
pub(crate) fn follow(method: &Method, from: &Assumed) -> Assumed {
    if method.steps.iter().any(|step| step.state != State::Holds) {
        return from.clone();
    }
    let mut at = from.clone();
    for sub in &method.inputs {
        if let Some(best) = sub.methods.first() {
            at = follow(best, &at);
        }
    }
    for step in &method.steps {
        at = after(step, &at);
    }
    at
}
