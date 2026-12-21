//! Buying and selling: the bargain on the table, and what a keeper asks or
//! pays. A price is never a number on a tag: it starts from the item's base
//! value and moves with the keeper's stock and need, how the keeper stands
//! toward the other side, and the mood of the town.

use kernel::{PersonId, Unit};
use world::items::{Holdings, Item};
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

/// The most kinds of goods in one lot.
pub const LOT_LINES: usize = 4;

/// One or more kinds of goods changing hands, with one total price. At most `LOT_LINES` lines, no
/// repeated item, every count above zero.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Lot {
    pub seller: PersonId,
    pub buyer: PersonId,
    pub lines: Vec<(Item, u16)>,
    /// The coins the buyer pays in all, beside the swap.
    pub coins: u32,
    /// Goods the buyer gives in part payment (barter); may be empty.
    pub swap: Vec<(Item, u16)>,
}

/// True when the lines may make a lot: no more than `LOT_LINES`, no item twice, no count of zero.
/// An empty list is fine only where `may_be_empty` says so (the swap of a lot).
fn lines_fit(lines: &[(Item, u16)], may_be_empty: bool) -> bool {
    (may_be_empty || !lines.is_empty())
        && lines.len() <= LOT_LINES
        && lines.iter().enumerate().all(|(i, &(item, n))| n > 0 && lines[..i].iter().all(|&(other, _)| other != item))
}

/// The share of the summed asks a lot of this many units costs, in percent: 100 for one or two,
/// 95 for three or four, 90 for five or more.
fn lot_discount(units: u32) -> u32 {
    match units {
        0..=2 => 100,
        3..=4 => 95,
        _ => 90,
    }
}

/// `sum * pct / 100`, rounded half up, never under one coin, kept within `u32`.
fn percent_of(sum: u64, pct: u32) -> u32 {
    ((sum * pct as u64 + 50) / 100).clamp(1, u32::MAX as u64) as u32
}

/// The keeper's asking price for a lot: the sum of `ask` per line, with no discount. This is the
/// price the exchange (`Rules`' `trade`) accepts line by line, so it is the price shown by default.
/// `None` if the lines do not make a lot or any line is refused.
pub fn ask_lot(lines: &[(Item, u16)], held: &Holdings, toward: Relation, mood: Tension) -> Option<u32> {
    if !lines_fit(lines, false) {
        return None;
    }
    let mut sum = 0u64;
    for &(item, n) in lines {
        sum += ask(item, n, held.count(item), toward, mood)? as u64;
    }
    Some(sum.clamp(1, u32::MAX as u64) as u32)
}

/// The lowest price a keeper may concede for a lot through the haggle: `ask_lot` less the lot
/// discount (3 to 4 units 95%, 5 or more 90%, rounded half up, never under one coin, never above
/// the ask). A concession, not a price on show: a lot sells under its asks only by this floor, which
/// the haggle (`Haggle`) reaches and the exchange has the last word over. `None` as `ask_lot`.
pub fn lot_floor(lines: &[(Item, u16)], held: &Holdings, toward: Relation, mood: Tension) -> Option<u32> {
    let ask = ask_lot(lines, held, toward, mood)?;
    let units: u32 = lines.iter().map(|&(_, n)| n as u32).sum();
    Some(percent_of(ask as u64, lot_discount(units)).min(ask))
}

/// The bid for a lot the keeper buys: the sum of `bid` per line, no discount. `None` if the lines
/// do not make a lot or any line is refused.
pub fn bid_lot(lines: &[(Item, u16)], held: &Holdings, wanted: &dyn Fn(Item) -> bool, toward: Relation, mood: Tension) -> Option<u32> {
    if !lines_fit(lines, false) {
        return None;
    }
    let mut sum = 0u64;
    for &(item, n) in lines {
        sum += bid(item, n, held.count(item), wanted(item), toward, mood)? as u64;
    }
    Some(sum.min(u32::MAX as u64) as u32)
}

/// The coins still due once goods worth `swap_value` are given in part payment. A swap worth more
/// than the total is allowed and leaves nothing due; change is not given.
pub fn coins_due(total: u32, swap_value: u32) -> u32 {
    total.saturating_sub(swap_value)
}

