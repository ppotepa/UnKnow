//! The notice board on the square: what its entries are about, who wrote
//! them and their words. Rewritten every morning from what is true in the
//! simulation, with the warnings and requests that people posted on top. Some
//! of the town read it each morning. Drawing it is the game's.

use crate::item_words::ItemWords;
use kernel::rng::stream;
use kernel::{chance, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::Held;
use overmind::{ask, Society};
use phrase::Notice;
use sim::{Happening, Sim};
use world::items::{stock_for, wanted_by, Item};
use world::social::incident;
use world::{About, Activity, Evidence, Feeling, Person, PlaceKind, Pos, Who, Relation, Skill, Stuff, World};

use crate::names::SpeechNames;
use crate::report::{Answer, Cause, What};
use crate::claims::{feeling_claim, incident_claim, killed_beast, needs_help, needs_item, offers_help, offers_stores};
use crate::intent::Intent;
use crate::{Ctx, Life};

/// Entries shown in each section of the board by default, and at most.
pub const DEFAULT_SIZE: usize = 12;
pub const MAX_SIZE: usize = 12;
/// Separates the board's draws from every other use of the talk stream.
const BOARD: u64 = 0x424F_4152;
/// Store units in one day of the town's food, for the board's reckoning.
const STORES_PER_DAY: u16 = 10;
/// Days a posted warning stays on the board.
const POSTED_DAYS: u32 = 3;
/// The most entries of the town's own news; what people post comes on top.
const NEWS_MOST: usize = 8;

/// The sections of the board, in the order they are shown.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Section {
    /// What happened, warnings, and the town's standing facts.
    News,
    /// Who needs hands, and who offers help.
    Work,
    /// Wishes posted with a reward, to be taken up with their author.
    Requests,
    /// Goods offered by keepers, goods they lack, prices that moved.
    Goods,
}

impl Section {
    pub const ALL: [Section; 4] = [Section::News, Section::Work, Section::Requests, Section::Goods];

    /// The title of the section's tab.
    pub fn title(self) -> &'static str {
        ["News", "Work", "Requests", "Goods"][self as usize]
    }

    /// The word in a chronicle line.
    pub fn word(self) -> &'static str {
        ["news", "work", "requests", "goods"][self as usize]
    }
}

/// What an entry follows from. An entry stays up while its source stands,
/// and comes down when it is gone.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Source {
    /// The town's own news.
    Town(Notice),
    /// A warning a person posted, by the mark of their intent.
    Warning(u32),
    /// A request, by its id.
    Request(u32),
    /// A place short of a hand while a worker keeps away from it.
    Hands(PlaceId, PersonId),
    /// A person offering help to another, by the mark of their intent.
    Help(PersonId, u32),
    /// The keepers of a place who hold goods to sell.
    Sells(PlaceId),
    /// The keepers of a place, who deal in an item or would buy it, and have none.
    Lacks(PlaceId, Item),
}

/// One entry: what it follows from, its section, the frame it puts in a
/// reader's mind, its words, who wrote it (none for the town's own news), the
/// day it went up, and for a request the reward and those who back it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The entry's own number over the whole run.
    pub id: u32,
    pub section: Section,
    pub source: Source,
    pub claim: Option<Claim>,
    pub text: String,
    /// True once the player has read it.
    pub read: bool,
    pub author: Option<PersonId>,
    /// Others who added their coins to a request.
    pub backers: Vec<PersonId>,
    /// Coins offered for doing what a request asks; 0 for none.
    pub reward: u16,
    /// The day it went up.
    pub day: u32,
}

impl Note {
    /// The word for what the entry is about, from what it follows from.
    pub fn category(&self) -> &'static str {
        match self.source {
            Source::Warning(m) if m & crate::leader::TASK_MARK != 0 => "Job",
            Source::Town(Notice::Trouble { .. }) | Source::Warning(_) => "Warning",
            Source::Town(Notice::Price { .. }) => "Price",
            Source::Town(Notice::Hours { .. }) => "Hours",
            Source::Town(_) => "News",
            Source::Request(_) => "Request",
            Source::Hands(..) => "Work",
            Source::Help(..) => "Offer",
            Source::Sells(_) => "Sale",
            Source::Lacks(..) => "Wanted",
        }
    }

    /// Whether a reader sees the entry as new: posted after the day the reader
    /// last read the board. With no reading on record, posted today or yesterday.
    pub fn is_new(&self, today: u32, last_read: Option<u32>) -> bool {
        match last_read {
            Some(day) => self.day > day,
            None => self.day + 1 >= today,
        }
    }
}

