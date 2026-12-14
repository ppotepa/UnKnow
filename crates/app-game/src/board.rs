//! The notice board on the square: rewritten every morning from what is true
//! in the simulation, read by the player one entry at a time and by some of
//! the townsfolk each morning.

use crate::game::Game;
use chronicle::Kind;
use kernel::rng::stream;
use kernel::{chance, GameTime, PersonId, PlaceId, Unit};
use overmind::ask;
use phrase::Notice;
use platform::Key;
use sim::Happening;
use world::items::Item;
use world::social::{deed, feels, incident};
use world::{beast, About, Activity, Attribute, Belief, Evidence, Feeling, Frame, PlaceKind, Pos, Ref, Relation, Skill, Thing, Verb, World};

/// Entries on a board by default, and at most.
pub const DEFAULT_SIZE: usize = 6;
pub const MAX_SIZE: usize = 12;
/// Separates the board's draws from every other use of the talk stream.
const BOARD: u64 = 0x424F_4152;
/// Store units in one day of the town's food, for the board's reckoning.
const STORES_PER_DAY: u16 = 10;

/// One entry: the frame it puts in a reader's mind, and its words.
#[derive(Clone, Debug)]
pub struct Note {
    pub claim: Option<Frame>,
    pub text: String,
    /// True once the player has read it.
    pub read: bool,
}

/// The board: where it stands, how many entries it holds, and today's entries.
#[derive(Clone, Debug)]
pub struct Board {
    pub at: Pos,
    pub size: usize,
    pub notes: Vec<Note>,
    /// The day it was last written.
    pub day: u64,
}

/// What happened on one day: incidents by kind and place, and quarrels.
#[derive(Clone, Debug, Default)]
pub struct DayLog {
    pub day: u64,
    pub incidents: Vec<(u8, PlaceId)>,
    pub quarrels: Vec<(PersonId, PersonId)>,
}

/// Today's log and yesterday's, and the prices the board saw this morning.
#[derive(Clone, Debug, Default)]
pub struct Days {
    pub today: DayLog,
    pub yesterday: DayLog,
    pub prices: Vec<(Item, u32)>,
}

impl Days {
    /// Moves to a new day: today becomes yesterday.
    fn roll(&mut self, day: u64) {
        if self.today.day != day {
            self.yesterday = std::mem::take(&mut self.today);
            self.today.day = day;
        }
    }
}

impl Board {
    /// A board on the square: its walkable tile two steps from the square's
    /// entry, or failing that the nearest walkable tile of the square.
    pub fn on_square(world: &World) -> Board {
        let at = world.places.iter().find(|p| p.kind == PlaceKind::Square).map_or(Pos::new(world.map.size() / 2, world.map.size() / 2), |sq| {
            let tiles = (sq.corner.y..sq.corner.y + sq.height).flat_map(|y| (sq.corner.x..sq.corner.x + sq.width).map(move |x| Pos::new(x, y)));
            tiles
                .filter(|&p| world.map.get(p) == world::Tile::Dirt || world.map.get(p) == world::Tile::Path || world.map.get(p) == world::Tile::Grass)
                .min_by_key(|&p| (p.steps_to(sq.entry).abs_diff(2), p.y, p.x))
                .unwrap_or(sq.entry)
        });
        Board { at, size: DEFAULT_SIZE, notes: Vec::new(), day: 0 }
    }
}

/// The place nearest to a tile, ties by id.
pub fn nearest_place(world: &World, at: Pos, kind: Option<PlaceKind>) -> PlaceId {
    world.places.iter().filter(|p| kind.is_none_or(|k| p.kind == k)).min_by_key(|p| (p.entry.steps_to(at), p.id.0)).map_or(PlaceId(0), |p| p.id)
}

impl Game {
    /// Writes down a happening for the board.
    pub(crate) fn note_happening(&mut self, h: Happening) {
        let day = self.sim.now().day();
        self.days.roll(day);
        match h {
            Happening::Incident { kind, at } => {
                let place = nearest_place(self.sim.world(), at, None);
                self.days.today.incidents.push((self.incident_code(kind, place), place));
            }
            Happening::Talk { a, b, heated: true } => self.days.today.quarrels.push((a, b)),
            _ => {}
        }
    }

    /// The claim code of an incident at a place. While the boar lives, a fright
    /// on a farm is the boar's doing, and the town says so.
    pub fn incident_code(&self, kind: sim::ShockKind, place: PlaceId) -> u8 {
        match kind {
            sim::ShockKind::Fright if self.sim.trouble().is_some() && self.sim.world().place(place).kind == PlaceKind::Farm => incident::BOAR,
            sim::ShockKind::Fright => incident::FRIGHT,
            sim::ShockKind::Insult => incident::QUARREL,
            sim::ShockKind::Theft => incident::THEFT,
        }
    }