/// A haggle in progress. `ask` is what the keeper wants now; `floor` is the lowest they will take
/// (the first ask times `give_way` percent); `patience` falls by one at each refused or countered offer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Haggle {
    pub ask: u32,
    pub floor: u32,
    pub patience: u8,
}

/// How the keeper answers an offer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reply {
    /// The keeper takes it, at this many coins.
    Accept(u32),
    /// The keeper will take this much instead.
    Counter(u32),
    /// The keeper has had enough.
    Refuse,
}

impl Haggle {
    /// Starts at `ask` for a seller. `give_way_pct` comes from `give_way(outcome)`; `patience`
    /// from the keeper's temperament (3 to 6). The floor is rounded half up and never above the ask.
    pub fn new(ask: u32, give_way_pct: u32, patience: u8) -> Haggle {
        let floor = ((ask as u64 * give_way_pct as u64 + 50) / 100).min(ask as u64) as u32;
        Haggle { ask, floor, patience }
    }

    /// The keeper answers an offer of `offer` coins for the whole lot. At or above the ask: accept
    /// (never more than the ask). Below the floor: counter with the midpoint of ask and floor, rounded
    /// up, while patience lasts, else refuse. From the floor up to the ask: counter with the larger of
    /// the floor and the midpoint of offer and ask, unless the offer already reaches it. Each counter
    /// lowers `ask` to it, and every call that does not accept costs one patience.
    pub fn respond(&mut self, offer: u32) -> Reply {
        if offer >= self.ask {
            return Reply::Accept(offer.min(self.ask));
        }
        let counter = if offer < self.floor {
            if self.patience == 0 {
                return Reply::Refuse;
            }
            ((self.ask as u64 + self.floor as u64 + 1) / 2) as u32
        } else {
            let c = (((offer as u64 + self.ask as u64 + 1) / 2) as u32).max(self.floor);
            if offer >= c {
                return Reply::Accept(offer);
            }
            c
        };
        let counter = counter.max(self.floor);
        self.ask = counter.min(self.ask);
        self.patience = self.patience.saturating_sub(1);
        Reply::Counter(counter)
    }
}

/// Why a lot cannot be settled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The seller holds fewer of this item than the lot says.
    SellerLacks(Item),
    BuyerLacksCoins,
    /// The buyer holds fewer of this item than they would give in part payment.
    BuyerLacksSwap(Item),
    /// The lot has no lines, too many, a repeated item or a count of zero.
    Empty,
}