/// One entry as a reader is shown it: its number, category, the day it was
/// posted, whether it is new to the reader, and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub id: u32,
    pub category: &'static str,
    pub day: u32,
    pub new: bool,
    pub text: String,
}

impl Listed {
    /// The day the entry was posted, as the board shows it: "day 12".
    pub fn date(&self) -> String {
        format!("day {}", self.day)
    }
}

/// The board: where it stands, how many entries of each section are shown,
/// every entry up, and the day it was last written.
#[derive(Clone, Debug)]
pub struct Board {
    pub at: Pos,
    /// How many entries of each section are shown; the board holds them all.
    pub size: usize,
    pub notes: Vec<Note>,
    /// The day it was last written.
    pub day: u64,
    /// The id of the next entry.
    pub next: u32,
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
        Board { at, size: DEFAULT_SIZE, notes: Vec::new(), day: 0, next: 1 }
    }

    /// The indices of the entries of one section that are shown, in order.
    pub fn shown(&self, section: Section) -> Vec<usize> {
        (0..self.notes.len()).filter(|&i| self.notes[i].section == section).take(self.size.clamp(1, MAX_SIZE)).collect()
    }

    /// The index of an entry by its id.
    pub fn find(&self, id: u32) -> Option<usize> {
        self.notes.iter().position(|n| n.id == id)
    }

    /// The entries of one section a reader is shown, in the board's order, each
    /// with its category, day and new mark. `last_read` is the day the reader
    /// last read the board, if they have.
    pub fn listing(&self, section: Section, today: u32, last_read: Option<u32>) -> Vec<Listed> {
        self.shown(section)
            .into_iter()
            .map(|i| {
                let n = &self.notes[i];
                Listed { id: n.id, category: n.category(), day: n.day, new: n.is_new(today, last_read), text: n.text.clone() }
            })
            .collect()
    }
}

/// A warning a person posted, kept until a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Posted {
    pub claim: Claim,
    pub author: PersonId,
    pub until: u32,
    /// The mark of the intent it carries out.
    pub mark: u32,
}

/// An entry about to go up: everything a note holds but its id, and its causes.
pub(crate) struct Draft {
    pub section: Section,
    pub source: Source,
    pub claim: Option<Claim>,
    pub text: String,
    pub author: Option<PersonId>,
    pub backers: Vec<PersonId>,
    pub reward: u16,
    pub cause: [Cause; 2],
}

impl Draft {
    /// An entry of the town's own, or one with an author, with no reward.
    pub fn plain(section: Section, source: Source, claim: Option<Claim>, text: String, author: Option<PersonId>, cause: Cause) -> Draft {
        Draft { section, source, claim, text, author, backers: Vec::new(), reward: 0, cause: [cause, Cause::None] }
    }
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
    let (open, close) = routine_hours(keeper, store.id)?;
    Some(Notice::Hours { place: store.id, open, close })
}

/// Public access from the opening hour up to (but excluding) the closing hour.
/// A separate door lock can still prevent entry.
pub fn public_hours(world: &World, soc: &Society, place: PlaceId) -> Option<(u8, u8)> {
    match world.places.get(place.index())?.kind {
        PlaceKind::Store => store_hours(world, soc, place).or(Some((8, 18))),
        PlaceKind::Tavern => Some((10, 23)),
        PlaceKind::Shrine => Some((6, 21)),
        PlaceKind::Workshop => Some((7, 18)),
        _ => None,
    }
}

/// The opening hours of a store, as its board entry gives them: its own keeper's routine.
pub fn store_hours(world: &World, soc: &Society, place: PlaceId) -> Option<(u8, u8)> {
    let keeper = world.people.iter().find(|p| p.work == place && is_keeper(soc, p.id))?;
    routine_hours(keeper, place)
}

/// The hours a person's routine keeps a place open: from the first hour of work there to the
/// end of the last, as (open, close) in whole hours.
fn routine_hours(keeper: &Person, place: PlaceId) -> Option<(u8, u8)> {
    let r = &keeper.routine;
    let first = r.iter().position(|s| s.activity == Activity::Work && s.place == place)?;
    let last = r.iter().rposition(|s| s.activity == Activity::Work && s.place == place)?;
    let close = r.get(last + 1)?.minute;
    Some(((r[first].minute / 60) as u8, close.div_ceil(60) as u8))
}

