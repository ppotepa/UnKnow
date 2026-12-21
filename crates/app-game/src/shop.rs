//! Trade and the player's things: the keeper's wares at their price, the
//! bargain the player puts to them, and the inventory where items are used.

use town::item_words::ItemWords;
use crate::converse::{Item as Row, Pick};
use crate::game::Game;
use kernel::rng::stream;
use kernel::{draw, PersonId};
use overmind::{ask, bid, Deal, Moment, Op};
use town::commerce::{buy_line, public_offer};
use talk::{Act, Tone};
use world::items::{wanted_by, Item, Kind};
use world::things::{check, Lot, Operation, Reason, Stand, Stock, Things};
use world::{Attribute, Tension};

/// A haggle offers this share of the asking price, in percent.
const HAGGLE_DOWN: u32 = 80;
/// A haggle asks this share of the keeper's bid, in percent.
const HAGGLE_UP: u32 = 125;

/// What the player reads when the check refuses an operation: one line, in the game's words.
pub(crate) fn refusal(reason: Reason) -> &'static str {
    match reason {
        Reason::Missing => "That is no longer here.",
        Reason::NotHeld => "You are not carrying that.",
        Reason::NotYours => "That belongs to someone else.",
        Reason::OutOfReach => "That is out of your reach.",
        Reason::NoTaker => "No one is near enough to take it.",
        Reason::NotAStore => "Meat goes to the common stores only at a store.",
        Reason::Closed(_) => "It is shut away in a closed container.",
        Reason::Ruined(_) => "It is ruined.",
        Reason::TooFew => "You do not have enough of that.",
        Reason::NotUsable => "That is for trade, not for use.",
        Reason::NotFood => "That cannot be eaten or drunk.",
        Reason::NotEquippable => "That cannot be worn or held.",
        Reason::Refused(_) => "That is refused.",
    }
}

/// The operation the book's Enter asks for: food and potions are used up, weapons and
/// armour are taken up or put on, and goods are refused as use.
fn use_op(item: Item) -> Operation {
    let lot = Lot::Count(item, 1);
    match item.kind() {
        Kind::Weapon | Kind::Armour => Operation::Equip(lot),
        Kind::Food | Kind::Potion | Kind::Goods => Operation::Use(lot),
    }
}

/// What the player says of an item used from the book.
fn used_words(item: Item, was_on: bool) -> String {
    let what = item.count_words(1);
    match (item.kind(), was_on) {
        (Kind::Food, _) => format!("You eat {what}."),
        (Kind::Potion, _) => format!("You drink {what}."),
        (Kind::Weapon, false) => format!("You take the {} in hand.", item.name()),
        (Kind::Weapon, true) => format!("You put the {} away.", item.name()),
        (Kind::Armour, false) => format!("You put on the {}.", item.name()),
        (Kind::Armour, true) => format!("You take off the {}.", item.name()),
        (Kind::Goods, _) => format!("You use {what}."),
    }
}

mod lot;

