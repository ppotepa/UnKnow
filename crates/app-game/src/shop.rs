//! Trade and the player's things: the keeper's wares at their price, the
//! bargain the player puts to them, and the inventory where items are used.

use crate::converse::{Item as Row, Pick};
use crate::game::Game;
use kernel::rng::stream;
use kernel::{draw, PersonId};
use overmind::{ask, bid, Deal, Moment, Op};
use talk::{Act, Tone};
use world::items::{wanted_by, Item, Kind};
use world::{Attribute, Tension};

/// A haggle offers this share of the asking price, in percent.
const HAGGLE_DOWN: u32 = 80;
/// A haggle asks this share of the keeper's bid, in percent.
const HAGGLE_UP: u32 = 125;

impl Game {
    /// What `keeper` asks for one of an item (`selling` false), or pays for
    /// one of the player's (`selling` true). `None` when they will not deal.
    pub fn price_of(&self, keeper: PersonId, item: Item, selling: bool) -> Option<u32> {
        let (toward, _) = self.soc.standing(keeper, self.player);
        let held = &self.soc.goods[keeper.index()];
        let mood = self.sim.mood();
        if selling {
            let wanted = wanted_by(&self.soc.trades[keeper.index()], item);
            bid(item, 1, held.count(item), wanted, toward, mood).filter(|&p| p <= held.coins)
        } else {
            ask(item, 1, held.count(item), toward, mood)
        }
    }

    /// The rows of the trade's first stage: the keeper's goods, then the player's.
    pub fn wares(&self, keeper: PersonId) -> Vec<Row> {
        let purse = self.life.coins(&self.soc, self.player);
        let mut rows = Vec::new();
        for (item, n) in self.soc.goods[keeper.index()].items() {
            let (label, pick) = match self.price_of(keeper, item, false) {
                Some(p) if p > purse => (format!("{} ({n})  {p}c, too dear", item.name()), Pick::Nothing),
                Some(p) => (format!("buy {} ({n})  {p}c", item.name()), Pick::Ware(item, false)),
                None => (format!("buy {} ({n})  ?", item.name()), Pick::Ware(item, false)),
            };
            rows.push(Row { label, pick });
        }
        for (item, _) in self.soc.goods[self.player.index()].items() {
            if let Some(p) = self.price_of(keeper, item, true) {
                rows.push(Row { label: format!("sell {}  {p}c", item.name()), pick: Pick::Ware(item, true) });
            }
        }
        if rows.is_empty() {
            rows.push(Row { label: "(nothing to trade)".to_string(), pick: Pick::Nothing });
        }
        rows
    }

    /// The bargain for one item at the keeper's own price, or at its base value when they name none.
    pub fn deal_for(&self, keeper: PersonId, item: Item, selling: bool) -> Deal {
        let coins = self.price_of(keeper, item, selling).unwrap_or(item.base());
        let (seller, buyer) = if selling { (self.player, keeper) } else { (keeper, self.player) };
        Deal { seller, buyer, item, count: 1, coins }
    }

    /// The sums the player may put to the keeper: the fair one, and a haggle.
    pub fn bids(&self, d: &Deal) -> Vec<Row> {
        let selling = d.seller == self.player;
        let keeper = if selling { d.buyer } else { d.seller };
        let purse = self.life.coins(&self.soc, self.player);
        let row = |label: String, pick| Row { label, pick };
        match (self.price_of(keeper, d.item, selling), selling) {
            (Some(p), false) => {
                let low = (p * HAGGLE_DOWN / 100).max(1);
                let mut rows = vec![row(format!("pay {p} coins"), Pick::Bid(p, false))];
                if low < p {
                    rows.push(row(format!("offer {low} coins"), Pick::Bid(low, true)));
                }
                rows
            }
            (Some(p), true) => vec![row(format!("sell for {p} coins"), Pick::Bid(p, false)), row(format!("ask {} coins", p * HAGGLE_UP / 100 + 1), Pick::Bid(p * HAGGLE_UP / 100 + 1, true))],
            (None, false) if d.coins > purse => vec![row("(you cannot pay)".to_string(), Pick::Nothing)],
            (None, _) => vec![row(format!("offer it for {} coins", d.coins), Pick::Bid(d.coins, false))],
        }
    }

    /// A line of trade talk from `speaker` about a bargain, through `phrase`.
    pub fn trade_words(&self, speaker: PersonId, act: Act, tone: Tone, d: &Deal) -> String {
        let thing = phrase::Thing { name: d.item.name(), count: d.count, price: Some(d.coins) };
        let sheet = self.soc.people[speaker.index()].sheet;
        let tension = if speaker == self.player { self.player_tension } else { self.sim.tension(speaker) };
        let who = phrase::Speaker { id: speaker, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension };
        let exchanges = self.conv.as_ref().map_or(0, |c| c.talk.exchanges() as u64);
        let seed = draw(self.sim.world().params.seed, stream::VOICE, speaker.0 as u64, exchanges, self.sim.now().0 ^ 0x5452);
        phrase::say_trade(act, tone, &thing, &who, seed)
    }

    /// The player's things, in list order.
    pub fn inventory(&self) -> Vec<(Item, u16)> {
        self.soc.goods[self.player.index()].items()
    }

