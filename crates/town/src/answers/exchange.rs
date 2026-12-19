//! Read-only evidence for questions about buying and selling (docs/lingua.md 22.4, packet P14). Nothing here
//! changes a world, a mind or a conversation, and nothing names a number the resident should not say: the
//! resident's purse is answered as "has some" and never as an amount, and a place it does not stand in is never
//! looked into. `reply.rs` decides the answer from these.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId};
use lingua::english::Concept;
use world::things::{At, Kind};

use crate::ledger::Account;
use crate::reply::{self, Trade};
use crate::speech::Ground;

/// How this resident comes by a fact.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Standing {
    /// Seen or carried now.
    Held,
    /// Remembered or told, with an age.
    Believed,
    Unknown,
}

/// A good the resident believes its workplace is short of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Need {
    pub concept: Concept,
    pub lacks: u32,
}

/// The most needs `needs` names.
const NEEDS: usize = 3;

/// At most three, most lacking first, then by kind; empty when nothing is believed to be short.
///
/// Reads the resident's own beliefs about its workplace stock (`motive::shortages`, as `motive::needed_kind` does)
/// and the town's planned use read from the ledger (`motive::planned_need`). Stock never believed is no need. A
/// kind with no spoken concept is left out.
pub(crate) fn needs(me: PersonId, g: &Ground, now: GameTime) -> Vec<Need> {
    let Some(l) = g.living else { return Vec::new() };
    let Some(person) = g.sim.world().people.get(me.index()) else { return Vec::new() };
    let mut short = crate::motive::shortages(me, person.work, l, &g.soc.minds, now);
    short.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out: Vec<Need> = Vec::new();
    for (kind, lacks, _) in short {
        let Some(concept) = reply::concept_of(kind) else { continue };
        if out.iter().all(|n| n.concept != concept) {
            out.push(Need { concept, lacks });
        }
        if out.len() == NEEDS {
            break;
        }
    }
    out
}

/// Whether the resident has any coins of its own to pay with. Never how many.
///
/// Reads the personal account of the ledger. The workplace account is not the resident's purse.
pub(crate) fn can_pay(me: PersonId, g: &Ground) -> bool {
    g.living.is_some_and(|l| l.ledger.coins(Account::Person(me)) > 0)
}

/// What it would sell to the asker now, and why there is nothing when there is nothing.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Wares {
    Goods(Vec<Concept>),
    /// The workplace sells and nothing is in stock now.
    Empty,
    /// The goods are kept at this workplace and the resident is not there.
    Elsewhere(PlaceId),
    NotASeller,
}

/// The kinds `reply::wares` goes through, in its order. `reply::GOODS` is private to `reply.rs`; keep the two equal.
const GOODS: [Kind; 16] = [
    Kind::Loaf, Kind::Stew, Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Wood, Kind::Plank, Kind::Notebook,
    Kind::Table, Kind::Bowl, Kind::Cup, Kind::Key, Kind::Lamp, Kind::Basket, Kind::Grain, Kind::Flour,
];

/// The most goods `reply::wares` names.
const WARES: usize = 3;

/// Whether a workplace is one that sells: its room has a counter or a shelf, the surfaces on which the town
/// lays out what is sold (`Living::furnish` puts the tavern's loaves on its counter and the store's goods on its
/// shelves; no other place has either). A trade's name is not read. This is the fixture of the room, which the
/// one who works there knows, and not its stock.
fn sells_at(g: &Ground, work: PlaceId) -> bool {
    let Some(l) = g.living else { return false };
    l.things.ids().into_iter().filter_map(|id| l.things.get(id).map(|t| (id, t.kind)))
        .any(|(id, kind)| matches!(kind, Kind::Counter | Kind::Shelf) && matches!(l.things.root(id), At::Room(p, _) if p == work))
}

/// What `me` would sell to `asker` now, asked about the place `at` (`None`: where the resident stands).
///
/// Reads, for the goods, only what `reply::would_sell` reads: what the resident carries or owns, and the stock of
/// its workplace while it stands inside. Where it does not stand at its workplace, the stock there is not read: the
/// answer is `Elsewhere` when that workplace sells, whatever lies on its shelves. A place that is not the
/// resident's workplace and not where it stands gives `NotASeller` (the resident has no sight of its goods).
pub(crate) fn wares(me: PersonId, asker: PersonId, at: Option<PlaceId>, g: &Ground, tr: &Trade) -> Wares {
    let stands = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place);
    let work = g.sim.world().people.get(me.index()).map(|p| p.work);
    let work_sells = work.is_some_and(|w| sells_at(g, w));
    let here = work.is_some() && stands == work;
    if let Some(asked) = at {
        if Some(asked) != stands {
            return match work {
                Some(w) if asked == w && work_sells => Wares::Elsewhere(w),
                _ => Wares::NotASeller,
            };
        }
    }
    let mut goods: Vec<Concept> = Vec::new();
    for kind in GOODS.into_iter().filter(|&k| reply::would_sell(k, me, asker, g, tr)) {
        if let Some(concept) = reply::concept_of(kind).filter(|c| !goods.contains(c)) {
            goods.push(concept);
            if goods.len() == WARES {
                break;
            }
        }
    }
    if !goods.is_empty() {
        return Wares::Goods(goods);
    }
    match work {
        Some(_) if work_sells && here => Wares::Empty,
        Some(w) if work_sells => Wares::Elsewhere(w),
        _ => Wares::NotASeller,
    }
}
