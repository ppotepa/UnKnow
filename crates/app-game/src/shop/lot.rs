//! The lot on the table in a trade: the lines of the cart, the price of the whole, the goods the player
//! gives in part payment, the haggle over the price, and how the lot is carried out. The engine's exchange
//! carries one item for one price (`overmind::Deal`), so a lot of several lines is checked whole first
//! (`overmind::settle_lot` on copies of the holdings) and then run as one exchange for each line.
//! The price on show is the sum of the keeper's asks, the one the exchange accepts line by line; the lot
//! discount (`overmind::lot_floor`) is a concession reached only by the haggle. Whatever differs from the
//! sum is laid on one lead line, put first, so that if the exchange refuses it nothing has moved.

use super::*;
use crate::converse::{Cart, Stage};
use overmind::{ask_lot, bid_lot, coins_due, give_way, lot_floor, settle_lot, Haggle, Refusal, Reply, LOT_LINES};
use town::commerce::reserved;
use world::items::Holdings;
use world::Skill;

/// What the player reads when a lot cannot be settled.
pub(crate) fn lot_refusal(r: Refusal) -> String {
    match r {
        Refusal::SellerLacks(i) => format!("There is not enough {} for that.", i.name()),
        Refusal::BuyerLacksCoins => "You do not have the coins for that.".to_string(),
        Refusal::BuyerLacksSwap(i) => format!("You do not have that much {} to give.", i.name()),
        Refusal::Empty => "That is not a bargain that can be made.".to_string(),
    }
}

/// True while a bargain is on the table: its line is the deal's.
fn open(c: &crate::converse::Conversation) -> bool {
    c.deal.is_some() && matches!(c.stage, Stage::Bid | Stage::Tone)
}

impl Game {
    /// The keeper's goods less what they keep back: the stock their asking prices are made from.
    pub(crate) fn shown_stock(&self, keeper: PersonId) -> Holdings {
        let mut h = self.soc.goods[keeper.index()];
        for (item, _) in h.items() {
            let r = reserved(&self.soc, keeper, item);
            if r > 0 {
                h.take(item, r);
            }
        }
        h
    }

    /// How many of an item the keeper puts on show.
    pub(crate) fn shown_of(&self, keeper: PersonId, item: Item) -> u16 {
        self.shown_stock(keeper).count(item)
    }

    /// Whether the lot on the table is one the player sells.
    pub(crate) fn lot_selling(&self) -> bool {
        match &self.conv {
            Some(c) if open(c) => c.deal.is_some_and(|d| d.seller == self.player),
            Some(c) => c.cart.selling,
            None => false,
        }
    }

    /// The lines of the lot on the table: the cart's, then the line being edited.
    pub(crate) fn lot_lines(&self) -> Vec<(Item, u16)> {
        let Some(c) = &self.conv else { return Vec::new() };
        let mut lines = c.cart.lines.clone();
        if let Some(d) = c.deal.filter(|_| open(c)) {
            lines.retain(|l| l.0 != d.item);
            lines.push((d.item, d.count));
        }
        lines
    }

    /// What the keeper wants for the lines, the sum of their asks with no discount (what they pay, when the
    /// player sells).
    pub(crate) fn lot_fair(&self, keeper: PersonId, lines: &[(Item, u16)], selling: bool) -> Option<u32> {
        let (toward, _) = self.soc.standing(keeper, self.player);
        let mood = self.sim.mood();
        let held = &self.soc.goods[keeper.index()];
        if selling {
            let trade = &self.soc.trades[keeper.index()];
            bid_lot(lines, held, &|i| wanted_by(trade, i), toward, mood).filter(|&p| p <= held.coins)
        } else {
            ask_lot(lines, &self.shown_stock(keeper), toward, mood)
        }
    }

    /// The lowest the keeper may come down to for the lines, the lot discount (buying only).
    pub(crate) fn lot_floor_of(&self, keeper: PersonId, lines: &[(Item, u16)]) -> Option<u32> {
        let (toward, _) = self.soc.standing(keeper, self.player);
        lot_floor(lines, &self.shown_stock(keeper), toward, self.sim.mood())
    }

    /// The coins offered for the whole lot: the line being edited at its own offer, the other lines at
    /// what the keeper asks for them.
    pub(crate) fn lot_total(&self) -> u32 {
        let Some(c) = &self.conv else { return 0 };
        let line = c.deal.filter(|_| open(c));
        if c.cart.lines.is_empty() {
            return line.map_or(0, |d| d.coins);
        }
        let (keeper, selling) = (c.who, self.lot_selling());
        let base = |lines: &[(Item, u16)]| lines.iter().map(|&(i, n)| i.base() * n as u32).sum::<u32>();
        match line {
            Some(d) => {
                let (whole, alone) = (self.lot_fair(keeper, &self.lot_lines(), selling), self.lot_fair(keeper, &[(d.item, d.count)], selling));
                match (whole, alone) {
                    (Some(w), Some(a)) => (w as i64 + d.coins as i64 - a as i64).max(1) as u32,
                    _ => d.coins + base(&c.cart.lines),
                }
            }
            None => self.lot_fair(keeper, &c.cart.lines, selling).unwrap_or_else(|| base(&c.cart.lines)),
        }
    }

