//! The bridge from a typed line to the trade window's own state (packet L3, G06): what the player types in a trade is
//! read as one of the window's acts (`town::speech::typed_trade`) and then done through the very same picks the
//! menu and the window use (`Pick::Ware`, `Pick::Bid`, `Pick::Tone`). So there is one state, one haggle and one
//! way to execute a bargain (`Game::make_offer`), whichever way the player went. The engine decides every outcome;
//! this only sets the stage and the terms the player named.

use crate::converse::{Pick, Stage};
use crate::game::Game;
use kernel::PersonId;
use talk::{Act, Tone};
use town::opportunity::{Channels, OpportunityId, OpportunityStatus};
use town::speech::typed_trade::{read_line, read_work, TypedTrade, TypedWork};
use world::Attribute;
use kernel::{draw, rng::stream};
use world::items::Item;
use town::item_words::ItemWords;

impl Game {
    /// Takes a typed line as a trade act when it is one and a keeper is there to take it. `to` is the one the line was
    /// said to. True when the line was a trade act and was done (or answered), so the town's other readers need not
    /// take it up again; false when it is no trade act, or no keeper with goods is the one spoken to, in which case
    /// nothing was changed.
    pub(crate) fn typed_trade_line(&mut self, to: Option<PersonId>, line: &str) -> bool {
        let open = self.conv.as_ref().filter(|c| c.trade).map(|c| c.who);
        let held = self.conv.as_ref().and_then(|c| c.deal).map(|d| d.item);
        let Some(keeper) = open.or(to).filter(|&k| k != self.player && k.index() < self.soc.goods.len() && self.is_keeper(k)) else { return false };
        let Some(act) = read_line(line, held) else { return false };
        // A price or a purchase that names no ware, said with no window open, leans on the talk ("How much is it?"
        // after "Do you have bread?"): the window knows no "it", so the line is left to the town's reading of the
        // thread, which does.
        if open.is_none() && matches!(act, TypedTrade::Price { item: None, .. } | TypedTrade::Buy { item: None, .. }) {
            return false;
        }
        // A ware the keeper does not really hold is not for the window to refuse: the town answers what it has.
        let named = match &act {
            TypedTrade::Wares { item } | TypedTrade::Price { item, .. } | TypedTrade::Buy { item, .. } | TypedTrade::Sell { item } => *item,
            _ => None,
        };
        if open.is_none() && !matches!(act, TypedTrade::Sell { .. }) && named.is_some_and(|i| !self.stocked(keeper, i)) {
            return false;
        }
        // A window is opened by the first line that asks for wares or names a price; the greeting that comes with it is
        // the window's own, as when the menu's Trade row is chosen.
        if open.is_none() {
            self.begin_trade(keeper);
        }
        if !self.conv.as_ref().is_some_and(|c| c.trade && c.who == keeper && c.stage != Stage::Over) {
            return false;
        }
        match act {
            TypedTrade::Wares { item } => {
                self.back_to_wares();
                if let Some(item) = item.filter(|&i| self.stocked(keeper, i)) {
                    self.choose(Pick::Ware(item, false));
                } else if item.is_some() {
                    self.keeper_says("I do not have that.");
                }
            }
            TypedTrade::Price { item, count } => {
                if self.put_on_table(keeper, item.or(held), count) {
                    let line = self.conv.as_ref().and_then(|c| c.deal).map(|d| self.trade_words(keeper, Act::Offer, Tone::Plain, &d));
                    if let (Some(line), Some(c)) = (line, self.conv.as_mut()) {
                        c.line = line;
                    }
                }
            }
            TypedTrade::Buy { item, count } => {
                if self.put_on_table(keeper, item.or(held), count) {
                    self.confirm_terms();
                }
            }
            TypedTrade::Sell { item } => {
                self.back_to_wares();
                match item.filter(|&i| self.soc.goods[self.player.index()].count(i) > 0) {
                    Some(item) => self.choose(Pick::Ware(item, true)),
                    None => self.keeper_says("Which of your things do you mean?"),
                }
            }
            TypedTrade::Sum { coins } => self.put_a_sum(coins),
            TypedTrade::Confirm => self.confirm_terms(),
            TypedTrade::TooDear => {
                let deal = self.conv.as_ref().filter(|c| c.stage == Stage::Bid).and_then(|c| c.deal);
                // The window's own haggle row: the smaller sum it offers, and a tone, as the buttons would.
                let row = deal.and_then(|d| self.bids(&d).into_iter().find(|r| matches!(r.pick, Pick::Bid(_, true))));
                match row {
                    Some(row) => {
                        self.choose(row.pick);
                        self.say_in_plain_tone();
                    }
                    None => self.keeper_says("What would you give for it?"),
                }
            }
        }
        true
    }