/// People other than the doer who hold a claim.
pub fn holders_claim(soc: &Society, c: &Claim) -> usize {
    let doer = c.gist().subject();
    (0..soc.people.len() as u32).map(PersonId).filter(|&p| Some(p) != doer && soc.minds.held(p, c).is_some()).count()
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
        // The tidying of the night comes first: repeats become habits (docs/lingua.md#contracts-of-reading). With `basis` as well as
        // `memory`, so that what was recorded before stays as it was.
        let organic = self.chat.organic();
        if organic.memory && organic.basis {
            let (world, today) = (cx.sim.world(), cx.sim.now().day() as u32);
            for who in self.chat.memory().people() {
                let profile = world.people.get(who.index()).map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
                self.chat.memory_mut().consolidate(who, today, &profile);
            }
        }
        for f in cx.soc.minds.fade(cx.sim.now()) {
            let source = Cause::Source(f.who, Box::new(f.was.clone()));
            self.note(None, What::Faded { who: f.who, was: f.was, now: f.now }, [source, Cause::Snap]);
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
            let claim = incident_claim(incident::BOAR, farm, now.day() as u32);
            let new = cx.soc.minds.held(who, &claim).is_none();
            cx.soc.minds.learn_held(who, Held { claim: claim.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
            let place = self.place_of(who, cx.sim);
            self.note(place, What::Learnt { who, claim: claim.clone(), whole: None, how: "saw-the-fields".into() }, [Cause::Trouble, Cause::Snap]);
            if new {
                self.weigh(who, &claim, cx);
            }
        }
    }

    /// The entries the simulation's state gives this morning, most pressing first.
    fn notices(&self, sim: &Sim, soc: &Society, board: &Board) -> Vec<(Notice, Option<Claim>)> {
        let today = sim.now().day() as u32;
        let yesterday = today.saturating_sub(1);
        let mut out: Vec<(Notice, Option<Claim>)> = Vec::new();
        if let Some(t) = sim.trouble() {
            let place = hunt_place(sim.world(), board);
            let since = t.since as u32;
            out.push((Notice::Trouble { place, since }, Some(incident_claim(incident::BOAR, place, since))));
        }
        // Deeds of the hunt that someone besides the doer knows of.
        let mut deeds: Vec<Claim> = Vec::new();
        for p in 0..soc.people.len() as u32 {
            for b in soc.minds.held_of(PersonId(p)) {
                if b.claim.gist().is_hunt() && b.claim.gist().is_deed() {
                    let c = b.claim.clone();
                    if !deeds.contains(&c) && holders_claim(soc, &c) > 0 {
                        deeds.push(c);
                    }
                }
            }
        }
        deeds.sort();
        // A blurred account of a deed the board already names in full is left out.
        let all = deeds.clone();
        deeds.retain(|d| !all.iter().any(|o| o != d && o.covers(d)));
        out.extend(deeds.into_iter().map(|c| (Notice::fact(&c), Some(c))));
        let log = &self.days.yesterday;
        let mut seen: Vec<(u8, PlaceId)> = Vec::new();
        for &(what, place) in &log.incidents {
            if !seen.contains(&(what, place)) && seen.len() < 2 {
                seen.push((what, place));
                let c = incident_claim(what, place, yesterday);
                out.push((Notice::fact(&c), Some(c)));
            }
        }
        for &(a, b) in log.quarrels.iter().take(2) {
            out.push((Notice::Quarrel { a, b, day: yesterday }, Some(feeling_claim(a, Feeling::Contempt, b))));
        }
        let mut talk: Vec<_> = soc.town.rumours().iter().filter(|r| r.claim.gist().is_deed()).collect();
        talk.sort_by(|a, b| b.strength.cmp(&a.strength).then(a.claim.cmp(&b.claim)));
        let said: Vec<Claim> = talk.iter().map(|r| r.claim.clone()).filter(|c| !out.iter().any(|(_, o)| o.as_ref() == Some(c))).take(2).collect();
        out.extend(said.into_iter().map(|c| (Notice::talk(&c), Some(c))));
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
        let more: Vec<Claim> = talk
            .iter()
            .map(|r| r.claim.clone())
            .chain(soc.town.rumours().iter().filter(|r| r.claim.gist().is_feeling()).map(|r| r.claim.clone()))
            .filter(|c| !out.iter().any(|(_, o)| o.as_ref() == Some(c)))
            .collect();
        out.extend(more.into_iter().map(|c| (Notice::talk(&c), Some(c))));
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

    /// The words of a posted warning: the frame as the board says it, and who posted it.
    pub(crate) fn warning_text(&self, p: &Posted, sim: &Sim) -> String {
        let names = SpeechNames { world: sim.world() };
        let today = sim.now().day() as u32;
        let said = phrase::notice(&Notice::fact(&p.claim), today, &names, self.seed ^ (p.mark as u64) << 8);
        format!("{said} Posted by {}.", world::Namer::person(&names, p.author))
    }

    /// The entries the town's state gives now, in every section, most pressing first in each.
    fn drafts(&self, cx: &Ctx) -> Vec<Draft> {
        let today = cx.sim.now().day() as u32;
        let names = SpeechNames { world: cx.sim.world() };
        let mut out: Vec<Draft> = self.posted.iter().map(|p| Draft::plain(Section::News, Source::Warning(p.mark), Some(p.claim.clone()), self.warning_text(p, cx.sim), Some(p.author), Cause::Mark(p.mark))).collect();
        for (i, (notice, claim)) in self.notices(cx.sim, cx.soc, cx.board).into_iter().take(NEWS_MOST).enumerate() {
            let claim: Option<Claim> = claim;
            let text = phrase::notice(&notice, today, &names, self.seed ^ (i as u64) << 8);
            let cause = claim.as_ref().map_or(Cause::Snap, |c| Cause::Claim(Box::new(c.clone())));
            out.push(Draft::plain(Section::News, Source::Town(notice), claim, text, None, cause));
        }
        out.extend(self.request_drafts(cx.sim));
        out.extend(self.work_drafts(cx));
        out.extend(self.goods_drafts(cx.sim, cx.soc));
        out
    }

    /// Work: places short of a hand while a worker keeps away, and offers of help in hand.
    fn work_drafts(&self, cx: &Ctx) -> Vec<Draft> {
        let world = cx.sim.world();
        let names = SpeechNames { world };
        let name = |p: PersonId| world::Namer::person(&names, p);
        let mut out = Vec::new();
        for &(who, place, until, mark) in &self.avoids {
            let now = cx.sim.now();
            let next = now.day() + u64::from(now.hour() >= 7);
            if cx.sim.farm_covered(who, place, next) { continue; }
            if world.person(who).work != place || !cx.sim.avoids(who, place) || out.iter().any(|d: &Draft| matches!(d.source, Source::Hands(p, _) if p == place)) {
                continue;
            }
            let other = world.people.iter().find(|p| p.work == place && p.id != who && !cx.sim.avoids(p.id, place)).map(|p| p.id);
            let claim = needs_help(other, place);
            let text = format!("Hands wanted at {}: {} keeps away until day {}.", world::Namer::place(&names, place), name(who), until + 1);
            out.push(Draft::plain(Section::Work, Source::Hands(place, who), Some(claim), text, other, Cause::Mark(mark)));
        }
        for (i, plans) in self.plans.iter().enumerate() {
            for p in plans {
                if let Intent::Offer { to, thing: Stuff::Help | Stuff::Work } = p.intent {
                    out.push(self.help_draft(PersonId(i as u32), to, p.mark, world));
                }
            }
        }
        out
    }

    /// One covered hand closes only the corresponding notice.
    pub fn covered(&mut self, job: crate::shift::Job, cause: Cause, cx: &mut Ctx) -> Vec<crate::Report> {
        if cx.sim.farm_covered(job.worker, job.work, job.due.day()) {
            if let Some(i) = cx.board.notes.iter().position(|n| n.source == Source::Hands(job.work, job.worker)) {
                let id = cx.board.notes.remove(i).id;
                self.note(None, What::Down { id, why: "covered" }, [Cause::Board(id), cause]);
            }
        }
        self.take()
    }

    pub(super) fn close_absence(&mut self, worker: PersonId, work: PlaceId, mark: u32, cx: &mut Ctx) {
        if let Some(i) = cx.board.notes.iter().position(|n| n.source == Source::Hands(work, worker)) {
            let id = cx.board.notes.remove(i).id;
            self.note(None, What::Down { id, why: "back" }, [Cause::Board(id), Cause::Mark(mark)]);
        }
        // Another absent hand could have been hidden by the one-notice limit.
        if let Some(d) = self.work_drafts(cx).into_iter().find(|d| matches!(d.source, Source::Hands(p, _) if p == work)) {
            if !cx.board.notes.iter().any(|n| n.source == d.source) { self.put_up(d, cx); }
        }
    }

    pub(super) fn publish_absence(&mut self, worker: PersonId, work: PlaceId, cx: &mut Ctx) {
        if cx.board.notes.iter().any(|n| matches!(n.source, Source::Hands(p, _) if p == work)) { return; }
        if let Some(d) = self.work_drafts(cx).into_iter().find(|d| d.source == Source::Hands(work, worker)) {
            self.put_up(d, cx);
        }
    }

    /// The entry of an offer of help in hand.
    pub(crate) fn help_draft(&self, who: PersonId, to: PersonId, mark: u32, world: &World) -> Draft {
        let names = SpeechNames { world };
        let claim = offers_help(who, to);
        let text = format!("{} offers a hand to {}.", world::Namer::person(&names, who), world::Namer::person(&names, to));
        Draft::plain(Section::Work, Source::Help(who, mark), Some(claim), text, Some(who), Cause::Mark(mark))
    }

    /// Goods: for each place where keepers work, what they lack of what
    /// they deal in or buy, and what they hold to sell; and prices that moved
    /// since the last morning.
    fn goods_drafts(&self, sim: &Sim, soc: &Society) -> Vec<Draft> {
        let world = sim.world();
        let names = SpeechNames { world };
        let mut lacks = Vec::new();
        let mut sells = Vec::new();
        let mut places: Vec<PlaceId> = world.people.iter().filter(|p| is_keeper(soc, p.id)).map(|p| p.work).collect();
        places.sort();
        places.dedup();
        for place in places {
            let keepers: Vec<PersonId> = world.people.iter().filter(|p| p.work == place && is_keeper(soc, p.id)).map(|p| p.id).collect();
            let at = world::Namer::place(&names, place);
            let first = keepers[0];
            let held = selling(soc, &keepers);
            if !held.is_empty() {
                let words: Vec<_> = held.iter().map(|i| i.plural()).collect();
                let claim = offers_stores(first, place);
                let text = format!("At {at}: {}. Ask {}.", list_words(&words), world.person(first).name);
                sells.push(Draft::plain(Section::Goods, Source::Sells(place), Some(claim), text, Some(first), Cause::Snap));
            }
            for &item in &Item::ALL {
                let wanted = keepers.iter().any(|k| wanted_by(&soc.trades[k.index()], item));
                if wanted && keepers.iter().all(|k| soc.goods[k.index()].count(item) == 0) {
                    let claim = needs_item(first, item as u8, place);
                    let text = format!("Wanted at {at}: {}. Ask {}.", item.plural(), world.person(first).name);
                    lacks.push(Draft::plain(Section::Goods, Source::Lacks(place, item), Some(claim), text, Some(first), Cause::Snap));
                }
            }
        }
        let today = sim.now().day() as u32;
        let prices = self.price_notices(sim, soc).into_iter().map(|n| Draft::plain(Section::Goods, Source::Town(n.clone()), None, phrase::notice(&n, today, &names, self.seed), None, Cause::Snap));
        prices.chain(lacks).chain(sells).collect()
    }

    /// Rewrites the board from this morning's facts: what stands stays, what
    /// is gone comes down, what is new goes up, and each is reported.
    pub(crate) fn write_board(&mut self, cx: &mut Ctx) {
        let today = cx.sim.now().day() as u32;
        self.posted.retain(|p| p.until >= today);
        let drafts = self.drafts(cx);
        self.reconcile(drafts, cx);
        self.days.prices = prices_now(cx.sim, cx.soc);
    }

    /// Brings the board to a list of drafts: an entry whose source is not
    /// among them comes down, a draft whose source is not up goes up, and a
    /// request whose backers changed is written again in place.
    fn reconcile(&mut self, drafts: Vec<Draft>, cx: &mut Ctx) {
        let mut k = 0;
        while k < cx.board.notes.len() {
            if drafts.iter().any(|d| d.source == cx.board.notes[k].source) {
                k += 1;
            } else {
                self.take_down(k, cx);
            }
        }
        for d in drafts {
            match cx.board.notes.iter_mut().find(|n| n.source == d.source) {
                Some(n) => {
                    // News keeps the words it went up with; the rest follow what changed.
                    if n.section != Section::News {
                        (n.text, n.reward, n.backers) = (d.text, d.reward, d.backers);
                    }
                }
                None => self.put_up(d, cx),
            }
        }
    }

    /// Puts one entry up at the end of its section and reports it.
    pub(crate) fn put_up(&mut self, d: Draft, cx: &mut Ctx) {
        let id = cx.board.next;
        cx.board.next += 1;
        let day = cx.sim.now().day() as u32;
        let place = d.author.and_then(|a| self.place_of(a, cx.sim));
        let note = Note { id, section: d.section, source: d.source, claim: d.claim, text: d.text, read: false, author: d.author, backers: d.backers, reward: d.reward, day };
        let at = cx.board.notes.iter().rposition(|n| n.section <= note.section).map_or(0, |i| i + 1);
        let what = What::Entry { id, section: note.section, claim: note.claim.clone(), author: note.author, backers: note.backers.clone(), reward: note.reward, text: note.text.clone() };
        cx.board.notes.insert(at, note);
        self.note(place, what, d.cause);
    }

    /// Takes one entry down, by its index, and reports why.
    pub(crate) fn take_down(&mut self, k: usize, cx: &mut Ctx) {
        let note = cx.board.notes.remove(k);
        let (why, cause) = self.why_down(&note, cx);
        self.note(None, What::Down { id: note.id, why }, [Cause::Board(note.id), cause]);
    }

    /// Why an entry came down, in a word, and what it follows from.
    fn why_down(&self, n: &Note, cx: &Ctx) -> (&'static str, Cause) {
        let killed = |b| Cause::Claim(Box::new(killed_beast(b)));
        match n.source {
            Source::Town(Notice::Trouble { .. }) if cx.sim.trouble().is_none() => ("ended", killed(world::beast::BOAR)),
            Source::Town(_) => ("old", Cause::Snap),
            Source::Warning(_) => ("expired", Cause::Snap),
            Source::Request(id) => match self.request(id) {
                Some(r) if r.done.is_some() => ("done", r.done.map_or(Cause::None, Cause::Mark)),
                Some(r) => ("ended", killed(beast_of(&r.want))),
                None => ("ended", Cause::Snap),
            },
            Source::Hands(..) => ("back", Cause::Snap),
            Source::Help(..) => ("over", Cause::Snap),
            Source::Sells(..) => ("sold", Cause::Snap),
            Source::Lacks(..) => ("stocked", Cause::Snap),
        }
    }

    /// True when the cause of an entry is gone now: the trouble over, a
    /// request done, or its beast dead with nobody who agreed to do it, goods sold out or come in, a worker
    /// back, an offer carried out or given up.
    fn gone(&self, n: &Note, cx: &Ctx) -> bool {
        match n.source {
            Source::Town(Notice::Trouble { .. }) => cx.sim.trouble().is_none(),
            Source::Request(id) => self.request(id).is_none_or(|r| !r.open() || (r.beast_gone(cx.sim) && !r.terms.iter().any(|t| t.answer == Answer::Agree))),
            Source::Sells(place) => selling(cx.soc, &keepers_at(cx.sim.world(), cx.soc, place)).is_empty(),
            Source::Lacks(place, item) => keepers_at(cx.sim.world(), cx.soc, place).iter().any(|k| cx.soc.goods[k.index()].count(item) > 0),
            Source::Hands(place, who) => !cx.sim.avoids(who, place),
            Source::Help(who, mark) => !self.plans[who.index()].iter().any(|p| p.mark == mark),
            Source::Town(_) | Source::Warning(_) => false,
        }
    }

    /// Takes down every entry whose cause is gone; cheap, called every tick.
    pub(crate) fn check_board(&mut self, cx: &mut Ctx) {
        let mut k = 0;
        while k < cx.board.notes.len() {
            if self.gone(&cx.board.notes[k], cx) {
                self.take_down(k, cx);
            } else {
                k += 1;
            }
        }
    }

    /// Some of the town read the board in the morning: more of those with a
    /// good Read skill. Each reader reads the news, the work and the requests
    /// (goods are learnt at the stall), believes each entry or not, the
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
            let read = self.note(place, What::Read { who, entries: cx.board.notes.len() }, [Cause::Board(cx.board.notes.first().map_or(0, |n| n.id)), Cause::None]);
            let entries: Vec<(u32, Claim)> = cx.board.notes.iter().filter(|n| n.section != Section::Goods).filter_map(|n| n.claim.clone().map(|c| (n.id, c))).collect();
            for (k, (id, claim)) in entries.into_iter().enumerate() {
                let believes = chance(self.seed, stream::TALK, i as u64, BOARD + 1 + k as u64, day, Unit::from_percent(45 + open));
                if believes && cx.soc.minds.held(who, &claim).is_none() {
                    let held = Held { claim: claim.clone(), confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: now, worn: 0 };
                    cx.soc.minds.learn_held(who, held);
                    let how = format!("from:board entry:e{id}");
                    self.note(place, What::Learnt { who, claim: claim.clone(), whole: None, how }, [Cause::Mark(read), Cause::Board(id)]);
                    self.weigh(who, &claim, cx);
                }
            }
        }
    }

    /// A person posts a warning on the board now: it goes up at once in the
    /// news, and stays for three days.
    pub(crate) fn post(&mut self, who: PersonId, claim: &Claim, mark: u32, cx: &mut Ctx) {
        let until = cx.sim.now().day() as u32 + POSTED_DAYS;
        let p = Posted { claim: claim.clone(), author: who, until, mark };
        let d = Draft::plain(Section::News, Source::Warning(mark), Some(claim.clone()), self.warning_text(&p, cx.sim), Some(who), Cause::Mark(mark));
        self.posted.push(p);
        self.put_up(d, cx);
    }
}