    /// Moves the lot's total to `total` by moving the line being edited.
    fn lot_set_total(&mut self, total: u32) {
        let now = self.lot_total();
        if let Some(d) = self.conv.as_mut().and_then(|c| c.deal.as_mut()) {
            d.coins = (d.coins as i64 + total as i64 - now as i64).max(1) as u32;
        }
    }

    /// What the keeper pays for `n` of one of the player's things, if they will deal.
    pub(crate) fn swap_coins(&self, keeper: PersonId, item: Item, n: u16) -> Option<u32> {
        let (toward, _) = self.soc.standing(keeper, self.player);
        let held = &self.soc.goods[keeper.index()];
        let wanted = wanted_by(&self.soc.trades[keeper.index()], item);
        bid(item, n, held.count(item), wanted, toward, self.sim.mood()).filter(|&p| p <= held.coins)
    }

    /// What the goods given in part payment come to.
    pub(crate) fn swap_value(&self, keeper: PersonId, swap: &[(Item, u16)]) -> u32 {
        swap.iter().map(|&(i, n)| self.swap_coins(keeper, i, n).unwrap_or(0)).fold(0, u32::saturating_add)
    }

    /// The lot's total split among its lines: every line but the lead at exactly what the keeper asks (or
    /// bids) for it alone, which the exchange cannot refuse on price, and the lead, the dearest line, at
    /// what is left. Returns the parts and the lead's index; the lead's part is 0 when the total does not
    /// cover the others.
    fn lot_split(&self, keeper: PersonId, lines: &[(Item, u16)], total: u32, selling: bool) -> (Vec<u32>, usize) {
        let (toward, _) = self.soc.standing(keeper, self.player);
        let mood = self.sim.mood();
        let held = &self.soc.goods[keeper.index()];
        let stock = self.shown_stock(keeper);
        let trade = &self.soc.trades[keeper.index()];
        let mut parts: Vec<u32> = lines
            .iter()
            .map(|&(item, n)| {
                let w = if selling { bid(item, n, held.count(item), wanted_by(trade, item), toward, mood) } else { ask(item, n, stock.count(item), toward, mood) };
                w.unwrap_or(item.base() * n as u32).max(1)
            })
            .collect();
        let lead = (0..parts.len()).rev().max_by_key(|&i| parts[i]).unwrap_or(0);
        let rest: u64 = parts.iter().enumerate().filter(|&(i, _)| i != lead).map(|(_, &p)| p as u64).sum();
        if let Some(p) = parts.get_mut(lead) {
            *p = (total as u64).saturating_sub(rest).min(u32::MAX as u64) as u32;
        }
        (parts, lead)
    }

    /// Checks the lot against both holdings, the swap and the purse, changing nothing.
    pub(crate) fn check_lot(&self, keeper: PersonId, lines: &[(Item, u16)], total: u32, selling: bool) -> Result<(), Refusal> {
        let (seller, buyer) = if selling { (self.player, keeper) } else { (keeper, self.player) };
        let (mut s, mut b) = (self.soc.goods[seller.index()], self.soc.goods[buyer.index()]);
        let purse = self.life.coins(&self.soc, self.player);
        if selling {
            s.coins = purse;
        } else {
            b.coins = purse;
            if let Some(&(item, _)) = lines.iter().find(|&&(item, n)| self.shown_of(keeper, item) < n) {
                return Err(Refusal::SellerLacks(item));
            }
        }
        let swap = if selling { Vec::new() } else { self.conv.as_ref().map(|c| c.cart.swap.clone()).unwrap_or_default() };
        let due = coins_due(total, self.swap_value(keeper, &swap));
        settle_lot(&overmind::Lot { seller, buyer, lines: lines.to_vec(), coins: due, swap }, &mut s, &mut b)
    }

    /// Sets the line being edited aside in the cart, so that another ware can be picked for the same lot.
    /// False when the lot is full or there is no line.
    pub(crate) fn lot_add(&mut self) -> bool {
        let player = self.player;
        let Some(c) = self.conv.as_mut() else { return false };
        let Some(d) = c.deal.filter(|_| c.stage == Stage::Bid) else { return false };
        if c.cart.lines.iter().all(|l| l.0 != d.item) && c.cart.lines.len() + 1 >= LOT_LINES {
            return false;
        }
        c.cart.lines.retain(|l| l.0 != d.item);
        c.cart.lines.push((d.item, d.count));
        c.cart.selling = d.seller == player;
        c.cart.total = None;
        c.haggle = None;
        c.deal = None;
        c.stage = Stage::Wares;
        true
    }