    /// The place a boar hunt is said to happen at: the farm nearest the lair.
    pub fn hunt_place(&self) -> PlaceId {
        let world = self.sim.world();
        let lair = world.lair.unwrap_or(self.board.at);
        nearest_place(world, lair, Some(PlaceKind::Farm))
    }

    /// The frame that the player killed the boar today.
    pub fn hunt_claim(&self) -> Frame {
        deed(Verb::Kill, self.player, Ref::Beast(beast::BOAR), Thing::None, self.hunt_place(), self.sim.now().day() as u32)
    }

    /// The morning: the day's log turns over, the farm hands see the boar if it
    /// still lives, the board is written, and some of the town reads it.
    pub(crate) fn morning(&mut self) {
        let now = self.sim.now();
        self.days.roll(now.day());
        self.jot_snapshot();
        self.wear();
        self.sightings();
        self.write_board();
        self.jot_board();
        self.board.day = now.day();
        self.readers();
    }

    /// Memories wear with age, everyone's alike: what was only heard blurs by
    /// steps and at last is forgotten. Each change is written as `FADED`.
    fn wear(&mut self) {
        let faded = self.soc.minds.fade(self.sim.now());
        if !self.journal.on {
            return;
        }
        for f in faded {
            let name = self.journal.name(f.who);
            let was = self.said(&f.was);
            let causes = [self.journal.source(f.who, &f.was), self.journal.snap];
            let now = f.now.map_or("-".to_string(), |n| self.said(&n));
            let id = self.jot_at(Kind::Faded, None, &format!("{name} {now} was:{was}"), &causes);
            if let Some(n) = f.now {
                self.journal.set_source(f.who, &n, id);
            }
        }
    }