/// The keepers who work at a place.
fn keepers_at(world: &World, soc: &Society, place: PlaceId) -> Vec<PersonId> {
    world.people.iter().filter(|p| p.work == place && is_keeper(soc, p.id)).map(|p| p.id).collect()
}

/// The items any of these keepers deals in and holds, in the order of `Item::ALL`.
fn selling(soc: &Society, keepers: &[PersonId]) -> Vec<Item> {
    Item::ALL
        .into_iter()
        .filter(|&item| keepers.iter().any(|k| soc.goods[k.index()].count(item) > 0 && stock_for(&soc.trades[k.index()]).iter().any(|&(i, _)| i == item)))
        .collect()
}

/// Words joined as a list: "a, b and c".
fn list_words(words: &[String]) -> String {
    match words.len() {
        0 => String::new(),
        1 => words[0].clone(),
        n => format!("{} and {}", words[..n - 1].join(", "), words[n - 1]),
    }
}

/// The beast a wish names, the boar when it names none.
pub(crate) fn beast_of(want: &Claim) -> u8 {
    match want.gist().patient {
        Who::Beast(b) => b,
        _ => world::beast::BOAR,
    }
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use crate::fixtures::{flour, FARMER, KEEPER};
    use world::social::{deed, feels};
    use know::fx::Belief;
    use world::{Gist};

    fn note(claim: Option<Claim>) -> Note {
        Note { id: 1, section: Section::News, source: Source::Warning(1), claim, text: String::new(), read: false, author: None, backers: Vec::new(), reward: 0, day: 1 }
    }

    #[test]
    fn the_claims_of_a_note_and_a_posted_warning_are_the_claims_of_their_frames() {
        let f = incident(incident::BOAR, PlaceId(3), 2);
        let c = Claim::from_gist(&f);
        assert_eq!(note(Some(c.clone())).claim.map(|c| *c.gist()), Some(f));
        assert!(note(None).claim.is_none());
        let p = Posted { claim: c, author: PersonId(1), until: 5, mark: 1 };
        assert_eq!(*p.claim.gist(), f);
    }

    #[test]
    fn holders_count_the_others_who_hold_a_claim() {
        let mut t = flour(false);
        let now = t.sim.now();
        let seen = |claim: Gist| Belief { claim, confidence: Unit::ONE, evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 };
        let kill = deed("Kill", PersonId(2), Who::Beast(world::beast::BOAR), Stuff::None, PlaceId(1), 1);
        let frames = [kill, incident(incident::BOAR, PlaceId(1), 1), feels(KEEPER, Feeling::Contempt, FARMER)];
        for (i, f) in frames.iter().enumerate() {
            t.soc.minds.learn(KEEPER, seen(*f));
            if i > 0 {
                t.soc.minds.learn(FARMER, seen(*f));
            }
        }
        assert!(frames.iter().any(|f| holders_claim(&t.soc, &Claim::from_gist(f)) > 0));
    }

    /// A board of twelve news entries, posted on days 1 to 12, with the sources
    /// of different categories among them.
    fn board_of_twelve() -> Board {
        let sources = [
            Source::Town(Notice::Quiet { day: 1 }),
            Source::Warning(1),
            Source::Request(2),
            Source::Hands(PlaceId(1), PersonId(2)),
            Source::Help(PersonId(3), 3),
            Source::Sells(PlaceId(4)),
            Source::Lacks(PlaceId(5), Item::ALL[0]),
            Source::Town(Notice::Price { item: "bread", place: PlaceId(6), before: 3, now: 4 }),
            Source::Town(Notice::Hours { place: PlaceId(7), open: 8, close: 18 }),
            Source::Town(Notice::Stores { days: 4 }),
            Source::Town(Notice::Folk { count: 40 }),
            Source::Town(Notice::Trouble { place: PlaceId(8), since: 10 }),
        ];
        let notes = sources
            .into_iter()
            .enumerate()
            .map(|(i, source)| Note { id: i as u32 + 1, section: Section::News, source, claim: None, text: format!("entry {}", i + 1), read: false, author: None, backers: Vec::new(), reward: 0, day: i as u32 + 1 })
            .collect();
        Board { at: Pos::new(0, 0), size: DEFAULT_SIZE, notes, day: 12, next: 13 }
    }

    #[test]
    fn a_board_of_twelve() {
        let board = board_of_twelve();
        let listed = board.listing(Section::News, 12, None);
        assert_eq!(listed.len(), 12, "twelve posted, twelve listed");
        let categories: Vec<&str> = listed.iter().map(|l| l.category).collect();
        assert_eq!(categories, ["News", "Warning", "Request", "Work", "Offer", "Sale", "Wanted", "Price", "Hours", "News", "News", "Warning"]);
        let days: Vec<u32> = listed.iter().map(|l| l.day).collect();
        assert_eq!(days, (1..=12).collect::<Vec<u32>>());
        assert_eq!(listed[0].date(), "day 1");
        assert_eq!(listed[11].date(), "day 12");
        // Posted on the last day and the one before: new with no reading on record.
        let new: Vec<bool> = listed.iter().map(|l| l.new).collect();
        assert_eq!(new, [false, false, false, false, false, false, false, false, false, false, true, true]);
    }

    #[test]
    fn the_first_six_are_todays() {
        let six = Board { size: 6, ..board_of_twelve() };
        let twelve = board_of_twelve();
        let first = twelve.listing(Section::News, 12, None);
        let short = six.listing(Section::News, 12, None);
        assert_eq!(short.len(), 6, "a board of size six lists six");
        assert_eq!(short, first[..6].to_vec());
        assert_eq!(short.iter().map(|l| l.id).collect::<Vec<u32>>(), [1, 2, 3, 4, 5, 6]);
        assert_eq!(twelve.shown(Section::News), (0..12).collect::<Vec<usize>>());
    }

    #[test]
    fn new_is_since_the_last_reading() {
        let note = |day: u32| Note { day, ..board_of_twelve().notes[0].clone() };
        // Read on day 10: what was posted on day 11 or later is new, what was posted by day 10 is not.
        assert!(note(11).is_new(12, Some(10)));
        assert!(note(12).is_new(12, Some(10)));
        assert!(!note(10).is_new(12, Some(10)));
        assert!(!note(9).is_new(12, Some(10)));
        let board = board_of_twelve();
        let listed = board.listing(Section::News, 12, Some(10));
        let new: Vec<u32> = listed.iter().filter(|l| l.new).map(|l| l.day).collect();
        assert_eq!(new, [11, 12]);
    }

    #[test]
    fn an_old_notice_is_not_new() {
        let old = Note { day: 3, ..board_of_twelve().notes[0].clone() };
        assert!(!old.is_new(12, None), "posted nine days ago, no reading on record");
        assert!(!old.is_new(12, Some(5)), "posted before the last reading");
        assert!(old.is_new(12, Some(2)), "posted after an earlier reading");
    }
}