    /// The player uses an item, as an operation of their own.
    pub fn use_item(&mut self, item: Item) -> bool {
        if item.kind() == Kind::Goods {
            return false;
        }
        let n = self.sim.bodies().len();
        let mut tension: Vec<Tension> = (0..n as u32).map(|i| self.sim.tension(PersonId(i))).collect();
        tension.push(self.player_tension);
        let mut moment = Moment { now: self.sim.now(), seed: self.sim.world().params.seed, mood: self.sim.mood(), place: self.place_here(), tension: &mut tension, near: &[], deal: None };
        let done = self.soc.alone(self.player, &[Op::Use { who: self.player, item }], &mut moment);
        self.player_tension = tension[n];
        let cause = self.journal.cause();
        self.jot_done(&done, [cause, None]);
        let names = crate::converse::Names { style: crate::converse::Style::Menu, ..self.names() };
        let line = done[0].spell(&names);
        self.log.push(line);
        done[0].changed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::converse::Stage;
    use crate::game::Target;
    use world::Params;

    /// The demo town at noon, and its stall keeper.
    fn noon() -> (Game, PersonId) {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        let keeper = (0..16).map(PersonId).find(|&p| g.soc.trades[p.index()] == genesis::STALL_KEEPER).expect("a stall keeper");
        (g, keeper)
    }

    /// Opens a trade with the keeper and buys the first of their wares at the asking price.
    fn purchase() -> (Game, PersonId, Item, u32) {
        let (mut g, keeper) = noon();
        g.begin_trade(keeper);
        let (item, _) = g.soc.goods[keeper.index()].items()[0];
        let deal = g.deal_for(keeper, item, false);
        assert!(g.make_offer(deal, Tone::Plain));
        (g, keeper, item, deal.coins)
    }

    #[test]
    fn a_scripted_purchase_moves_coins_and_item_and_repeats() {
        let (g, keeper, item, price) = purchase();
        let (before, _) = noon();
        let mine = g.soc.goods[g.player.index()];
        assert_eq!(mine.coins, 40 - price);
        assert_eq!(mine.count(item), before.soc.goods[g.player.index()].count(item) + 1);
        assert_eq!(g.soc.goods[keeper.index()].count(item) + 1, before.soc.goods[keeper.index()].count(item));
        assert!(g.log.iter().any(|l| l.starts_with("GIVE ")) && g.log.iter().any(|l| l.starts_with("PAY ")), "{:?}", g.log);
        assert_eq!(purchase().0.hash(), g.hash());
        assert_eq!(g.conv.as_ref().unwrap().stage, Stage::Wares);
    }

    /// Packet 3S10: with the living world on, a purchase in the window is an entry of the ledger.
    #[test]
    fn a_window_purchase_moves_the_ledger() {
        use town::ledger::Account;
        let (mut g, keeper) = noon();
        g.enable_living();
        g.life.one_purse(&mut g.soc);
        let (buyer, seller) = (Account::Person(g.player), Account::Person(keeper));
        let l = |g: &Game, a| g.life.living().unwrap().ledger.coins(a);
        let (b0, s0) = (l(&g, buyer), l(&g, seller));
        g.begin_trade(keeper);
        let (item, _) = g.soc.goods[keeper.index()].items()[0];
        let deal = g.deal_for(keeper, item, false);
        assert!(g.make_offer(deal, Tone::Plain));
        assert_eq!((l(&g, buyer), l(&g, seller)), (b0 - deal.coins, s0 + deal.coins));
        assert_eq!(g.life.coins(&g.soc, g.player), b0 - deal.coins);
        assert_eq!(g.soc.goods[g.player.index()].coins, b0 - deal.coins);
        g.life.living().unwrap().reconcile().unwrap();
    }

    #[test]
    fn a_distrusted_buyer_is_refused() {
        let (mut g, keeper) = noon();
        g.soc.minds.adjust(keeper, g.player, 30, -40, -70);
        g.begin_trade(keeper);
        let (item, n) = g.soc.goods[keeper.index()].items()[0];
        assert_eq!(g.price_of(keeper, item, false), None);
        g.make_offer(g.deal_for(keeper, item, false), Tone::Plain);
        assert_eq!(g.soc.goods[keeper.index()].count(item), n);
        assert_eq!(g.soc.goods[g.player.index()].coins, 40);
        assert!(g.log.iter().any(|l| l.starts_with("SAY refuse")), "{:?}", g.log);
    }

    #[test]
    fn a_friend_is_asked_less_than_a_stranger() {
        let (mut g, keeper) = noon();
        let stranger = g.price_of(keeper, Item::Bread, false).or(g.price_of(keeper, Item::Meat, false));
        g.soc.minds.adjust(keeper, g.player, 60, 60, 60);
        let friend = g.price_of(keeper, Item::Bread, false).or(g.price_of(keeper, Item::Meat, false));
        assert!(friend < stranger, "{friend:?} {stranger:?}");
    }

    #[test]
    fn a_draught_lowers_the_players_tension_and_it_fades_with_time() {
        let (mut g, _) = noon();
        g.soc.goods[g.player.index()].add(Item::Draught, 1);
        let rattled = Tension { anxiety: kernel::Unit::from_percent(60), ..g.player_tension };
        g.player_tension = rattled;
        assert!(g.use_item(Item::Draught));
        assert!(g.player_tension.anxiety < rattled.anxiety);
        g.player_tension = rattled;
        for _ in 0..600 {
            g.step();
        }
        assert!(g.player_tension.anxiety < rattled.anxiety);
    }

    #[test]
    fn a_stall_with_its_keeper_is_a_target() {
        let (g, keeper) = noon();
        let map = &g.sim.world().map;
        let stalls: Vec<world::Pos> = (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| world::Pos::new(x, y))).filter(|&p| map.get(p) == world::Tile::Stall).collect();
        assert!(stalls.iter().any(|&s| g.keeper(Target::Stall(s)) == Some(keeper)));
        assert_eq!(g.offers(Target::Person(keeper)), vec![crate::game::Offer::Talk, crate::game::Offer::Trade]);
    }
}
