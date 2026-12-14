//! The notice board on the square: what its entries are about, who wrote
//! them and their words. Rewritten every morning from what is true in the
//! simulation, with the warnings and requests that people posted on top. Some
//! of the town read it each morning. Drawing it is the game's.

use kernel::rng::stream;
use kernel::{chance, PersonId, PlaceId, Unit};
use overmind::{ask, Society};
use phrase::Notice;
use sim::{Happening, Sim};
use world::items::{stock_for, Item};
use world::social::{feels, incident};
use world::{About, Activity, Belief, Evidence, Feeling, Frame, PlaceKind, Pos, Relation, Skill, World};

use crate::names::SpeechNames;
use crate::report::{Cause, What};
use crate::{Ctx, Life};

/// Entries on a board by default, and at most.
pub const DEFAULT_SIZE: usize = 6;
pub const MAX_SIZE: usize = 12;
/// Separates the board's draws from every other use of the talk stream.
const BOARD: u64 = 0x424F_4152;
/// Store units in one day of the town's food, for the board's reckoning.
const STORES_PER_DAY: u16 = 10;
/// Days a posted warning or request stays on the board.
const POSTED_DAYS: u32 = 3;

/// One entry: the frame it puts in a reader's mind, its words, who wrote it
/// (none for the town's own entries) and the reward it offers, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub claim: Option<Frame>,
    pub text: String,
    /// True once the player has read it.
    pub read: bool,
    pub author: Option<PersonId>,
    /// Coins offered for doing what a request asks; 0 for none.
    pub reward: u16,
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

impl Board {
    /// A board on the square: its walkable tile two steps from the square's
    /// entry, or failing that the nearest walkable tile of the square.
    pub fn on_square(world: &World) -> Board {
        let at = world.places.iter().find(|p| p.kind == PlaceKind::Square).map_or(Pos::new(world.map.size() / 2, world.map.size() / 2), |sq| {
            let tiles = (sq.corner.y..sq.corner.y + sq.height).flat_map(|y| (sq.corner.x..sq.corner.x + sq.width).map(move |x| Pos::new(x, y)));
            tiles
                .filter(|&p| matches!(world.map.get(p), world::Tile::Dirt | world::Tile::Path | world::Tile::Grass))
                .min_by_key(|&p| (p.steps_to(sq.entry).abs_diff(2), p.y, p.x))
                .unwrap_or(sq.entry)
        });
        Board { at, size: DEFAULT_SIZE, notes: Vec::new(), day: 0 }
    }
}

/// A warning or a request a person posted, kept until a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Posted {
    pub claim: Frame,
    pub author: PersonId,
    pub reward: u16,
    pub until: u32,
    /// The mark of the intent it carries out.
    pub mark: u32,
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
    pub fn roll(&mut self, day: u64) {
        if self.today.day != day {
            self.yesterday = std::mem::take(&mut self.today);
            self.today.day = day;
        }
    }
}

/// The place nearest to a tile, ties by id.
pub fn nearest_place(world: &World, at: Pos, kind: Option<PlaceKind>) -> PlaceId {
    world.places.iter().filter(|p| kind.is_none_or(|k| p.kind == k)).min_by_key(|p| (p.entry.steps_to(at), p.id.0)).map_or(PlaceId(0), |p| p.id)
}

/// The claim code of an incident at a place. While the boar lives, a fright
/// on a farm is the boar's doing, and the town says so.
pub fn incident_code(sim: &Sim, kind: sim::ShockKind, place: PlaceId) -> u8 {
    match kind {
        sim::ShockKind::Fright if sim.trouble().is_some() && sim.world().place(place).kind == PlaceKind::Farm => incident::BOAR,
        sim::ShockKind::Fright => incident::FRIGHT,
        sim::ShockKind::Insult => incident::QUARREL,
        sim::ShockKind::Theft => incident::THEFT,
    }
}

/// The place a boar hunt is said to happen at: the farm nearest the lair.
pub fn hunt_place(world: &World, board: &Board) -> PlaceId {
    nearest_place(world, world.lair.unwrap_or(board.at), Some(PlaceKind::Farm))
}

