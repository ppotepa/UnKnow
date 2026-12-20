//! What a keeper puts before a customer: the public offer, the stock they hold
//! back, and what they would pay for the customer's things. The prices are the
//! ones `overmind::ask` and `overmind::bid` give; this module only decides what
//! is shown and what is for sale.

use kernel::PersonId;
use overmind::{ask, bid, Society};
use sim::Sim;
use world::items::{wanted_by, Item, Kind};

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
        t.soc.minds.adjust(keeper, customer, 30, -40, -70);
        let offer = public_offer(&t.soc, &t.sim, keeper, customer);
        assert_eq!(offer.len(), 1);
        assert_eq!(offer[0].price, None);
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