impl Game {
    /// The things of the town (none when the living world is off) and everyone's holdings, for `check`.
    pub fn stock(&self) -> Stock<'_> {
        static NO_THINGS: std::sync::OnceLock<Things> = std::sync::OnceLock::new();
        let things = match self.life.living() {
            Some(living) => &living.things,
            None => NO_THINGS.get_or_init(Things::new),
        };
        Stock { things, holds: &self.soc.goods }
    }

    /// Where the player stands, for `check`: in the room they are in, or outdoors.
    pub fn stand(&self) -> Stand {
        Stand { who: self.player, place: self.room_place(), tile: self.player_tile() }
    }

    /// Where a villager stands, for `check`. Not for the player: `stand` is theirs.
    pub(crate) fn stand_of(&self, who: PersonId) -> Stand {
        Stand { who, place: self.sim.bodies()[who.index()].inside, tile: self.tile_of(who) }
    }

    /// Whether the check allows an operation by the player, with `others` standing about. Pure.
    pub(crate) fn allowed(&self, op: &Operation, others: &[Stand]) -> Result<(), Reason> {
        check(self.sim.world(), &self.stock(), self.stand(), others, op)
    }

    /// Whether the check allows an operation by the player; a refusal is said in a toast and
    /// the operation is not run.
    pub(crate) fn permitted(&mut self, op: &Operation, others: &[Stand]) -> bool {
        match self.allowed(op, others) {
            Ok(()) => true,
            Err(reason) => {
                self.say_toast(refusal(reason).to_string());
                false
            }
        }
    }

    /// What `keeper` asks for one of an item (`selling` false), or pays for
    /// one of the player's (`selling` true). `None` when they will not deal, or when the
    /// item is not on show (stock the keeper keeps back is not for sale).
    pub fn price_of(&self, keeper: PersonId, item: Item, selling: bool) -> Option<u32> {
        if selling {
            buy_line(&self.soc, &self.sim, keeper, self.player, item)
        } else {
            public_offer(&self.soc, &self.sim, keeper, self.player).into_iter().find(|l| l.item == item).and_then(|l| l.price)
        }
    }

    /// The rows of the trade's first stage: what the keeper puts on show, then the player's things the
    /// keeper would buy.
    pub fn wares(&self, keeper: PersonId) -> Vec<Row> {
        let purse = self.life.coins(&self.soc, self.player);
        let mut rows = Vec::new();
        for line in public_offer(&self.soc, &self.sim, keeper, self.player) {
            let (item, n) = (line.item, line.shown);
            let (label, pick) = match line.price {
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

    /// The sums the player may put to the keeper for the lot on the table (the deal's line and the
    /// cart's): the fair one, what the keeper has said they would take, and a haggle.
    pub fn bids(&self, d: &Deal) -> Vec<Row> {
        let selling = d.seller == self.player;
        let keeper = if selling { d.buyer } else { d.seller };
        let purse = self.life.coins(&self.soc, self.player);
        let row = |label: String, pick| Row { label, pick };
        let lines = self.lot_lines();
        let fair = if lines.is_empty() { self.lot_fair(keeper, &[(d.item, d.count)], selling) } else { self.lot_fair(keeper, &lines, selling) };
        let said = self.conv.as_ref().and_then(|c| c.haggle).filter(|_| !selling);
        match (fair, selling) {
            (Some(p), false) => {
                let low = (p * HAGGLE_DOWN / 100).max(1);
                let mut rows = vec![row(format!("pay {p} coins"), Pick::Bid(p, false))];
                if let Some(h) = said.filter(|h| h.ask < p) {
                    rows.insert(0, row(format!("take {} coins", h.ask), Pick::Bid(h.ask, false)));
                }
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

    /// Whether the player may use an item from the book; a refusal is said in a toast.
    pub fn may_use(&mut self, item: Item) -> bool {
        self.permitted(&use_op(item), &[])
    }

    /// The player uses an item, as an operation of their own, and says what was used.
    pub fn use_item(&mut self, item: Item) -> bool {
        if !self.may_use(item) {
            return false;
        }
        let was_on = self.is_on(item);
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
        let changed = done[0].changed();
        if changed {
            self.say_toast(used_words(item, was_on));
        }
        changed
    }

    /// Whether the player may put one of an item on the ground where they stand; a refusal is
    /// said in a toast.
    pub fn may_drop(&mut self, item: Item) -> bool {
        self.permitted(&Operation::Drop(Lot::Count(item, 1)), &[])
    }

    /// The player drops one of an item where they stand, after the check (the mouse's drag to
    /// the world). The item leaves their holdings and lies on the tile; what was wielded or
    /// worn is put down with the last one (`Holdings::take`).
    pub fn drop_item(&mut self, item: Item) -> bool {
        if !self.may_drop(item) || !self.soc.goods[self.player.index()].take(item, 1) {
            return false;
        }
        let (place, at) = (self.room_place(), self.player_tile());
        self.ground.push((place, at, item));
        self.log.push(format!("You drop {}.", item.count_words(1)));
        self.say_toast(format!("You drop {}.", item.count_words(1)));
        true
    }

    /// The pile the player stands on or faces, as an index into `ground`: in the same place, on
    /// their tile or the tile in front of them.
    pub(crate) fn pile_near(&self) -> Option<usize> {
        let (place, here) = (self.room_place(), self.player_tile());
        let (dx, dy) = match self.facing {
            sim::Facing::Up => (0, -1),
            sim::Facing::Down => (0, 1),
            sim::Facing::Left => (-1, 0),
            sim::Facing::Right => (1, 0),
        };
        let front = world::Pos::new(here.x + dx, here.y + dy);
        let on = |p: world::Pos| self.ground.iter().position(|&(pl, at, _)| pl == place && at == p);
        on(here).or_else(|| on(front))
    }

    /// The player picks up the pile at `ground[i]` after the check's Take; the toast says what.
    pub(crate) fn pick_up(&mut self, i: usize) -> bool {
        let Some(&(_, _, item)) = self.ground.get(i) else { return false };
        if !self.permitted(&Operation::Take(Lot::Count(item, 1)), &[]) {
            return false;
        }
        self.ground.remove(i);
        self.soc.goods[self.player.index()].add(item, 1);
        self.log.push(format!("You pick up {}.", item.count_words(1)));
        self.say_toast(format!("You pick up {}.", item.count_words(1)));
        true
    }

    /// E: picks up the pile underfoot or in front. False when there is none.
    pub(crate) fn pick_up_near(&mut self) -> bool {
        match self.pile_near() {
            Some(i) => self.pick_up(i),
            None => false,
        }
    }

    /// A click on a pile of the world, within reach, picks it up. False when the click is not on
    /// a pile in reach (the click then goes on as it did: a walk there).
    pub(crate) fn click_pile(&mut self, x: i32, y: i32) -> bool {
        let Some((wx, wy)) = self.to_world(x, y) else { return false };
        let at = world::Pos::new(wx.div_euclid(self.tile), wy.div_euclid(self.tile));
        let place = self.room_place();
        let here = self.player_tile();
        match self.ground.iter().position(|&(pl, p, _)| pl == place && p == at && p.steps_to(here) <= 1) {
            Some(i) => self.pick_up(i),
            None => false,
        }
    }

    /// Whether the player has an item on (wielded or worn).
    pub fn is_on(&self, item: Item) -> bool {
        let held = &self.soc.goods[self.player.index()];
        held.wielded == Some(item) || held.worn == Some(item)
    }

    /// The player lays an item on their figure, as the mouse's drag does: food and potions are
    /// used, weapons and armour taken up or put on, through the same check as the key. What is
    /// on already stays on, and the toast says so; goods are refused with the check's words.
    pub fn dress_item(&mut self, item: Item) -> bool {
        if !self.may_use(item) {
            return false;
        }
        if matches!(item.kind(), Kind::Weapon | Kind::Armour) && self.is_on(item) {
            self.say_toast("That is on already.".to_string());
            return false;
        }
        self.use_item(item)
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
        // The wares on show are few and cheap, so one price may round to the same coin; the whole of them may not.
        let items: Vec<Item> = g.wares(keeper).iter().filter_map(|r| match r.pick { Pick::Ware(i, false) => Some(i), _ => None }).collect();
        let prices = |g: &Game| items.iter().map(|&i| g.price_of(keeper, i, false).unwrap_or(0)).collect::<Vec<u32>>();
        let stranger = prices(&g);
        g.soc.minds.adjust(keeper, g.player, 60, 60, 60);
        let friend = prices(&g);
        assert!(!items.is_empty() && friend.iter().zip(&stranger).all(|(f, s)| f <= s) && friend.iter().sum::<u32>() < stranger.iter().sum::<u32>(), "{friend:?} {stranger:?}");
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

    #[test]
    fn use_refuses_goods_with_a_word() {
        let (mut g, _) = noon();
        let me = g.player.index();
        g.soc.goods[me].add(Item::Hide, 1);
        let before = g.soc.goods[me].count(Item::Hide);
        assert!(!g.use_item(Item::Hide));
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some(refusal(Reason::NotUsable)));
        assert_eq!(g.soc.goods[me].count(Item::Hide), before);
    }
}