/// True for a person whose trade has goods to sell.
pub fn is_keeper(soc: &Society, who: PersonId) -> bool {
    !stock_for(&soc.trades[who.index()]).is_empty()
}

/// The hours of the first place of a kind that has a keeper at a post there,
/// read from the keeper's routine: from the first hour of work there to the end of the last.
pub fn hours(world: &World, soc: &Society, kind: PlaceKind) -> Option<Notice> {
    let store = world.places.iter().find(|p| p.kind == kind)?;
    let keeper = world.people.iter().find(|p| p.work == store.id && is_keeper(soc, p.id))?;
    let r = &keeper.routine;
    let first = r.iter().position(|s| s.activity == Activity::Work && s.place == store.id)?;
    let last = r.iter().rposition(|s| s.activity == Activity::Work && s.place == store.id)?;
    let close = r.get(last + 1)?.minute;
    Some(Notice::Hours { place: store.id, open: (r[first].minute / 60) as u8, close: close.div_ceil(60) as u8 })
}

/// The opening hours of a store, as its board entry gives them.
pub fn store_hours(world: &World, soc: &Society, place: PlaceId) -> Option<(u8, u8)> {
    match hours(world, soc, PlaceKind::Store)? {
        Notice::Hours { place: p, open, close } if p == place => Some((open, close)),
        _ => None,
    }
}

/// People other than the doer who hold a frame.
pub fn holders(soc: &Society, claim: &Frame) -> usize {
    let doer = claim.subject();
    (0..soc.people.len() as u32).map(PersonId).filter(|&p| Some(p) != doer && soc.minds.holds(p, claim).is_some()).count()
}

/// The store's keeper, or failing that a stall's: whose prices the board follows.
fn price_keeper(world: &World, soc: &Society) -> Option<PersonId> {
    let keepers = || world.people.iter().filter(|p| is_keeper(soc, p.id));
    keepers().find(|p| world.place(p.work).kind == PlaceKind::Store).or_else(|| keepers().next()).map(|p| p.id)
}

/// What the keeper asks a stranger for one of each item they hold.
fn prices_now(sim: &Sim, soc: &Society) -> Vec<(Item, u32)> {
    let Some(k) = price_keeper(sim.world(), soc) else { return Vec::new() };
    let held = &soc.goods[k.index()];
    held.items().into_iter().filter_map(|(item, n)| ask(item, 1, n, Relation::STRANGER, sim.mood()).map(|p| (item, p))).collect()
}

impl Life {
    /// Writes down a happening for tomorrow's board.
    pub(crate) fn note_day(&mut self, sim: &Sim, h: Happening) {
        self.days.roll(sim.now().day());
        match h {
            Happening::Incident { kind, at } => {
                let place = nearest_place(sim.world(), at, None);
                self.days.today.incidents.push((incident_code(sim, kind, place), place));
            }
            Happening::Talk { a, b, heated: true } => self.days.today.quarrels.push((a, b)),
            _ => {}
        }
    }

    /// Memories wear with age, everyone's alike: what was only heard blurs by
    /// steps and at last is forgotten.
    pub(crate) fn wear(&mut self, cx: &mut Ctx) {
        for f in cx.soc.minds.fade(cx.sim.now()) {
            self.note(None, What::Faded { who: f.who, was: f.was, now: f.now }, [Cause::Source(f.who, f.was), Cause::Snap]);
        }
    }

