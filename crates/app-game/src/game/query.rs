//! What the game can be asked about the player and the people near: tiles, targets, offers and the nearest person.

use super::*;

impl Game {
    /// The one rule for where a body stands: the tile of the centre line of its feet. The feet
    /// box is half a tile wide and a quarter tall and ends at `y`, so its centre is at
    /// `y - tile / 8`. The box never overlaps a solid tile, so this tile is never solid: after a
    /// bump the tile is the free one, on the near side.
    pub fn tile_at(&self, x: i32, y: i32) -> Pos {
        Pos::new(x.div_euclid(self.tile), (y - self.tile / 8).div_euclid(self.tile))
    }

    /// The tile the player stands on (`tile_at` their feet).
    pub fn player_tile(&self) -> Pos {
        self.tile_at(self.x, self.y)
    }

    /// True when feet may stand on a tile, outdoors or in the player's room. The one definition
    /// of collision and navigation: the player's walk, the pointer's planner and the probe's
    /// `goto` all ask it. A door tile outdoors is entered by a push, not stood on.
    pub fn standable(&self, p: Pos) -> bool {
        match &self.room {
            Some(r) => r.walkable(p),
            None => self.sim.world().map.walkable(p) && self.sim.world().map.get(p) != Tile::Door,
        }
    }

    /// The tile of the town the player is at: their own outdoors, the door's
    /// threshold while in a room.
    pub fn spot(&self) -> Pos {
        match self.room {
            Some(_) => self.tile_at(self.outside.0, self.outside.1),
            None => self.player_tile(),
        }
    }

    /// Turns the levels of cognitive detail on around the player (7S1): far residents take their
    /// turn less often; the focus follows the player's tile each step.
    pub fn enable_attention(&mut self) {
        self.life.set_attention(Some(self.spot()), town::attention::Config::DEFAULT);
    }

    /// Where a person's feet are, in world pixels, or in room pixels for one in the player's room.
    pub fn feet(&self, who: PersonId) -> (i32, i32) {
        if let Some(p) = self.seat(who) {
            return (p.x * self.tile + self.tile / 2, p.y * self.tile + self.tile * 3 / 4);
        }
        let body = &self.sim.bodies()[who.index()];
        (body.x * self.tile / 256, body.y * self.tile / 256 + self.tile / 4)
    }

    pub fn tile_of(&self, who: PersonId) -> Pos {
        if let Some(p) = self.seat(who) {
            return p;
        }
        let body = &self.sim.bodies()[who.index()];
        Pos::new(body.x.div_euclid(256), body.y.div_euclid(256))
    }

    /// The nearest thing in reach the player can act on: the notice board when
    /// standing at it, a person, a beast, then a stall or the store door with
    /// its keeper present.
    pub fn target(&self) -> Option<Target> {
        let here = self.player_tile();
        if let Some(room) = &self.room {
            if here == room.door_tile() {
                return Some(Target::Exit);
            }
            return self.nearest().map(Target::Person);
        }
        // The board or a door first when the player stands at it: people crowd the square.
        let door = self.sim.world().places.iter().find(|p| p.indoor && p.entry.steps_to(here) <= 1);
        let front = |p: &world::Place| Pos::new(p.entry.x, p.entry.y + 1);
        let store = |id: PlaceId| if self.sim.world().place(id).kind == PlaceKind::Store { Target::Store(id) } else { Target::Door(id) };
        if let Some(p) = door.filter(|p| front(p) == here) {
            return Some(store(p.id));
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
        door.map(|p| store(p.id))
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
            Target::Board | Target::Beast(_) | Target::Door(_) | Target::Exit | Target::Object(_) => return None,
            Target::Stall(at) => (at, None),
            Target::Store(id) => (self.sim.world().place(id).entry, Some(id)),
        };
        (0..self.sim.bodies().len() as u32).map(PersonId).filter(|&p| self.is_keeper(p)).find(|&p| {
            let body = &self.sim.bodies()[p.index()];
            let by = body.inside.is_none() && self.tile_of(p).steps_to(spot) <= 2;
            by || (place.is_some() && body.inside == place)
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
            Target::Object(_) => crate::objects::offers(self, target),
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
        (far <= self.tile * 2).then_some(far)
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
