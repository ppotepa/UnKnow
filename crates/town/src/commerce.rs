//! What a keeper puts before a customer: the public offer, the stock they hold
//! back, and what they would pay for the customer's things. The prices are the
//! ones `overmind::ask` and `overmind::bid` give; this module only decides what
//! is shown and what is for sale.

use crate::Life;
use kernel::{Hash64, PersonId};
use overmind::{ask, bid, Done, Exchange, Note, Op, Society};
use sim::Sim;
use world::items::{wanted_by, Item, Kind};

/// The trades kept for each person.
pub const KEPT_TRADES: usize = 16;

/// One trade that was carried out through the exchange: goods one way, coins the other.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TradeRecord {
    /// The day it was made.
    pub day: u32,
    pub keeper: PersonId,
    pub customer: PersonId,
    pub lines: Vec<(Item, u16)>,
    pub coins: u32,
}

/// The last `KEPT_TRADES` trades of each person who took part in one, oldest first.
#[derive(Clone, Default, Debug)]
pub struct Trades {
    /// Sorted by person.
    by: Vec<(PersonId, Vec<TradeRecord>)>,
}

impl Trades {
    /// True when no trade was ever kept (and so nothing is hashed).
    pub fn is_empty(&self) -> bool {
        self.by.is_empty()
    }

    /// The trades `who` took part in, oldest first; at most `KEPT_TRADES`.
    pub fn of(&self, who: PersonId) -> &[TradeRecord] {
        match self.by.binary_search_by_key(&who, |e| e.0) {
            Ok(k) => &self.by[k].1,
            Err(_) => &[],
        }
    }

    fn push(&mut self, who: PersonId, rec: TradeRecord) {
        let k = match self.by.binary_search_by_key(&who, |e| e.0) {
            Ok(k) => k,
            Err(k) => {
                self.by.insert(k, (who, Vec::new()));
                k
            }
        };
        let list = &mut self.by[k].1;
        if list.len() == KEPT_TRADES {
            list.remove(0);
        }
        list.push(rec);
    }

    /// Keeps one trade for the keeper and for the customer.
    pub fn record(&mut self, rec: TradeRecord) {
        let (keeper, customer) = (rec.keeper, rec.customer);
        self.push(keeper, rec.clone());
        if customer != keeper {
            self.push(customer, rec);
        }
    }

    /// Feeds every kept trade into a hash, in order.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u64(self.by.len() as u64);
        for (who, list) in &self.by {
            h.u32(who.0).u64(list.len() as u64);
            for r in list {
                h.u32(r.day).u32(r.keeper.0).u32(r.customer.0).u32(r.coins).u64(r.lines.len() as u64);
                for &(item, n) in &r.lines {
                    h.u8(item as u8).u16(n);
                }
            }
        }
    }
}

/// The goods and coins a listener's operations moved as one trade: who sold, who bought, what, how
/// many and for how many coins. None when no goods were given for coins paid back.
pub(crate) fn trade_of(done: &[Done]) -> Option<(PersonId, PersonId, Item, u16, u32)> {
    let ran = |d: &&Done| d.note == Note::Done;
    let (seller, buyer, item, n) = done.iter().filter(ran).find_map(|d| match d.op {
        Op::Give { from, to, item, n } => Some((from, to, item, n)),
        _ => None,
    })?;
    let coins = done.iter().filter(ran).find_map(|d| match d.op {
        Op::Pay { from, to, n } if from == buyer && to == seller => Some(n),
        _ => None,
    })?;
    Some((seller, buyer, item, n, coins))
}

impl Life {
    /// The last trades `who` took part in, oldest first, at most sixteen.
    pub fn last_trades(&self, who: PersonId) -> &[TradeRecord] {
        self.trades.of(who)
    }

    /// Keeps a trade that went through the exchange (a `Deal` carried out by `overmind::apply`): to be
    /// called with the exchange `exchange_kept` returned, after the purses were settled. `keeper` is
    /// the one who deals for a living; the other party is the customer. False when the exchange
    /// carried out no trade between them.
    pub fn record_exchange(&mut self, day: u32, keeper: PersonId, ex: &Exchange) -> bool {
        let Some((seller, buyer, item, n, coins)) = trade_of(&ex.done) else { return false };
        if keeper != seller && keeper != buyer {
            return false;
        }
        let customer = if keeper == seller { buyer } else { seller };
        self.trades.record(TradeRecord { day, keeper, customer, lines: vec![(item, n)], coins });
        true
    }

