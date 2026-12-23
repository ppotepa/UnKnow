//! Rooms: the inside of a building, laid out from its kind and the seed, with
//! the people the simulation holds there standing at seeded spots. The player
//! enters by a door, which may be shut, and entering a home uninvited is a deed.

use crate::claims;
use crate::game::Game;
use chronicle::Kind;
use kernel::rng::stream;
use kernel::{draw_below, GameTime, PersonId, PlaceId};
use know::Onlooker;
use overmind::{Bond, Op};
use world::{Attribute, PlaceKind, Pos, World};

pub use world::rooms::Furn;

/// One room: its size in tiles with the walls, the door's column in the
/// bottom wall, the furniture, and where people stand, the keeper's first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub place: PlaceId,
    pub w: i32,
    pub h: i32,
    pub door: i32,
    pub things: Vec<(Furn, Pos)>,
    pub spots: Vec<Pos>,
}

impl Room {
    /// Lays out the room of a place from its kind and the seed (`world::rooms::lay`).
    pub fn lay(world: &World, place: PlaceId) -> Room {
        let l = world::rooms::lay(world, place);
        Room { place, w: l.w, h: l.h, door: l.door, things: l.furniture, spots: l.spots }
    }

    /// The door tile, in the bottom wall.
    pub fn door_tile(&self) -> Pos {
        Pos::new(self.door, self.h - 1)
    }

    /// The furniture on a tile.
    pub fn thing(&self, p: Pos) -> Option<Furn> {
        self.things.iter().find(|t| t.1 == p).map(|t| t.0)
    }

    /// True for a floor tile free of furniture, or the door.
    pub fn walkable(&self, p: Pos) -> bool {
        p == self.door_tile() || ((1..self.w - 1).contains(&p.x) && (1..self.h - 1).contains(&p.y) && self.thing(p).is_none())
    }
}

/// The hours a public place is open, from the hour to before the hour. The
/// store follows its keeper's routine, as the board says; a home is never open.
pub fn hours(g: &Game, place: PlaceId) -> Option<(u8, u8)> {
    town::public_hours(g.sim.world(), &g.soc, place)
}

impl Game {
    /// The place whose room the player is in.
    pub fn room_place(&self) -> Option<PlaceId> {
        self.room.as_ref().map(|r| r.place)
    }

    /// True when a person is where the player is: in the same room, or both outdoors.
    pub fn with_player(&self, who: PersonId) -> bool {
        self.sim.bodies()[who.index()].inside == self.room_place()
    }

    /// Where a person stands in the player's room: the keepers of the place
    /// first, then the others by id, each at the first free spot from a seeded start.
    pub fn seat(&self, who: PersonId) -> Option<Pos> {
        let room = self.room.as_ref()?;
        let world = self.sim.world();
        let mut inside: Vec<PersonId> = (0..self.player.0).map(PersonId).filter(|&p| self.sim.bodies()[p.index()].inside == Some(room.place)).collect();
        inside.sort_by_key(|&p| (world.person(p).work != room.place, p));
        let n = room.spots.len();
        let mut taken = vec![false; n];
        for (k, &p) in inside.iter().enumerate() {
            let start = if k == 0 && world.person(p).work == room.place { 0 } else { 1 + draw_below(world.params.seed, stream::TERRAIN, 0x5345_4154, p.0 as u64, room.place.0 as u64, n as u32 - 1) as usize };
            let i = (0..n).map(|j| (start + j) % n).find(|&i| !taken[i]).unwrap_or(k % n);
            taken[i] = true;
            if p == who {
                return Some(room.spots[i]);
            }
        }
        None
    }

    /// True for a public place that is open at this hour; a home never is.
    pub fn public_open(&self, place: PlaceId) -> bool {
        let hour = self.sim.now().hour() as u8;
        hours(self, place).is_some_and(|(open, close)| hour >= open && hour < close)
    }

    /// What a shut public door says, on the card and in the toast alike: the name and the hours.
    /// None for a door that is open now and for a place with no hours (a home).
    pub fn shut_words(&self, place: PlaceId) -> Option<String> {
        if self.used.shut.contains(&place) {
            return Some("You have shut the door.".to_string());
        }
        self.hours_shut(place)
    }

    /// The words for a place that its hours keep shut now, not counting a door the player shut.
    pub(crate) fn hours_shut(&self, place: PlaceId) -> Option<String> {
        let (open, close) = hours(self, place)?;
        (!self.public_open(place)).then(|| format!("{} is shut. Open from {open} to {close}.", self.sim.world().place(place).name))
    }

