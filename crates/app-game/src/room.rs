//! Rooms: the inside of a building, laid out from its kind and the seed, with
//! the people the simulation holds there standing at seeded spots. The player
//! enters by a door, which may be shut, and entering a home uninvited is a deed.

use crate::game::Game;
use chronicle::Kind;
use kernel::rng::stream;
use kernel::{draw_below, GameTime, PersonId, PlaceId};
use know::Onlooker;
use overmind::{Bond, Op};
use world::{Attribute, Claim, Deed, DeedKind, PlaceKind, Pos, World};

/// A piece of furniture, drawn by code and in the way of walking.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Furn {
    Counter,
    Shelf,
    Table,
    Bench,
    Bed,
    Hearth,
    Barrel,
    Altar,
    Anvil,
}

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

/// Tables of a tavern: where one may stand, four of them chosen by the seed.
const TAVERN_TABLES: [(i32, i32); 6] = [(4, 4), (8, 4), (11, 4), (4, 7), (8, 7), (11, 7)];

impl Room {
    /// Lays out the room of a place from its kind and the seed.
    pub fn lay(world: &World, place: PlaceId) -> Room {
        let seed = world.params.seed;
        let d = |k: u64, n: u32| draw_below(seed, stream::TERRAIN, 0x524F_4F4D, place.0 as u64, k, n) as i32;
        let kind = world.place(place).kind;
        let (w, h) = match kind {
            PlaceKind::Home => (9, 7),
            PlaceKind::Tavern => (14, 10),
            PlaceKind::Shrine => (11, 9),
            _ => (11, 8),
        };
        let w = w + d(0, 2);
        let mut r = Room { place, w, h, door: w / 2 + d(1, 3) - 1, things: Vec::new(), spots: Vec::new() };
        let row = |r: &mut Room, f: Furn, y: i32, xs: std::ops::Range<i32>| r.things.extend(xs.map(|x| (f, Pos::new(x, y))));
        match kind {
            PlaceKind::Store => {
                row(&mut r, Furn::Shelf, 1, 1..w - 1);
                row(&mut r, Furn::Counter, 3, 3..w - 3);
                r.spots.push(Pos::new(w / 2, 2));
                let corner = if d(2, 2) == 0 { 1 } else { w - 2 };
                r.things.extend([(Furn::Barrel, Pos::new(corner, 4)), (Furn::Barrel, Pos::new(corner, 5))]);
                r.spots.extend([(3, 5), (w - 4, 5), (2, 6), (w - 3, 6), (6, 6)].map(|(x, y)| Pos::new(x, y)));
            }
            PlaceKind::Tavern => {
                row(&mut r, Furn::Counter, 2, 1..5);
                r.things.extend([(Furn::Hearth, Pos::new(w - 3, 1)), (Furn::Barrel, Pos::new(1, 1)), (Furn::Barrel, Pos::new(3, 1))]);
                r.spots.push(Pos::new(2, 1));
                let skip = d(3, 6) as usize;
                for (i, &(x, y)) in TAVERN_TABLES.iter().enumerate().filter(|&(i, _)| i != skip && i != (skip + 3) % 6) {
                    r.things.push((Furn::Table, Pos::new(x, y)));
                    r.spots.extend([Pos::new(x - 1, y), Pos::new(x + 1, y)]);
                    if i % 2 == 0 {
                        r.spots.push(Pos::new(x, y - 1));
                    }
                }
            }
            PlaceKind::Workshop => {
                row(&mut r, Furn::Bench, 1, 2..6);
                r.things.extend([(Furn::Hearth, Pos::new(w - 2, 1)), (Furn::Anvil, Pos::new(w - 4, 3)), (Furn::Barrel, Pos::new(1, 4 + d(4, 2)))]);
                r.spots.extend([(3, 2), (w - 4, 4), (5, 2), (w - 3, 3), (3, 5)].map(|(x, y)| Pos::new(x, y)));
            }
            PlaceKind::Shrine => {
                r.things.push((Furn::Altar, Pos::new(w / 2, 1)));
                r.spots.push(Pos::new(w / 2, 2));
                for y in [4, 6] {
                    row(&mut r, Furn::Bench, y, 2..w / 2 - 1);
                    row(&mut r, Furn::Bench, y, w / 2 + 2..w - 2);
                    r.spots.extend([Pos::new(3, y - 1), Pos::new(w - 4, y - 1), Pos::new(w / 2 - 2, y - 1), Pos::new(w / 2 + 2, y - 1)]);
                }
            }
            _ => {
                let beds = 2 + d(5, 2);
                for b in 0..beds {
                    r.things.push((Furn::Bed, Pos::new(1 + b * 2, 1)));
                }
                r.things.extend([(Furn::Hearth, Pos::new(w - 2, 1)), (Furn::Table, Pos::new(w / 2, 4))]);
                r.spots.extend([(w / 2 - 1, 4), (w / 2 + 1, 4), (w / 2, 3), (w - 3, 2), (2, 3)].map(|(x, y)| Pos::new(x, y)));
            }
        }
        r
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
    match g.sim.world().place(place).kind {
        PlaceKind::Store => g.store_hours(place).or(Some((8, 18))),
        PlaceKind::Tavern => Some((10, 23)),
        PlaceKind::Shrine => Some((6, 21)),
        PlaceKind::Workshop => Some((7, 18)),
        _ => None,
    }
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

    /// The player goes through a building's door, if it is open to them.
    pub fn enter(&mut self, place: PlaceId) {
        let p = self.sim.world().place(place);
        let (kind, name) = (p.kind, p.name.clone());
        let hour = self.sim.now().hour() as u8;
        if let Some((open, close)) = hours(self, place) {
            if hour < open || hour >= close {
                self.say_toast(format!("{name} is shut. It opens at {open}:00."));
                return;
            }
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
        self.inside(place).iter().any(|&p| self.soc.minds.relation(p, self.player).liking >= 40)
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
        let deed = Deed { who: self.player, what: DeedKind::Insult, to: Some(owner), place, at: self.sim.world().place(place).entry, day: now.day() as u32 };
        let onlookers: Vec<Onlooker> = inside.iter().map(|&p| Onlooker { who: p, steps: 1, senses: self.soc.people[p.index()].sheet.attribute(Attribute::Senses), busy: false }).collect();
        let seed = self.sim.world().params.seed;
        let event = self.jot_deed(Some(&deed.claim()), "uninvited", self.journal.cause());
        let w = self.soc.minds.witness_reported(&deed, &onlookers, false, seed, now);
        let witnessed = self.jot_seen(event, &deed.claim(), &w.seen, &w.newly);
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
        let before = self.soc.town.strength(&deed.claim());
        let after = self.soc.town.add(deed.claim(), by);
        self.jot_rumour(&deed.claim(), by, before, after, event);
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
        self.sim.advance((wake - now.0) as u32);
        self.prejot();
        let me = self.player.index();
        let coins = self.soc.goods[me].coins;
        let fee = coins / 2;
        self.soc.goods[me].coins -= fee;
        self.soc.health[me] = 30;
        let entry = self.sim.world().place(tavern).entry;
        self.x = entry.x * self.tile + self.tile / 2;
        self.y = (entry.y + 1) * self.tile + self.tile * 3 / 4;
        self.sim.set_player(entry);
        self.go_in(tavern);
        let fell = self.journal.cause();
        let Some(host) = host else { return };
        self.soc.goods[host.index()].coins += fee;
        let claim = Claim::Did { who: host, what: DeedKind::Rescue, to: Some(self.player), place: tavern, day: now.day() as u32 };
        let deed = Deed { who: host, what: DeedKind::Rescue, to: Some(self.player), place: tavern, at: entry, day: now.day() as u32 };
        let event = self.jot_deed(Some(&claim), &format!("fee:{fee} coins:{coins}>{} health:30", coins - fee), fell);
        self.jot_go(self.player, true, tavern, event);
        self.soc.minds.witness(&deed, &[], false, self.sim.world().params.seed, self.sim.now());
        let before = self.soc.town.strength(&claim);
        let after = self.soc.town.add(claim, 20);
        self.jot_rumour(&claim, 20, before, after, event);
        for p in (0..self.player.0).map(PersonId).filter(|&p| p != host).collect::<Vec<_>>() {
            if self.soc.minds.holds(p, &claim).is_none() && draw_below(self.sim.world().params.seed, stream::TALK, p.0 as u64, 0x4641_4C4C, now.0, 3) > 0 {
                let told = self.soc.minds.tell_reported(host, p, claim, self.sim.now());
                self.jot_tell(host, p, &claim, told, event);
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
    for (i, c) in g.beasts.iter_mut().enumerate().filter(|(_, c)| c.alive && c.beast == overmind::Beast::Squirrel) {
        let near: Vec<Pos> = world.wild.iter().copied().filter(|p| p.steps_to(c.home) <= 2).collect();
        if !near.is_empty() {
            c.at = near[draw_below(world.params.seed, stream::TERRAIN, 0x524F_414D, i as u64, now.0 / 600, near.len() as u32) as usize];
        }
    }
}