    /// Keeps a trade made some other way (a lot settled line by line).
    pub fn record_trade(&mut self, rec: TradeRecord) {
        self.trades.record(rec);
    }
}

/// One line of what a keeper puts before a customer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OfferLine {
    pub item: Item,
    /// How many the keeper shows: what they hold less what they keep back.
    pub shown: u16,
    /// The ask for one; `None` when the keeper will not deal with this customer.
    pub price: Option<u32>,
}

/// Units of `item` the keeper keeps for their own use. Today: 0 for all but the food of a
/// keeper with a household, and then 1. Integer, deterministic.
pub fn reserved(soc: &Society, keeper: PersonId, item: Item) -> u16 {
    u16::from(item.kind() == Kind::Food && !soc.minds.kin_of(keeper).is_empty())
}

/// The public offer: only what the keeper would sell. Stock held back (see `reserved`) is not
/// shown and not sold. The price of one is asked of the stock that is shown.
pub fn public_offer(soc: &Society, sim: &Sim, keeper: PersonId, customer: PersonId) -> Vec<OfferLine> {
    let Some(held) = soc.goods.get(keeper.index()) else { return Vec::new() };
    let (toward, _) = soc.standing(keeper, customer);
    let mood = sim.mood();
    held.items()
        .into_iter()
        .filter_map(|(item, count)| {
            let shown = count.saturating_sub(reserved(soc, keeper, item));
            (shown > 0).then(|| OfferLine { item, shown, price: ask(item, 1, shown, toward, mood) })
        })
        .collect()
}

/// The coins the keeper would pay the customer for one of the customer's items, if any:
/// the keeper has a use for it, trusts the customer and can pay.
pub fn buy_line(soc: &Society, sim: &Sim, keeper: PersonId, customer: PersonId, item: Item) -> Option<u32> {
    let held = soc.goods.get(keeper.index())?;
    let (toward, _) = soc.standing(keeper, customer);
    let wanted = soc.trades.get(keeper.index()).is_some_and(|t| wanted_by(t, item));
    bid(item, 1, held.count(item), wanted, toward, sim.mood()).filter(|&p| p <= held.coins)
}

/// A small town for the tests of this module and of `interaction`: one world, its society and board.
#[cfg(test)]
pub(crate) mod fixture {
    use crate::{Board, Life};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    pub(crate) struct Town {
        pub sim: Sim,
        pub soc: Society,
        pub board: Board,
        pub life: Life,
    }

