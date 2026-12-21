//! The composer's rows and keys: the menu at each stage, the topics, the keys and the choice made.

use super::*;

impl Game {
    /// The rows the composer offers at its current stage.
    pub fn menu(&self) -> Vec<Item> {
        let Some(c) = &self.conv else { return Vec::new() };
        if c.group_id.is_some() {
            return crate::group_conversation::menu(self, c);
        }
        match c.stage {
            Stage::Group => GROUPS.iter().enumerate().map(|(i, g)| Item { label: g.0.to_string(), pick: Pick::Group(i) }).chain(self.request_rows(c.who)).collect(),
            Stage::Act => GROUPS[c.group].1.iter().map(|&a| Item { label: a.name().to_string(), pick: Pick::Act(a) }).collect(),
            Stage::Topic => self.topics(c.who, c.act),
            Stage::Tone => TONES.iter().map(|&t| Item { label: tone_name(t).to_string(), pick: Pick::Tone(t) }).collect(),
            Stage::Over => vec![Item { label: "close".to_string(), pick: Pick::Close }],
            Stage::Wares => self.wares(c.who),
            Stage::Bid => c.deal.map_or(Vec::new(), |d| self.bids(&d)),
            Stage::Terms => self.terms_rows(),
        }
    }

    /// Topics for an act, from what the player's own mind holds.
    pub(super) fn topics(&self, who: PersonId, act: Act) -> Vec<Item> {
        let names = self.mind_names();
        let today = self.sim.now().day() as u32;
        let mine = self.soc.minds.all_held(self.player);
        let mut items = Vec::new();
        match act {
            Act::Ask | Act::Insist => {
                items.push(Item { label: "what is new".to_string(), pick: Pick::Topic(None) });
                if act == Act::Ask {
                    items.push(Item { label: "who do people heed?".to_string(), pick: Pick::Town });
                }
                for p in self.known_people() {
                    if p != who {
                        let claim = claims::asks_about(who, p);
                        items.push(Item { label: format!("about {}", names.short(p)), pick: Pick::Topic(Some(claim)) });
                    }
                }
                for h in mine.iter().filter(|h| !reads::is_feeling(&h.claim) && !reads::owes(&h.claim)) {
                    items.push(Item { label: format!("is it true: {}", names.label_claim(&h.claim, today)), pick: Pick::Topic(Some(h.claim.clone())) });
                }
            }
            Act::Tell | Act::Gossip | Act::Warn => {
                for h in &mine {
                    items.push(Item { label: names.label_claim(&h.claim, today), pick: Pick::Topic(Some(h.claim.clone())) });
                }
                // A claim of one's own kill can be made whether it is true or not.
                let boast = claims::boar_kill(self.player, self.hunt_place(), self.sim.now().day() as u32);
                if act == Act::Tell && self.soc.minds.held(self.player, &boast).is_none() && self.sim.world().lair.is_some() {
                    items.push(Item { label: "I killed the boar".to_string(), pick: Pick::Topic(Some(boast)) });
                }
                if items.is_empty() {
                    items.push(Item { label: "(nothing yet)".to_string(), pick: Pick::Topic(None) });
                }
            }
            _ => items.push(Item { label: "-".to_string(), pick: Pick::Topic(None) }),
        }
        items
    }

    /// People the player has met or holds a belief about and knows by name, in id order.
    pub fn known_people(&self) -> Vec<PersonId> {
        let mut out: Vec<PersonId> = (0..self.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|&p| self.soc.minds.relation(self.player, p).familiarity > 0)
            .collect();
        for h in self.soc.minds.held_of(self.player) {
            let named = [reads::doer(&h.claim), reads::done_to(&h.claim)];
            out.extend(named.into_iter().flatten().filter(|p| *p != self.player && p.index() < self.sim.bodies().len()));
        }
        out.retain(|&p| self.known.named(p));
        out.sort();
        out.dedup();
        out
    }