    /// While the boar lives, everybody who works on a farm sees what it did there last night.
    fn sightings(&mut self) {
        if self.sim.trouble().is_none() {
            return;
        }
        let now = self.sim.now();
        let world = self.sim.world();
        let hands: Vec<(PersonId, PlaceId)> =
            world.people.iter().filter(|p| world.place(p.work).kind == PlaceKind::Farm).map(|p| (p.id, p.work)).collect();
        let cause = self.journal.trouble.or(self.journal.snap);
        for (who, farm) in hands {
            let claim = world::social::incident(incident::BOAR, farm, now.day() as u32);
            self.soc.minds.learn(who, Belief { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
            self.jot_learnt(who, &claim, "saw-the-fields", &[cause]);
        }
    }

    /// People other than the doer who hold a frame.
    pub fn holders(&self, claim: &Frame) -> usize {
        let doer = claim.subject();
        (0..self.soc.people.len() as u32).map(PersonId).filter(|&p| Some(p) != doer && self.soc.minds.holds(p, claim).is_some()).count()
    }

    /// The entries the simulation's state gives this morning, most pressing first.
    fn notices(&self) -> Vec<(Notice, Option<Frame>)> {
        let now = self.sim.now();
        let today = now.day() as u32;
        let yesterday = today.saturating_sub(1);
        let mut out: Vec<(Notice, Option<Frame>)> = Vec::new();
        if let Some(t) = self.sim.trouble() {
            let place = self.hunt_place();
            let since = t.since as u32;
            out.push((Notice::Trouble { place, since }, Some(world::social::incident(incident::BOAR, place, since))));
        }
        // Deeds of the hunt that someone besides the doer knows of.
        let mut deeds: Vec<Frame> = Vec::new();
        for p in 0..self.soc.people.len() as u32 {
            for b in self.soc.minds.beliefs(PersonId(p)) {
                if b.claim.is_hunt() && b.claim.is_deed() && !deeds.contains(&b.claim) && self.holders(&b.claim) > 0 {
                    deeds.push(b.claim);
                }
            }
        }
        deeds.sort();
        // A blurred account of a deed the board already names in full is left out.
        let all = deeds.clone();
        deeds.retain(|d| !all.iter().any(|o| o != d && o.covers(d)));
        out.extend(deeds.into_iter().map(|c| (Notice::Fact(c), Some(c))));
        let log = &self.days.yesterday;
        let mut seen: Vec<(u8, PlaceId)> = Vec::new();
        for &(what, place) in &log.incidents {
            if !seen.contains(&(what, place)) && seen.len() < 2 {
                seen.push((what, place));
                let c = world::social::incident(what, place, yesterday);
                out.push((Notice::Fact(c), Some(c)));
            }
        }
        for &(a, b) in log.quarrels.iter().take(2) {
            out.push((Notice::Quarrel { a, b, day: yesterday }, Some(feels(a, Feeling::Contempt, b))));
        }
        let mut talk: Vec<_> = self.soc.town.rumours().iter().filter(|r| r.claim.is_deed()).collect();
        talk.sort_by(|a, b| b.strength.cmp(&a.strength).then(a.claim.cmp(&b.claim)));
        let said: Vec<Frame> = talk.iter().map(|r| r.claim).filter(|&c| !out.iter().any(|(_, o)| *o == Some(c))).take(2).collect();
        out.extend(said.into_iter().map(|c| (Notice::Talk(c), Some(c))));
        out.extend(self.price_notices().into_iter().map(|n| (n, None)));
        if log.day > 0 && log.incidents.is_empty() && log.quarrels.is_empty() {
            out.push((Notice::Quiet { day: yesterday }, None));
        }
        out.push((Notice::Stores { days: self.sim.stores() / STORES_PER_DAY }, None));
        for kind in [PlaceKind::Store, PlaceKind::Square] {
            if let Some(n) = self.hours(kind) {
                out.push((n, None));
            }
        }
        out.push((Notice::Folk { count: self.player.0 as u16 }, None));
        // When little happened, more of what the town talks about fills the board.
        let more: Vec<Frame> = talk.iter().map(|r| r.claim).chain(self.soc.town.rumours().iter().map(|r| r.claim).filter(|c| c.is_feeling()))
            .filter(|&c| !out.iter().any(|(_, o)| *o == Some(c))).collect();
        out.extend(more.into_iter().map(|c| (Notice::Talk(c), Some(c))));
        out
    }

    /// The store's keeper, or failing that a stall's: whose prices the board follows.
    fn price_keeper(&self) -> Option<PersonId> {
        let world = self.sim.world();
        let keepers = || world.people.iter().filter(|p| self.is_keeper(p.id));
        keepers().find(|p| world.place(p.work).kind == PlaceKind::Store).or_else(|| keepers().next()).map(|p| p.id)
    }

    /// What the keeper asks a stranger for one of each item they hold.
    fn prices_now(&self) -> Vec<(Item, u32)> {
        let Some(k) = self.price_keeper() else { return Vec::new() };
        let held = &self.soc.goods[k.index()];
        held.items().into_iter().filter_map(|(item, n)| ask(item, 1, n, Relation::STRANGER, self.sim.mood()).map(|p| (item, p))).collect()
    }

    /// Prices that moved since the last morning, at most two.
    fn price_notices(&self) -> Vec<Notice> {
        let Some(k) = self.price_keeper() else { return Vec::new() };
        let place = self.sim.world().person(k).work;
        let mut out = Vec::new();
        for (item, now) in self.prices_now() {
            if let Some(&(_, before)) = self.days.prices.iter().find(|p| p.0 == item) {
                if before != now && out.len() < 2 {
                    out.push(Notice::Price { item: item.name(), place, before, now });
                }
            }
        }
        out
    }

    /// The hours of the first place of a kind that has a keeper at a post there,
    /// read from the keeper's routine: from the first hour of work there to the end of the last.
    fn hours(&self, kind: PlaceKind) -> Option<Notice> {
        let world = self.sim.world();
        let store = world.places.iter().find(|p| p.kind == kind)?;
        let keeper = world.people.iter().find(|p| p.work == store.id && self.is_keeper(p.id))?;
        let r = &keeper.routine;
        let first = r.iter().position(|s| s.activity == Activity::Work && s.place == store.id)?;
        let last = r.iter().rposition(|s| s.activity == Activity::Work && s.place == store.id)?;
        let close = r.get(last + 1)?.minute;
        Some(Notice::Hours { place: store.id, open: (r[first].minute / 60) as u8, close: close.div_ceil(60) as u8 })
    }

    /// The opening hours of a store, as its board entry gives them.
    pub(crate) fn store_hours(&self, place: PlaceId) -> Option<(u8, u8)> {
        match self.hours(PlaceKind::Store)? {
            Notice::Hours { place: p, open, close } if p == place => Some((open, close)),
            _ => None,
        }
    }

    /// Sets how many entries the board holds and writes it again.
    pub fn resize_board(&mut self, size: usize) {
        let was = self.board.size;
        self.board.size = size.clamp(1, MAX_SIZE);
        let prices = std::mem::take(&mut self.days.prices);
        self.write_board();
        if !prices.is_empty() {
            self.days.prices = prices;
        }
        if self.board.size != was {
            self.jot_board();
        }
    }

    /// Rewrites the board from this morning's facts.
    fn write_board(&mut self) {
        let now = self.sim.now();
        let today = now.day() as u32;
        let seed = self.sim.world().params.seed;
        let names = self.names();
        let notes: Vec<Note> = self
            .notices()
            .into_iter()
            .take(self.board.size.clamp(1, MAX_SIZE))
            .enumerate()
            .map(|(i, (notice, claim))| Note { claim, text: phrase::notice(&notice, today, &names, seed ^ (i as u64) << 8), read: false })
            .collect();
        self.board.notes = notes;
        self.days.prices = self.prices_now();
    }

    /// Some of the town read the board in the morning: more of those with a
    /// good Read skill. Each reader believes each entry or not, the open-minded
    /// more readily.
    fn readers(&mut self) {
        let now = self.sim.now();
        let seed = self.sim.world().params.seed;
        let day = now.day();
        for i in 0..self.player.index() {
            let who = PersonId(i as u32);
            let persona = self.soc.people[i];
            let reads = 30 + persona.sheet.skill(Skill::Read) / 2;
            if !chance(seed, stream::TALK, i as u64, BOARD, day, Unit::from_percent(reads.min(90))) {
                continue;
            }
            let open = (persona.temperament.openness.0 as u32 * 40 / 65535) as u8;
            let name = self.journal.name(who);
            let read = self.jot_at(Kind::Read, None, &format!("{name} entries:{}", self.board.notes.len()), &[self.board_event(0)]);
            for k in 0..self.board.notes.len() {
                let Some(claim) = self.board.notes[k].claim else { continue };
                let believes = chance(seed, stream::TALK, i as u64, BOARD + 1 + k as u64, day, Unit::from_percent(45 + open));
                if believes && self.soc.minds.holds(who, &claim).is_none() {
                    let belief = Belief { claim, confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
                    self.soc.minds.learn(who, belief);
                    self.jot_learnt(who, &claim, &format!("from:board entry:{}", k + 1), &[read, self.board_event(k)]);
                }
            }
        }
    }

    /// The player reads one entry: its claim goes into their mind and becomes a topic.
    pub fn read_note(&mut self, i: usize) {
        let now = self.sim.now();
        let Some(note) = self.board.notes.get_mut(i) else { return };
        note.read = true;
        let claim = note.claim;
        let about = claim.map_or("-".to_string(), |c| self.said(&c));
        let cause = self.journal.cause();
        let read = self.jot(Kind::Read, &format!("you entry:{} about:{about}", i + 1), &[cause, self.board_event(i)]);
        let Some(claim) = claim else { return };
        if self.soc.minds.holds(self.player, &claim).is_none() {
            let belief = Belief { claim, confidence: Unit::from_percent(70), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
            self.soc.minds.learn(self.player, belief);
            self.jot_learnt(self.player, &claim, &format!("from:board entry:{}", i + 1), &[read, self.board_event(i)]);
        }
    }

    /// A key while the board is open: move, read, close.
    pub fn board_key(&mut self, key: Key) {
        let Some(cursor) = self.reading else { return };
        let n = self.board.notes.len().max(1);
        match key {
            Key::Up => self.reading = Some((cursor + n - 1) % n),
            Key::Down => self.reading = Some((cursor + 1) % n),
            Key::Confirm => self.read_note(cursor),
            Key::Cancel | Key::Menu => self.reading = None,
            _ => {}
        }
    }

    /// `a` passes on to `b` the freshest deed `a` learned in the last day that
    /// `b` does not hold: how news of a deed spreads. A high-standing teller's
    /// news is passed on further. The telling may wear the news down by one
    /// step of one role, more often from a teller of low Wits. Returns the
    /// frame as told. `talk` is the event of the talk, for the chronicle.
    pub(crate) fn pass_on(&mut self, a: PersonId, b: PersonId, talk: Option<kernel::EventId>) -> Option<Frame> {
        let now = self.sim.now();
        let hops = 3 + (self.soc.standing_of(a) >= HIGH) as u8 * 2;
        let fresh = |bel: &Belief| bel.claim.is_deed() && now.since(bel.acquired) <= GameTime::DAY && bel.hops < hops;
        let held = self.soc.minds.beliefs(a).iter().filter(|bel| fresh(bel) && self.soc.minds.holds(b, &bel.claim).is_none()).max_by_key(|bel| (bel.acquired, bel.claim)).map(|bel| bel.claim)?;
        let wits = self.soc.people[a.index()].sheet.attribute(Attribute::Wits);
        let seed = self.sim.world().params.seed;
        let draw = know::Draw { seed, who: a, salt: now.0 ^ (b.0 as u64) << 40 };
        let news = self.soc.minds.worn_in_telling(&held, wits, draw, now.day() as u32);
        let told = self.soc.minds.tell_reported(a, b, news, now);
        let mv = self.jot_tell(a, b, &news, told, talk);
        let before = self.soc.town.strength(&news);
        let after = self.soc.town.add(news, 3);
        self.jot_rumour(&news, 3, before, after, mv);
        Some(news)
    }
}

/// Standing from which a person is heeded: their news travels further and is repeated aloud.
pub const HIGH: u8 = 60;
