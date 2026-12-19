//! What a resident has, and what another person may be said to have (packet P33a, commit 2). Read only: nothing here
//! words, decides or writes, and nothing calls it yet (P33 wires it in).
//!
//! Where a thing lies is `Thing.at`: `At::Held` in a person's hands, `At::Room` on a room's tiles, `In` or `On` another
//! thing. `Things::root` climbs the containers to the outer place. Whom a thing belongs to is `Thing.owner`:
//! `Owner::Person`, or `Owner::Place` for the stock of a workplace. The two are kept apart. A borrowed thing is held
//! and not owned, so it is not the resident's; the stock of its workplace is owned by the place, so it is not the
//! resident's either.
//!
//! Left out, because the engine does not tell it apart for residents:
//! - carried against worn: `At` has only `Held`, and no state is worn;
//! - coins: they sit in the ledger's personal account (`Ledger::coins`) and no `Kind` names them; `exchange::can_pay`
//!   answers whether there are any;
//! - the overmind's count (`world::items::Holdings`): a second book, whose sync with the things is not established (P04).
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use world::things::{At, Kind, Owner, ThingId};

use super::exchange::Standing;
use crate::handle::{self, Stand};
use crate::reply;
use crate::speech::Ground;

/// Where a thing of the resident's lies, as far as the engine tells it for a resident. `Carried` and `Worn` are not here:
/// the engine has `At::Held` and no worn state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum How {
    /// In the resident's hands: `At::Held(me)`, or inside a container the resident holds.
    InHand,
    /// On a tile of the resident's home: the root of the thing is `At::Room(home, _)`.
    AtHome,
    /// On a tile of the resident's workplace: the root of the thing is `At::Room(work, _)`.
    AtWork,
}

/// One lot the resident has, or another person may be said to have.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Hold {
    pub kind: Kind,
    pub qty: u16,
    pub how: How,
    /// Whom the thing belongs to. Every lot of `own` is `Owner::Person(me)`; `of` may give any owner.
    pub owner: Owner,
    /// How the resident comes by the fact: seen now, or owned and out of sight.
    pub standing: Standing,
}

/// What the resident can part with of a kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Part {
    /// This many, all its own and free to give or sell now.
    Yes(u16),
    /// It has some of its own, but it keeps them: its workplace is believed short of the kind (`motive::needed_kind`).
    NeedsIt,
    /// It has some, but none of it is its own: borrowed, or the stock of its workplace.
    NotMine,
    /// It has none it can reach.
    None,
}

/// The lots the resident has of its own, in id order: owned by `me`, and in its hands, at its home, or at its
/// workplace. A thing it owns that another person holds (a loan out) is left out: no `How` names it. A thing it holds
/// without owning, and the stock of its workplace, are left out too.
///
/// `Standing::Held` when the resident sees it now (`handle::visible` from its own stand, which includes what it holds);
/// `Standing::Believed` when it owns the thing and does not see it now. The `now` of the packet is not used: the
/// ground read is the state at the moment.
pub(crate) fn own(me: PersonId, g: &Ground, _now: GameTime) -> Vec<Hold> {
    let (Some(l), Some(person)) = (g.living, g.sim.world().people.get(me.index())) else { return Vec::new() };
    let Some(stand) = g.stands.iter().find(|s| s.who == me).copied() else { return Vec::new() };
    let others: Vec<Stand> = g.stands.iter().filter(|o| o.who != me).copied().collect();
    let seen = handle::visible(&l.things, &stand, &others);
    let mut out: Vec<Hold> = Vec::new();
    for id in l.things.ids() {
        let Some(t) = l.things.get(id) else { continue };
        if t.owner != Owner::Person(me) {
            continue;
        }
        let how = match l.things.root(id) {
            At::Held(p) if p == me => How::InHand,
            At::Room(p, _) if p == person.home => How::AtHome,
            At::Room(p, _) if p == person.work => How::AtWork,
            // Outside the list on purpose: in another person's hands, in a room that is neither home nor work,
            // or on a tile outdoors. `root` climbs `In` and `On` to the outer place, so they never reach this match.
            At::Held(_) | At::Room(_, _) | At::Tile(_) => continue,
            At::In(_) | At::On(_) => continue,
        };
        let standing = if seen.iter().any(|(s, _)| *s == id) { Standing::Held } else { Standing::Believed };
        out.push(Hold { kind: t.kind, qty: t.qty, how, owner: t.owner, standing });
    }
    out
}

/// What `me` may say `whom` has: only what `me` sees carried now. A thing `whom` holds is in the result when
/// `handle::visible` from `me`'s stand gives it, which is the engine's sight rule (holders within two tiles, and so on).
/// The contents of a closed container are not seen, so they are not in the result.
///
/// Never a purse (coins are not things) and never the stock of `whom`'s workplace or home, which `me` does not see.
/// What `me` believes with a kept belief is not here: the belief (`Minds::believes_knows` on `admit::stock_key`) says that
/// a person holds some of a kind and keeps no quantity, while `Hold.qty` is required. See the report.
pub(crate) fn of(me: PersonId, whom: PersonId, g: &Ground, _now: GameTime) -> Vec<Hold> {
    let Some(l) = g.living else { return Vec::new() };
    let Some(stand) = g.stands.iter().find(|s| s.who == me).copied() else { return Vec::new() };
    let others: Vec<Stand> = g.stands.iter().filter(|o| o.who != me).copied().collect();
    handle::visible(&l.things, &stand, &others)
        .into_iter()
        .filter_map(|(id, _)| l.things.get(id).copied().map(|t| (id, t)))
        .filter(|(id, _)| l.things.root(*id) == At::Held(whom))
        .map(|(_, t)| Hold { kind: t.kind, qty: t.qty, how: How::InHand, owner: t.owner, standing: Standing::Held })
        .collect()
}

/// What `me` can part with of `kind`, read by the rules that keep a resident from selling or giving its last goods.
///
/// The lots come from `reply::own_things` (held, owned, or the workplace's stock) and each is kept only when
/// `reply::in_stock` passes it, which refuses a borrowed thing and a workplace stock that is not in reach. A lot of
/// another owner is not the resident's to give: it makes `NotMine` when nothing of its own is left. `NeedsIt` is the
/// `motive::needed_kind` answer for the kind's concept: the workplace is believed short of it.
///
/// `reply::would_sell` is not called. It reads the price for one asker (`ask_for`), so it needs an asker and a `Trade`
/// that this signature does not carry; the price is not part of what the resident can give away.
pub(crate) fn can_part_with(me: PersonId, kind: Kind, g: &Ground) -> Part {
    let Some(l) = g.living else { return Part::None };
    let lots = reply::own_things(g, me, kind);
    if lots.is_empty() {
        return Part::None;
    }
    let mut mine: Vec<(ThingId, u16)> = Vec::new();
    let mut not_mine = false;
    for (id, qty) in lots {
        if !l.things.get(id).is_some_and(|t| t.owner == Owner::Person(me)) {
            not_mine = true;
            continue;
        }
        if reply::in_stock(g, me, id, qty) {
            mine.push((id, qty));
        }
    }
    if mine.is_empty() {
        return if not_mine { Part::NotMine } else { Part::None };
    }
    if let Some(concept) = reply::concept_of(kind) {
        if crate::motive::needed_kind(me, concept, g, g.sim.now()).is_some() {
            return Part::NeedsIt;
        }
    }
    Part::Yes(mine.iter().fold(0u16, |acc, &(_, qty)| acc.saturating_add(qty)))
}
