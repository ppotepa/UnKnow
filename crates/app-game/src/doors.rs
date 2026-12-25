//! The doors of the town: which stand open to the player and when, going in and out, and what comes of walking into a
//! home nobody asked them into.

use crate::claims;
use crate::game::Game;
use chronicle::Kind;
use kernel::rng::stream;
use kernel::{draw_below, GameTime, PersonId, PlaceId};
use know::Onlooker;
use overmind::{Bond, Op};
use sim::doors::DoorId;
use world::built::FixtureKind;
use world::{Attribute, PlaceKind};

/// The hours a public place is open, from the hour to before the hour. The
/// store follows its keeper's routine, as the board says; a home is never open.
pub fn hours(g: &Game, place: PlaceId) -> Option<(u8, u8)> {
    town::public_hours(g.sim.world(), &g.soc, place)
}

impl Game {
    /// True for a public place that is open at this hour; a home never is.
    pub fn public_open(&self, place: PlaceId) -> bool {
        let hour = self.sim.now().hour() as u8;
        hours(self, place).is_some_and(|(open, close)| hour >= open && hour < close)
    }

    /// What a shut public door says, on the card and in the toast alike: the name and the hours.
    /// None for a door that is open now and for a place with no hours (a home).
    pub fn shut_words(&self, place: PlaceId) -> Option<String> {
        if self.sim.doors.shut(self.front_door(place)) {
            return Some("You have shut the door.".to_string());
        }
        self.hours_shut(place)
    }

    /// The name of a place's outer door in the store of shut doors.
    pub(crate) fn front_door(&self, place: PlaceId) -> DoorId {
        DoorId::front(place, self.sim.world().building(place))
    }

    /// The words for a place that its hours keep shut now, not counting a door the player shut.
    pub(crate) fn hours_shut(&self, place: PlaceId) -> Option<String> {
        let (open, close) = hours(self, place)?;
        (!self.public_open(place)).then(|| format!("{} is shut. Open from {open} to {close}.", self.sim.world().place(place).name))
    }

    /// E with nothing else in reach, in a building: the table, counter or shelf the player stands
    /// against and faces. Facing bare floor says nothing of a counter beside them. A counter
    /// with nobody who works there inside says so, once; a toast says one thing in one line.
    pub(crate) fn act_facing(&mut self) -> bool {
        if !self.say.on {
            return false;
        }
        let Some(at) = self.fixture_ahead() else { return false };
        let kind = self.fixture(at).map(|f| f.kind);
        let kept = self.inside(at.place).iter().any(|&p| self.sim.world().person(p).work == at.place);
        let text = if kind == Some(FixtureKind::Counter) && !kept { Some("Nobody is at the counter.".to_string()) } else { crate::side::say::look_at(self, at) };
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

    /// The player steps over the threshold: they stand in the outer doorway, looking in.
    fn go_in(&mut self, place: PlaceId) {
        self.put_in(place);
        if let Some(b) = self.building() {
            let (door, step) = (b.door.tile(), b.step);
            self.facing = crate::game::facing_of((door.x - step.x, door.y - step.y), sim::Facing::Up);
        }
        self.bubbles.clear();
    }

    /// The player steps out of the building, onto the street before its door.
    pub fn leave(&mut self) {
        let Some(place) = self.room_place() else { return };
        let cause = self.journal.cause();
        self.jot_go(self.player, false, place, cause);
        if let Some(b) = self.building() {
            let (door, step) = (b.door.tile(), b.step);
            self.facing = crate::game::facing_of((step.x - door.x, step.y - door.y), sim::Facing::Down);
        }
        self.stand_on(self.street_tile());
        self.bubbles.clear();
    }

    /// True when someone inside a home likes the player well enough to let them in.
    pub fn invited(&self, place: PlaceId) -> bool {
        self.winter_place() == Some(place) || self.inside(place).iter().any(|&p| self.soc.minds.relation(p, self.player).liking >= 40)
    }

    /// The people inside a place, by id.
    pub fn inside(&self, place: PlaceId) -> Vec<PersonId> {
        (0..self.player.0).map(PersonId).filter(|&p| self.sim.bodies()[p.index()].inside() == Some(place)).collect()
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