    /// True when the keeper holds some of `item` to sell.
    fn stocked(&self, keeper: PersonId, item: Item) -> bool {
        self.soc.goods[keeper.index()].count(item) > 0 && self.on_the_shelf(keeper, item)
    }

    /// With the living world on, bread is the loaves the town really holds for the keeper to sell: the ones the keeper
    /// carries and those in the room of their workplace. The window's own counts are the old holdings, which a store
    /// that sells no bread still carries; a line the town would answer "I don't have bread." must not buy any.
    fn on_the_shelf(&self, keeper: PersonId, item: Item) -> bool {
        use world::things::{At, Kind};
        let (Some(l), Item::Bread) = (self.life.living(), item) else { return true };
        let work = self.sim.world().person(keeper).work;
        l.things.ids().into_iter().filter_map(|id| l.things.get(id).map(|t| (id, t))).any(|(id, t)| {
            t.kind == Kind::Loaf && t.qty > 0 && (l.things.held_by(keeper).contains(&id) || matches!(l.things.root(id), At::Room(r, _) if r == work))
        })
    }

    /// The window back at its first stage, the wares, whatever stage it stood at.
    fn back_to_wares(&mut self) {
        if let Some(c) = self.conv.as_mut().filter(|c| matches!(c.stage, Stage::Bid | Stage::Tone)) {
            c.stage = Stage::Wares;
            c.cursor = 0;
        }
    }

    /// The keeper's line in the talk, for a thing the player must say again. Nothing is guessed.
    fn keeper_says(&mut self, text: &str) {
        if let Some(c) = self.conv.as_mut() {
            c.line = text.to_string();
        }
    }

    /// Puts `count` of `item` on the table at the keeper's price, as choosing the ware and stepping its count would.
    /// False, with the keeper asking again, when no kind is named or the keeper has none of it.
    fn put_on_table(&mut self, keeper: PersonId, item: Option<Item>, count: u16) -> bool {
        let Some(item) = item else {
            self.keeper_says("Which one do you mean?");
            return false;
        };
        if !self.stocked(keeper, item) {
            self.keeper_says("I do not have that.");
            return false;
        }
        self.back_to_wares();
        self.choose(Pick::Ware(item, false));
        let limit = self.soc.goods[keeper.index()].count(item).max(1);
        if let Some(d) = self.conv.as_mut().and_then(|c| c.deal.as_mut()) {
            let unit = d.coins / u32::from(d.count.max(1));
            d.count = count.clamp(1, limit);
            d.coins = unit * u32::from(d.count);
        }
        true
    }

    /// Puts the sum the player named to the keeper for the bargain on the table: a smaller sum than the price is a
    /// haggle (asked a tone, here the plain one), the price itself closes it. No bargain on the table: nothing to
    /// put it to, and the keeper asks what it is for.
    fn put_a_sum(&mut self, coins: u32) {
        let Some(deal) = self.conv.as_ref().filter(|c| c.stage == Stage::Bid).and_then(|c| c.deal) else {
            self.keeper_says("What is that for?");
            return;
        };
        let selling = deal.seller == self.player;
        let haggle = if selling { coins > deal.coins } else { coins < deal.coins };
        self.choose(Pick::Bid(coins, haggle));
        self.say_in_plain_tone();
    }