    /// With a cart and no line being edited, takes the cart's last line back as the line being edited, so
    /// that the lot can be put to the keeper.
    pub(crate) fn lot_promote(&mut self) {
        let Some(c) = self.conv.as_ref() else { return };
        if open(c) {
            return;
        }
        let Some(&(item, n)) = c.cart.lines.last() else { return };
        let (keeper, selling) = (c.who, c.cart.selling);
        let mut deal = self.deal_for(keeper, item, selling);
        deal.count = n;
        deal.coins = deal.coins.saturating_mul(n as u32);
        if let Some(c) = self.conv.as_mut() {
            c.cart.lines.pop();
            c.deal = Some(deal);
            c.stage = Stage::Bid;
        }
    }

    /// Ticks one more of the player's things for the swap (and none after the last), when the keeper would
    /// take it. A toast says why not.
    pub(crate) fn lot_swap_step(&mut self, item: Item) {
        let Some(keeper) = self.conv.as_ref().map(|c| c.who) else { return };
        if self.swap_coins(keeper, item, 1).is_none() {
            return self.say_toast("They have no use for that.".to_string());
        }
        let held = self.soc.goods[self.player.index()].count(item);
        let Some(c) = self.conv.as_mut() else { return };
        c.haggle = None;
        match c.cart.swap.iter().position(|l| l.0 == item) {
            Some(i) if c.cart.swap[i].1 < held => c.cart.swap[i].1 += 1,
            Some(i) => {
                c.cart.swap.remove(i);
            }
            None if c.cart.swap.len() < LOT_LINES => c.cart.swap.push((item, 1)),
            None => {}
        }
    }

    /// Turns the barter on or off; off, the swap is emptied.
    pub(crate) fn lot_barter_toggle(&mut self) {
        if let Some(c) = self.conv.as_mut() {
            c.cart.barter = !c.cart.barter;
            if !c.cart.barter {
                c.cart.swap.clear();
            }
        }
    }

    /// A haggle for a lot the keeper asks `fair` for. The lot discount is the keeper's concession, so the
    /// floor is the lower of the contest's and `lot_floor`. How far the keeper gives way is estimated from the
    /// player's charm against the keeper's wits (the exchange's own contest is not known beforehand); their
    /// patience, three to six offers, from their steadiness. The exchange still has the last word.
    fn new_haggle(&self, keeper: PersonId, fair: u32, lot_floor: u32) -> Haggle {
        let (me, them) = (self.soc.people[self.player.index()].sheet, self.soc.people[keeper.index()].sheet);
        let edge = me.skill(Skill::Charm) as i32 - them.attribute(Attribute::Wits) as i32 * 5;
        let outcome = if edge >= 25 {
            talk::Outcome::Yields
        } else if edge >= -10 {
            talk::Outcome::Partly
        } else {
            talk::Outcome::Holds
        };
        let patience = 3 + (them.attribute(Attribute::Nerve).min(9) as u32 * 3 / 9) as u8;
        let mut h = Haggle::new(fair, give_way(outcome), patience);
        h.floor = h.floor.min(lot_floor.max(1)).min(fair);
        h
    }

    /// The player puts the lot to the keeper for `total` coins. As a haggle (buying), the keeper's haggle
    /// answers: a price they take (the talk then asks for a tone), a price they would take instead, or
    /// that they have had enough. Otherwise, and when the player sells, the lot is settled or the talk asks
    /// for a tone and the exchange decides.
    pub(crate) fn bargain(&mut self, total: u32, haggle: bool) {
        self.lot_promote();
        let Some((keeper, deal)) = self.conv.as_ref().and_then(|c| c.deal.map(|d| (c.who, d))) else { return };
        let selling = deal.seller == self.player;
        if let Some(c) = self.conv.as_mut() {
            c.cart.total = Some(total);
        }
        if !haggle {
            self.settle_bargain(Tone::Plain);
            return;
        }
        let lines = self.lot_lines();
        let fair = if selling { None } else { self.lot_fair(keeper, &lines, false) };
        let Some(fair) = fair else {
            if let Some(c) = self.conv.as_mut() {
                c.stage = Stage::Tone;
            }
            return;
        };
        let mut h = self.conv.as_ref().and_then(|c| c.haggle).unwrap_or_else(|| self.new_haggle(keeper, fair, self.lot_floor_of(keeper, &lines).unwrap_or(fair)));
        let reply = h.respond(total);
        if let Reply::Counter(k) = reply {
            self.lot_set_total(k);
        }
        let Some(c) = self.conv.as_mut() else { return };
        c.haggle = Some(h);
        c.said = format!("You: How about {total} coins?");
        match reply {
            Reply::Accept(p) => {
                c.cart.total = Some(p);
                c.stage = Stage::Tone;
            }
            Reply::Counter(k) => {
                c.cart.total = None;
                c.line = format!("I could do it for {k} coins.");
            }
            Reply::Refuse => {
                c.cart.total = None;
                c.line = "No. That is as low as I go.".to_string();
            }
        }
    }

