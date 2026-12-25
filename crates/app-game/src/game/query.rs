//! What the game can be asked about the player and the people near: tiles, targets, offers and the nearest person.

use super::*;

/// The door the player means from the tile `here`, of doors given as (place, entry, step before it): the one whose
/// step is that tile (`true`), else the first whose entry is within one of it.
fn door_for<T: Copy>(doors: impl Iterator<Item = (T, Pos, Option<Pos>)> + Clone, here: Pos) -> Option<(T, bool)> {
    let at_step = doors.clone().find(|d| d.2 == Some(here)).map(|d| (d.0, true));
    at_step.or_else(|| doors.into_iter().find(|d| d.1.steps_to(here) <= 1).map(|d| (d.0, false)))
}

impl Game {
    /// Turns the levels of cognitive detail on around the player (7S1): far residents take their
    /// turn less often; the focus follows the player's tile each step.
    pub fn enable_attention(&mut self) {
        self.life.set_attention(Some(self.street_tile()), town::attention::Config::DEFAULT);
    }

    /// The nearest thing in reach the player can act on: the notice board when
    /// standing at it, a person, a beast, then a stall or the store door with
    /// its keeper present.
    pub fn target(&self) -> Option<Target> {
        let here = self.player_tile();
        if self.indoors() {
            return if self.at_way_out() { Some(Target::Exit) } else { self.nearest().map(Target::Person) };
        }
        // The board or a door first when the player stands at it: people crowd the square.
        let world = self.sim.world();
        let doors = world.places.iter().filter(|p| p.indoor).map(|p| (p.id, p.entry, world.building(p.id).map(|b| b.step)));
        let door = door_for(doors, here);
        let store = |id: PlaceId| if self.sim.world().place(id).kind == PlaceKind::Store { Target::Store(id) } else { Target::Door(id) };
        if let Some((id, true)) = door {
            return Some(store(id));
        }
        if self.board.at.steps_to(here) <= 1 {
            return Some(Target::Board);
        }
        if let Some(p) = self.nearest() {
            return Some(Target::Person(p));
        }
        if let Some(i) = self.beast_in_reach() {
            return Some(Target::Beast(i));
        }
        let map = &self.sim.world().map;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let at = Pos::new(here.x + dx, here.y + dy);
                if map.get(at) == Tile::Stall && self.keeper(Target::Stall(at)).is_some() {
                    return Some(Target::Stall(at));
                }
            }
        }
        door.map(|(id, _)| store(id))
    }

    /// True for a person whose trade has goods to sell.
    pub fn is_keeper(&self, who: PersonId) -> bool {
        !stock_for(&self.soc.trades[who.index()]).is_empty()
    }

    /// Who trades for a target: the person, the keeper standing by the stall,
    /// or the store's keeper inside it or at its door.
    pub fn keeper(&self, target: Target) -> Option<PersonId> {
        let (spot, place) = match target {
            Target::Person(p) => return Some(p).filter(|&p| self.is_keeper(p)),
            Target::Board | Target::Beast(_) | Target::Door(_) | Target::Exit | Target::Object(_) | Target::Fixture(_) => return None,
            Target::Stall(at) => (at, None),
            Target::Store(id) => (self.sim.world().place(id).entry, Some(id)),
        };
        (0..self.sim.bodies().len() as u32).map(PersonId).filter(|&p| self.is_keeper(p)).find(|&p| {
            let body = &self.sim.bodies()[p.index()];
            let by = body.inside().is_none() && self.tile_of(p).steps_to(spot) <= 2;
            by || (place.is_some() && body.inside() == place)
        })
    }

    /// Organic normal play: the living world is on, speech is organic and the winter demo is not
    /// running. There T opens the typed line and no person offers the menu talk.
    pub(crate) fn typed_talk(&self) -> bool {
        self.say.on && self.winter.is_none() && self.life.speech_mode() == town::organic::SpeechMode::Organic
    }

    /// What a target offers: a person talks (by the menu, outside organic normal play), and a
    /// keeper trades too.
    pub fn offers(&self, target: Target) -> Vec<Offer> {
        let meat = self.soc.goods[self.player.index()].count(Item::Meat) > 0;
        let mut list = match target {
            Target::Person(p) => {
                let mut v = Vec::new();
                // Talk is always the first row of a person's list, typed speech or not (a typed Talk
                // opens the line and sends the greeting, `talk_to`).
                v.push(Offer::Talk);
                if self.is_keeper(p) {
                    v.push(Offer::Trade);
                }
                v
            }
            Target::Board => vec![Offer::Read],
            Target::Beast(_) => vec![Offer::Strike],
            Target::Exit => vec![Offer::Leave],
            Target::Object(_) | Target::Fixture(_) => crate::objects::offers(self, target),
            Target::Door(id) if self.sim.world().place(id).kind == PlaceKind::Home && !self.invited(id) => [vec![Offer::Intrude], crate::objects::offers(self, target)].concat(),
            Target::Door(_) => [vec![Offer::Enter], crate::objects::offers(self, target)].concat(),
            Target::Stall(_) => vec![Offer::Trade],
            Target::Store(_) if self.keeper(target).is_some() => vec![Offer::Enter, Offer::Trade],
            Target::Store(_) => vec![Offer::Enter],
        };
        if meat {
            self.meat_offers(target, &mut list);
        }
        if let Target::Person(p) = target {
            let loaf = Operation::Give(Lot::Count(Item::Bread, 1), p);
            if self.soc.goods[self.player.index()].count(Item::Bread) > 0 && self.allowed(&loaf, &[self.stand_of(p)]).is_ok() {
                list.push(Offer::GiveBread);
            }
            for (item, offer) in [(Item::Hide, Offer::GiveHide), (Item::Wood, Offer::GiveWood), (Item::Herbs, Offer::GiveHerbs)] {
                let gift = Operation::Give(Lot::Count(item, 1), p);
                if self.soc.goods[self.player.index()].count(item) > 0 && self.allowed(&gift, &[self.stand_of(p)]).is_ok() {
                    list.push(offer);
                }
            }
        }
        // A keeper who has turned away from the visitor offers no trade.
        if list.contains(&Offer::Trade) && self.keeper(target).is_some_and(|k| self.life.shuns(k, self.player, self.sim.now())) {
            list.retain(|o| *o != Offer::Trade);
        }
        if self.group_conversation_here().is_some() {
            list.push(Offer::Listen);
        }
        list
    }

    /// Adds what meat can be done with, and only what the check allows: a cut for a person
    /// within reach of the player, and everything for the common stores, at the store's door
    /// or inside it with its keeper. A door of another place is no taker.
    pub(super) fn meat_offers(&self, target: Target, list: &mut Vec<Offer>) {
        let meat = self.soc.goods[self.player.index()].count(Item::Meat);
        let stores = |place| self.allowed(&Operation::Store(Lot::Count(Item::Meat, meat), place), &[]).is_ok();
        match target {
            Target::Person(p) => {
                let taker = [self.stand_of(p)];
                if self.allowed(&Operation::Give(Lot::Count(Item::Meat, 1), p), &taker).is_ok() {
                    list.push(Offer::Give);
                }
                if let Some(room) = self.room_place().filter(|_| self.keeps_store(p)) {
                    if stores(room) {
                        list.push(Offer::Stores);
                    }
                }
            }
            Target::Store(id) if self.keeper(target).is_some() && stores(id) => list.push(Offer::Stores),
            _ => {}
        }
    }

    /// True when the person works at the store the player is inside.
    pub(super) fn keeps_store(&self, who: PersonId) -> bool {
        let world = self.sim.world();
        self.room_place().is_some_and(|room| world.place(room).kind == PlaceKind::Store && world.person(who).work == room)
    }

    /// How far `who` stands from the player, when they are with the player and within the nearest reach (two tiles).
    pub fn close_by(&self, who: PersonId) -> Option<i32> {
        if !self.with_player(who) {
            return None;
        }
        let (px, py) = self.feet(who);
        let far = (px - self.x).abs().max((py - self.y).abs());
        (far <= 2 * world::built::UNIT).then_some(far)
    }

    /// The person where the player is nearest to them, within reach of a word.
    pub fn nearest(&self) -> Option<PersonId> {
        let mut best: Option<(i32, PersonId)> = None;
        for i in 0..self.player.0 {
            let who = PersonId(i);
            if let Some(far) = self.close_by(who) {
                if best.is_none_or(|(d, _)| far < d) {
                    best = Some((far, who));
                }
            }
        }
        best.map(|(_, who)| who)
    }

    /// Who a typed line goes to when the box opens (decision 364): the partner of the open talk while they are in
    /// reach, unless someone else stands within the nearest reach and the partner does not (the one walked up to
    /// takes it); with no partner in reach, the nearest.
    pub fn addressee_for_typing(&self) -> Option<PersonId> {
        let partner = self.life.chat().engaged(self.player).filter(|&p| crate::side::say::slash::in_reach(self, p));
        match partner {
            Some(p) if self.close_by(p).is_some() || self.nearest().is_none() => Some(p),
            Some(_) => self.nearest(),
            None => self.nearest(),
        }
    }
}

#[cfg(test)]
mod tests;
