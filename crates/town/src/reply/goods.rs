//! The goods of a reply: the flat prices and limits of the stock rules, and the words and kinds that name a good.

use super::*;

/// The number of the record of the person spoken to in the context of a decision: the record of
/// the speaker is 0, and the one faced follows it (3S6 never drops either).
pub const FACING_RECORD: u8 = 1;

/// Coins one measure of grain is asked for (organic mode: grain has no item of its own).
pub const GRAIN_UNIT: u32 = 3;

/// Coins one measure of flour is asked for (organic mode): from someone the seller likes, and from
/// anyone else.
pub const FLOUR_NEIGHBOUR: u32 = 3;

pub const FLOUR_OTHER: u32 = 4;

/// Liking and familiarity from which a seller gives what is asked for nothing.
pub const GIFT_LIKING: i8 = 70;

pub const GIFT_FAMILIAR: u8 = 60;

/// How many a seller offers when the request names no number ("some wheat").
pub const LOT: u32 = 2;

/// The most coins one unit of a needed thing is worth to a buyer who is short of it.
pub const CEILING: u32 = 5;

/// The lowest total a seller takes for an asked total: two thirds, rounded up.
pub fn floor_of(ask: u32) -> u32 {
    (ask - ask / 3).max(1)
}

/// How far a seller comes down at one "too much": a fifth of the standing price, at least one
/// coin, and never below the floor.
pub fn lowered(standing: u32, ask: u32) -> u32 {
    standing.saturating_sub((standing / 5).max(1)).max(floor_of(ask)).min(standing)
}

/// The open offers as the language names them, by the id of the thing offered.
pub fn open_offers(open: &[Quote], g: &Ground) -> Vec<lingua::speech_plan::OpenOffer> {
    open.iter()
        .filter_map(|q| {
            let t = g.living?.things.get(q.thing)?;
            Some(lingua::speech_plan::OpenOffer { id: q.thing.0, item: concept_of(t.kind)?, qty: u32::from(q.qty), coins: q.coins })
        })
        .collect()
}

/// The concept of a kind of thing, when the language has a word for it.
pub fn concept_of(k: Kind) -> Option<Concept> {
    Some(match k {
        Kind::Loaf => Concept::Bread,
        Kind::Stew => Concept::Meal,
        Kind::Axe => Concept::Axe,
        Kind::Saw => Concept::Saw,
        Kind::Hammer => Concept::Hammer,
        Kind::Wood => Concept::Wood,
        Kind::Plank => Concept::Plank,
        Kind::Notebook => Concept::Notebook,
        Kind::Table => Concept::Table,
        Kind::Bowl => Concept::Bowl,
        Kind::Cup => Concept::Cup,
        Kind::Key => Concept::Key,
        Kind::Lamp => Concept::Candle,
        Kind::Basket => Concept::Basket,
        Kind::Grain => Concept::Grain,
        Kind::Flour => Concept::Flour,
        _ => return None,
    })
}

/// The identity of a good is independent of which stock happens to be available.
pub fn kind_for(c: Concept, _me: PersonId, _g: &Ground, _organic: bool) -> Option<Kind> {
    kind_of(c)
}

/// The good a word means to one who has goods: the good it names, else, for a wider word ("food", "a tool"), the first held
/// here that is one.
pub(in crate::reply) fn ware_meant(c: Concept, me: PersonId, g: &Ground) -> Option<Kind> {
    kind_of(c).or_else(|| {
        let wider = |k: &Kind| concept_of(*k).is_some_and(|x| lingua::mcl::dict::is_a(x.mcl(), c.mcl()));
        GOODS.into_iter().filter(|_| c != Concept::Thing).find(|k| wider(k) && !own_things(g, me, *k).is_empty())
    })
}

pub(crate) const GOODS: [Kind; 16] = [
    Kind::Loaf, Kind::Stew, Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Wood, Kind::Plank, Kind::Notebook,
    Kind::Table, Kind::Bowl, Kind::Cup, Kind::Key, Kind::Lamp, Kind::Basket, Kind::Grain, Kind::Flour,
];

/// The kind of thing a concept names, when there is one.
pub fn kind_of(c: Concept) -> Option<Kind> {
    if c == Concept::Wheat { return Some(Kind::Grain); }
    GOODS.into_iter().find(|&k| concept_of(k) == Some(c))
}

pub(crate) fn item_of(k: Kind) -> Option<Item> {
    match k {
        Kind::Loaf => Some(Item::Bread),
        _ => None,
    }
}