    /// Carries out the lot on the table at its total, after checking the whole of it: one exchange for each
    /// line, the lead line first (see `lot_split`), the swap paid for at the keeper's bid. A refused lead line
    /// leaves the lot on the table with nothing moved; any other refusal stops the rest and the toast says
    /// that only part was settled. True when every line went through.
    pub(crate) fn settle_bargain(&mut self, tone: Tone) -> bool {
        self.lot_promote();
        let Some((keeper, deal)) = self.conv.as_ref().and_then(|c| c.deal.map(|d| (c.who, d))) else { return false };
        let selling = deal.seller == self.player;
        let total = self.conv.as_ref().and_then(|c| c.cart.total).unwrap_or_else(|| self.lot_total());
        let lines = self.lot_lines();
        let swap = if selling { Vec::new() } else { self.conv.as_ref().map(|c| c.cart.swap.clone()).unwrap_or_default() };
        if let Err(r) = self.check_lot(keeper, &lines, total, selling) {
            self.say_toast(lot_refusal(r));
            return false;
        }
        let (parts, lead) = self.lot_split(keeper, &lines, total, selling);
        if parts.get(lead) == Some(&0) || (lines.len() > 1 && parts.contains(&0)) {
            self.say_toast("That is too little for the lot.".to_string());
            return false;
        }
        let (seller, buyer) = if selling { (self.player, keeper) } else { (keeper, self.player) };
        let line = |i: usize| Deal { seller, buyer, item: lines[i].0, count: lines[i].1, coins: parts[i] };
        let mut swaps: Vec<Deal> = Vec::new();
        for &(item, n) in &swap {
            if let Some(coins) = self.swap_coins(keeper, item, n) {
                swaps.push(Deal { seller: self.player, buyer: keeper, item, count: n, coins });
            }
        }
        // The lead line carries every coin by which the lot differs from the asks, so the exchange can refuse
        // only it: it goes first, before anything has moved, unless the purse needs the swap's coins.
        let needs_swap = !selling && !swaps.is_empty() && self.life.coins(&self.soc, self.player) < parts[lead];
        let mut steps: Vec<Deal> = Vec::new();
        if needs_swap {
            steps.extend(swaps.iter().copied());
        }
        steps.push(line(lead));
        if !needs_swap {
            steps.extend(swaps.iter().copied());
        }
        steps.extend((0..lines.len()).filter(|&i| i != lead).map(line));
        let all = steps.len();
        let mut done = 0;
        for step in steps {
            if self.conv.as_ref().is_none_or(|c| c.stage == Stage::Over) {
                break;
            }
            let mine = |g: &Game| g.soc.goods[g.player.index()].count(step.item);
            let before = mine(self);
            let made = self.make_offer(step, tone);
            let moved = if step.buyer == self.player { mine(self) > before } else { mine(self) < before };
            if !(made && moved) {
                if done == 0 && step == line(lead) && !needs_swap {
                    // Nothing moved: the lot stays on the table.
                    if self.conv.as_ref().is_some_and(|c| c.stage != Stage::Over) {
                        self.say_toast("They will not take that for the lot.".to_string());
                    }
                    return false;
                }
                break;
            }
            done += 1;
        }
        if let Some(c) = self.conv.as_mut() {
            c.cart = Cart::default();
            c.haggle = None;
            c.deal = None;
        }
        if done < all {
            self.say_toast("Only part of it was settled.".to_string());
        }
        done == all
    }

    /// The last thing that changed hands between the keeper and the player, in a line.
    pub(crate) fn last_trade_line(&self, keeper: PersonId) -> Option<String> {
        let rec = self.life.last_trades(keeper).iter().rev().find(|r| r.customer == self.player || r.keeper == self.player)?;
        let things: Vec<String> = rec.lines.iter().map(|&(i, n)| i.count_words(n)).collect();
        let verb = if rec.customer == self.player { "You bought" } else { "You sold" };
        Some(format!("{verb} {} for {} coins, day {}.", things.join(" and "), rec.coins, crate::side::status::day_number(self, u64::from(rec.day))))
    }
}

#[cfg(test)]
mod tests;