    /// E with nothing else in reach, in a room: the table, counter or shelf the player stands
    /// against and faces. Facing bare floor says nothing of a counter beside them. A counter
    /// with nobody who works there inside says so, once; a toast says one thing in one line.
    pub(crate) fn act_facing(&mut self) -> bool {
        if !self.say.on {
            return false;
        }
        let Some(room) = self.room.as_ref() else { return false };
        let here = self.player_tile();
        let (dx, dy) = match self.facing {
            sim::Facing::Up => (0, -1),
            sim::Facing::Down => (0, 1),
            sim::Facing::Left => (-1, 0),
            sim::Facing::Right => (1, 0),
        };
        let at = Pos::new(here.x + dx, here.y + dy);
        let place = room.place;
        let Some(f) = room.thing(at).filter(|f| matches!(f, Furn::Table | Furn::Counter | Furn::Shelf)) else { return false };
        let kept = self.inside(place).iter().any(|&p| self.sim.world().person(p).work == place);
        let text = if f == Furn::Counter && !kept { Some("Nobody is at the counter.".to_string()) } else { crate::side::say::look_at(self, f, at) };
        match text {
            Some(text) => {
                if self.toast.as_ref().is_none_or(|t| t.0 != text) {
                    self.say_toast(text);
                }
                true
            }
            None => false,
        }
    }

    /// The player goes through a building's door, if it is open to them.
    pub fn enter(&mut self, place: PlaceId) {
        let kind = self.sim.world().place(place).kind;
        if let Some(shut) = self.shut_words(place) {
            self.say_toast(shut);
            return;
        }
        self.go_in(place);
        let cause = self.journal.cause();
        self.jot_go(self.player, true, place, cause);
        if kind == PlaceKind::Home && !self.invited(place) {
            self.intrude(place);
        }
    }

    /// Puts the player inside a room, one step in from its door.
    fn go_in(&mut self, place: PlaceId) {
        self.outside = (self.x, self.y);
        let room = Room::lay(self.sim.world(), place);
        let at = Pos::new(room.door, room.h - 2);
        self.room = Some(room);
        self.x = at.x * self.tile + self.tile / 2;
        self.y = at.y * self.tile + self.tile * 3 / 4;
        self.facing = sim::Facing::Up;
        self.bubbles.clear();
    }

    /// The player steps out of the room, back before its door.
    pub fn leave(&mut self) {
        if let Some(room) = self.room.take() {
            let cause = self.journal.cause();
            self.jot_go(self.player, false, room.place, cause);
            (self.x, self.y) = self.outside;
            self.facing = sim::Facing::Down;
            self.bubbles.clear();
        }
    }

    /// True when someone inside a home likes the player well enough to let them in.
    pub fn invited(&self, place: PlaceId) -> bool {
        self.winter_place() == Some(place) || self.inside(place).iter().any(|&p| self.soc.minds.relation(p, self.player).liking >= 40)
    }

    /// The people inside a place, by id.
    pub fn inside(&self, place: PlaceId) -> Vec<PersonId> {
        (0..self.player.0).map(PersonId).filter(|&p| self.sim.bodies()[p.index()].inside == Some(place)).collect()
    }

    /// Walking into a home uninvited: whoever is inside sees it, takes it as an
    /// affront to the household, trusts the player less and grows wary.
    fn intrude(&mut self, place: PlaceId) {
        let inside = self.inside(place);
        let Some(&owner) = inside.iter().find(|&&p| self.sim.world().person(p).home == place).or(inside.first()) else { return };
        let now = self.sim.now();
        let claim = claims::insulted(self.player, owner, place, now.day() as u32);
        let deed = claims::deed_of(&claim, self.sim.world().place(place).entry);
        let onlookers: Vec<Onlooker> = inside.iter().map(|&p| Onlooker { who: p, steps: 1, senses: self.soc.people[p.index()].sheet.attribute(Attribute::Senses), busy: false }).collect();
        let seed = self.sim.world().params.seed;
        let event = self.jot_deed_claim(Some(&claim), "uninvited", self.journal.cause());
        let w = self.soc.minds.witness_held(&deed, &onlookers, false, seed, now);
        let witnessed = self.jot_seen(event, &w);
        let seen = w.seen;
        for (k, &p) in seen.iter().enumerate() {
            let cause = witnessed.get(k).and_then(|s| s.1).or(event);
            self.journal.open(cause);
            self.alone(p, &[Op::Relate { from: p, to: self.player, bond: Bond::Trust, by: -8 }, Op::Relate { from: p, to: self.player, bond: Bond::Liking, by: -5 }]);
            let mut t = self.sim.tension(p);
            let before = t.suspicion;
            t.suspicion = t.suspicion.saturating_add(kernel::Unit::from_percent(15));
            self.sim.set_tension(p, t);
            let pct = crate::journal::pct;
            let text = format!("TENSE {} suspicion +15 [{}>{}]", self.journal.name(p), pct(before), pct(t.suspicion));
            self.jot(Kind::Op, &text, &[cause]);
            self.journal.close(cause);
        }
        let by = 2 * seen.len().min(5) as i8;
        let before = self.soc.town.strength_of(&claim);
        let after = self.soc.town.add_claim(&claim, by);
        self.jot_rumour_claim(&claim, by, before, after, event);
        let name = self.names().short(owner);
        let seen = match seen.len() {
            1 => "One person sees you.".to_string(),
            n => format!("{n} people see you."),
        };
        self.say_toast(format!("You walk into {name}'s home uninvited. {seen}"));
    }

