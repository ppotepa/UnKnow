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
        // The tidying of the night comes first: repeats become habits (docs/lingua.md 22.16). With `basis` as well as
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

mod notices;
#[allow(unused_imports)]
use notices::*;

mod upkeep;
#[allow(unused_imports)]
use upkeep::*;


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
mod tests;