    /// While the boar lives, everybody who works on a farm sees what it did
    /// there last night, and weighs it.
    pub(crate) fn sightings(&mut self, cx: &mut Ctx) {
        if cx.sim.trouble().is_none() {
            return;
        }
        let now = cx.sim.now();
        let world = cx.sim.world();
        let hands: Vec<(PersonId, PlaceId)> = world.people.iter().filter(|p| world.place(p.work).kind == PlaceKind::Farm).map(|p| (p.id, p.work)).collect();
        for (who, farm) in hands {
            let claim = incident(incident::BOAR, farm, now.day() as u32);
            let new = cx.soc.minds.holds(who, &claim).is_none();
            cx.soc.minds.learn(who, Belief { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
            let place = self.place_of(who, cx.sim);
            self.note(place, What::Learnt { who, claim, whole: None, how: "saw-the-fields".into() }, [Cause::Trouble, Cause::Snap]);
            if new {
                self.weigh(who, claim, cx);
            }
        }
    }

    /// The entries the simulation's state gives this morning, most pressing first.
    fn notices(&self, sim: &Sim, soc: &Society, board: &Board) -> Vec<(Notice, Option<Frame>)> {
        let today = sim.now().day() as u32;
        let yesterday = today.saturating_sub(1);
        let mut out: Vec<(Notice, Option<Frame>)> = Vec::new();
        if let Some(t) = sim.trouble() {
            let place = hunt_place(sim.world(), board);
            let since = t.since as u32;
            out.push((Notice::Trouble { place, since }, Some(incident(incident::BOAR, place, since))));
        }
        // Deeds of the hunt that someone besides the doer knows of.
        let mut deeds: Vec<Frame> = Vec::new();
        for p in 0..soc.people.len() as u32 {
            for b in soc.minds.beliefs(PersonId(p)) {
                if b.claim.is_hunt() && b.claim.is_deed() && !deeds.contains(&b.claim) && holders(soc, &b.claim) > 0 {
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
                let c = incident(what, place, yesterday);
                out.push((Notice::Fact(c), Some(c)));
            }
        }
        for &(a, b) in log.quarrels.iter().take(2) {
            out.push((Notice::Quarrel { a, b, day: yesterday }, Some(feels(a, Feeling::Contempt, b))));
        }
        let mut talk: Vec<_> = soc.town.rumours().iter().filter(|r| r.claim.is_deed()).collect();
        talk.sort_by(|a, b| b.strength.cmp(&a.strength).then(a.claim.cmp(&b.claim)));
        let said: Vec<Frame> = talk.iter().map(|r| r.claim).filter(|&c| !out.iter().any(|(_, o)| *o == Some(c))).take(2).collect();
        out.extend(said.into_iter().map(|c| (Notice::Talk(c), Some(c))));
        out.extend(self.price_notices(sim, soc).into_iter().map(|n| (n, None)));
        if log.day > 0 && log.incidents.is_empty() && log.quarrels.is_empty() {
            out.push((Notice::Quiet { day: yesterday }, None));
        }
        out.push((Notice::Stores { days: sim.stores() / STORES_PER_DAY }, None));
        for kind in [PlaceKind::Store, PlaceKind::Square] {
            if let Some(n) = hours(sim.world(), soc, kind) {
                out.push((n, None));
            }
        }
        out.push((Notice::Folk { count: sim.bodies().len() as u16 }, None));
        // When little happened, more of what the town talks about fills the board.
        let more: Vec<Frame> = talk
            .iter()
            .map(|r| r.claim)
            .chain(soc.town.rumours().iter().map(|r| r.claim).filter(|c| c.is_feeling()))
            .filter(|&c| !out.iter().any(|(_, o)| *o == Some(c)))
            .collect();
        out.extend(more.into_iter().map(|c| (Notice::Talk(c), Some(c))));
        out
    }

    /// Prices that moved since the last morning, at most two.
    fn price_notices(&self, sim: &Sim, soc: &Society) -> Vec<Notice> {
        let Some(k) = price_keeper(sim.world(), soc) else { return Vec::new() };
        let place = sim.world().person(k).work;
        let mut out = Vec::new();
        for (item, now) in prices_now(sim, soc) {
            if let Some(&(_, before)) = self.days.prices.iter().find(|p| p.0 == item) {
                if before != now && out.len() < 2 {
                    out.push(Notice::Price { item: item.name(), place, before, now });
                }
            }
        }
        out
    }

    /// The words of a posted entry: the frame as the board says it, who
    /// posted it, and the reward when there is one.
    pub(crate) fn posted_text(&self, p: &Posted, sim: &Sim) -> String {
        let names = SpeechNames { world: sim.world() };
        let today = sim.now().day() as u32;
        let said = phrase::notice(&Notice::Fact(p.claim), today, &names, self.seed ^ (p.mark as u64) << 8);
        let by = world::Names::person(&names, p.author);
        match p.reward {
            0 => format!("{said} Posted by {by}."),
            r => format!("{said} Reward: {r} coins. Posted by {by}."),
        }
    }

    /// Rewrites the board from this morning's facts, the posted entries that
    /// still stand first, and reports each entry.
    pub(crate) fn write_board(&mut self, cx: &mut Ctx) {
        let today = cx.sim.now().day() as u32;
        self.posted.retain(|p| p.until >= today);
        let names = SpeechNames { world: cx.sim.world() };
        let mut notes: Vec<(Note, Cause)> = self.posted.iter().map(|p| (self.posted_note(p, cx.sim), Cause::Mark(p.mark))).collect();
        let room = cx.board.size.clamp(1, MAX_SIZE).saturating_sub(notes.len());
        for (i, (notice, claim)) in self.notices(cx.sim, cx.soc, cx.board).into_iter().take(room).enumerate() {
            let text = phrase::notice(&notice, today, &names, self.seed ^ (i as u64) << 8);
            let cause = claim.map_or(Cause::Snap, Cause::Claim);
            notes.push((Note { claim, text, read: false, author: None, reward: 0 }, cause));
        }
        cx.board.notes = notes.iter().map(|n| n.0.clone()).collect();
        self.days.prices = prices_now(cx.sim, cx.soc);
        for (index, (n, cause)) in notes.into_iter().enumerate() {
            self.note(None, What::Entry { index, claim: n.claim, author: n.author, reward: n.reward, text: n.text }, [cause, Cause::None]);
        }
    }

    /// The note of a posted entry.
    pub(crate) fn posted_note(&self, p: &Posted, sim: &Sim) -> Note {
        Note { claim: Some(p.claim), text: self.posted_text(p, sim), read: false, author: Some(p.author), reward: p.reward }
    }

    /// Some of the town read the board in the morning: more of those with a
    /// good Read skill. Each reader believes each entry or not, the
    /// open-minded more readily, and weighs what is new to them.
    pub(crate) fn readers(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let day = now.day();
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            let persona = cx.soc.people[i];
            let reads = 30 + persona.sheet.skill(Skill::Read) / 2;
            if !chance(self.seed, stream::TALK, i as u64, BOARD, day, Unit::from_percent(reads.min(90))) {
                continue;
            }
            let open = (persona.temperament.openness.0 as u32 * 40 / 65535) as u8;
            let place = self.place_of(who, cx.sim);
            let read = self.note(place, What::Read { who, entries: cx.board.notes.len() }, [Cause::Board(0), Cause::None]);
            for k in 0..cx.board.notes.len() {
                let Some(claim) = cx.board.notes[k].claim else { continue };
                let believes = chance(self.seed, stream::TALK, i as u64, BOARD + 1 + k as u64, day, Unit::from_percent(45 + open));
                if believes && cx.soc.minds.holds(who, &claim).is_none() {
                    let belief = Belief { claim, confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
                    cx.soc.minds.learn(who, belief);
                    let how = format!("from:board entry:{}", k + 1);
                    self.note(place, What::Learnt { who, claim, whole: None, how }, [Cause::Mark(read), Cause::Board(k)]);
                    self.weigh(who, claim, cx);
                }
            }
        }
    }

    /// A person posts a warning or a request on the board now: it goes up at
    /// once, below what is there, and stays for three days.
    pub(crate) fn post(&mut self, who: PersonId, claim: Frame, reward: u16, mark: u32, cx: &mut Ctx) {
        let until = cx.sim.now().day() as u32 + POSTED_DAYS;
        let p = Posted { claim, author: who, reward, until, mark };
        self.posted.push(p);
        let note = self.posted_note(&p, cx.sim);
        cx.board.notes.push(note.clone());
        let index = cx.board.notes.len() - 1;
        let place = self.place_of(who, cx.sim);
        self.note(place, What::Entry { index, claim: note.claim, author: note.author, reward, text: note.text }, [Cause::Mark(mark), Cause::None]);
    }
}