    /// The player fell: they wake at the tavern the next morning, poorer by half
    /// their coins, which the host takes for the care, and the town knows who carried them in.
    pub fn fall(&mut self) {
        let world = self.sim.world();
        let Some(tavern) = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).map(|p| p.id) else { return };
        let host = world.people.iter().find(|p| p.work == tavern).map(|p| p.id);
        self.leave();
        self.carrying = None;
        let now = self.sim.now();
        let wake = (now.day() + 1) * GameTime::DAY + 7 * GameTime::HOUR;
        if !self.catch_up_town((wake - now.0) as u32) { return; }
        let me = self.player.index();
        self.life.one_purse(&mut self.soc);
        let coins = self.soc.goods[me].coins;
        let fee = coins / 2;
        self.soc.goods[me].coins -= fee;
        self.soc.health[me] = 30;
        // The host has dressed what is still open.
        while self.soc.wounds[me].dress() {}
        let entry = self.sim.world().place(tavern).entry;
        self.x = entry.x * self.tile + self.tile / 2;
        self.y = (entry.y + 1) * self.tile + self.tile * 3 / 4;
        self.sim.set_player(entry);
        self.go_in(tavern);
        let fell = self.journal.cause();
        let Some(host) = host else { return };
        self.soc.goods[host.index()].coins += fee;
        self.life.one_purse_because(&mut self.soc, town::purse::WHY_FEE);
        let claim = claims::rescued(host, self.player, tavern, now.day() as u32);
        let deed = claims::deed_of(&claim, entry);
        let event = self.jot_deed_claim(Some(&claim), &format!("fee:{fee} coins:{coins}>{} health:30", coins - fee), fell);
        self.jot_go(self.player, true, tavern, event);
        self.soc.minds.witness_held(&deed, &[], false, self.sim.world().params.seed, self.sim.now());
        let before = self.soc.town.strength_of(&claim);
        let after = self.soc.town.add_claim(&claim, 20);
        self.jot_rumour_claim(&claim, 20, before, after, event);
        for p in (0..self.player.0).map(PersonId).filter(|&p| p != host).collect::<Vec<_>>() {
            if self.soc.minds.held(p, &claim).is_none() && draw_below(self.sim.world().params.seed, stream::TALK, p.0 as u64, 0x4641_4C4C, now.0, 3) > 0 {
                let told = self.soc.minds.tell_held(host, p, &claim, self.sim.now());
                self.jot_tell_claim(host, p, &claim, told, event);
            }
        }
        let name = self.names().short(host);
        self.say_toast(format!("You wake at the tavern. {name} took {fee} coins for the care, and the town has heard."));
    }
}

/// Moves the squirrels about their clearings: every ten game minutes each live
/// one hops to a wild tile within two steps of its home, chosen by the seed.
pub fn roam(g: &mut Game) {
    let now = g.sim.now();
    if now.0 % (10 * GameTime::MINUTE) >= g.pace as u64 {
        return;
    }
    let world = g.sim.world();
    for i in 0..g.beasts.len() {
        let c = g.beasts[i];
        if !c.alive || c.beast != overmind::Beast::Squirrel {
            continue;
        }
        // A squirrel keeps to a free tile: not one another live beast (or the player) stands on.
        let here = g.player_tile();
        let near: Vec<Pos> = world.wild.iter().copied().filter(|&p| p.steps_to(c.home) <= 2 && p != here && free_of_beasts(&g.beasts, i, p)).collect();
        if !near.is_empty() {
            g.beasts[i].at = near[draw_below(world.params.seed, stream::TERRAIN, 0x524F_414D, i as u64, now.0 / 600, near.len() as u32) as usize];
        }
    }
}

/// True when no live beast but `me` stands on `p`.
pub(crate) fn free_of_beasts(beasts: &[crate::wild::Creature], me: usize, p: Pos) -> bool {
    beasts.iter().enumerate().all(|(k, b)| k == me || !b.alive || b.at != p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::hash::Hash64;

    /// The digest of every place's layout on seeds 1 to 8.
    fn layouts() -> u64 {
        let mut h = Hash64::new();
        for seed in 1..=8u64 {
            let world = genesis::generate(&world::Params { seed, ..world::Params::default() });
            for p in &world.places {
                let r = Room::lay(&world, p.id);
                h.u32(p.id.0).i32(r.w).i32(r.h).i32(r.door).u32(r.things.len() as u32);
                for &(f, at) in &r.things {
                    h.u8(f as u8).i32(at.x).i32(at.y);
                }
                h.u32(r.spots.len() as u32);
                for s in &r.spots {
                    h.i32(s.x).i32(s.y);
                }
            }
        }
        h.finish()
    }

    #[test]
    fn layouts_are_pinned() {
        assert_eq!(layouts(), PINNED, "the drawn rooms changed");
    }
    const PINNED: u64 = 14164359587160498721;
}