/// Checks every line against both holdings before moving anything; then moves goods and coins
/// at once, or changes nothing. The seller's goods go to the buyer, the swap goods and the coins
/// to the seller. Counts and coins saturate at their limits and never wrap.
pub fn settle_lot(lot: &Lot, seller: &mut Holdings, buyer: &mut Holdings) -> Result<(), Refusal> {
    if !lines_fit(&lot.lines, false) || !lines_fit(&lot.swap, true) {
        return Err(Refusal::Empty);
    }
    if let Some(&(item, _)) = lot.lines.iter().find(|&&(item, n)| seller.count(item) < n) {
        return Err(Refusal::SellerLacks(item));
    }
    if let Some(&(item, _)) = lot.swap.iter().find(|&&(item, n)| buyer.count(item) < n) {
        return Err(Refusal::BuyerLacksSwap(item));
    }
    if buyer.coins < lot.coins {
        return Err(Refusal::BuyerLacksCoins);
    }
    for &(item, n) in &lot.lines {
        seller.take(item, n);
        buyer.add(item, n);
    }
    for &(item, n) in &lot.swap {
        buyer.take(item, n);
        seller.add(item, n);
    }
    buyer.coins -= lot.coins;
    seller.coins = seller.coins.saturating_add(lot.coins);
    Ok(())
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

    fn held(items: &[(Item, u16)], coins: u32) -> Holdings {
        let mut h = Holdings { coins, ..Holdings::default() };
        for &(i, n) in items {
            h.add(i, n);
        }
        h
    }

    fn lot(lines: &[(Item, u16)], coins: u32, swap: &[(Item, u16)]) -> Lot {
        Lot { seller: PersonId(1), buyer: PersonId(2), lines: lines.to_vec(), coins, swap: swap.to_vec() }
    }

    #[test]
    fn a_lot_is_asked_at_the_sum_and_conceded_at_the_floor() {
        let (r, calm) = (Relation::STRANGER, Tension::ZERO);
        let stock = held(&[(Item::Spear, 6)], 0);
        let sum = ask(Item::Spear, 3, 6, r, calm).unwrap() as u64;
        assert_eq!(ask_lot(&[(Item::Spear, 3)], &stock, r, calm), Some(sum as u32), "no discount on show");
        let floor3 = lot_floor(&[(Item::Spear, 3)], &stock, r, calm).unwrap();
        assert_eq!(floor3, ((sum * 95 + 50) / 100).max(1) as u32);
        assert!(floor3 <= sum as u32, "{floor3} {sum}");
        // One or two units concede nothing, five or more a tenth.
        assert_eq!(lot_floor(&[(Item::Spear, 2)], &stock, r, calm), ask(Item::Spear, 2, 6, r, calm));
        let five = ask(Item::Spear, 5, 6, r, calm).unwrap() as u64;
        assert_eq!(lot_floor(&[(Item::Spear, 5)], &stock, r, calm), Some(((five * 90 + 50) / 100).max(1) as u32));
        assert_eq!(lot_floor(&[], &stock, r, calm), None);
    }

    #[test]
    fn ask_lot_is_none_if_one_line_is_refused() {
        let (r, calm) = (Relation::STRANGER, Tension::ZERO);
        let stock = held(&[(Item::Spear, 2), (Item::Knife, 1)], 0);
        assert!(ask_lot(&[(Item::Spear, 1), (Item::Knife, 1)], &stock, r, calm).is_some());
        assert_eq!(ask_lot(&[(Item::Spear, 1), (Item::Knife, 2)], &stock, r, calm), None, "more than held");
        assert_eq!(ask_lot(&[(Item::Spear, 1), (Item::Bow, 1)], &stock, r, calm), None, "none of it held");
        assert_eq!(ask_lot(&[(Item::Spear, 1)], &stock, Relation { trust: -40, ..r }, calm), None, "distrusted");
        assert_eq!(ask_lot(&[(Item::Spear, 1), (Item::Spear, 1)], &stock, r, calm), None, "a repeated item");
        assert_eq!(ask_lot(&[], &stock, r, calm), None);
        let wanted = |i: Item| i == Item::Spear;
        assert!(bid_lot(&[(Item::Spear, 1)], &stock, &wanted, r, calm).is_some());
        assert_eq!(bid_lot(&[(Item::Spear, 1), (Item::Knife, 1)], &stock, &wanted, r, calm), None);
    }

    #[test]
    fn haggle_accepts_at_or_above_the_ask() {
        let mut h = Haggle::new(100, 80, 4);
        assert_eq!(h.respond(100), Reply::Accept(100));
        assert_eq!(h.respond(130), Reply::Accept(100));
        assert_eq!(h.patience, 4, "an accepted offer costs no patience");
    }

    #[test]
    fn haggle_counters_above_the_floor_and_never_below() {
        let mut h = Haggle::new(100, 80, 5);
        assert_eq!(h.floor, 80);
        match h.respond(85) {
            Reply::Counter(c) => assert!((86..100).contains(&c) && c >= h.floor, "{c}"),
            other => panic!("{other:?}"),
        }
        let mut low = Haggle::new(100, 80, 5);
        for _ in 0..5 {
            match low.respond(1) {
                Reply::Counter(c) => assert!(c >= 80, "{c}"),
                other => panic!("{other:?}"),
            }
            assert!(low.ask >= 80);
        }
    }

    #[test]
    fn haggle_refuses_when_patience_runs_out() {
        let mut h = Haggle::new(100, 80, 2);
        assert!(matches!(h.respond(10), Reply::Counter(_)));
        assert!(matches!(h.respond(10), Reply::Counter(_)));
        assert_eq!(h.patience, 0);
        assert_eq!(h.respond(10), Reply::Refuse);
        let now = h.ask;
        assert!(now < 100);
        assert_eq!(h.respond(100), Reply::Accept(now), "the lowered ask still stands once they are tired");
    }

    #[test]
    fn the_counter_falls_with_each_round() {
        let mut h = Haggle::new(100, 80, 6);
        let counters: Vec<u32> = (0..3)
            .map(|_| match h.respond(1) {
                Reply::Counter(c) => c,
                other => panic!("{other:?}"),
            })
            .collect();
        assert!(counters[0] > counters[1] && counters[1] > counters[2], "{counters:?}");
        assert!(counters.iter().all(|&c| c >= 80 && c < 100));
        assert_eq!(h.ask, counters[2]);
    }

    #[test]
    fn a_better_give_way_lowers_the_floor() {
        let yields = Haggle::new(100, give_way(talk::Outcome::Yields), 4);
        let partly = Haggle::new(100, give_way(talk::Outcome::Partly), 4);
        let firm = Haggle::new(100, give_way(talk::Outcome::Yields) + 28, 4);
        assert!(yields.floor < partly.floor && partly.floor < firm.floor, "{yields:?} {partly:?} {firm:?}");
        assert_eq!(firm.floor, 100);
    }

    #[test]
    fn settle_moves_goods_and_coins_together() {
        let mut seller = held(&[(Item::Spear, 3), (Item::Knife, 1)], 5);
        let mut buyer = held(&[], 50);
        let l = lot(&[(Item::Spear, 2), (Item::Knife, 1)], 30, &[]);
        assert_eq!(settle_lot(&l, &mut seller, &mut buyer), Ok(()));
        assert_eq!((seller.count(Item::Spear), seller.count(Item::Knife), seller.coins), (1, 0, 35));
        assert_eq!((buyer.count(Item::Spear), buyer.count(Item::Knife), buyer.coins), (2, 1, 20));
        assert_eq!(settle_lot(&lot(&[(Item::Spear, 1)], 99, &[]), &mut seller, &mut buyer), Err(Refusal::BuyerLacksCoins));
        assert_eq!(settle_lot(&lot(&[], 1, &[]), &mut seller, &mut buyer), Err(Refusal::Empty));
    }

    #[test]
    fn settle_changes_nothing_when_a_later_line_fails() {
        let mut seller = held(&[(Item::Spear, 3)], 5);
        let mut buyer = held(&[], 50);
        let (s0, b0) = (seller, buyer);
        let l = lot(&[(Item::Spear, 1), (Item::Knife, 1)], 10, &[]);
        assert_eq!(settle_lot(&l, &mut seller, &mut buyer), Err(Refusal::SellerLacks(Item::Knife)));
        assert_eq!((seller, buyer), (s0, b0));
        let l = lot(&[(Item::Spear, 1)], 10, &[(Item::Hide, 1)]);
        assert_eq!(settle_lot(&l, &mut seller, &mut buyer), Err(Refusal::BuyerLacksSwap(Item::Hide)));
        assert_eq!((seller, buyer), (s0, b0));
    }

    #[test]
    fn settle_with_a_swap_moves_both_ways() {
        let mut seller = held(&[(Item::Spear, 2)], 0);
        let mut buyer = held(&[(Item::Hide, 3)], 10);
        let l = lot(&[(Item::Spear, 1)], 4, &[(Item::Hide, 2)]);
        assert_eq!(settle_lot(&l, &mut seller, &mut buyer), Ok(()));
        assert_eq!((seller.count(Item::Spear), seller.count(Item::Hide), seller.coins), (1, 2, 4));
        assert_eq!((buyer.count(Item::Spear), buyer.count(Item::Hide), buyer.coins), (1, 1, 6));
        assert_eq!(coins_due(10, 7), 3);
        assert_eq!(coins_due(10, 25), 0, "a swap worth more leaves nothing due and no change");
    }

    #[test]
    fn overflow_of_counts_saturates_not_wraps() {
        let mut seller = held(&[(Item::Spear, 5), (Item::Hide, u16::MAX)], u32::MAX - 1);
        let mut buyer = held(&[(Item::Spear, u16::MAX - 1), (Item::Hide, 1)], 10);
        let l = lot(&[(Item::Spear, 5)], 10, &[(Item::Hide, 1)]);
        assert_eq!(settle_lot(&l, &mut seller, &mut buyer), Ok(()));
        assert_eq!(buyer.count(Item::Spear), u16::MAX);
        assert_eq!(seller.count(Item::Hide), u16::MAX);
        assert_eq!(seller.coins, u32::MAX);
        let units = [(Item::Spear, u16::MAX), (Item::Knife, u16::MAX), (Item::Bow, u16::MAX), (Item::Hide, u16::MAX)];
        let everything = held(&units, 0);
        assert!(ask_lot(&units, &everything, Relation::STRANGER, Tension::ZERO).is_some());
    }
}