    /// Agrees to the terms on the table, once: the bargain is put at its own sum, as the window's Buy button does.
    /// With nothing on the table, or after it was done, nothing happens.
    fn confirm_terms(&mut self) {
        let Some(deal) = self.conv.as_ref().filter(|c| c.stage == Stage::Bid).and_then(|c| c.deal) else { return };
        self.choose(Pick::Bid(deal.coins, false));
    }

    /// A haggle waits for a tone: the plain one, as the player's own words carry no other.
    fn say_in_plain_tone(&mut self) {
        if self.conv.as_ref().is_some_and(|c| c.stage == Stage::Tone && c.trade) {
            self.choose(Pick::Tone(Tone::Plain));
        }
    }

    /// Takes a typed line as an act about work when it is one. The one spoken to tells their own open offer of work
    /// (`Opportunities::told`, channel SPOKEN) in the words of `phrase::say_work`; a third party who knows of one tells
    /// who needs someone and gives no terms (channel RUMOUR); "I can do it" or a bare "Deal" after an offer was heard
    /// takes it up through `Life::accept_spoken`, the one acceptance. True when the line was done or answered.
    pub(crate) fn typed_work_line(&mut self, to: Option<PersonId>, line: &str) -> bool {
        let Some(who) = to.filter(|&p| p != self.player && p.index() < self.soc.goods.len()) else { return false };
        let Some(act) = read_work(line, None) else { return false };
        let open: Vec<(OpportunityId, PersonId, bool)> = self.life.opportunities().all().iter()
            .filter(|s| s.status == OpportunityStatus::Open)
            .map(|s| (s.id(), s.issuer, s.channels.has(Channels::SPOKEN)))
            .collect();
        let text = match act {
            TypedWork::Ask => {
                let own = open.iter().find(|o| o.1 == who).map(|o| o.0);
                let other = open.iter().find(|o| o.1 != who).map(|o| o.0);
                let Some(id) = own.or(other) else { return false };
                self.life.opportunities_mut().told(id, who);
                self.work_words(who, id, own.is_none())
            }
            TypedWork::Take => {
                let Some(id) = open.iter().find(|o| o.1 == who && o.2).map(|o| o.0) else { return false };
                let (player, now) = (self.player, self.sim.now());
                match self.life.accept_spoken(id, player, now) {
                    Ok(()) => "Good. Bring it before the evening.".to_string(),
                    Err(why) => why.to_string(),
                }
            }
        };
        self.note_line_claim(crate::lines::Thread::Person(who), crate::lines::Source::Heard, Some(who), text, None);
        true
    }

    /// What `who` says of the spoken offer `id`: the terms when it is theirs, only who needs someone when it is not.
    fn work_words(&self, who: PersonId, id: OpportunityId, hearsay: bool) -> String {
        let Some(s) = self.life.opportunities().get(id) else { return String::new() };
        let world = self.sim.world();
        let item = s.item.name();
        let place = s.place.and_then(|p| world.places.get(p.index())).map(|p| p.name.as_str());
        let issuer = world.people.get(s.issuer.index()).map(|p| p.name.as_str());
        let work = phrase::Work {
            wants: Some(phrase::Thing { name: item, count: s.count, price: None }),
            place,
            pay: if hearsay { None } else { Some(s.reward) },
            heard_of: if hearsay { issuer } else { None },
        };
        let sheet = self.soc.people[who.index()].sheet;
        let speaker = phrase::Speaker { id: who, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension: self.sim.tension(who) };
        let seed = draw(world.params.seed, stream::VOICE, who.0 as u64, u64::from(s.n), self.sim.now().0 ^ 0x574b);
        phrase::say_work(&work, Tone::Plain, &speaker, seed)
    }
}
