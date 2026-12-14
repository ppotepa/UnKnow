//! Buying and selling: the bargain on the table, and what a keeper asks or
//! pays. A price is never a number on a tag: it starts from the item's base
//! value and moves with the keeper's stock and need, how the keeper stands
//! toward the other side, and the mood of the town.

use kernel::{PersonId, Unit};
use world::items::Item;
use world::{Relation, Tension};

/// A keeper who trusts someone this little or less will not trade with them.
pub const DISTRUST: i8 = -30;

/// A bargain put to a keeper: `seller` hands over `count` of `item`, `buyer` pays `coins`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deal {
    pub seller: PersonId,
    pub buyer: PersonId,
    pub item: Item,
    pub count: u16,
    pub coins: u32,
}

/// The keeper's own goods weigh on the price: few in stock is dear, many is cheap.
/// 122% for the last one down to 82% for six or more.
fn scarcity(stock: u16) -> u32 {
    130 - stock.clamp(1, 6) as u32 * 8
}

/// How the keeper stands toward the other side: 70% for a close friend, 100% for
/// a stranger the town says nothing of, up to 130% for someone disliked.
fn regard(toward: Relation) -> u32 {
    (100 - (toward.liking as i32 + toward.trust as i32) / 4).clamp(70, 130) as u32
}

/// A tense town asks more and pays less: up to a quarter either way.
fn unease(mood: Tension) -> u32 {
    mood.level().0 as u32 * 25 / Unit::ONE.0 as u32
}

/// `base * a% * b% * c%`, rounded, never under one coin.
fn scale(base: u32, a: u32, b: u32, c: u32) -> u32 {
    ((base as u64 * a as u64 * b as u64 * c as u64 + 500_000) / 1_000_000).max(1) as u32
}

/// What a keeper with `stock` of an item asks for `count` of them. `None` when the
/// keeper distrusts the buyer or has too few.
pub fn ask(item: Item, count: u16, stock: u16, toward: Relation, mood: Tension) -> Option<u32> {
    if toward.trust <= DISTRUST || stock < count || count == 0 {
        return None;
    }
    Some(scale(item.base() * count as u32, scarcity(stock), regard(toward), 100 + unease(mood)))
}

/// What a keeper with `stock` of an item pays for `count` more. `None` when the
/// keeper distrusts the seller or has no use for it. Need falls from 60% of the
/// base with nothing in stock to 30% with six.
pub fn bid(item: Item, count: u16, stock: u16, wanted: bool, toward: Relation, mood: Tension) -> Option<u32> {
    if toward.trust <= DISTRUST || !wanted || count == 0 {
        return None;
    }
    let need = 60 - stock.min(6) as u32 * 5;
    Some(scale(item.base() * count as u32, need, 200 - regard(toward), 100 - unease(mood)))
}

/// How far from the fair price a keeper will go after the contest: the share of
/// the asking price they still accept, in percent.
/// A partly won contest still brings a keeper down to four fifths, so that a
/// haggle with a stranger works sometimes, and more often for a skilled tongue.
pub fn give_way(outcome: talk::Outcome) -> u32 {
    match outcome {
        talk::Outcome::Yields => 72,
        talk::Outcome::Partly => 80,
        _ => 100,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_friend_pays_less_and_a_distrusted_buyer_nothing() {
        let friend = Relation { familiarity: 60, liking: 50, trust: 40 };
        let calm = Tension::ZERO;
        let f = ask(Item::Coat, 1, 2, friend, calm).unwrap();
        let s = ask(Item::Coat, 1, 2, Relation::STRANGER, calm).unwrap();
        assert!(f < s, "{f} {s}");
        assert_eq!(ask(Item::Coat, 1, 2, Relation { trust: -40, ..Relation::STRANGER }, calm), None);
        assert_eq!(ask(Item::Coat, 3, 2, friend, calm), None);
    }

    #[test]
    fn stock_and_mood_move_the_price() {
        let r = Relation::STRANGER;
        let tense = Tension { anxiety: Unit::ONE, irritability: Unit::ONE, suspicion: Unit::ONE };
        assert!(ask(Item::Spear, 1, 1, r, Tension::ZERO) > ask(Item::Spear, 1, 6, r, Tension::ZERO));
        assert!(ask(Item::Spear, 1, 3, r, tense) > ask(Item::Spear, 1, 3, r, Tension::ZERO));
        assert!(bid(Item::Hide, 1, 0, true, r, Tension::ZERO) > bid(Item::Hide, 1, 6, true, r, Tension::ZERO));
        assert_eq!(bid(Item::Hide, 1, 0, false, r, Tension::ZERO), None);
    }
}