    /// A key while a talk is open.
    pub fn talk_key(&mut self, key: Key) {
        // The trade window takes Left and Right as steps along its wares (trade_screen.rs); the rest is the menu's.
        if crate::trade_screen::key(self, key) {
            return;
        }
        let rows = self.menu();
        let Some(c) = self.conv.as_mut() else { return };
        match key {
            Key::Up => c.cursor = (c.cursor + rows.len() - 1) % rows.len().max(1),
            Key::Down => c.cursor = (c.cursor + 1) % rows.len().max(1),
            Key::Cancel => self.back(),
            Key::Confirm => {
                if let Some(row) = rows.get(c.cursor) {
                    let pick = row.pick.clone();
                    self.choose(pick);
                }
            }
            _ => {}
        }
    }

    /// One step back in the composer; at the top it takes leave, and after the end it closes.
    pub(super) fn back(&mut self) {
        if self.conv.as_ref().is_some_and(|c| c.group_id.is_some()) {
            crate::group_conversation::back(self);
            return;
        }
        let Some(c) = self.conv.as_mut() else { return };
        c.cursor = 0;
        match c.stage {
            Stage::Group | Stage::Wares => {
                self.make_move_claim(Act::TakeLeave, Tone::Plain, None);
            }
            Stage::Bid => c.stage = Stage::Wares,
            Stage::Tone if c.trade => c.stage = Stage::Bid,
            Stage::Over => self.conv = None,
            Stage::Act => c.stage = Stage::Group,
            Stage::Topic if GROUPS[c.group].1.len() > 1 => c.stage = Stage::Act,
            Stage::Topic => c.stage = Stage::Group,
            Stage::Tone => c.stage = Stage::Topic,
            Stage::Terms => c.stage = Stage::Group,
        }
    }

    pub(crate) fn choose(&mut self, pick: Pick) {
        if self.conv.as_ref().is_some_and(|c| c.group_id.is_some()) {
            crate::group_conversation::choose(self, pick);
            return;
        }
        let Some(c) = self.conv.as_mut() else { return };
        c.cursor = 0;
        match pick {
            Pick::Close => self.conv = None,
            Pick::Group(g) => {
                c.group = g;
                let acts = GROUPS[g].1;
                if acts == [Act::TakeLeave] {
                    self.make_move_claim(Act::TakeLeave, Tone::Plain, None);
                } else if acts.len() == 1 {
                    self.choose(Pick::Act(acts[0]));
                } else {
                    c.stage = Stage::Act;
                }
            }
            Pick::Act(a) => {
                c.act = a;
                c.stage = Stage::Topic;
                let who = c.who;
                let topics = self.topics(who, a);
                if topics.len() == 1 {
                    self.choose(topics[0].pick.clone());
                }
            }
            Pick::Topic(t) => {
                c.topic = t;
                c.stage = Stage::Tone;
            }
            Pick::Town => {
                c.topic = None;
                c.town = true;
                c.stage = Stage::Tone;
            }
            Pick::Nothing => {}
            Pick::Listen | Pick::JoinGroup | Pick::GroupTarget(_) | Pick::GroupClaim(_)
            | Pick::SharePrivate | Pick::SharePublic | Pick::LeaveGroup => {}
            Pick::Request(_) | Pick::TakeUp(_) | Pick::Accept => self.choose_request(pick),
            Pick::Ware(item, selling) => {
                let who = c.who;
                let deal = self.deal_for(who, item, selling);
                if let Some(c) = self.conv.as_mut() {
                    // A cart of the other direction is dropped; the item picked leaves the cart to be edited.
                    if !c.cart.lines.is_empty() && c.cart.selling != selling {
                        c.cart.lines.clear();
                        c.cart.swap.clear();
                    }
                    c.cart.lines.retain(|l| l.0 != item);
                    c.cart.total = None;
                    c.haggle = None;
                    c.deal = Some(deal);
                    c.stage = Stage::Bid;
                }
            }
            Pick::Bid(coins, haggle) => self.bargain(coins, haggle),
            Pick::Tone(t) if c.trade => {
                self.settle_bargain(t);
            }
            Pick::Tone(t) => {
                let (act, topic, town) = (c.act, c.topic.clone(), std::mem::take(&mut c.town));
                if !self.make_move_claim(act, t, topic.as_ref()) {
                    if let Some(c) = self.conv.as_mut() {
                        c.stage = Stage::Group;
                    }
                } else if town {
                    self.answer_town();
                }
            }
        }
    }
}