    /// The generated town of seed 1, as it stands at its start.
    pub(crate) fn town() -> Town {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let h = kernel::Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let life = Life::new(&sim, &mut soc);
        Town { sim, soc, board, life }
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::town;
    use super::*;
    use world::items::Holdings;

    /// A keeper of person 1 with no household, holding exactly `stock`.
    fn keeper_with(stock: &[(Item, u16)]) -> (super::fixture::Town, PersonId, PersonId) {
        let mut t = town();
        let (keeper, customer) = (PersonId(1), PersonId(0));
        t.soc.trades[keeper.index()] = "keeper".to_string();
        t.soc.minds.set_kin(keeper, Vec::new());
        let mut h = Holdings { coins: 50, ..Holdings::default() };
        for &(i, n) in stock {
            h.add(i, n);
        }
        t.soc.goods[keeper.index()] = h;
        (t, keeper, customer)
    }

    #[test]
    fn reserved_stock_is_not_in_the_public_offer() {
        let (mut t, keeper, customer) = keeper_with(&[(Item::Bread, 2), (Item::Hide, 2)]);
        t.soc.minds.set_kin(keeper, vec![PersonId(2)]);
        assert_eq!(reserved(&t.soc, keeper, Item::Bread), 1);
        assert_eq!(reserved(&t.soc, keeper, Item::Hide), 0);
        let offer = public_offer(&t.soc, &t.sim, keeper, customer);
        let bread = offer.iter().find(|l| l.item == Item::Bread).expect("bread is shown");
        assert_eq!(bread.shown, 1);
        assert_eq!(offer.iter().find(|l| l.item == Item::Hide).map(|l| l.shown), Some(2));
    }

    #[test]
    fn a_keeper_with_no_shown_stock_offers_nothing() {
        let (mut t, keeper, customer) = keeper_with(&[(Item::Bread, 1)]);
        t.soc.minds.set_kin(keeper, vec![PersonId(2)]);
        assert!(public_offer(&t.soc, &t.sim, keeper, customer).is_empty());
        t.soc.goods[keeper.index()] = Holdings::default();
        assert!(public_offer(&t.soc, &t.sim, keeper, customer).is_empty());
    }

    #[test]
    fn the_public_offer_prices_match_shop_price_of() {
        let (t, keeper, customer) = keeper_with(&[(Item::Coat, 2), (Item::Draught, 3)]);
        let (toward, _) = t.soc.standing(keeper, customer);
        let mood = t.sim.mood();
        let offer = public_offer(&t.soc, &t.sim, keeper, customer);
        assert_eq!(offer.len(), 2);
        for line in offer {
            let held = t.soc.goods[keeper.index()].count(line.item);
            assert_eq!(line.price, ask(line.item, 1, held, toward, mood), "{:?}", line.item);
        }
    }

    #[test]
    fn a_distrusted_customer_is_shown_wares_without_a_price() {
        let (mut t, keeper, customer) = keeper_with(&[(Item::Coat, 2)]);
        t.soc.minds.adjust(keeper, customer, 30, -40, -200);
        let offer = public_offer(&t.soc, &t.sim, keeper, customer);
        assert_eq!(offer.len(), 1);
        assert_eq!(offer[0].price, None);
    }

    fn trade_rec(day: u32, keeper: PersonId, customer: PersonId) -> TradeRecord {
        TradeRecord { day, keeper, customer, lines: vec![(Item::Bread, 1)], coins: 2 }
    }

    #[test]
    fn trade_history_keeps_sixteen() {
        let mut t = town();
        let (keeper, customer, other) = (PersonId(1), PersonId(0), PersonId(2));
        for day in 0..20 {
            t.life.record_trade(trade_rec(day, keeper, customer));
        }
        t.life.record_trade(trade_rec(20, other, customer));
        let kept = t.life.last_trades(keeper);
        assert_eq!(kept.len(), KEPT_TRADES);
        assert_eq!((kept[0].day, kept[KEPT_TRADES - 1].day), (4, 19));
        assert_eq!(t.life.last_trades(customer).len(), KEPT_TRADES, "the customer keeps theirs too");
        assert_eq!(t.life.last_trades(customer)[KEPT_TRADES - 1].day, 20);
        assert_eq!(t.life.last_trades(other).len(), 1);
        assert!(t.life.last_trades(PersonId(9)).is_empty());
    }

    #[test]
    fn a_carried_out_deal_is_a_trade_and_a_dropped_one_is_not() {
        let (keeper, customer) = (PersonId(1), PersonId(0));
        let give = Op::Give { from: keeper, to: customer, item: Item::Bread, n: 2 };
        let pay = Op::Pay { from: customer, to: keeper, n: 5 };
        let done = |op: &Op, note| Done { op: op.clone(), note, change: None, told: None };
        let both = [done(&give, Note::Done), done(&pay, Note::Done)];
        assert_eq!(trade_of(&both), Some((keeper, customer, Item::Bread, 2, 5)));
        assert_eq!(trade_of(&[done(&give, Note::Done), done(&pay, Note::Dropped)]), None);
        assert_eq!(trade_of(&[done(&give, Note::Done)]), None, "a gift is no trade");
    }

    #[test]
    fn a_keeper_buys_only_what_their_trade_wants_and_can_pay_for() {
        let (mut t, keeper, customer) = keeper_with(&[]);
        assert!(buy_line(&t.soc, &t.sim, keeper, customer, Item::Bread).is_some());
        assert_eq!(buy_line(&t.soc, &t.sim, keeper, customer, Item::Spear), None);
        t.soc.goods[keeper.index()].coins = 0;
        assert_eq!(buy_line(&t.soc, &t.sim, keeper, customer, Item::Bread), None);
    }
}
