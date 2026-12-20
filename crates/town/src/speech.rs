//! The living chat: anyone says a line of free English into space; it reaches
//! each listener by distance, rooms and attention; each listener analyses only
//! what they heard with their own vocabulary and context, decides from what
//! they know whether and how to answer, plans the meaning, and speaks it after
//! a deadline in game time as a new line that others can hear.
//!
//! Free text is perception, never a command: nothing typed changes the world.
//! Only a reply's deed does, and only through the ledger or the handling rules.

use std::collections::BTreeMap;

use kernel::{draw, draw_below, stream, GameTime, Hash64, PersonId};
use lingua::mcl::profile::{Level, Profile};
use know::context::{Context, RefKind};
use lingua::english::say::{Np, Say};
use lingua::english::graph::{self, verdict::{Kind as Gap, Trouble}};
use lingua::english::{
    Act, Analysis, Arg, Concept, Content, Engine, LanguageContext, LanguageEngine, Referent, Register, SpeechPlan, Utterance,
};
use overmind::Society;
use sim::Sim;
use world::things::{At, ThingId};
use world::Pos;

use crate::delivery::{self, Topology};
use crate::handle::{self, Stand};
use crate::organic::{self, HeardSpeech, SpeechEmission, SpeechId, SpeechMode, SpeechTarget};
use crate::living::Living;
use crate::project::Projects;
use crate::minds::{LineKind, Minds, SpeakFeatures};
use crate::motive::{Motive, Motives};
use crate::repertoire::{self, Gain, Repertoire};
pub use lingua::english::{vocatives, Vocative};
use crate::variants::{Domain, Variant, Variants};
use crate::answer;
use crate::reply::{self, Deed};

mod aftermath;
mod attention;
mod expect;
mod interpret;
mod planning;
mod quote;
mod realize;
mod repair;
mod settle;
pub mod observe;
mod story;
mod wording;
// The snapshot has no live consumer. Keep its original contract fixtures available for comparison.
#[cfg(test)]
mod view;
pub use crate::answers::{families::Outcome as FamilyOutcome, modes::Modes as FamilyModes};
mod obligations;
#[cfg(test)]
mod hearing_tests;

/// How far a line carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Volume {
    Whisper,
    Say,
    Call,
}

/// One line said by someone.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Utter {
    pub id: u64,
    pub speaker: PersonId,
    pub from: Stand,
    pub text: String,
    pub volume: Volume,
    pub to: Option<PersonId>,
}

/// What became of a line for one listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    OutOfRange,
    Heard,
    Understood,
    Attentive,
    Responding,
    Ignored,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Delivery {
    pub listener: PersonId,
    pub reach: Reach,
    /// An intact line understood by a resident, or received intact by a visitor.
    /// A response can also be a request to repeat an unintelligible line.
    pub understood: bool,
    /// What reached them; at the edge of hearing some words become "...".
    pub heard: String,
}

/// One line and what became of it for each listener, kept for reading only (research
/// mode). In no hash; nothing in the town reads it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Seen {
    pub id: u64,
    pub speaker: PersonId,
    pub text: String,
    pub deliveries: Vec<Delivery>,
}

/// A reply, spoken.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Spoken {
    pub utter: Utter,
    pub plan: SpeechPlan,
    /// The id of the line answered.
    pub because: u64,
    /// Complete meanings the addressed listener received, collected in lab mode.
    pub delivered_parts: Vec<(usize, lingua::mcl::Message)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeedOutcome {
    Suppressed,
    Rejected,
    Applied,
    /// Handed to a consumer outside the chat (`Deed::TakeMeat`, `Deed::TakeUp`, `Deed::Accept`) that has not reported yet: not a success.
    Queued,
}

/// The operation id of a deed: the line answered, the actor and the addressee (the key of `Chat::receipts`).
pub type OrderId = (u64, u32, u32);

/// Why the game did not carry out a queued gift of meat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeatRefusal {
    /// The handling rules refused the give (reach, stand, permission).
    NoPermission,
    /// The operation was not done (no meat in the pack, nothing moved).
    NotDone,
    /// The giver is not the player, whose pack the game moves.
    NotPlayer,
}

/// A gift of meat a resident accepted in talk, waiting for the game to move it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeatOrder {
    pub id: OrderId,
    pub giver: PersonId,
    pub taker: PersonId,
}

/// The game's side of a queued gift of meat (an inherent impl here, so that `lib.rs` is untouched).
impl crate::Life {
    /// The cuts of meat a resident accepted in talk since the last call, each with the id to settle it by.
    pub fn take_meat_orders(&mut self) -> Vec<MeatOrder> {
        self.chat.take_meat_orders()
    }

    /// The game reports one order: carried out, or why not. The receipt turns from `Queued` to Applied or Rejected,
    /// once; false when the order is not a queued one (settled already, or never queued).
    pub fn settle_meat_gift(&mut self, id: OrderId, result: Result<(), MeatRefusal>) -> bool {
        self.chat.settle_meat(id, result)
    }
}

/// A selected operation and its result, independent of what was said.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DeedTrace {
    pub trigger: u64,
    pub actor: PersonId,
    pub addressee: PersonId,
    pub deed: Deed,
    pub outcome: DeedOutcome,
    /// Why a queued gift was rejected by the consumer; None otherwise.
    pub why: Option<MeatRefusal>,
    /// None until routing, then whether the addressee understood the reply.
    pub understood: Option<bool>,
}

/// A price quoted and not yet taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Quote {
    pub me: PersonId,
    pub asker: PersonId,
    pub thing: ThingId,
    pub qty: u16,
    pub coins: u32,
}

/// What a listener may look at: the world as it is, never changed through this.
pub struct Ground<'a> {
    pub sim: &'a Sim,
    pub soc: &'a Society,
    pub living: Option<&'a Living>,
    pub projects: &'a Projects,
    /// The requests of the board, read only.
    pub requests: &'a [crate::request::Request],
    /// Every body, residents first, then visitors.
    pub stands: Vec<Stand>,
    /// The price now open between the two who talk, if any.
    pub quote: Option<Quote>,
}

/// The same, where a reply's deed must change the world.
pub struct GroundMut<'a> {
    pub sim: &'a Sim,
    pub soc: &'a Society,
    pub living: Option<&'a mut Living>,
    pub projects: &'a Projects,
    pub requests: &'a [crate::request::Request],
    pub stands: Vec<Stand>,
    pub minds: Option<&'a mut crate::minds::Minds>,
}

impl GroundMut<'_> {
    pub fn ground(&self) -> Ground<'_> {
        Ground {
            sim: self.sim,
            soc: self.soc,
            living: self.living.as_deref(),
            projects: self.projects,
            stands: self.stands.clone(),
            quote: None,
            requests: self.requests,
        }
    }
}

impl Ground<'_> {
    pub(crate) fn with_quote(&self, quote: Option<Quote>) -> Ground<'_> {
        Ground {
            sim: self.sim,
            soc: self.soc,
            living: self.living,
            projects: self.projects,
            stands: self.stands.clone(),
            quote,
            requests: self.requests,
        }
    }

    fn name(&self, who: PersonId) -> Option<String> {
        self.sim.world().people.get(who.index()).map(|p| p.name.clone())
    }

    fn resident(&self, who: PersonId) -> bool {
        who.index() < self.sim.bodies().len()
    }
}

/// The stands of the townsfolk, from their bodies.
pub fn resident_stands(sim: &Sim) -> Vec<Stand> {
    sim.bodies()
        .iter()
        .enumerate()
        .map(|(i, b)| Stand {
            who: PersonId(i as u32),
            place: b.inside,
            tile: Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)),
        })
        .collect()
}

const SAY_TILES: i32 = 6;
const CALL_TILES: i32 = 14;
/// Silence for this long ends a conversation.
const STALE: u64 = 10 * GameTime::MINUTE;
const HISTORY: usize = 64;
/// Lines kept for reading (`Chat::recent`).
const SEEN: usize = 8;
/// Emissions and perceived deliveries kept in organic mode, for the probe and the metrics.
const LOG: usize = 256;
/// A concept understood this many times is learnt (twice as many, said).
const LEARN: u8 = 3;
const SALT: u64 = 0x4348_4154;

fn tiles(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

/// How far, for hearing, a line travels to a listener; `None` when it does not
/// reach. Indoors a line is heard in the whole room and by nobody outside it.
pub fn hearing(from: &Stand, to: &Stand, v: Volume, addressed: bool) -> Option<i32> {
    if from.place != to.place {
        return None;
    }
    let d = tiles(from.tile, to.tile);
    match v {
        Volume::Whisper => (addressed && d <= 1).then_some(d),
        Volume::Say | Volume::Call if from.place.is_some() => Some(0),
        Volume::Say => (d <= SAY_TILES).then_some(d),
        Volume::Call => (d <= CALL_TILES).then_some(d),
    }
}

fn blur(text: &str, eff: i32, v: Volume, seed: u64, id: u64, who: PersonId) -> (String, bool) {
    let edge = match v {
        Volume::Whisper => return (text.to_string(), false),
        Volume::Say => SAY_TILES - 2,
        Volume::Call => CALL_TILES - 2,
    };
    if eff <= edge {
        return (text.to_string(), false);
    }
    let p = ((eff - edge) * 40) as u32;
    let mut lost = false;
    let words: Vec<&str> = text
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            if draw_below(seed, stream::TALK, id, SALT ^ (u64::from(who.0) << 16) ^ i as u64, 0, 100) < p {
                lost = true;
                "..."
            } else {
                w
            }
        })
        .collect();
    (words.join(" "), lost)
}

fn names_in(text: &str, name: &str) -> bool {
    let first = name.split_whitespace().next().unwrap_or("").to_lowercase();
    !first.is_empty() && text.split(|c: char| !c.is_alphanumeric()).any(|w| w.to_lowercase() == first)
}

/// What a person understands and says.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Vocab {
    knows: Vec<Concept>,
    says: Vec<Concept>,
    heard: Vec<(Concept, u8)>,
    /// The language profile (6L3): the full speaker unless the person is a newcomer or not a native speaker.
    profile: Profile,
}

/// Words outside everyday talk, which a trade or a curious mind adds.
fn rare(c: Concept) -> bool {
    use Concept::*;
    matches!(
        c,
        Mayor | Baker | Smith | Builder | Guard | Trader | Cart | Roof | Wall | Rope | Salt | Candle | Letter | Wheat
            | Fish | Egg | Milk | Apple | River | Bridge | Stone | Field | Farm | Workshop | Week | Evening | Fire
            | Cut | Make | Saw | Hammer | Bag | Basket | Knife | Plank | Meet | Open
    )
}

fn trade_words(trade: &str, organic: bool) -> &'static [Concept] {
    use Concept::*;
    match trade {
        // Organic mode only: the stranger who sells grain names his goods.
        "trader" if organic => &[Wheat, Cart, Bag, Basket, Salt, Rope, Egg, Milk],
        "smith" => &[Smith, Hammer, Saw, Make, Cut, Stone, Fire, Workshop, Knife],
        "carpenter" => &[Saw, Hammer, Plank, Builder, Workshop, Wall, Roof, Make, Cut, Rope],
        "farmer" => &[Farm, Field, Wheat, Cart, Milk, Egg, Apple, Rope],
        "cook" | "host" => &[Salt, Milk, Egg, Fish, Apple, Candle, Fire, Wheat, Baker],
        "keeper" | "clerk" => &[Shop, Letter, Bag, Basket, Candle, Rope, Trader, Knife, Salt, Week],
        "warden" | "forester" => &[Guard, Rope, Knife, Fire, Cut, Stone],
        _ => &[],
    }
}

/// The person's own stream for slips (6L4): the person's id mixed with the world's seed.
fn profile_seed(who: PersonId, g: &Ground) -> u64 {
    draw(g.sim.world().params.seed, stream::TALK, u64::from(who.0), SALT ^ 0x6C3, 0)
}

/// Deterministic personal synonym seed for `who` (`Organic.synonyms`, 9L3/9S5).
fn synonym_profile_seed(world_seed: u64, who: PersonId) -> u64 {
    Hash64::new().u64(world_seed).u32(who.0).u64(0x594E_0913).finish().max(1)
}

/// The profile of a native speaker (6L3): the full speaker, except a newcomer, who speaks at B1.
fn native_profile(who: PersonId, g: &Ground, synonyms: bool) -> Profile {
    let newcomer = g.sim.world().people.get(who.index()).is_some_and(|p| p.trade == "newcomer");
    let base = if newcomer { Profile::at(Level::B1) } else { Profile::default() };
    let seed = if synonyms {
        synonym_profile_seed(g.sim.world().params.seed, who)
    } else {
        profile_seed(who, g)
    };
    Profile { seed, ..base }
}

/// The profile of a non-native speaker (6L3): A2 to C1, drawn from the seed, the higher the more open the person is.
fn learner_profile(who: PersonId, g: &Ground, openness: u32, synonyms: bool) -> Profile {
    let jitter = draw_below(g.sim.world().params.seed, stream::TALK, u64::from(who.0), SALT ^ 0x6C4, 0, 31);
    let score = (openness + jitter).saturating_sub(15).min(99);
    let level = Level::ALL[1 + (score / 25) as usize];
    let seed = if synonyms {
        synonym_profile_seed(g.sim.world().params.seed, who)
    } else {
        profile_seed(who, g)
    };
    Profile { seed, ..Profile::at(level) }
}

fn start_vocab(who: PersonId, g: &Ground, organic: bool, native: bool, synonyms: bool) -> Vocab {
    if native {
        // Native speaker: every concept of the language is understood and said; "unknown" is only about the thing.
        // Every concept of the language, those the reader added since the first 115 included (the town's events for
        // its news, weather, kin: 4S4, 4S5, 4S6).
        let mut says = Concept::every();
        says.sort();
        says.dedup();
        let profile = native_profile(who, g, synonyms);
        return Vocab { knows: says.clone(), says, heard: Vec::new(), profile };
    }
    let seed = g.sim.world().params.seed;
    let person = g.sim.world().people.get(who.index());
    let openness = person.map_or(50, |p| u32::from(p.temperament.openness.0) * 100 / 65_535);
    let mut knows = Vec::new();
    let mut says = Vec::new();
    // every concept of the language is within a learner's reach, as a native's: the first 115 and those added since
    // (like, the kin of 4S4, the weather of 4S5, the news of 4S6); the draws below decide which are known and said
    let mut all = Concept::every();
    all.sort();
    all.dedup();
    // The words of the requests, the week and the beasts (docs/lingua.md 22.15) are the native speaker's: a learner's
    // draws, and every run recorded with them, stay as they were.
    all.retain(|c| *c < Concept::Post);
    for &c in &all {
        let core = !rare(c);
        let trade = person.is_some_and(|p| trade_words(&p.trade, organic).contains(&c));
        let roll = |salt: u64| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ salt ^ ((c as u64) << 8), 0, 100);
        let extra = person.is_none() || roll(1) < 15 + openness / 4;
        if core || trade || extra {
            knows.push(c);
            if core || trade || roll(2) < 60 {
                says.push(c);
            }
        }
    }
    Vocab { knows, says, heard: Vec::new(), profile: learner_profile(who, g, openness, synonyms) }
}

struct Member {
    who: PersonId,
    engagement: u8,
    last: GameTime,
}

/// A resident's own answer, linked to the move remembered in this conversation.
struct Exchange {
    by: PersonId,
    to: PersonId,
    latest: bool,
    question: u64,
    /// Earlier question fingerprint and the original two-question line.
    pair: Option<(u64, String)>,
    /// Some answers can be quoted but cannot be represented losslessly.
    answer: Option<lingua::mcl::Message>,
    /// Quotation is local to this exchange. Never use these words as another plan.
    words: String,
    in_focus: bool,
}

struct Conv {
    id: u32,
    members: Vec<Member>,
    ctx: Context,
    refs: Vec<Referent>,
    last: Option<Utterance>,
    /// What was spoken of in this exchange, newest first (packet 5L5).
    mentions: Vec<lingua::english::reference::Mention>,
    last_at: GameTime,
    closed: bool,
    /// The newest line of each speaker here.
    newest: Vec<(PersonId, u64)>,
    quote: Option<Quote>,
    /// Every price said and not yet taken (organic mode only; empty in the old mode), oldest first.
    open: Vec<Quote>,
    /// Who has already said "Pardon?" in this exchange (organic mode): once is enough.
    pardoned: Vec<PersonId>,
    /// How many times a price was called too much here (organic mode), bounded.
    haggled: u8,
    /// The plan of the last line a resident said here, who said it: what "Repeat that." goes back to.
    last_said: Option<(PersonId, SpeechPlan)>,
    /// Completed location topics, scoped to the speaker and addressed listener.
    locations: Vec<(PersonId, PersonId, interpret::LocationTopic)>,
    anchor: interpret::Anchor,
    /// The account of a day this resident is giving.
    story: Option<story::Story>,
    /// The latest completely delivered conflict answer, scoped to this pair.
    dispute: Option<(PersonId, PersonId, u64)>,
    /// What this resident asked about goods before the talk turned aside.
    suspended: Option<expect::Suspended>,
    claim: Option<interpret::Claim>,
    reports: Vec<u64>,
    /// Last answered question that allows a new topic. Pending turns may
    /// change the live context before the player hears their answer.
    follow_topic: Option<(Concept, lingua::mcl::Message)>,
    /// The visitor's last question as this resident took it, once it was answered aloud: what "You, not me." puts right.
    asked: Option<lingua::mcl::Message>,
    /// One question actually heard by the player, never restored from an earlier episode.
    clarification: Option<Clarification>,
    exchange: Option<Exchange>,
    /// When the talk began (hashed only with `organic.memory` on): what "before this talk" means to a memory.
    started: GameTime,
    /// The meaning guessed for a line of a new form, asked about and waiting for "yes" or "no" (`learning`; in no hash).
    guess: Option<Guess>,
    /// The resident's own questions that wait for an answer, newest last (`intent`; in no hash).
    opens: Vec<expect::Open>,
}

/// A line of a new form and the known line it may mean (docs/lingua.md 22.16).
struct Guess {
    /// The resident that asked.
    me: PersonId,
    /// The one asked.
    from: PersonId,
    at: GameTime,
    hyp: lingua::english::learn::Hypothesis,
}

/// What learning makes of a line, before it is answered as any other.
enum Step {
    /// A fixed answer instead of the usual reply.
    Reply(lingua::english::lead::Response),
    /// The question about a line of a new form, and the guess it asks about. The guess is kept only once the question
    /// is to be said (`Chat::speak`): a question that is cancelled is not one anyone heard, so a later "yes" confirms nothing.
    Asking(lingua::english::lead::Response, Guess),
    /// The line is answered as another line: the reading and the text of the line it was taken to mean.
    Reread(Analysis, String),
    /// A word the player taught, asked about: what was told, in words, and what that rests on (`answers::coined`).
    Told(String, crate::basis::Basis),
}

/// A line said to the resident, as the resident says it of itself: "Do you want a drink?" is "Do I want a drink?".
fn first_person(line: &str) -> String {
    line.split(' ')
        .map(|word| {
            let end = word.find(|c: char| !(c.is_alphabetic() || c == '\'')).unwrap_or(word.len());
            let (core, tail) = word.split_at(end);
            let swapped = match core.to_lowercase().as_str() {
                "you" => "I",
                "your" => "my",
                "yours" => "mine",
                "you're" => "I'm",
                "you've" => "I've",
                _ => return word.to_string(),
            };
            format!("{swapped}{tail}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Conv {
    fn location_topic(&self, by: PersonId, to: PersonId) -> Option<interpret::LocationTopic> {
        self.locations.iter().find(|(speaker, listener, _)| *speaker == by && *listener == to).map(|row| row.2)
    }

    fn note_location(&mut self, by: PersonId, to: PersonId, topic: Option<interpret::LocationTopic>) {
        const KEEP: usize = 8;
        self.locations.retain(|(speaker, listener, _)| *speaker != by || *listener != to);
        if let Some(topic) = topic {
            if self.locations.len() == KEEP {
                self.locations.remove(0);
            }
            self.locations.push((by, to, topic));
        }
    }
}

struct Clarification {
    player: PersonId,
    listener: PersonId,
    original: String,
    trouble: Trouble,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Report {
    None,
    Question,
    Pair { question: u64 },
    Answer { question: u64, explicit_report: bool },
}

struct Pending {
    work: Option<crate::answers::frames_q::Work>,
    before: interpret::Before,
    conv: u32,
    me: PersonId,
    speaker: PersonId,
    because: u64,
    /// When the line was heard. Days named in it are counted from here.
    heard_at: GameTime,
    due: GameTime,
    volume: Volume,
    heard: Analysis,
    dialogue: reply::Dialogue,
    gap: Option<Trouble>,
    understood: bool,
    /// The player just asked which question they had put to this resident.
    report: Report,
    /// The words as heard, kept for the episode and pacing.
    line: String,
    /// The surface the reader's spans refer to when two turns formed one construction.
    completed: Option<String>,
    /// The willingness points the net added when the reply was decided.
    bias: i8,
    /// The speak decision the reply's outcome is credited to.
    decision: Option<u64>,
    /// The reply is "Are you looking for me?" to a greeting said to nobody in particular.
    looking: bool,
    /// What the reader made of the line, for the lab's `/why` (`trace.rs`); in no hash.
    stages: Option<crate::trace::Trace>,
}

/// A reply spoken, watched for two minutes: does the one answered go on?
struct Watch {
    me: PersonId,
    speaker: PersonId,
    decision: u64,
    at: GameTime,
}

/// How many times in one exchange a price is called too much before the buyer lets it be.
const HAGGLES: u8 = 3;

/// How long after a reply the answered speaker's next line counts as going on.
const FOLLOW_UP: u64 = 2 * GameTime::MINUTE;

struct Loan {
    thing: ThingId,
    item: lingua::mcl::Concept,
    lender: PersonId,
    borrower: PersonId,
    due_day: u32,
    /// The lender's decision to lend, when the lender has a mind.
    decision: Option<u64>,
}

struct Promised {
    id: u32,
    me: PersonId,
    speaker: PersonId,
    item: lingua::mcl::Concept,
    delivered: bool,
    due_day: u32,
    mark: usize,
    /// The decision of `me` that accepted the promise, when `me` has a mind.
    decision: Option<u64>,
}

impl Promised {
    fn accepts(&self, delivered: lingua::mcl::Concept) -> bool {
        self.item == delivered || crate::concepts::things_of_mcl(self.item).iter()
            .any(|&k| crate::concepts::mcl_of_thing(k) == delivered)
    }

    fn specific(&self) -> Option<lingua::mcl::Concept> {
        (crate::concepts::things_of_mcl(self.item).len() <= 1).then_some(self.item)
    }

    /// Both attention before the deadline and settlement use the actual handover.
    fn fulfilled(&self, living: Option<&Living>) -> bool {
        self.delivered || living.is_some_and(|l| {
            l.ledger.entries().iter().skip(self.mark).any(|e| {
                e.delivery(self.speaker, self.me, &l.things).is_some_and(|k| self.accepts(crate::concepts::mcl_of_thing(k)))
            })
        })
    }
}

/// What the chat has counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub lines: u32,
    pub replies: u32,
    pub cancelled: u32,
    pub sales: u32,
    pub loans: u32,
    pub loans_returned: u32,
    pub loans_overdue: u32,
    pub promises: u32,
    pub promises_kept: u32,
    pub promises_broken: u32,
    pub supports: u32,
    pub learnt: u32,
    /// Replies that refused (any reason). In no hash: a measure, not state (2S3).
    pub refusals: u32,
    /// Replies worded in the curt register (any reason). In no hash.
    pub curt: u32,
    /// Replies that cut in on a long line before it was done (2S2). In no hash.
    pub cut_in: u32,
    /// Lines per speech act, indexed by the position of the act in `lingua::english::Act::ALL`
    /// (packet 7S6: how many of the 23 act slots the run uses). In no hash.
    pub acts: [u32; 23],
}

/// How the plans of the replies were worded: through the adapter, passed as the decision made them,
/// or as a text made without a plan. In no hash; read by tests only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViaCounts {
    pub adapter: u32,
    pub passed: u32,
    pub text: u32,
}

impl ViaCounts {
    fn note(&mut self, v: answer::Via) {
        match v {
            answer::Via::Adapter => self.adapter += 1,
            answer::Via::Passed => self.passed += 1,
            answer::Via::Text => self.text += 1,
        }
    }
}

// Only a selected sale can reach this point. The ledger remains authoritative for ownership.
fn sale_contract(stock: bool, funds: Option<bool>, accepted: bool) -> bool {
    use worldgraph::source::{Condition, Outcome};
    let Some(frame) = worldgraph::graph().frame("trade") else { return false };
    let role = |i: usize| frame.roles[i].name.as_str();
    let Ok(effects) = frame.contract.evaluate(|premise| match *premise {
        Condition::Owns { actor, object } => match (role(actor), role(object)) {
            ("buyer", "price") => funds,
            ("seller", "theme") => Some(stock),
            _ => None,
        },
        Condition::Consents { actor } => match role(actor) {
            "buyer" => Some(accepted),
            "seller" => Some(true), // the resident selected this sale
            _ => None,
        },
        _ => None,
    }) else { return false };
    let moves = |object, from, to| effects.iter().any(|e| matches!(e, Outcome::Transfer(t)
        if (role(t.object), role(t.from), role(t.to)) == (object, from, to)));
    accepted && stock && funds == Some(true) && effects.len() == 2
        && moves("theme", "seller", "buyer") && moves("price", "buyer", "seller")
}

/// The answer that replaces a reply when its deed fails: an apology, said to whom the reply was.
fn apology(plan: &SpeechPlan, was: Option<&answer::Said>) -> answer::Said {
    let to = was.and_then(|s| match &s.op {
        lingua::mcl::Operation::Say { to, .. } => *to,
        _ => None,
    });
    answer::Said::of(plan.clone(), to)
}

/// The cultural variants one line carries: found when it is realized, read when it is heard.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) struct LineVar {
    greeting: Option<Variant>,
    item: Option<Variant>,
}

/// A greeting said and not yet returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct OpenGreet {
    from: PersonId,
    to: Option<PersonId>,
    at: GameTime,
    v: Variant,
}

/// How long a greeting waits for its return before it counts as unanswered (seconds).
const GREET_WAIT: u64 = 120;

/// Most who answer one greeting said to the air.
const GREET_ANSWERS: usize = 2;
/// Seconds between those who answer one greeting.
const GREET_TURN: u64 = 4;
/// The chance, out of a hundred, that a person in a group asks "Are you looking for me?".
const LOOKING_PER_CENT: u32 = 60;
const LOOKING_SALT: u64 = 0x4C4F_4F4B;

/// "Are you looking for me?": what a person in a group says to a greeting that may not be theirs.
fn looking_plan() -> SpeechPlan {
    Say::new(Act::Clarify, Concept::Look).agent(Np::Addressee).patient(Np::Speaker).ongoing().plan()
}

/// What the reader made of a line of the player for one listener (lingua.md 13.7, step 3S8c):
/// the claim kept, or the reason it was refused (one of `hear::REASONS`). In no hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    Stored(Box<crate::hear::Heard>),
    Refused(&'static str),
}

/// What the reader was given for one line one listener took up (the dialogue lab, `Chat::set_lab`): the
/// words, the context the thread gave, whether a conversation with the speaker existed, the analysis.
#[derive(Clone, Debug)]
pub struct ReadTrace {
    pub reader: &'static str,
    pub choice: Option<String>,
    pub composition: Option<String>,
    pub graph: Option<String>,
    pub earlier: Option<lingua::mcl::Message>,
    pub child_spans: Vec<(usize, usize)>,
    /// What the reader of turns made of the same words (the visitor's lines only).
    pub observed: Option<observe::Observed>,
    pub line: u64,
    pub listener: PersonId,
    pub text: String,
    pub conv: bool,
    pub cx: LanguageContext,
    pub analysis: Analysis,
}

#[derive(Default)]
struct Lab {
    reads: Vec<ReadTrace>,
    deeds: Vec<DeedTrace>,
    families: Vec<FamilyTrace>,
    trace_families: bool,
    /// Whether the stages of each reply are kept (`trace.rs`): on in every lab.
    trace_stages: bool,
    /// The stages of the last reply made (`trace.rs`); kept while `trace_stages` is on.
    trace: Option<crate::trace::Trace>,
}

/// Answer families reached by the decision made when the resident was due to speak.
pub struct FamilyTrace {
    pub trigger: u64,
    pub listener: PersonId,
    pub outcomes: Vec<FamilyOutcome>,
}

pub struct Chat {
    language: Box<dyn lingua::plan::LanguagePort>,
    used: bool,
    receipts: std::collections::BTreeMap<(u64, u32, u32), DeedTrace>,
    next_id: u64,
    next_conv: u32,
    convs: Vec<Conv>,
    pending: Vec<Pending>,
    watches: Vec<Watch>,
    history: Vec<(u64, PersonId, GameTime)>,
    vocab: BTreeMap<u32, Vocab>,
    /// What residents picked up of the language (organic mode; empty otherwise, and then in no hash).
    repertoires: BTreeMap<u32, Repertoire>,
    loans: Vec<Loan>,
    promised: Vec<Promised>,
    /// What people have bound themselves to in talk (`norms.rs`); empty with the switch off, and then in no hash.
    duties: crate::norms::Duties,
    supports: Vec<(u32, PersonId)>,
    counters: Counters,
    /// How the lines of replies were worded (3S7d); in no hash and in no output.
    via: ViaCounts,
    /// The records of the lines said (3S9), kept only when asked for; in no hash.
    keep_said: bool,
    /// Dialogue lab evidence, kept only when asked for and in no hash.
    lab: Option<Lab>,
    /// The switches of organic talk (`features.rs`), set by `Life::set_organic`; an option, in no hash.
    organic: crate::features::Organic,
    family_modes: FamilyModes,
    said_rows: Vec<String>,
    visitors: Vec<Stand>,
    outbox: Vec<(Spoken, Vec<Delivery>)>,
    next_promise: u32,
    /// The last few lines with their deliveries, for reading only.
    seen: Vec<Seen>,
    /// Which speech system runs (set by `Life::say`); `Old` changes nothing.
    mode: SpeechMode,
    emissions: Vec<SpeechEmission>,
    heard_log: Vec<HeardSpeech>,
    /// How many emissions and deliveries were ever made (never dropped, in no hash).
    totals: (u64, u64),
    /// What the motive rules remember (organic mode); in no hash.
    motives: Motives,
    /// Who has the floor in each local group of three or more (organic mode); in no hash.
    floor: crate::floor::Floor,
    /// The motive of the line about to be said, taken by its emission.
    next_motive: Option<Motive>,
    /// Tastes of the residents and the gifts they have read (organic mode; off otherwise).
    tastes: overmind::Tastes,
    /// Cultural variants of the residents (organic mode; off otherwise and then in no hash).
    variants: Variants,
    /// The variants of the line about to be said, taken by its routing.
    next_line_var: Option<LineVar>,
    /// The idiolect of each resident last seen (switch `idiolect`; empty and in no hash while it is off).
    idioms: BTreeMap<u32, lingua::english::constructions::Idiom>,
    /// Greetings waiting to be returned.
    open_greets: Vec<OpenGreet>,
    /// The item word each person last said or understood, for sales to reinforce.
    last_item: BTreeMap<u32, Variant>,
    /// The people whose names the player has learnt, sorted (None: every name may be said). Residents
    /// name a person in their speech only when this lets them; in no hash.
    known_names: Option<Vec<u32>>,
    /// The name each person was given by one they talk to, `(who hears, who gave it)`: a claim about the speaker kept per
    /// villager (organic mode). In the hash only when there is one.
    given_names: BTreeMap<(u32, u32), String>,
    /// What residents hold of the player's claims about themself (masterplan 4S7).
    facts: crate::player_facts::PlayerFacts,
    /// What residents remember of their past talks (packet OB; kept and hashed only with `episodes` on).
    episodes: crate::episodes::Episodes,
    /// What residents owe in turns: prompts, afterthoughts, leave-takings (packet OC; kept and hashed only with `turns` on).
    turns: crate::turns::Turns,
    /// What residents remember of events: sales, lines of talk, people in sight (docs/lingua.md section 19; kept and
    /// hashed only with `memory` on).
    memory: crate::memory::Memory,
    impressions: attention::Impressions,
    /// The claims the listeners took in from the line of the player, for `Life::say_inner` to store; drained
    /// there, and in no hash.
    heard: Vec<(PersonId, crate::hear::Heard)>,
    /// The orders and tasks of the town as the game last showed them; a copy, in no hash.
    chain: Option<Box<crate::chain::Chain>>,
    /// Who understood a speaker take back what it told last (listener, speaker); drained as
    /// `heard` is, and in no hash.
    withdrawn: Vec<(PersonId, PersonId)>,
    /// What each listener made of the line just routed (`kept_of`); in no hash.
    kept: Vec<(PersonId, Kept)>,
    /// What bystanders kept of lines not told to them (packet OA, `overhear`); in no hash.
    pub(crate) overheard: crate::overhear::Log,
    /// The lies residents told (packet OG, switch `deceit`); in no hash.
    pub(crate) lies: crate::deceit::Log,
    /// Terms of a request said in talk, (taker, the one asked, deed), for `Life` to write; drained each tick, in no hash.
    taken_up: Vec<(OrderId, PersonId, PersonId, Deed)>,
    /// Bonds a reply moved, (from, to, familiarity, liking, trust), for the society to write; drained each tick, in no hash.
    bonds: Vec<(PersonId, PersonId, i16, i16, i16)>,
    /// Cuts of meat a resident took from a visitor in talk, (giver, taker); the game moves the meat; in no hash.
    meat: Vec<MeatOrder>,
}

impl Default for Chat {
    fn default() -> Self {
        Chat::new()
    }
}

impl Chat {
    pub fn new() -> Chat {
        Self::with_language(Box::new(lingua::english::port::English::without_settings()))
    }

    pub(crate) fn with_language(language: Box<dyn lingua::plan::LanguagePort>) -> Chat {
        // a new chat has no switch on; the reader keeps the switch per thread, so one set by an earlier chat is put down
        lingua::english::set_worldgraph(false);
        lingua::english::set_peel(false);
        Chat {
            language,
            used: false,
            receipts: Default::default(),
            next_id: 1,
            next_conv: 1,
            convs: Vec::new(),
            pending: Vec::new(),
            watches: Vec::new(),
            history: Vec::new(),
            vocab: BTreeMap::new(),
            repertoires: BTreeMap::new(),
            loans: Vec::new(),
            promised: Vec::new(),
            duties: crate::norms::Duties::default(),
            supports: Vec::new(),
            counters: Counters::default(),
            via: ViaCounts::default(),
            keep_said: false,
            lab: None,
            organic: crate::features::Organic::default(),
            family_modes: FamilyModes::default(),
            said_rows: Vec::new(),
            visitors: Vec::new(),
            outbox: Vec::new(),
            next_promise: 1,
            seen: Vec::new(),
            mode: SpeechMode::Old,
            emissions: Vec::new(),
            heard_log: Vec::new(),
            totals: (0, 0),
            motives: Motives::default(),
            floor: crate::floor::Floor::default(),
            next_motive: None,
            tastes: overmind::Tastes::off(),
            variants: Variants::off(),
            next_line_var: None,
            idioms: BTreeMap::new(),
            open_greets: Vec::new(),
            last_item: BTreeMap::new(),
            known_names: None,
            given_names: BTreeMap::new(),
            facts: Default::default(),
            episodes: Default::default(),
            turns: Default::default(),
            memory: Default::default(),
            impressions: Default::default(),
            heard: Vec::new(),
            chain: None,
            withdrawn: Vec::new(),
            kept: Vec::new(),
            overheard: Default::default(),
            lies: Default::default(),
            taken_up: Vec::new(),
            bonds: Vec::new(),
            meat: Vec::new(),
        }
    }

    /// Tells the chat whose names the player knows; a resident names nobody else.
    pub fn set_known_names(&mut self, mut who: Vec<u32>) {
        who.sort_unstable();
        who.dedup();
        if self.known_names.as_ref() != Some(&who) {
            self.known_names = Some(who);
        }
    }

    /// Whether a resident may say `who`'s name: the player knows it (or nothing is tracked).
    pub fn nameable(&self, who: PersonId) -> bool {
        self.known_names.as_ref().is_none_or(|k| k.binary_search(&who.0).is_ok())
    }

    /// Starts (or stops) cultural variants; call with `Variants::new` at the organic start.
    pub fn set_variants(&mut self, v: Variants) {
        self.variants = v;
    }

    pub fn variants(&self) -> &Variants {
        &self.variants
    }

    /// The variation `who` uses for `plan` as the next line, and what it carries. The default
    /// (and no variants) when they are off.
    pub(crate) fn vary(&self, who: PersonId, plan: &SpeechPlan) -> (lingua::english::Variation, LineVar) {
        let mut lv = LineVar::default();
        let mut profile = self.vocab.get(&who.0).map_or_else(Profile::default, |v| v.profile);
        if self.organic.synonyms {
            if profile.seed == 0 && self.variants.is_on() {
                profile.seed = synonym_profile_seed(self.variants.seed(), who);
            }
        } else {
            if profile.accuracy >= 1000 {
                profile.seed = 0;
            }
            profile.vocabulary = 0;
        }
        let idiom = if self.organic.idiolect { self.idioms.get(&who.0).copied().unwrap_or_default() } else { Default::default() };
        if !self.variants.is_on() {
            return (lingua::english::Variation { idiom, profile, ..Default::default() }, lv);
        }
        let id = self.next_id;
        let rng = |k: u64| draw(self.variants.seed(), stream::TALK, id, 0x4B32 + k, who.0 as u64);
        if plan.utt.act == Act::Greet && plan.register != lingua::english::Register::Curt {
            lv.greeting = Some(self.variants.choose(who, Domain::Greeting, rng(0)));
        }
        if let Some(c) = &plan.utt.content {
            let mut cs = Vec::new();
            concepts_of(c, &mut cs);
            if cs.iter().any(|c| lingua::english::Variation::item_varies(*c)) {
                lv.item = Some(self.variants.choose(who, Domain::ItemWord, rng(1)));
            }
        }
        let var = lingua::english::Variation { greeting: lv.greeting.map_or(0, |v| v.id), item: lv.item.map_or(0, |v| v.id), idiom, profile };
        (var, lv)
    }

    /// The variants of the line about to be said; its routing takes them.
    pub(crate) fn set_next_line_var(&mut self, lv: LineVar) {
        self.next_line_var = Some(lv);
    }

    /// Greetings not returned in time count against their form.
    fn expire_greets(&mut self, now: GameTime) {
        if self.open_greets.is_empty() {
            return;
        }
        let (old, keep): (Vec<OpenGreet>, Vec<OpenGreet>) =
            std::mem::take(&mut self.open_greets).into_iter().partition(|g| now.since(g.at) > GREET_WAIT);
        self.open_greets = keep;
        for g in old {
            self.variants.reinforce(g.from, g.v, false);
        }
    }

    /// A greeting line was said: it returns an open one, or opens one itself.
    fn note_greeting(&mut self, u: &Utter, v: Variant, now: GameTime) {
        let hit = self.open_greets.iter().position(|g| {
            g.from != u.speaker && g.to.is_none_or(|t| t == u.speaker) && u.to.is_none_or(|t| t == g.from)
        });
        match hit {
            Some(i) => {
                let g = self.open_greets.remove(i);
                self.variants.reinforce(g.from, g.v, true);
            }
            None => {
                self.open_greets.push(OpenGreet { from: u.speaker, to: u.to, at: now, v });
                if self.open_greets.len() > 16 {
                    let g = self.open_greets.remove(0);
                    self.variants.reinforce(g.from, g.v, false);
                }
            }
        }
    }

    /// A sale was made or refused: the item words the two last used go up or down.
    fn note_trade_words(&mut self, people: [PersonId; 2], success: bool) {
        for p in people {
            if let Some(v) = self.last_item.get(&p.0).copied() {
                self.variants.reinforce(p, v, success);
            }
        }
    }

    pub fn used(&self) -> bool {
        self.used
    }

    pub fn via_counts(&self) -> ViaCounts {
        self.via
    }

    /// Counts one line of the speech act it carries (packet 7S6). In no hash.
    pub(crate) fn count_act(&mut self, act: &Act) {
        if let Some(slot) = Act::ALL.iter().position(|a| a == act) {
            self.counters.acts[slot] += 1;
        }
    }

    /// How many deed receipts the chat holds (one per addressed line that carried a deed, never pruned).
    pub fn receipt_count(&self) -> usize {
        self.receipts.len()
    }

    pub fn counters(&self) -> Counters {
        self.counters
    }

    /// Who `who` is talking with now, the most engaged of them.
    pub fn engaged(&self, who: PersonId) -> Option<PersonId> {
        self.convs
            .iter()
            .filter(|c| !c.closed)
            .filter(|c| c.members.iter().any(|m| m.who == who && m.engagement > 0))
            .flat_map(|c| c.members.iter().filter(|m| m.who != who && m.engagement > 0))
            .max_by_key(|m| (m.engagement, std::cmp::Reverse(m.who.0)))
            .map(|m| m.who)
    }

    /// The engagement (0 to 100) of `who` in the open talk with `with`; None when there is none.
    pub fn engagement_of(&self, who: PersonId, with: PersonId) -> Option<u8> {
        let i = self.conv_of(who, with)?;
        if self.convs[i].closed { return None; }
        self.convs[i].members.iter().find(|m| m.who == who).map(|m| m.engagement)
    }

    /// A fresh id for a line.
    pub fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn set_visitors(&mut self, v: Vec<Stand>) {
        // A traveller keeps the customs of a settlement of its own, not the town's.
        for s in &v {
            if self.variants.is_on() && !self.variants.has(s.who) {
                self.variants.set_origin(s.who, 1 + (s.who.0 % 250) as u8);
            }
        }
        self.visitors = v;
    }

    pub fn visitors(&self) -> &[Stand] {
        &self.visitors
    }

    /// The last few lines said, oldest first, with what became of each for every listener.
    /// Read-only: no decision of the town reads it.
    pub fn recent(&self) -> &[Seen] {
        &self.seen
    }

    /// Turns the residents' tastes on for a world seed, or off.
    pub fn set_tastes(&mut self, tastes: overmind::Tastes) {
        self.tastes = tastes;
    }

    /// The residents' tastes and the gifts read (empty when off).
    pub fn tastes(&self) -> &overmind::Tastes {
        &self.tastes
    }

    /// Chooses the speech system for the lines to come.
    pub fn set_mode(&mut self, mode: SpeechMode) {
        self.mode = mode;
    }

    /// Sets the switches of organic talk (`features.rs`); `Life::set_organic` calls this.
    pub(crate) fn set_organic(&mut self, o: crate::features::Organic) {
        self.organic = o;
        // The graph of the world's concepts is the reader's last resort only with the switch on (`worldgraph`); the reader keeps
        // the switch for the thread it is set on, which is the one the town speaks on.
        lingua::english::set_worldgraph(o.worldgraph);
        // so are the words of talk (`peel`), taken off before the line is read
        lingua::english::set_peel(o.peel);
    }

    /// The switches of organic talk now set.
    pub(crate) fn organic(&self) -> crate::features::Organic {
        self.organic
    }

    /// The last emissions, oldest first (organic mode only; empty in old mode). In no hash.
    pub fn emissions(&self) -> &[SpeechEmission] {
        &self.emissions
    }

    /// What listeners perceived of the last emissions, oldest first (organic mode only). In no hash.
    pub fn heard_log(&self) -> &[HeardSpeech] {
        &self.heard_log
    }

    /// Keeps what the reader got for each line from now on (the dialogue lab), or stops; in no hash.
    pub fn set_lab(&mut self, on: bool) {
        self.lab = on.then(|| Lab { trace_stages: true, ..Lab::default() });
    }

    /// The reads kept since the last call; drained.
    pub fn take_lab(&mut self) -> Vec<ReadTrace> {
        self.lab.as_mut().map(|lab| std::mem::take(&mut lab.reads)).unwrap_or_default()
    }

    pub fn take_deed_trace(&mut self) -> Vec<DeedTrace> {
        self.lab.as_mut().map(|lab| std::mem::take(&mut lab.deeds)).unwrap_or_default()
    }

    pub(crate) fn set_family_modes(&mut self, modes: FamilyModes) {
        self.family_modes = modes;
        if let Some(lab) = &mut self.lab {
            lab.trace_families = true;
        }
    }

    pub(crate) fn take_family_trace(&mut self) -> Vec<FamilyTrace> {
        self.lab.as_mut().map(|lab| std::mem::take(&mut lab.families)).unwrap_or_default()
    }

    /// The stages of the last reply made, once; drained. Kept only in the lab, with the family trace on.
    pub(crate) fn take_trace(&mut self) -> Option<crate::trace::Trace> {
        self.lab.as_mut().and_then(|lab| lab.trace.take())
    }

    /// The thread between two people as it stands: referents, the last reading, the mentions
    /// (newest first) and whether it is closed. None when they have none (never met, or stale).
    /// Whether this pair has a delivered repair request that can take a completion.
    pub fn has_open_question(&self, listener: PersonId, speaker: PersonId) -> bool {
        self.conv_of(listener, speaker).map(|index| &self.convs[index])
            .filter(|conversation| !conversation.closed)
            .and_then(|conversation| conversation.clarification.as_ref())
            .is_some_and(|repair| repair.listener == listener && repair.player == speaker)
    }

    pub fn thread_of(&self, a: PersonId, b: PersonId) -> Option<(Vec<Referent>, Option<Utterance>, Vec<lingua::english::reference::Mention>, bool)> {
        let i = self.conv_of(a, b)?;
        let c = &self.convs[i];
        Some((c.refs.clone(), c.last.clone(), c.mentions.clone(), c.closed))
    }

    /// Keeps the rows of the lines said from now on (3S9), or stops.
    pub fn set_keep_said(&mut self, on: bool) {
        self.keep_said = on;
        if !on {
            self.said_rows.clear();
        }
    }

    pub(crate) fn keeps_said(&self) -> bool { self.keep_said }

    /// Keeps the record of one line said, when records are asked for.
    pub(crate) fn keep_said_row(&mut self, record: crate::said_record::SaidRecord) {
        if self.keep_said {
            self.said_rows.push(record.encode());
        }
    }

    /// The rows kept since the last call.
    pub fn take_said_rows(&mut self) -> Vec<String> { std::mem::take(&mut self.said_rows) }

    /// How many emissions and how many deliveries were ever made, however many the bounded
    /// logs still hold. Read-only, in no hash.
    pub fn totals(&self) -> (u64, u64) {
        self.totals
    }

    /// The floor of the local groups: turns, credit, joins and leaves, roles.
    pub fn floor(&self) -> &crate::floor::Floor {
        &self.floor
    }

    pub(crate) fn floor_mut(&mut self) -> &mut crate::floor::Floor {
        &mut self.floor
    }

    /// What the motive rules remember and have counted.
    pub fn motives(&self) -> &Motives {
        &self.motives
    }

    pub(crate) fn motives_mut(&mut self) -> &mut Motives {
        &mut self.motives
    }

    /// Names the motive of the next line said; its emission records it.
    pub(crate) fn set_next_motive(&mut self, m: Motive) {
        self.next_motive = Some(m);
    }

    /// Records the one emission of a line.
    fn emit(&mut self, u: &Utter, now: GameTime, resident: bool, group: Option<u32>) {
        let motive = self.next_motive.take();
        self.motives.count(resident, motive);
        let surface: String = u.text.chars().take(organic::SURFACE_MAX).collect();
        let words = u.text.split_whitespace().count() as u32;
        self.emissions.push(SpeechEmission {
            id: SpeechId(u.id),
            speaker: u.speaker,
            target: u.to.map_or(group.map_or(SpeechTarget::Open, SpeechTarget::Group), SpeechTarget::Person),
            at: now,
            place: organic::SpeechPlace { tile: u.from.tile, room: u.from.place },
            surface,
            volume: u.volume,
            duration: (words / 2).max(1),
            motive,
        });
        self.totals.0 += 1;
        if self.emissions.len() > LOG {
            self.emissions.remove(0);
        }
    }

    fn log_heard(&mut self, h: HeardSpeech) {
        self.heard_log.push(h);
        self.totals.1 += 1;
        if self.heard_log.len() > LOG {
            self.heard_log.remove(0);
        }
    }

    /// Replies spoken since the last call, with who heard them.
    pub fn take_outbox(&mut self) -> Vec<(Spoken, Vec<Delivery>)> {
        std::mem::take(&mut self.outbox)
    }

    /// Teaches a person words, for a scenario or a test.
    pub fn set_vocab(&mut self, who: PersonId, knows: &[Concept], says: &[Concept]) {
        let norm = |v: &[Concept]| {
            let mut v = v.to_vec();
            v.sort();
            v.dedup();
            v
        };
        self.vocab.insert(who.0, Vocab { knows: norm(knows), says: norm(says), heard: Vec::new(), profile: Profile::default() });
    }

    /// What a person understands and says, as it stands now.
    pub fn words(&mut self, who: PersonId, g: &Ground) -> (Vec<Concept>, Vec<Concept>) {
        let v = self.vocab_of(who, g);
        (v.knows.clone(), v.says.clone())
    }

    fn vocab_of(&mut self, who: PersonId, g: &Ground) -> &mut Vocab {
        let organic = self.mode == SpeechMode::Organic;
        let native = self.organic.native_vocab;
        let synonyms = self.organic.synonyms;
        if self.organic.idiolect {
            let seed = g.sim.world().params.seed;
            if let Some(p) = g.sim.world().people.get(who.index()) {
                let mut idiom = crate::idiolect::in_mood(crate::idiolect::profile(seed, who, p), &reply::Mood::of(who, g));
                if !crate::idiolect::opener_now(seed, self.next_id, who, p) {
                    idiom.opener = 0;
                }
                self.idioms.insert(who.0, idiom);
            }
        }
        let v = self.vocab.entry(who.0).or_insert_with(|| start_vocab(who, g, organic, native, synonyms));
        if synonyms {
            v.profile.seed = synonym_profile_seed(g.sim.world().params.seed, who);
        }
        v
    }

    /// A townsperson: anyone not set as a visitor.
    fn conv_of(&self, a: PersonId, b: PersonId) -> Option<usize> {
        self.convs.iter().position(|c| c.members.iter().any(|m| m.who == a) && c.members.iter().any(|m| m.who == b))
    }

    /// The next player turn spends the opportunity, even if addressed elsewhere or lost.
    fn take_clarification(&mut self, u: &Utter, g: &Ground) -> Option<Clarification> {
        let mut found = None;
        for c in &mut self.convs {
            if !c.clarification.as_ref().is_some_and(|q| q.player == u.speaker) {
                continue;
            }
            let q = c.clarification.take()?;
            if !c.closed && u.to.is_none_or(|to| to == q.listener) {
                found = Some(q);
            }
        }
        let q = found?;
        if self.mode != SpeechMode::Organic || !self.organic.grammar {
            return None;
        }
        if u.to.is_none() && (self.engaged(u.speaker) != Some(q.listener)
            || g.stands.iter().any(|s| s.who != q.listener && g.name(s.who).is_some_and(|n| names_in(&u.text, &n)))) {
            return None;
        }
        Some(q)
    }

    fn lang(&mut self, listener: PersonId, speaker: PersonId, g: &Ground) -> LanguageContext {
        let (knows, says) = {
            let v = self.vocab_of(listener, g);
            (v.knows.clone(), v.says.clone())
        };
        let current = self.conv_of(listener, speaker).filter(|&i| !self.convs[i].closed);
        let (mut refs, last, mut mentions) = match current {
            Some(i) => (self.convs[i].refs.clone(), self.convs[i].last.clone(), self.convs[i].mentions.clone()),
            None => (Vec::new(), None, Vec::new()),
        };
        if self.organic.focus {
            if let Some(i) = current {
                let fctx = &self.convs[i].ctx;
                if let know::context::Resolve::One(RefKind::Person(pid)) = fctx.resolve_scored(know::context::RefFilter::Person) {
                    refs.retain(|r| !(r.person && r.id == pid.0));
                    refs.push(Referent { id: pid.0, concept: Concept::Man, person: true, name: g.name(pid) });
                }
                if let know::context::Resolve::One(RefKind::Place(plid)) = fctx.resolve_scored(know::context::RefFilter::Place) {
                    if let Some(pl) = g.sim.world().places.get(plid.index()) {
                        let pc = match pl.kind {
                            world::PlaceKind::Home => Concept::Home,
                            world::PlaceKind::Farm => Concept::Farm,
                            world::PlaceKind::Workshop => Concept::Workshop,
                            world::PlaceKind::Store => Concept::Shop,
                            world::PlaceKind::Tavern => Concept::Inn,
                            world::PlaceKind::Shrine => Concept::Shrine,
                            world::PlaceKind::Square => Concept::Square,
                            world::PlaceKind::Well => Concept::Well,
                        };
                        refs.retain(|r| !(!r.person && r.id == plid.0 && r.concept == pc));
                        refs.push(Referent { id: plid.0, concept: pc, person: false, name: Some(pl.name.clone()) });
                    }
                }
                if let know::context::Resolve::One(RefKind::Thing(tid)) = fctx.resolve_scored(know::context::RefFilter::SpecificThing) {
                    if let Some(tc) = g.living.and_then(|l| l.things.get(ThingId(tid))).and_then(|t| reply::concept_of(t.kind)) {
                        refs.retain(|r| !(!r.person && r.id == tid));
                        refs.push(Referent { id: tid, concept: tc, person: false, name: None });
                    }
                }
            }
        }
        // A talk that reopens within the day takes up the topics of the last one.
        if self.organic.episodes && mentions.is_empty() {
            if let Some(m) = self.episodes.recent_topics(listener, speaker, g.sim.now()) {
                mentions = m.to_vec();
            }
        }
        // Where the line is said, for "here": the place the listener stands in (only while the memory is on).
        let here = if self.organic.memory { g.stands.iter().find(|s| s.who == listener).and_then(|s| s.place).map(|l| l.0) } else { None };
        // What the listener was taught of the language (with `learning`): ways of asking, and words that are kinds of known things.
        let (learned, coined) = match self.repertoires.get(&listener.0).filter(|_| self.mode == SpeechMode::Organic && self.organic.learning) {
            Some(rep) => (rep.learned_rules(), rep.coined().iter().map(|c| (c.text.clone(), c.parent)).collect()),
            None => (Vec::new(), Vec::new()),
        };
        LanguageContext { knows, says, referents: refs, last, mentions, speaker_name: g.name(speaker), addressee_name: g.name(listener), daypart: Some(daypart(g.sim.now())), here, learned, coined }
    }

    fn expire(&mut self, now: GameTime) {
        self.expire_greets(now);
        self.note_unspoken();
        let pending = &self.pending;
        self.convs.retain(|c| {
            let keep = now.since(c.last_at) <= STALE || pending.iter().any(|p| p.conv == c.id);
            if !keep && self.organic.turns {
                for a in &c.members {
                    for b in c.members.iter().filter(|b| b.who != a.who) {
                        self.turns.end(a.who, b.who);
                    }
                }
            }
            keep
        });
        self.settle_episodes(now);
    }

    /// A talk the player has had with a resident who has not spoken in it yet is kept for the episode as well.
    fn note_unspoken(&mut self) {
        if !self.organic.episodes {
            return;
        }
        // Once settled, a closed conversation must not seed a new draft on
        // every tick. That would evict the real departure from memory.
        for c in self.convs.iter().filter(|c| !c.closed) {
            for a in c.members.iter().filter(|m| !self.visitors.iter().any(|v| v.who == m.who)) {
                for b in c.members.iter().filter(|m| self.visitors.iter().any(|v| v.who == m.who)) {
                    self.episodes.heard(c.id, a.who, b.who, c.last_at, &c.mentions);
                }
            }
        }
    }

    /// The terms of requests said in talk since the last call: (operation id, taker, the one asked, deed).
    /// The receipts stay `Queued` until the caller reports each with `settle_terms`.
    pub(crate) fn take_taken_up(&mut self) -> Vec<(OrderId, PersonId, PersonId, Deed)> {
        std::mem::take(&mut self.taken_up)
    }

    /// Whether what is promised in talk binds (the `norms` switch, organic mode only).
    pub(crate) fn norms_on(&self) -> bool {
        self.mode == SpeechMode::Organic && self.organic.norms
    }

    /// The duties made in talk; empty with the switch off.
    pub(crate) fn duties(&self) -> &crate::norms::Duties {
        &self.duties
    }

    pub(crate) fn duties_mut(&mut self) -> &mut crate::norms::Duties {
        &mut self.duties
    }

    /// A resident keeps in memory that they posted (or backed) a notice (packet Z3; the caller checks the switch).
    pub(crate) fn remember_post(&mut self, who: PersonId, now: GameTime, world: &world::World) {
        let profile = world.people.get(who.index()).map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
        if let Some(record) = crate::memory::posted(who, Self::memory_when(now), &profile) {
            self.memory.note(who, record);
        }
    }

    /// Asks that a bond between two be moved when the tick next drains the queue (`Life::chat_tick`).
    #[allow(dead_code)]
    pub(crate) fn note_bond(&mut self, from: PersonId, to: PersonId, familiarity: i16, liking: i16, trust: i16) {
        self.bonds.push((from, to, familiarity, liking, trust));
    }

    /// The gifts of meat accepted in talk since the last call: (giver, taker).
    /// The orders are left unsettled (`Queued`); the game uses `take_meat_orders` and settles each.
    pub(crate) fn take_meat(&mut self) -> Vec<(PersonId, PersonId)> {
        std::mem::take(&mut self.meat).into_iter().map(|o| (o.giver, o.taker)).collect()
    }

    /// The gifts of meat accepted in talk since the last call, with their operation ids.
    pub(crate) fn take_meat_orders(&mut self) -> Vec<MeatOrder> {
        std::mem::take(&mut self.meat)
    }

    /// The outcome of a receipt, for tests and the lab.
    pub fn receipt(&self, id: OrderId) -> Option<&DeedTrace> {
        self.receipts.get(&id)
    }

    /// The bonds asked to move since the last call.
    pub(crate) fn take_bonds(&mut self) -> Vec<(PersonId, PersonId, i16, i16, i16)> {
        std::mem::take(&mut self.bonds)
    }

    /// The residents who just said a leave-taking, to be sent on their way (packet OP; empty with `turns` off).
    pub(crate) fn take_gone(&mut self) -> Vec<(PersonId, lingua::english::lead::Leaving)> {
        self.turns.take_gone()
    }

    /// What the residents owe in turns (empty unless `turns` is on).
    #[cfg(test)]
    pub(crate) fn turns(&self) -> &crate::turns::Turns {
        &self.turns
    }

    #[cfg(test)]
    pub(crate) fn turns_mut(&mut self) -> &mut crate::turns::Turns {
        &mut self.turns
    }

    /// What residents remember of their talks (empty unless `episodes` is on).
    #[cfg(test)]
    pub(crate) fn episodes(&self) -> &crate::episodes::Episodes {
        &self.episodes
    }

    /// A talk that is over (stale, closed or replaced) becomes an episode of each resident who spoke in it.
    fn settle_episodes(&mut self, now: GameTime) {
        if self.organic.episodes {
            let live: Vec<(u32, bool)> = self.convs.iter().map(|c| (c.id, c.closed)).collect();
            self.episodes.settle(&live, now);
        }
    }

    fn note_history(&mut self, u: &Utter, now: GameTime) {
        self.history.push((u.id, u.speaker, now));
        if self.history.len() > HISTORY {
            self.history.remove(0);
        }
    }

    /// A line is said. Returns, for every other body, what became of it.
    pub fn say(&mut self, u: Utter, now: GameTime, g: &Ground) -> Vec<Delivery> {
        self.say_with(u, now, g, None)
    }

    /// As `say`, with the minds of the residents: the one who would answer lets their own mind
    /// weigh whether to, and how fast.
    pub fn say_with(&mut self, u: Utter, now: GameTime, g: &Ground, minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.used = true;
        self.next_id = self.next_id.max(u.id + 1);
        self.route(u, now, g, true, minds)
    }

    fn route(&mut self, u: Utter, now: GameTime, g: &Ground, may_answer: bool, mut minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.expire(now);
        self.heard.clear();
        self.withdrawn.clear();
        self.kept.clear();
        self.counters.lines += 1;
        self.note_history(&u, now);
        let lv = self.next_line_var.take().unwrap_or_default();
        if self.mode == SpeechMode::Organic {
            if let Some(v) = lv.greeting {
                self.note_greeting(&u, v, now);
            }
            if let Some(v) = lv.item {
                self.last_item.insert(u.speaker.0, v);
            }
        }
        let seed = g.sim.world().params.seed;
        let everything = LanguageContext::everything();
        let mut out: Vec<Delivery> = Vec::new();
        let mut heard_by: Vec<(PersonId, Delivery, Option<Analysis>)> = Vec::new();
        let clarification = if may_answer && !g.resident(u.speaker) { self.take_clarification(&u, g) } else { None };
        // Only the very next player turn may ask for the other half of a recalled exchange.
        let mut recalled_in = None;
        if may_answer && !g.resident(u.speaker) {
            for c in self.convs.iter_mut().filter(|c| c.members.iter().any(|m| m.who == u.speaker)) {
                if c.exchange.as_mut().is_some_and(|e| std::mem::take(&mut e.in_focus)) && !c.closed {
                    recalled_in = Some(c.id);
                }
            }
        }
        let mut readings = Vec::new();
        let mut res_kept = 0u32;
        let organic = self.mode == SpeechMode::Organic;
        let awake = |g: &Ground, who: PersonId| !(g.resident(who) && reply::asleep(g, who));
        let sounding: Vec<Stand> = if organic { g.stands.iter().filter(|s| awake(g, s.who)).copied().collect() } else { Vec::new() };
        if organic {
            let group = if u.to.is_none() { self.floor.target_group(&u.from, &sounding) } else { None };
            self.emit(&u, now, g.resident(u.speaker), group);
        }
        let mut listeners: Vec<&Stand> = g.stands.iter().filter(|s| s.who != u.speaker).collect();
        if organic {
            listeners.sort_by_key(|s| s.who.0);
        }
        for s in listeners {
            let addressed = u.to == Some(s.who);
            let mut at_clarity = kernel::Unit::ONE;
            let (text, blurred) = if organic {
                let topo = delivery::TownTopology;
                // A whisper to someone is meant for them alone: nobody else catches it.
                if u.volume == Volume::Whisper && u.to.is_some() && !addressed {
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, understood: false, heard: String::new() });
                    continue;
                }
                // Overhearing (packet OA): a crowd and work cost clarity, and each ear is its own.
                let (crowd, ear) = if self.organic.overhear {
                    let work = g.resident(s.who) && reply::workplace(g.sim.world(), &g.stands, s.who) == s.place && s.place.is_some();
                    (crate::overhear::noise(s, u.speaker, &sounding, work), crate::overhear::ear(seed, s.who))
                } else {
                    (kernel::Unit::ZERO, kernel::Unit::ZERO)
                };
                let clarity = delivery::clarity(
                    u.volume,
                    &u.from,
                    s,
                    &topo,
                    kernel::Unit(delivery::noise_at(&u.from, s).0.saturating_add(crowd.0)),
                    kernel::Unit(delivery::sensitivity_of(s.who).0.saturating_add(ear.0)),
                );
                at_clarity = clarity;
                if clarity.0 == 0 {
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, understood: false, heard: String::new() });
                    continue;
                }
                let (h, lost) = delivery::hear(
                    SpeechId(u.id),
                    u.speaker,
                    u.to,
                    &u.text,
                    u.volume,
                    now,
                    seed,
                    s.who,
                    topo.path(&u.from, s),
                    clarity,
                );
                let text = h.perceived_surface.clone();
                self.log_heard(h);
                (text, lost)
            } else {
                let Some(eff) = hearing(&u.from, s, u.volume, addressed) else {
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, understood: false, heard: String::new() });
                    continue;
                };
                blur(&u.text, eff, u.volume, seed, u.id, s.who)
            };
            let named = g.name(s.who).is_some_and(|n| names_in(if organic { &text } else { &u.text }, &n));
            let engaged = self.conv_of(s.who, u.speaker).is_some_and(|i| {
                !self.convs[i].closed && self.convs[i].members.iter().any(|m| m.who == s.who && m.engagement > 0)
            });
            let attention = addressed || named || engaged;
            if !g.resident(s.who) {
                let reach = if blurred {
                    Reach::Heard
                } else if addressed {
                    Reach::Attentive
                } else {
                    Reach::Understood
                };
                out.push(Delivery { listener: s.who, reach, understood: !blurred, heard: text });
                continue;
            }
            // Someone addressed does not pretend not to hear because of a grudge: they answer (and may refuse),
            // so only their own state decides to ignore them; a passer-by's also weighs the asker.
            let willing = reply::willing_toward(s.who, u.speaker, g);
            let unwilling = (!attention && willing < 20) || reply::willing(s.who, g) < 10;
            let asleep = reply::asleep(g, s.who);
            if asleep && addressed && may_answer && organic && self.organic.turns && !g.resident(u.speaker) {
                self.turns.woke(s.who, u.speaker, now, u.id);
            }
            if asleep || unwilling {
                out.push(Delivery { listener: s.who, reach: Reach::Ignored, understood: false, heard: text });
                continue;
            }
            let cx = self.lang(s.who, u.speaker, g);
            let profile = self.vocab_of(s.who, g).profile;
            let third = organic && self.organic.overhear && u.to.is_some_and(|t| t != s.who);
            let of_resident = g.resident(u.speaker);
            let visitor = may_answer && !of_resident && u.to.is_none_or(|to| to == s.who);
            let player = organic && visitor;
            let repair = clarification.as_ref().filter(|q| q.listener == s.who && !blurred);
            let (graph, base) = self.language.read_listener(&text, &lingua::mcl::Context::default(), &cx);
            let interpret::Choice { analysis: a, mut reading, trace } = self.interpret(
                s.who, &u, &text, &cx, &graph, base, repair, addressed || named, profile, g, now,
                player, visitor, attention, blurred,
            );
            let reads = interpret::readable(&a, profile);
            if self.lab.is_some() {
                let conv = self.conv_of(s.who, u.speaker).is_some_and(|i| !self.convs[i].closed);
                let observed = player.then(|| observe::observe(&graph, &a));
                if let Some(l) = self.lab.as_mut() {
                    let earlier = reading.before.question.as_ref()
                        .and_then(|part| part.0.readings.first())
                        .map(|r| lingua::english::speech::heard(r).0);
                    l.reads.push(ReadTrace { line: u.id, listener: s.who, text: text.clone(), conv, cx: cx.clone(),
                        reader: reading.reader.unwrap_or("legacy"),
                        analysis: a.clone(), choice: trace, composition: reading.before.composition.clone(),
                        graph: reading.graph.clone(), earlier, child_spans: reading.before.spans.clone(), observed });
                }
            }
            let clear = reads && a.readings.first().is_some_and(|r| r.confidence >= 50)
                && a.unknown.is_empty() && a.class_only.is_empty()
                && a.unsupported.is_none();
            // A plausible first reading may still need a role or a choice of referent.
            let understood = clear && !blurred && a.missing.is_empty() && !a.ambiguous_ref && a.seq.tie().is_none();
            if player && self.organic.turns && self.turns.walking(s.who, u.speaker, now) {
                // One who has said it must go still answers a line put to it once ("Another time, perhaps."), never silence.
                let put_to_it = a.readings.first().is_some_and(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_) | Act::Request));
                if addressed && understood && (reading.independent || put_to_it || matches!(reading.dialogue, reply::Dialogue::Invite { .. })) {
                    self.turns.decline_once(s.who, u.speaker, now, u.id);
                } else if addressed && understood {
                    if let Some(act @ (Act::Farewell | Act::Thank)) = a.readings.first().map(|r| r.utt.act) {
                        self.turns.part_once(s.who, u.speaker, now, u.id, act == Act::Thank);
                    }
                }
                out.push(Delivery { listener: s.who, reach: Reach::Ignored, understood: false, heard: text });
                continue;
            }
            // A reply may settle the very request that made the listener pay attention.
            let level = (organic && attention && understood && !of_resident && !third)
                .then(|| reading.level.unwrap_or_else(|| self.player_listening(s.who, &u, &a, addressed || named, reads, g, now)));
            reading.level = level;
            if !understood && reading.dialogue != reply::Dialogue::Ordinary {
                reading.dialogue = reply::Dialogue::Unclear;
            }
            if organic && understood {
                self.motives.note_heard(s.who, u.speaker, u.to, &a, now);
                // A name said in the open is heard by everyone in hearing, not only the one who answers.
                if !g.resident(u.speaker) {
                    if let Some(name) = given_name(a.readings.first().map(|r| &r.utt)) {
                        self.given_names.insert((s.who.0, u.speaker.0), name);
                    }
                }
                // Only a line understood spreads its wording.
                for v in [lv.greeting, lv.item].into_iter().flatten() {
                    self.variants.expose(s.who, v, true);
                }
                if let Some(v) = lv.item {
                    self.last_item.insert(s.who.0, v);
                }
            }
            // Overhearing (packet OA): a bystander keeps what it caught, and a blurred line keeps a partial claim.
            // A telling to another, said where a third stands (a member of the group, a passer-by) is overheard,
            // not told; a resident's line to anyone else is overheard by the few nearest (packet OA2).
            let keeps = organic
                && self.organic.overhear
                && g.resident(s.who)
                && if of_resident { !addressed && res_kept < crate::overhear::PER_LINE } else { !attention || blurred || third };
            if keeps {
                res_kept += u32::from(of_resident);
                let line = crate::overhear::Line {
                    id: u.id,
                    seed,
                    listener: s.who,
                    speaker: u.speaker,
                    heard: &text,
                    clarity: at_clarity,
                    trust: g.soc.minds.relation(s.who, u.speaker).trust,
                    now,
                    people: &g.sim.world().people,
                    minds: &g.soc.minds,
                };
                match crate::overhear::keep(&mut self.overheard, &line, &a, &|t| Engine.analyze(t, &cx)) {
                    Ok(heard) => {
                        self.kept.push((s.who, Kept::Stored(Box::new(heard.clone()))));
                        if of_resident {
                            self.overheard.hold(s.who, heard.held);
                        } else {
                            self.heard.push((s.who, heard));
                        }
                    }
                    Err(reason) => self.kept.push((s.who, Kept::Refused(reason))),
                }
            }
            if attention && !blurred {
                if organic {
                    self.acquire(s.who, &text, &cx, &everything);
                } else {
                    self.learn(s.who, &u.text, &cx, &everything);
                }
                if reading.dialogue == reply::Dialogue::Withdraw {
                    self.withdrawn.push((s.who, u.speaker));
                } else if let Some(level) = level {
                    self.hear_player(s.who, u.speaker, &a, g, now, level);
                }
            }
            let reach = match (clear, attention) {
                (true, true) => Reach::Attentive,
                (true, false) => Reach::Understood,
                _ => Reach::Heard,
            };
            readings.push((s.who, reading));
            heard_by.push((s.who, Delivery { listener: s.who, reach, understood, heard: text }, Some(a)));
        }
        // Only one listener answers: the addressee, else one named, else the most engaged. A greeting
        // said to nobody in particular is the exception (organic): each who heard it decides alone.
        let chosen: Vec<(usize, bool)> = if !may_answer {
            Vec::new()
        } else if let Some(to) = u.to {
            heard_by.iter().position(|h| h.0 == to).map(|i| (i, false)).into_iter().collect()
        } else {
            let named = heard_by.iter().position(|h| g.name(h.0).is_some_and(|n| names_in(if organic { &h.1.heard } else { &u.text }, &n)));
            let one = named.or_else(|| {
                heard_by
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| {
                        let c = &self.convs[self.conv_of(h.0, u.speaker)?];
                        let e = c.members.iter().find(|m| m.who == h.0)?.engagement;
                        (!c.closed && e > 0).then_some((e, std::cmp::Reverse(h.0 .0), i))
                    })
                    .max()
                    .map(|x| x.2)
            });
            let greeting = organic && heard_by.iter().any(|h| h.2.as_ref().and_then(|a| a.readings.first()).is_some_and(|r| r.utt.act == Act::Greet));
            if let Some(i) = one {
                vec![(i, false)]
            } else if greeting {
                self.greeting_answerers(&u, &heard_by, g, seed)
            } else if organic {
                self.open_line(&u, &heard_by, g, now)
            } else {
                // Nobody addressed, nobody engaged: the nearest who understood a greeting, or a question or
                // request in the second person, notices it and answers; the rest are bystanders.
                heard_by
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| {
                        let r = h.2.as_ref()?.readings.first()?;
                        if !matches!(h.1.reach, Reach::Understood | Reach::Attentive) {
                            return None;
                        }
                        let second = r.utt.content.as_ref().is_some_and(|c| {
                            [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Addressee)
                        });
                        let ok = match r.utt.act {
                            Act::Greet => true,
                            Act::AskIf | Act::AskWh(_) | Act::Request => second,
                            _ => false,
                        };
                        let s = g.stands.iter().find(|s| s.who == h.0)?;
                        ok.then_some((std::cmp::Reverse(tiles(u.from.tile, s.tile)), reply::willing_toward(h.0, u.speaker, g), std::cmp::Reverse(h.0 .0), i))
                    })
                    .max()
                    .map(|x| (x.3, false))
                    .into_iter()
                    .collect()
            }
        };
        for (turn, (i, looking)) in chosen.into_iter().enumerate() {
            let me = heard_by[i].0;
            let Some(analysis) = heard_by[i].2.clone() else { continue };
            // Audible words stop silence prompts. Only an understood move can change the topic.
            if organic && self.organic.turns && !g.resident(u.speaker) {
                let understood = heard_by[i].1.understood;
                let asks = understood && analysis.readings.first().is_some_and(|r| !matches!(r.utt.act,
                    Act::Accept | Act::Refuse | Act::Assert | Act::Farewell));
                let topic = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| match &c.thing {
                    Arg::Thing { concept, .. } => Some(*concept),
                    _ => None,
                });
                // A bare yes or no names nothing but answers the oldest open question; any other statement
                // with no topic closes no question that has one (`turns::Heard::closes`).
                let replies = understood && analysis.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Accept | Act::Refuse));
                // A bare count fills the one open quantity role (no purchase, no unit conversion); with two goods
                // waiting and none named the resident asks which and nothing is bound.
                if !asks {
                    // What this listener caught decides, not what was said: a count or good lost on the way binds nothing.
                    if let Some((qty, unit, named)) = Self::heard_quantity(&u.text, &heard_by[i].1.heard) {
                        if let crate::turns::QuantityBinding::Tie(_) = self.turns.bind_quantity(me, u.speaker, qty, unit, named) {
                            self.turns.ask_which(me, u.speaker, now, u.id);
                        }
                    }
                }
                self.turns.heard_line(me, u.speaker, crate::turns::Heard { understood, asks, replies, topic: topic.filter(|_| understood) }, now);
            }
            self.follow_up(me, &u, now, minds.as_deref_mut());
            let reading = readings.iter_mut().find(|(who, _)| *who == me).map(|(_, r)| std::mem::take(r)).unwrap_or_default();
            if self.engage(me, &u, now, g, analysis, &heard_by[i].1, reading, minds.as_deref_mut()) {
                heard_by[i].1.reach = Reach::Responding;
                // Those who answer a greeting do so in turn, a few seconds apart, never together.
                if let Some(p) = self.pending.last_mut().filter(|p| p.me == me && p.because == u.id) {
                    p.looking = looking;
                    if p.understood && !p.looking && self.organic.memory && p.dialogue == reply::Dialogue::Ordinary {
                        use crate::answers::talk::{want, Meta};
                        let exchange = self.convs.iter().find(|c| c.id == p.conv && !c.closed)
                            .and_then(|c| c.exchange.as_ref()).filter(|e| e.by == p.me && e.to == p.speaker);
                        if let (Some(e), [r]) = (exchange, p.heard.sentences.as_slice()) {
                            let focus = recalled_in == Some(p.conv);
                            let direct = e.latest && self.organic.grammar && self.organic.intent;
                            p.report = match (want(r.utt.act, r.utt.content.as_ref()), r.utt.act) {
                                _ if direct && e.pair.is_some() && p.before.question.is_none()
                                    && crate::answers::recall::asks_last_question(g.sim.world(), me, u.speaker, &lingua::english::speech::heard(r).0) =>
                                    Report::Pair { question: e.question },
                                (Some(Meta::Repeat), Act::AskWh(lingua::english::Wh::What)) if focus || direct =>
                                    Report::Answer { question: e.question, explicit_report: true },
                                (Some(Meta::Repeat | Meta::Reword), _) if focus => Report::Question,
                                (Some(Meta::Repeat), _) if direct => Report::Answer { question: e.question, explicit_report: false },
                                _ => Report::None,
                            };
                        }
                    }
                    p.due = p.due.plus(GREET_TURN * turn as u64);
                }
            }
        }
        out.extend(heard_by.into_iter().map(|h| h.1));
        out.sort_by_key(|d| d.listener.0);
        if may_answer && organic && self.organic.turns && g.resident(u.speaker)
            && out.iter().any(|d| Some(d.listener) == u.to && d.reach == Reach::Attentive)
        {
            self.turns_asked(&u, None, now, g);
        }
        if organic {
            // The line takes the floor, and each one who heard it has its part in it.
            let hearers: Vec<PersonId> = out.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| d.listener).collect();
            let words = u.text.split_whitespace().count() as u32;
            self.floor.note_turn(u.id, &u.from, u.to, &hearers, &sounding, (words / 2).max(1), now);
        }
        self.seen.push(Seen { id: u.id, speaker: u.speaker, text: u.text.clone(), deliveries: out.clone() });
        if self.seen.len() > SEEN {
            self.seen.remove(0);
        }
        out
    }

    /// Who answers a line said to nobody in particular when nobody is engaged (organic mode). First the
    /// keeper standing in their own workplace, when the speaker stands in it too: they answer any
    /// understood question, request or offer, and what stands between them does not stop it. Else the one
    /// the speaker talked with last, within ten game minutes, if they heard it. Else the nearest who
    /// understood a question, request or offer and faces the speaker (or is spoken to as "you"). The rest
    /// are bystanders.
    fn open_line(&self, u: &Utter, heard_by: &[(PersonId, Delivery, Option<Analysis>)], g: &Ground, now: GameTime) -> Vec<(usize, bool)> {
        let reading = |h: &(PersonId, Delivery, Option<Analysis>)| h.2.as_ref().and_then(|a| a.readings.first()).cloned();
        let understood = |h: &(PersonId, Delivery, Option<Analysis>)| matches!(h.1.reach, Reach::Understood | Reach::Attentive);
        let asks = |act: Act| matches!(act, Act::AskIf | Act::AskWh(_) | Act::Request | Act::Offer);
        let keeper = heard_by
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                let r = reading(h)?;
                let at = u.from.place?;
                let s = g.stands.iter().find(|s| s.who == h.0)?;
                let mine = g.resident(h.0) && s.place == Some(at) && reply::workplace(g.sim.world(), &g.stands, h.0) == Some(at);
                (mine && understood(h) && asks(r.utt.act)).then_some((tiles(u.from.tile, s.tile), h.0 .0, i))
            })
            .min();
        if let Some((_, _, i)) = keeper {
            return vec![(i, false)];
        }
        let partner = self
            .convs
            .iter()
            .filter(|c| now.since(c.last_at) <= STALE && c.members.iter().any(|m| m.who == u.speaker))
            .max_by_key(|c| (c.last_at, c.id))
            .and_then(|c| c.members.iter().map(|m| m.who).find(|&w| w != u.speaker));
        if let Some(i) = partner.and_then(|w| heard_by.iter().position(|h| h.0 == w)) {
            return vec![(i, false)];
        }
        heard_by
            .iter()
            .enumerate()
            .filter_map(|(i, h)| {
                let r = reading(h)?;
                if !understood(h) {
                    return None;
                }
                let second = r.utt.content.as_ref().is_some_and(|c| {
                    [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Addressee)
                });
                let s = g.stands.iter().find(|s| s.who == h.0)?;
                let faces = g.sim.bodies().get(h.0.index()).is_some_and(|b| faces_toward(b.facing, s, &u.from));
                // A greeting never gets here: `greeting_answerers` takes it before this is asked.
                let ok = match r.utt.act {
                    act if asks(act) => second || faces,
                    _ => false,
                };
                ok.then_some((std::cmp::Reverse(tiles(u.from.tile, s.tile)), reply::willing_toward(h.0, u.speaker, g), std::cmp::Reverse(h.0 .0), i))
            })
            .max()
            .map(|x| (x.3, false))
            .into_iter()
            .collect()
    }

    /// Who answers a greeting said to nobody in particular, each deciding alone from motive and
    /// context: a keeper at the counter answers, and answers alone; someone in a group may ask
    /// whether they are the one looked for; an idle passer-by who is willing answers; one at work,
    /// pressed, asleep or far stays silent. At most `GREET_ANSWERS` answer, nearest first. The only
    /// draw is keyed by the seed, the line and the listener.
    fn greeting_answerers(&self, u: &Utter, heard_by: &[(PersonId, Delivery, Option<Analysis>)], g: &Ground, seed: u64) -> Vec<(usize, bool)> {
        // (rank, distance, who, index, looking)
        let mut cands: Vec<(u8, i32, u32, usize, bool)> = Vec::new();
        for (i, h) in heard_by.iter().enumerate() {
            let me = h.0;
            let greets = h.2.as_ref().and_then(|a| a.readings.first()).is_some_and(|r| r.utt.act == Act::Greet);
            if !g.resident(me) || !greets || !matches!(h.1.reach, Reach::Understood | Reach::Attentive) {
                continue;
            }
            let Some(s) = g.stands.iter().find(|s| s.who == me) else { continue };
            let d = tiles(u.from.tile, s.tile);
            if s.place != u.from.place || d > crate::floor::NEAR {
                continue;
            }
            let w = reply::willing_toward(me, u.speaker, g);
            let working = g.sim.bodies().get(me.index()).is_some_and(|b| b.activity == world::Activity::Work);
            let keeper = working && reply::workplace(g.sim.world(), &g.stands, me).is_some();
            if keeper {
                cands.push((0, d, me.0, i, false));
                continue;
            }
            if working || w < 30 || (reply::pledged(me, g) && w < 60) {
                continue;
            }
            let own = self.floor.group_of(me);
            if own.is_some() && own != self.floor.group_of(u.speaker) {
                let ask = draw_below(seed, stream::TALK, u.id, LOOKING_SALT ^ u64::from(me.0), 0, 100) < LOOKING_PER_CENT;
                if ask {
                    cands.push((2, d, me.0, i, true));
                }
            } else if w >= 45 {
                cands.push((1, d, me.0, i, false));
            }
        }
        cands.sort();
        if cands.first().is_some_and(|c| c.0 == 0) {
            cands.truncate(1);
        }
        cands.truncate(GREET_ANSWERS);
        cands.into_iter().map(|c| (c.3, c.4)).collect()
    }

    /// With `learning`, what the player's line teaches (docs/lingua.md 22.16): "A crossbow is a kind of bow." coins a word; a
    /// fragment after the resident's own "What is a crossbow?" does too; a line of a new form is asked about by the line it
    /// could mean, and "yes" learns the form (the line is then answered as the one it means) and "no" drops it.
    fn learn_step(&mut self, p: &Pending, ci: usize, now: GameTime, gm: &mut GroundMut) -> Option<Step> {
        use lingua::english::{learn, lead::Response};
        if self.mode != SpeechMode::Organic || !self.organic.learning || p.looking || p.speaker.index() < gm.sim.bodies().len() {
            return None;
        }
        let day = now.day() as u32;
        let cx = {
            let g = gm.ground();
            self.lang(p.me, p.speaker, &g)
        };
        let guess = match self.convs[ci].guess.take() {
            Some(g) if g.me == p.me && g.from == p.speaker && now.0.saturating_sub(g.at.0) <= 10 * GameTime::MINUTE => Some(g),
            Some(g) if !(g.me == p.me && g.from == p.speaker) => {
                self.convs[ci].guess = Some(g);
                None
            }
            _ => None,
        };
        if let Some(g) = guess {
            let answer = p.line.trim().trim_end_matches(['.', '!', '?']).to_lowercase();
            if ["yes", "yeah", "yep", "sure", "ok", "okay", "right", "exactly", "i do"].contains(&answer.as_str()) {
                self.repertoires.entry(p.me.0).or_default().learn_pattern(&g.hyp.pattern, &g.hyp.canonical, p.speaker.0, day);
                let again = Engine.analyze(&g.hyp.line, &cx);
                return Some(Step::Reread(again, g.hyp.line));
            }
            if ["no", "nope", "not really", "no thanks"].contains(&answer.as_str()) {
                return Some(Step::Reply(Response::NoFollow));
            }
        }
        if let Some(def) = learn::definition(&p.line, &cx) {
            let entry = self.organic.worldgraph.then(|| crate::graph_view::entry_taught(&def.word, def.parent, &p.line)).flatten();
            self.repertoires.entry(p.me.0).or_default().coin_entry(&def.word, def.parent, p.speaker.0, day, entry);
            return Some(Step::Reply(Response::Learnt));
        }
        if let Some(word) = self.repertoires.get_mut(&p.me.0).and_then(|r| r.take_wondering(p.speaker.0, day)) {
            if let Some(parent) = learn::parent_fragment(&p.line, &cx) {
                let entry = self.organic.worldgraph.then(|| crate::graph_view::entry_taught(&word, parent, &p.line)).flatten();
                self.repertoires.entry(p.me.0).or_default().coin_entry(&word, parent, p.speaker.0, day, entry);
                return Some(Step::Reply(Response::Learnt));
            }
        }
        // "What is a crossbow?" of a word this resident was taught: what it was told, and by whom.
        if let Some(word) = crate::answers::coined::asks(&p.line) {
            if let Some((said, basis)) = self.repertoires.get(&p.me.0).and_then(|rep| crate::answers::coined::reply(rep, p.speaker, &word)) {
                return Some(Step::Told(said, basis));
            }
        }
        // A line understood through a rule the listener learnt (and not the reader's own) counts as a use of that rule.
        if p.understood {
            let rules = self.repertoires.get(&p.me.0).map(Repertoire::learned_rules).unwrap_or_default();
            if let Some(rule) = rules.iter().find(|r| lingua::english::intents::match_extra(&p.line, std::slice::from_ref(*r)).is_some()) {
                self.repertoires.entry(p.me.0).or_default().used(&rule.0);
            }
        }
        if p.dialogue == reply::Dialogue::Ordinary && (!p.understood || p.gap.is_some()) {
            if let Some(hyp) = learn::hypotheses(&p.line, &cx).into_iter().next() {
                let line = first_person(&hyp.line);
                return Some(Step::Asking(Response::Means(line), Guess { me: p.me, from: p.speaker, at: now, hyp }));
            }
        }
        None
    }

    /// A resident's own question in a form it learnt: "Do you want a drink?" is said "Fancy a drink?" once the form has been met
    /// often enough (`Repertoire::own_forms`). The rule is turned round (the canonical line as the pattern, the learnt pattern as
    /// the result) and used only when the result, read back through the learnt rule, is the very line it replaces.
    fn own_form(&self, me: PersonId, text: &str, world: &world::World) -> Option<String> {
        use lingua::english::intents::match_extra;
        let curiosity = world.people.get(me.index())?.character.curiosity;
        let rep = self.repertoires.get(&me.0)?;
        let body = text.strip_suffix('?')?;
        let mut chars = body.chars();
        let first = chars.next()?;
        let small = first.to_lowercase().collect::<String>() + chars.as_str();
        for form in rep.own_forms(curiosity) {
            let canonical = form.canonical.trim_end_matches(['?', '.', '!']).to_lowercase();
            let Some(said) = match_extra(&small, &[(canonical, form.pattern.clone())]) else { continue };
            let mut letters = said.trim_end_matches(['?', '.', '!']).chars();
            let Some(head) = letters.next() else { continue };
            let line = format!("{}{}?", head.to_uppercase().collect::<String>(), letters.as_str());
            let back = line.strip_suffix('?').unwrap_or(&line);
            let mut back_chars = back.chars();
            let back_small = back_chars.next().map(|f| f.to_lowercase().collect::<String>() + back_chars.as_str())?;
            if match_extra(&back_small, &[(form.pattern.clone(), form.canonical.clone())]).as_deref() == Some(text) {
                return Some(line);
            }
        }
        None
    }

    /// Organic mode: a word heard in a sentence that was understood becomes understood at once; it
    /// is never said before it is grounded (`perceive`). What is spoken of enters the working context.
    fn acquire(&mut self, who: PersonId, text: &str, cx: &LanguageContext, everything: &LanguageContext) {
        let full = Engine.analyze(
            text,
            &LanguageContext {
                referents: cx.referents.clone(),
                last: cx.last.clone(),
                mentions: cx.mentions.clone(),
                speaker_name: cx.speaker_name.clone(),
                addressee_name: cx.addressee_name.clone(),
                ..everything.clone()
            },
        );
        let Some(r) = full.readings.first().filter(|r| r.confidence >= 50) else { return };
        let mut used = Vec::new();
        if let Some(c) = &r.utt.content {
            concepts_of(c, &mut used);
        }
        let Some(v) = self.vocab.get_mut(&who.0) else { return };
        let rep = self.repertoires.entry(who.0).or_default();
        for c in used {
            let known = v.knows.binary_search(&c).is_ok();
            if !c.is_verb() {
                rep.mention(c, None);
            }
            if rep.understood(c, known) == Gain::Receptive {
                if let Err(at) = v.knows.binary_search(&c) {
                    v.knows.insert(at, c);
                    self.counters.learnt += 1;
                }
            }
        }
    }

    /// Evaluate the turn against the context *before* admitting its contents.
    /// Admission and the reply use the same level, even when the previous topic differs.
    fn player_listening(&self, listener: PersonId, u: &Utter, a: &Analysis, addressed: bool, reads: bool, g: &Ground, now: GameTime) -> u8 {
        if !self.organic.listening {
            return 100;
        }
        let conv = self.conv_of(listener, u.speaker).map(|i| &self.convs[i]).filter(|c| !c.closed && c.ctx.turn > 0);
        let prev = conv.and_then(|c| c.members.iter().find(|m| m.who == listener).map(|m| m.engagement));
        let focus = conv.filter(|_| self.organic.focus).map(|c| c.ctx.focus_concepts()).unwrap_or_default();
        let msg = a.readings.first().map(|r| lingua::english::speech::heard(r).0);
        let turn = crate::listening::ListenTurn {
            listener, speaker: u.speaker, prev, addressed, streak: conv.map_or(1, |c| c.ctx.turn / 2 + 1),
            msg: msg.as_ref(), profile_reads: reads, has_unknown: !a.unknown.is_empty() || !a.class_only.is_empty(), g,
        };
        let mut stakes = self.stakes(&turn, now);
        // A request to continue a story still has a conversation to finish.
        // An unrelated question cannot borrow that interest.
        if self.organic.focus && conv.is_some_and(|c| c.anchor == interpret::Anchor::News || c.story.as_ref().is_some_and(|s| s.nearest(now)))
            && a.readings.first().is_some_and(|r| r.utt.act == Act::AskWh(lingua::english::Wh::What)
                && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Happen)) {
            stakes.unfinished = true;
        }
        crate::listening::selective(&turn, &focus, self.organic.memory.then_some(&self.memory), now, stakes)
    }

    /// A line of the player that a resident attended and heard clearly (lingua.md 13.7, step 3S8c): the
    /// reader's reading, normalised, is kept for the listener (`take_heard`), or its refusal is (`kept_of`).
    fn hear_player(&mut self, listener: PersonId, speaker: PersonId, a: &Analysis, g: &Ground, now: GameTime, listening_lvl: u8) {
        let Some(r) = a.readings.first() else { return };
        let trust = g.soc.minds.relation(listener, speaker).trust;
        let people = &g.sim.world().people;
        // A name the listener knows: a person they have met, whose name or first name it is, and only one.
        let known = |name: &str| -> Option<PersonId> {
            let mut met = people.iter().enumerate().filter(|(i, p)| {
                let first = p.name.split_whitespace().next().unwrap_or("");
                (p.name == name || first == name) && g.soc.minds.relation(listener, PersonId(*i as u32)).familiarity > 0
            });
            let (i, _) = met.next()?;
            met.next().is_none().then_some(PersonId(i as u32))
        };
        let worldgraph = self.organic.worldgraph;
        let rule = |c: &know::claim::Claim| crate::plausible::plausible_with(c, listener, speaker, g, worldgraph).0;
        let likely: Option<&dyn Fn(&know::claim::Claim) -> u8> = (self.organic.canon || self.organic.norms).then_some(&rule as &dyn Fn(&know::claim::Claim) -> u8);
        let h = crate::hear::Hearing { listener, speaker, trust, now, known: &known, likely };
        for said in crate::player_facts::read(r, given_name(Some(&r.utt))) {
            self.facts.keep(listener, speaker, said, trust, now);
        }
        match crate::hear::normalise_line(r, &h, self.organic.wide_memory, listening_lvl) {
            Ok(claims) => {
                for heard in claims {
                    self.kept.push((listener, Kept::Stored(Box::new(heard.clone()))));
                    self.heard.push((listener, heard));
                }
            }
            Err(e) => self.kept.push((listener, Kept::Refused(e.reason))),
        }
    }

    /// What residents hold of the player's claims about themself.
    pub fn facts(&self) -> &crate::player_facts::PlayerFacts {
        &self.facts
    }

    pub(crate) fn facts_mut(&mut self) -> &mut crate::player_facts::PlayerFacts {
        &mut self.facts
    }

    /// The claims taken in from the player's lines of the last routing, for the listeners' memories; drained.
    pub fn take_heard(&mut self) -> Vec<(PersonId, crate::hear::Heard)> {
        std::mem::take(&mut self.heard)
    }

    /// Shows the talk the orders and tasks of the town, which the game keeps. What a resident tells of them is only
    /// what the record says it was told.
    pub(crate) fn show_chain(&mut self, chain: &crate::chain::Chain) {
        self.chain = Some(Box::new(chain.clone()));
    }

    /// Who takes back, for which listener, what it told last, from the last routing; drained.
    pub(crate) fn take_withdrawn(&mut self) -> Vec<(PersonId, PersonId)> {
        std::mem::take(&mut self.withdrawn)
    }

    /// What `listener` made of the line just routed: stored, or refused with the reason. None when they did
    /// not take it in (not attended, blurred, ignored, or not clear).
    pub fn kept_of(&self, listener: PersonId) -> Option<Kept> {
        self.kept.iter().rev().find(|(w, _)| *w == listener).map(|(_, k)| k.clone())
    }

    /// Organic mode: `who` met the thing a word names (a sale, a gift, being shown it). A word it had
    /// heard is said from now on; one it never heard is not taught by the sight.
    fn perceive(&mut self, who: PersonId, concept: Concept, settled: bool, g: &Ground) {
        let (known, says) = {
            let v = self.vocab_of(who, g);
            (v.knows.binary_search(&concept).is_ok(), v.says.binary_search(&concept).is_ok())
        };
        let rep = self.repertoires.entry(who.0).or_default();
        rep.identify(concept, None);
        if settled {
            rep.confirm(concept, None);
        }
        if rep.grounded(concept, known, says) == Gain::Productive {
            if let Some(v) = self.vocab.get_mut(&who.0) {
                if let Err(at) = v.says.binary_search(&concept) {
                    v.says.insert(at, concept);
                }
            }
        }
    }

    /// Counts the concepts a listener who paid attention would have read had
    /// they known the word; at the third hearing it is theirs.
    fn learn(&mut self, who: PersonId, text: &str, cx: &LanguageContext, everything: &LanguageContext) {
        let full = Engine.analyze(
            text,
            &LanguageContext {
                referents: cx.referents.clone(),
                last: cx.last.clone(),
                mentions: cx.mentions.clone(),
                speaker_name: cx.speaker_name.clone(),
                addressee_name: cx.addressee_name.clone(),
                ..everything.clone()
            },
        );
        let Some(r) = full.readings.first().filter(|r| r.confidence >= 50) else { return };
        let mut used = Vec::new();
        if let Some(c) = &r.utt.content {
            concepts_of(c, &mut used);
        }
        let Some(v) = self.vocab.get_mut(&who.0) else { return };
        for c in used {
            if v.knows.binary_search(&c).is_ok() && v.says.binary_search(&c).is_ok() {
                continue;
            }
            let n = match v.heard.iter_mut().find(|h| h.0 == c) {
                Some(h) => {
                    h.1 = h.1.saturating_add(1);
                    h.1
                }
                None => {
                    v.heard.push((c, 1));
                    1
                }
            };
            if n == LEARN {
                if let Err(at) = v.knows.binary_search(&c) {
                    v.knows.insert(at, c);
                    self.counters.learnt += 1;
                }
            }
            if n == 2 * LEARN {
                if let Err(at) = v.says.binary_search(&c) {
                    v.says.insert(at, c);
                }
            }
        }
    }

    /// `me` is the one who answers: join the conversation, plan the reply and
    /// set its deadline. False when they choose silence.
    #[allow(clippy::too_many_arguments)]
    fn engage(&mut self, me: PersonId, u: &Utter, now: GameTime, g: &Ground, analysis: Analysis, delivery: &Delivery, resolved: interpret::Reading, minds: Option<&mut Minds>) -> bool {
        let interpret::Reading { level, gap, dialogue, completed, mut before, graph, reader, .. } = resolved;
        let staged = self.lab.as_ref().filter(|lab| lab.trace_stages).map(|_| {
            let mut t = crate::trace::Trace::default();
            t.push("read", format!("reader={} readings={} unknown={} class_only={} unsupported={}", reader.unwrap_or("legacy"),
                analysis.readings.len(), analysis.unknown.len(), analysis.class_only.len(), analysis.unsupported.is_some()));
            t.push("construction", graph.unwrap_or_else(|| "none".to_string()));
            t
        });
        let line = &delivery.heard;
        let since = self.conv_of(me, u.speaker).filter(|&i| !self.convs[i].closed).map(|i| now.since(self.convs[i].last_at).min(u64::from(u32::MAX)) as u32);
        let at = match self.conv_of(me, u.speaker) {
            Some(i) if !self.convs[i].closed => i,
            _ => {
                self.convs.retain(|c| {
                    !(c.members.iter().any(|m| m.who == me) && c.members.iter().any(|m| m.who == u.speaker))
                });
                let id = self.next_conv;
                self.next_conv += 1;
                self.convs.push(Conv {
                    id,
                    members: vec![
                        Member { who: u.speaker, engagement: 0, last: now },
                        Member { who: me, engagement: 0, last: now },
                    ],
                    ctx: Context::new(id),
                    refs: Vec::new(),
                    last: None,
                    mentions: Vec::new(),
                    last_at: now,
                    closed: false,
                    newest: Vec::new(),
                    quote: None,
                    open: Vec::new(),
                    pardoned: Vec::new(),
                    haggled: 0,
                    last_said: None,
                    dispute: None,
                    locations: Vec::new(),
                    anchor: interpret::Anchor::None,
                    story: None,
                    suspended: None,
                    claim: None,
                    reports: Vec::new(),
                    follow_topic: None,
                    asked: None,
                    clarification: None,
                    exchange: None,
                    started: now,
                    guess: None,
                    opens: Vec::new(),
                });
                self.convs.len() - 1
            }
        };
        let listener_profile = self.organic.listening.then(|| self.vocab_of(me, g).profile);
        let heard_mcl = (self.organic.focus || self.organic.listening)
            .then(|| analysis.readings.first().map(|r| lingua::english::speech::heard(r).0))
            .flatten();
        let conv = &mut self.convs[at];
        conv.note_location(me, u.speaker, None);
        let prev_listening = (conv.ctx.turn > 0)
            .then(|| conv.members.iter().find(|m| m.who == me).map_or(100, |m| m.engagement));
        conv.last_at = now;
        conv.ctx.next_turn(u.speaker);
        let streak = conv.ctx.turn.div_ceil(2).max(1);
        let listening_lvl = listener_profile.map(|prof| {
            if let Some(level) = level {
                return level;
            }
            let addressed = u.to == Some(me) || g.name(me).is_some_and(|n| names_in(line, &n));
            let profile_reads = heard_mcl.as_ref().is_none_or(|m| prof.reads(m));
            crate::listening::compute(&crate::listening::ListenTurn {
                listener: me,
                speaker: u.speaker,
                prev: prev_listening,
                addressed,
                streak,
                msg: heard_mcl.as_ref(),
                profile_reads,
                has_unknown: !analysis.unknown.is_empty() || !analysis.class_only.is_empty(),
                g,
            })
        });
        for m in &mut conv.members {
            m.engagement = if m.who == me { listening_lvl.unwrap_or(100) } else { 100 };
            m.last = now;
        }
        if self.organic.focus {
            if let Some(mut hm) = heard_mcl {
                resolve_names_for_focus(&mut hm, me, u.speaker, false, g);
                conv.ctx.ingest_message(&hm, u.speaker);
            }
        }
        if listening_lvl == Some(0) {
            return false;
        }
        match conv.newest.iter_mut().find(|n| n.0 == u.speaker) {
            Some(n) => n.1 = u.id,
            None => conv.newest.push((u.speaker, u.id)),
        }
        let reading = analysis.readings.first().map(|r| r.utt.clone());
        let farewell = reading.as_ref().is_some_and(|r| r.act == Act::Farewell);
        let mut ctx = conv.ctx.clone();
        // The plan made now and the one made when the line is said must see the same open prices.
        if self.organic.episodes && self.mode == SpeechMode::Organic && dialogue == reply::Dialogue::Ordinary {
            self.restore_quotes(at, me, u.speaker, now, g);
        }
        let g2 = g.with_quote(self.convs[at].quote);
        // The mind of the one who would answer weighs whether to, and how fast.
        let (speak, decision) = match minds {
            Some(m) => {
                let act = reading.as_ref().map(|r| r.act);
                let kind = match act {
                    Some(Act::Greet) => LineKind::Greeting,
                    Some(Act::AskIf | Act::AskWh(_)) => LineKind::Question,
                    Some(Act::Request | Act::Offer | Act::Propose) => LineKind::Request,
                    _ => LineKind::Other,
                };
                let feel = g.soc.affect_of(me, g.sim.tension(me));
                let f = SpeakFeatures {
                    willing: reply::willing_toward(me, u.speaker, g),
                    familiarity: g.soc.minds.relation(me, u.speaker).familiarity,
                    addressed: u.to == Some(me),
                    kind,
                    arousal: feel.map_or(0, |a| (a.arousal.0.clamp(0, 65_536) * 100 / 65_536) as u8),
                    hunger: g.living.map_or(0, |l| l.hunger(me)).min(100),
                    work_pressing: reply::pledged(me, g),
                    since_secs: since,
                };
                m.speak_decision(me, &f, now.day() as u32)
            }
            None => (Default::default(), None),
        };
        let open = self.convs[at].open.clone();
        let suspicion = if self.mode == SpeechMode::Organic { self.motives.suspicion(me, u.speaker, now) } else { 0 };
        // A name the speaker gives is kept by the one who hears it, as a claim about the speaker.
        if delivery.understood && self.mode == SpeechMode::Organic && !g.resident(u.speaker) {
            if let Some(name) = given_name(reading.as_ref()) {
                self.given_names.insert((me.0, u.speaker.0), name);
            }
        }
        let known = self.known_names.as_deref();
        let facts = self.facts.of(me, u.speaker);
        let again_plan = self.convs[at].last_said.as_ref().filter(|l| l.0 == me).map(|l| l.1.clone());
        let debts = self.debts_between(me, u.speaker, now, g.living);
        let tr = reply::Trade { guard_sales: self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(u.speaker), organic: self.mode == SpeechMode::Organic, infer: self.mode == SpeechMode::Organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known, facts, again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening: listening_lvl, memory: self.organic.memory.then_some(&self.memory), heard: Some(now), told: self.convs[at].story.as_ref().map_or(&[][..], |s| s.told.as_slice()), recent: self.convs[at].story.as_ref().map_or(&[][..], |s| s.recent.as_slice()), since: self.organic.memory.then_some(self.convs[at].started), last_question: self.convs[at].exchange.as_ref().map(|e| e.question), debts: &debts, chain: self.chain.as_deref(), episodes: self.organic.episodes.then_some(&self.episodes), assertion: self.convs[at].claim.as_ref().filter(|c| c.shared(me, u.speaker)).and_then(|c| c.proposition.as_deref()), reports: &self.convs[at].reports, recalled: None, aside: self.convs[at].story.as_ref().is_some_and(|s| s.aside), beside: None, modes: self.family_modes, family_trace: None, dispute: self.convs[at].dispute.filter(|&(by, to, _)| by == me && to == u.speaker).map(|(_, _, source)| source), intent: self.mode == SpeechMode::Organic && self.organic.intent, canon: self.mode == SpeechMode::Organic && self.organic.canon, norms: self.mode == SpeechMode::Organic && self.organic.norms, learning: self.mode == SpeechMode::Organic && self.organic.learning, basis: self.mode == SpeechMode::Organic && self.organic.basis, worldgraph: self.mode == SpeechMode::Organic && self.organic.worldgraph, peel: self.mode == SpeechMode::Organic && self.organic.peel, trace: None };
        let planned = if gap.as_ref().is_some_and(|t| t.certain && graph::verdict::question(t, line).is_some()) {
            Some(reply::Turn::of(vec![Say::bare(Act::Clarify).plan()], 0, None, 0))
        } else {
            reply::respond_to(dialogue, me, &analysis, &mut ctx, &g2, now, speak.score, &tr)
                .map(|t| if tr.basis { crate::answers::news::grounded(t, me, u.speaker, &g2, now) } else { t })
        };
        let conv = &mut self.convs[at];
        if let Some(r) = &reading {
            lingua::english::reference::note(&mut conv.mentions, r);
        }
        conv.last = reading;
        let cid = conv.id;
        // A newer line of the same speaker replaces any reply still waiting.
        if farewell {
            conv.closed = true;
            self.turns.end(me, u.speaker);
        }
        if self.mode == SpeechMode::Organic {
            // Only what this line supersedes goes: the listener's reply still waiting to this
            // speaker. An answer owed to someone else (or by the speaker) stays owed.
            self.pending.retain(|p| !(p.conv == cid && p.me == me && p.speaker == u.speaker));
        } else {
            self.pending.retain(|p| p.conv != cid);
        }
        match planned {
            None => false,
            Some(turn) => {
                if let (Some(interpret::Binding::Quote), Some(Deed::Sell { thing, qty, coins })) = (before.binding, turn.deed()) {
                    before.sale = Some((*thing, *qty, *coins));
                }
                let latency = turn.latency;
                // The pace of the one who answers (2S2): patience and fear move the delay; a long
                // line is cut into by one who is ready to, and the answer then comes at once.
                let paced = if self.mode == SpeechMode::Organic { reply::pace(me, u.speaker, g, line.split_whitespace().count()) } else { reply::Pace { delay: 0, cut_in: false } };
                self.counters.cut_in += u32::from(paced.cut_in);
                let wait = if paced.cut_in { 0 } else { i64::from(latency) + i64::from(speak.delay_secs) + i64::from(paced.delay) };
                let unread = !delivery.understood || analysis.readings.is_empty()
                    || !analysis.unknown.is_empty() || !analysis.class_only.is_empty();
                let work = (unread && self.mode == SpeechMode::Organic && self.organic.worldgraph
                    && dialogue == reply::Dialogue::Ordinary && !g.resident(u.speaker))
                    .then(|| crate::answers::frames_q::from_text(line)).flatten();
                self.pending.push(Pending {
                    work,
                    before: before.for_delivery(delivery.understood),
                    conv: cid,
                    me,
                    speaker: u.speaker,
                    because: u.id,
                    heard_at: now,
                    due: now.plus(wait.max(0) as u64),
                    volume: u.volume,
                    heard: analysis,
                    understood: delivery.understood,
                    report: Report::None,
                    line: line.clone(),
                    completed,
                    dialogue,
                    gap,
                    bias: speak.score,
                    decision,
                    looking: false,
                    stages: staged,
                });
                true
            }
        }
    }

    /// The speaker of a line goes on within two minutes of a reply to them: the answering
    /// decision of the one who replied is credited +1 (once: the id is the decision's own).
    fn follow_up(&mut self, me: PersonId, u: &Utter, now: GameTime, minds: Option<&mut Minds>) {
        let Some(m) = minds else { return };
        let (hit, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches)
            .into_iter()
            .partition(|w| w.me == me && w.speaker == u.speaker && now.since(w.at) <= FOLLOW_UP);
        self.watches = keep;
        for w in hit {
            let id = crate::minds::outcome_id(crate::minds::SPEAK_RESULT | w.decision << 8, w.me, w.speaker, now.day() as u32);
            m.observe(w.me, w.decision, id, kernel::fx::Fx::ONE, now.day() as u32);
        }
    }

    /// Replies whose two minutes have passed without a follow-up: when the one answered is no
    /// longer within hearing the answer was left unheard, which counts -1 to the decision;
    /// otherwise the talk simply ended and nothing is credited.
    fn settle_watches(&mut self, now: GameTime, gm: &mut GroundMut) {
        let (over, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches).into_iter().partition(|w| now.since(w.at) > FOLLOW_UP);
        self.watches = keep;
        for w in over {
            let (me_at, from_at) = {
                let g = gm.ground();
                (g.stands.iter().find(|s| s.who == w.me).copied(), g.stands.iter().find(|s| s.who == w.speaker).copied())
            };
            let near = matches!((me_at, from_at), (Some(a), Some(b)) if hearing(&a, &b, Volume::Say, true).is_some());
            if near {
                continue;
            }
            if let Some(m) = gm.minds.as_deref_mut() {
                let id = crate::minds::outcome_id(crate::minds::SPEAK_RESULT | w.decision << 8, w.me, w.speaker, now.day() as u32);
                m.observe(w.me, w.decision, id, -kernel::fx::Fx::ONE, now.day() as u32);
            }
        }
    }

    /// True while `who` has a reply of their own waiting to be spoken.
    pub(crate) fn replying(&self, who: PersonId) -> bool {
        self.pending.iter().any(|p| p.me == who)
    }

    /// True while some resident has a reply due to `to`: read-only, for the interface's dots.
    pub fn reply_pending(&self, to: PersonId) -> bool {
        self.pending.iter().any(|p| p.speaker == to)
    }

    /// The name `who` was given by `by`, when `who` was told it.
    pub fn given_name(&self, who: PersonId, by: PersonId) -> Option<&str> {
        self.given_names.get(&(who.0, by.0)).map(String::as_str)
    }

    /// What residents remember of events (empty while the switch `memory` is off).
    pub fn memory(&self) -> &crate::memory::Memory {
        &self.memory
    }

    pub fn memory_mut(&mut self) -> &mut crate::memory::Memory {
        &mut self.memory
    }

    /// Whether a resident's reply to a line is still to come (not an owed prompt or leave-taking). (Named `replying_any` because `replying(who)` exists.)
    pub fn replying_any(&self) -> bool {
        !self.pending.is_empty() || self.turns.owes()
    }

    /// Whether a reply is waiting for its deadline.
    pub fn waiting(&self) -> bool {
        self.replying_any() || self.motives.off_grid()
    }

    /// Whether any reply or promise could be due.
    pub fn due(&self, now: GameTime) -> bool {
        self.pending.iter().any(|p| p.due <= now)
            || !self.promised.is_empty()
            || !self.loans.is_empty()
            || self.turns.due(now)
            || (self.organic.memory && self.memory.pass_due(now.0 / 60))
    }

    /// Spoken replies whose time has come; each is reconsidered against the
    /// world as it is now, and cancelled if what it rested on has changed.
    pub fn tick(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
        if self.organic.memory {
            self.remember_sights(now, gm);
        }
        if !self.used {
            return Vec::new();
        }
        self.expire(now);
        self.settle_days(now, gm);
        self.settle_watches(now, gm);
        let (mut taken, keep): (Vec<Pending>, Vec<Pending>) =
            std::mem::take(&mut self.pending).into_iter().partition(|p| p.due <= now);
        self.pending = keep;
        taken.sort_by_key(|p| (p.due, p.because));
        let mut spoken = Vec::new();
        for mut p in taken {
            // One audible turn at a time in a group of three or more: a reply waits for the line
            // being said to end, and goes on then.
            if let Some(until) = self.line_in_the_way(p.me, now, gm) {
                p.due = until;
                self.pending.push(p);
                continue;
            }
            if let Some(out) = self.speak(p, now, gm) {
                spoken.push(out);
            }
        }
        if self.organic.turns && self.mode == SpeechMode::Organic {
            let more = self.turn_lines(now, gm);
            spoken.extend(more);
        }
        self.outbox.extend(spoken.iter().cloned());
        spoken
    }

    /// When the line another is saying in `me`'s group of three or more ends, if it is still being said.
    fn line_in_the_way(&self, me: PersonId, now: GameTime, gm: &GroundMut) -> Option<GameTime> {
        if self.mode != SpeechMode::Organic {
            return None;
        }
        let g = gm.ground();
        let sounding: Vec<Stand> = g.stands.iter().filter(|s| !(g.resident(s.who) && reply::asleep(&g, s.who))).copied().collect();
        let at = sounding.iter().find(|s| s.who == me)?;
        let near = sounding.iter().filter(|s| s.who != me && crate::floor::close(s, at)).count();
        if near + 1 < crate::floor::GROUP_MIN {
            return None;
        }
        self.floor.busy_until(at, &sounding, now)
    }

    fn speak(&mut self, p: Pending, now: GameTime, gm: &mut GroundMut) -> Option<(Spoken, Vec<Delivery>)> {
        let Some(ci) = self.convs.iter().position(|c| c.id == p.conv) else {
            self.counters.cancelled += 1;
            return None;
        };
        if self.organic.turns && self.turns.walking(p.me, p.speaker, now) {
            // The resident ended this talk itself a moment ago and walked on.
            self.counters.cancelled += 1;
            return None;
        }
        // With `learning`: a definition, a taught fragment, or the guess about a new form (`learn_step`).
        let mut p = p;
        let (mut taught, mut told_word, asking) = self.read_step(&mut p, ci, now, gm);
        let mut framed = p.work.filter(|_| !p.looking && taught.is_none() && told_word.is_none()
            && self.mode == SpeechMode::Organic && self.organic.worldgraph)
            .and_then(|work| crate::answers::frames_q::plan(work, p.me, &gm.ground(), Register::Plain));
        // With `intent`: a fragment ("Tom") that answers a question of the resident's own goes on as the full message.
        if taught.is_none() {
            self.bind_fragment(&mut p, ci, now, gm);
        }
        let mut said: Option<String> = None;
        let mut vague = None;
        let mut gap = None;
        let surface = p.completed.as_deref().unwrap_or(&p.line);
        let family_trace = self.lab.as_ref().filter(|lab| lab.trace_families)
            .map(|_| std::cell::RefCell::new(Vec::new()));
        let stage_trace = self.lab.as_ref().filter(|lab| lab.trace_stages)
            .map(|_| std::cell::RefCell::new(p.stages.clone().unwrap_or_default()));
        let (planned, mut earlier, from) = {
            let g = gm.ground();
            let me_at = g.stands.iter().find(|s| s.who == p.me).copied();
            let from_at = g.stands.iter().find(|s| s.who == p.speaker).copied();
            let in_range = matches!((me_at, from_at), (Some(m), Some(f)) if hearing(&f, &m, p.volume, true).is_some());
            let newest = self.convs[ci].newest.iter().find(|n| n.0 == p.speaker).map(|n| n.1);
            if !in_range || newest != Some(p.because) || reply::asleep(&g, p.me) {
                self.counters.cancelled += 1;
                return None;
            }
            if self.organic.episodes && self.mode == SpeechMode::Organic && p.dialogue == reply::Dialogue::Ordinary {
                self.restore_quotes(ci, p.me, p.speaker, now, &g);
            }
            let mut ctx = self.convs[ci].ctx.clone();
            let g2 = g.with_quote(self.convs[ci].quote);
            let organic = self.mode == SpeechMode::Organic;
            let open = self.convs[ci].open.clone();
            // Organic: what cannot be acted on is asked about, never guessed at (`repair.rs`).
            let found = self.read_repair(&p, now, &g, &g2, &open, surface);
            let (repair, hush) = (found.repair, found.hush);
            gap = found.gap;
            vague = found.vague;
            let suspicion = if organic { self.motives.suspicion(p.me, p.speaker, now) } else { 0 };
            let again_plan = self.convs[ci].last_said.as_ref().filter(|l| l.0 == p.me).map(|l| l.1.clone());
            let listening = self.organic.listening.then(|| {
                self.convs[ci].members.iter().find(|m| m.who == p.me).map_or(100, |m| m.engagement)
            });
            let debts = self.debts_between(p.me, p.speaker, now, g.living);
            let tr = reply::Trade { guard_sales: self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(p.speaker), organic, infer: organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known: self.known_names.as_deref(), facts: self.facts.of(p.me, p.speaker), again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening, memory: self.organic.memory.then_some(&self.memory), heard: Some(p.heard_at), told: self.convs[ci].story.as_ref().map_or(&[][..], |s| s.told.as_slice()), recent: self.convs[ci].story.as_ref().map_or(&[][..], |s| s.recent.as_slice()), since: self.organic.memory.then_some(self.convs[ci].started), last_question: self.convs[ci].exchange.as_ref().map(|e| e.question), debts: &debts, chain: self.chain.as_deref(), episodes: self.organic.episodes.then_some(&self.episodes), assertion: self.convs[ci].claim.as_ref().filter(|c| c.shared(p.me, p.speaker)).and_then(|c| c.proposition.as_deref()), reports: &self.convs[ci].reports, recalled: None, aside: self.convs[ci].story.as_ref().is_some_and(|s| s.aside), beside: None, modes: self.family_modes, family_trace: family_trace.as_ref(), dispute: self.convs[ci].dispute.filter(|&(by, to, _)| by == p.me && to == p.speaker).map(|(_, _, source)| source), intent: organic && self.organic.intent, canon: organic && self.organic.canon, norms: organic && self.organic.norms, learning: organic && self.organic.learning, basis: organic && self.organic.basis, worldgraph: organic && self.organic.worldgraph, peel: organic && self.organic.peel, trace: stage_trace.as_ref() };
            // Only the reply to the line itself is traced, not the answers owed to its earlier questions.
            let tr_earlier = reply::Trade { trace: None, ..tr };
            let seed = g.sim.world().params.seed;
            // Both questions were bound before the line entered memory.
            // Decide against today's ground, and never perform a deed
            // from a subordinate part of a coordinated question.
            let earlier = p.before.question.as_deref().into_iter().chain(&p.before.extra_questions)
                .filter(|_| repair.is_none() && !hush && !p.looking && taught.is_none() && told_word.is_none() && framed.is_none())
                .filter_map(|(a, d)| reply::respond_to(*d, p.me, a, &mut ctx.clone(), &g2, now, p.bias, &tr_earlier))
                .collect::<Vec<_>>();
            let planned = self.plan_turn(&p, repair, hush, &mut taught, &mut told_word, &mut framed, &mut said, &mut ctx, &g2, now, &tr, seed);
            self.convs[ci].ctx = ctx;
            (planned, earlier, me_at?)
        };
        if let Some((lab, outcomes)) = self.lab.as_mut().zip(family_trace) {
            lab.families.push(FamilyTrace { trigger: p.because, listener: p.me, outcomes: outcomes.into_inner() });
        }
        let mut stages = stage_trace.map(std::cell::RefCell::into_inner);
        let Some(mut turn) = planned else {
            self.counters.cancelled += 1;
            return None;
        };
        // The asker was still there to hear it: only now does the question about the new form stand, and "yes" can answer it.
        if let Some(guess) = asking {
            self.convs[ci].guess = Some(guess);
        }
        // The ground a part was given after the decision (`news::grounded`) is the one the trace shows.
        if let (Some(done), Some(part)) = (stages.as_mut(), turn.parts.first()) {
            if let Some((_, text)) = done.stages.iter_mut().find(|(name, _)| *name == "source") {
                if let Some(rest) = text.strip_prefix("basis=unset") {
                    *text = format!("basis={}{rest}", part.basis.name());
                }
            }
        }
        // One selected operation per addressed line. A second delivery cannot spend it again.
        let key = (p.because, p.me.0, p.speaker.0);
        let receipt = self.reserve_deed(&p, &turn, key)?;
        let ambiguous_action = self.admit_turn(&p, &mut turn, &earlier);
        let quoted_pair = self.quote_report(&p, ci, &mut turn, &mut said);
        let joined = !earlier.is_empty() && !ambiguous_action && said.is_none() && turn.deed().is_none() && turn.recalled.is_none();
        let answered_both = joined && p.before.extra_questions.is_empty();
        if joined {
            turn.prepend_answers(&mut earlier);
        }
        let reply::Turn { mut parts, main, print, lies, recalled, loan_ground, .. } = turn;
        let deed = parts[main].deed.take();
        let response = parts[main].response.as_ref();
        let revises_price = response.is_some_and(|response| response.revises_price);
        let explicit_complete = response.is_some_and(|response| response.complete);
        let worded = parts.iter().any(|part| part.response.is_some());
        if parts.len() == 1 && response.is_some() {
            said = parts[main].response.as_mut().map(|response| std::mem::take(&mut response.text));
        }
        let lied = !lies.is_empty();
        let reminder = recalled.is_some();
        self.lies_told(lies);
        let mut plan = parts[main].said.plan.clone();
        if said.is_none() && plan.utt.act == Act::Clarify && parts.len() == 1 && !p.looking {
            if let Some((q, trouble)) = vague {
                said = Some(q);
                gap = Some(trouble);
            }
        }
        if self.mode == SpeechMode::Organic {
            // A resident asks "Pardon?" once in an exchange, and calls a price too much a few times at most.
            // The second time they say a short line instead: an unreadable line is never met with silence.
            let repair_on = self.organic.repair;
            let conv = &mut self.convs[ci];
            let pardon = plan.utt.act == Act::Clarify && said.is_none() && !p.looking && parts.len() == 1;
            let haggle = plan.utt.act == Act::Refuse && crate::line::has_pred(&plan, &[Concept::Buy]);
            if haggle && conv.haggled >= HAGGLES {
                self.counters.cancelled += 1;
                return None;
            }
            if pardon && conv.pardoned.contains(&p.me) {
                said = Some(short_line(gm.ground().sim.world().params.seed, p.because, repair_on));
            } else if pardon {
                conv.pardoned.push(p.me);
            } else {
                conv.pardoned.retain(|&x| x != p.me);
            }
            if haggle {
                conv.haggled += 1;
                if let Some(concept) = crate::line::thing_concept(&plan) {
                    self.motives.note_declined(p.me, p.speaker, concept, now);
                    self.note_trade_words([p.me, p.speaker], false);
                }
            }
        }
        let sold = match &deed {
            Some(d) => self.settle_deed(&p, d, key, now, gm, &mut plan, &mut parts, main),
            None => None,
        };
        let Realized { cx, var, lv, at, counted, kept_parts, repaired, plain, report, mut text, worded_parts } =
            self.realize(&p, gm, &plan, &mut parts, said, main, worded, joined, revises_price, explicit_complete);
        if let (Some(lab), Some(mut done)) = (self.lab.as_mut(), stages.take()) {
            done.push("text", text.clone());
            lab.trace = Some(done);
        }
        let direct = plain && recalled.is_none() && p.report == Report::None && deed.is_none();
        let episode = self.word_episode(&p, ci, now, gm, from, &plan, &cx, &mut text, direct, worded);
        // A report changes only the wording. Replaying a price as the current plan would issue a new quote.
        let mut recalled_question = quoted_pair;
        if let Some(line) = recalled.filter(|_| plain) {
            text = line.text;
            recalled_question = line.question;
        } else if p.report == Report::Question && plain && deed.is_none() && self.organic.memory {
            if let Some(e) = &self.convs[ci].exchange {
                if let Some(words) = self.memory.of(p.me).into_iter().find(|r| r.fp == e.question)
                    .and_then(|r| crate::answers::recall::repeat_question(r, plan.certainty)) {
                    text = words;
                    recalled_question = Some(e.question);
                }
            }
        }
        // With `learning`, a resident says a plain question in a form it learnt, when the whole reply is that one question.
        if self.mode == SpeechMode::Organic && self.organic.learning && parts.len() == 1 && !p.before.greet && !reminder && deed.is_none() {
            if let Some(own) = self.own_form(p.me, &text, gm.sim.world()) {
                text = own;
            }
        }
        let delivered_greeting = self.prefix_greeting(&p, &plan, &cx, var, repaired, &mut text, parts.len());
        if text.trim().is_empty() {
            self.counters.cancelled += 1;
            return None;
        }
        let [first_question, remembered] = if self.organic.memory { self.remember_talk(&p, now, gm.sim.world()) } else { [None; 2] };
        self.next_line_var = Some(lv);
        for v in counted {
            self.via.note(v);
        }
        if self.keep_said {
            let record = crate::said_record::SaidRecord { source: crate::said_record::Source::Reply, who: p.me, to: Some(p.speaker), at: now.0, print, text: crate::said_record::text_print(&text), parts: kept_parts };
            self.keep_said_row(record);
        }
        let id = self.fresh_id();
        let line = Utter { id, speaker: p.me, from, text, volume: p.volume, to: Some(p.speaker) };
        self.settle_offers(&p, ci, now, gm, &deed, sold);
        let g = gm.ground();
        self.next_motive = Some(Motive::Question);
        // In organic mode a line about a trade can be answered in turn, by a resident: that is how an
        // offer is taken or called too much, and how the sale is made. Other replies end the exchange.
        let go_on = self.mode == SpeechMode::Organic && trade_line(&plan);
        if self.mode == SpeechMode::Organic {
            self.motives.replied(p.me, now);
        }
        let deliveries = self.route(line.clone(), now, &g, go_on, None);
        let understood = deliveries.iter().any(|d| d.listener == p.speaker && d.understood);
        if let Some(record) = receipt.and_then(|key| self.receipts.get_mut(&key)) {
            record.understood = Some(understood);
            if let Some(lab) = &mut self.lab { lab.deeds.push(record.clone()); }
        }
        if let Some(pending) = episode {
            self.episodes.delivered(pending, understood);
        }
        let received = deliveries.iter().any(|d| d.listener == p.speaker && d.reach == Reach::Attentive);
        let fresh = understood && p.report == Report::None && !reminder && recalled_question.is_none();
        let visible_main = worded_parts.iter().any(|part| part.id == at);
        let told = Told { parts: &parts, worded_parts: &worded_parts, plan: &plan, at, main, fresh, received, visible_main, plain, repaired, worded,
            reminder, lied, has_deed: deed.is_some(), remembered, first_question, answered_both, recalled_question, loan_ground };
        self.remember_said(&p, now, &g, &told);
        self.record_exchange(&p, now, &g, &told, &line.text);
        self.record_claim(&p, now, &g, &told, gap);
        self.note_replied(&p, &line, now, &g, &told);
        self.tally_reply(&p, &plan, now);
        let delivered_parts = if self.lab.is_some() {
            let delivered_report = report.filter(|_| understood).map(|message| (at, message));
            delivered_greeting.filter(|_| received).into_iter().chain(delivered_report).chain(told.complete_parts().filter_map(|(part, answer)| {
                let lingua::mcl::Operation::Say { message, .. } = &answer.op else { return None };
                Some((part.id, message.clone()))
            })).collect()
        } else {
            Vec::new()
        };
        Some((Spoken { utter: line, plan, because: p.because, delivered_parts }, deliveries))
    }

    /// The prices of the last talk of the pair come back with its topics when it reopens within the day (packet OB).
    fn restore_quotes(&mut self, ci: usize, me: PersonId, asker: PersonId, now: GameTime, g: &Ground) {
        if !self.convs[ci].open.is_empty() || self.convs[ci].quote.is_some() {
            return;
        }
        self.settle_episodes(now);
        let kept = self.episodes.recent_quotes(me, asker, now).map(<[Quote]>::to_vec);
        if let Some(mut open) = kept {
            open.retain(|q| q.me == me && q.asker == asker && reply::in_stock(g, me, q.thing, q.qty));
            let c = &mut self.convs[ci];
            c.quote = open.last().copied();
            c.open = open;
        }
    }

    /// A resident asked a visitor something: if it goes unanswered the resident prompts and closes it (packet OC).
    fn turns_asked(&mut self, u: &Utter, plan: Option<&SpeechPlan>, now: GameTime, g: &Ground) {
        let Some(to) = u.to.filter(|&t| !g.resident(t)) else { return };
        // "Which product?" keeps the open quantity roles as they are; it opens no question of its own.
        if u.text == crate::turns::WHICH_PRODUCT {
            return;
        }
        // A question for an amount ("How many bags of flour?") is kept as an open quantity role of its good.
        let amount = plan.is_some_and(|p| expect::Open::of(&lingua::english::speech::said(p).0, now).is_some_and(|o| o.role == lingua::mcl::Role::Amount));
        let topic = if let Some(plan) = plan {
            plan.utt.content.as_ref().and_then(|c| match &c.thing {
                Arg::Thing { concept, .. } => Some(*concept),
                _ => None,
            })
        } else {
            if !u.text.trim_end().ends_with('?') { return; }
            crate::turns::topic_of(&u.text)
        };
        let waits = crate::turns::waits(u.speaker, to, g);
        if amount {
            self.turns.asked_quantity(u.speaker, to, now, u.id, &u.text, topic, waits);
        } else {
            self.turns.asked(u.speaker, to, now, u.id, &u.text, topic, waits);
        }
    }

    /// A bare count in a line heard ("Five bags.", "Five loaves.", "Five."): the count, the container it is in (a
    /// bag, a basket, a bowl, a cup) and the good it names, when it names one. `None` for any other line. A line
    /// that gives no count ("Some flour.") is no count.
    fn bare_quantity(text: &str) -> Option<(u32, Option<Concept>, Option<Concept>)> {
        // The sentence reader gives such a line no reading, so the typed words are read (`quantity::bare_quantity`).
        let q = lingua::english::quantity::bare_quantity(text)?;
        Some((q.qty?, q.unit, q.good))
    }

    /// The bare count of `said` as this listener caught it (`heard`, with "..." for each lost word). When no word was
    /// lost it is the count of the line. When words were lost it counts only if the caught words give the very same
    /// count, container and good: a lost "Five" or a lost "bags" leaves no count, so nothing is bound and no "Which?"
    /// is asked from a number the listener never heard.
    fn heard_quantity(said: &str, heard: &str) -> Option<(u32, Option<Concept>, Option<Concept>)> {
        let full = Self::bare_quantity(said)?;
        if heard == said {
            return Some(full);
        }
        (Self::bare_quantity(heard)? == full).then_some(full)
    }

    /// A reply was said to a visitor: a question in it is owed an answer, what the resident holds
    /// more on the topic may follow it, and a run of replies may be the last (packet OC).
    fn turns_replied(&mut self, p: &Pending, line: &Utter, plan: &SpeechPlan, now: GameTime, g: &Ground) {
        if g.resident(p.speaker) {
            return;
        }
        // A grammar repair is consumed by the next turn. Scheduling a return here
        // would bring the discarded question back after the player changes topic.
        let repairing = self.convs.iter().any(|c| c.id == p.conv && c.clarification.is_some());
        // With `intent`, a question for one role is kept as open: a fragment may answer it later (`expect::bind`).
        if self.organic.intent && matches!(plan.utt.act, Act::AskWh(_)) {
            if let Some(open) = expect::Open::of(&lingua::english::speech::said(plan).0, now) {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    expect::push(&mut c.opens, open);
                }
            }
        }
        if !repairing && (matches!(plan.utt.act, Act::AskIf | Act::AskWh(_)) || (plan.utt.act == Act::Clarify && plan.utt.content.is_some())) {
            if plan.utt.act == Act::Clarify && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && c.thing == Arg::Asked) {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    c.last = Some(plan.utt.clone());
                }
            }
            self.turns_asked(line, Some(plan), now, g);
        }
        let closed = self.convs.iter().any(|c| c.id == p.conv && c.closed) || plan.utt.act == Act::Farewell;
        if closed {
            self.turns.end(p.me, p.speaker);
            return;
        }
        // A request to finish the same thought is still part of that turn.
        if plan.utt.act == Act::Clarify {
            return;
        }
        let n = self.turns.replied(p.me, p.speaker, p.conv, now);
        let listening_lvl = self.organic.listening.then(|| {
            self.convs
                .iter()
                .find(|c| c.id == p.conv)
                .and_then(|c| c.members.iter().find(|m| m.who == p.me))
                .map_or(100, |m| m.engagement)
        });
        if listening_lvl.is_none_or(|l| l >= 60) {
            if let Some((concept, qty, rest)) = crate::turns::more(p.me, &plan.utt, g) {
                let gossip = g.sim.world().people.get(p.me.index()).map_or(50, |x| x.character.gossip);
                self.turns.plan_stock(p.me, p.speaker, now, line.id, concept, qty, rest, g.sim.world().params.seed, gossip);
            }
        }
        // With `norms`: what the other owes, or agreed to do for a request of the resident's, is spoken of once a day.
        if self.norms_on() && listening_lvl.is_none_or(|l| l >= 60) {
            if let Some(kind) = crate::turns::need_of(p.me, p.speaker, &self.duties, g, now) {
                self.turns.plan_need(p.me, p.speaker, now, line.id, kind);
            }
        }
        if let Some(why) = crate::turns::leaving_with_listening(p.me, p.speaker, g, n, listening_lvl) {
            self.turns.plan_leave(p.me, p.speaker, now, line.id, why);
        }
    }

    /// Says the lines of the turns that are due, each through the floor: a resident whose line is in the
    /// way of another's waits for it, and none talks while another is saying a line (packet OC).
    fn turn_lines(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
        use crate::turns::Kind;
        let mut out = Vec::new();
        self.turns.tidy(now);
        for mut it in self.turns.take_due(now) {
            if let Some(until) = self.line_in_the_way(it.me, now, gm) {
                self.turns.put_back(it, until.max(now.plus(1)));
                continue;
            }
            // A resident busy with a reply of its own says nothing else first.
            if it.kind != Kind::Woken && self.pending.iter().any(|p| p.me == it.me) {
                self.turns.put_back(it, now.plus(2));
                continue;
            }
            let (me_at, to_at, asleep, resident) = {
                let g = gm.ground();
                (
                    g.stands.iter().find(|s| s.who == it.me).copied(),
                    g.stands.iter().find(|s| s.who == it.to).copied(),
                    reply::asleep(&g, it.me),
                    g.resident(it.me),
                )
            };
            let (Some(me_at), Some(to_at)) = (me_at, to_at) else { continue };
            // The other has gone out of hearing: nothing is said into the air.
            if !resident || hearing(&me_at, &to_at, Volume::Say, true).is_none() || hearing(&to_at, &me_at, Volume::Say, true).is_none() {
                continue;
            }
            let ended = self.conv_of(it.me, it.to).is_some_and(|i| self.convs[i].closed);
            if matches!(it.kind, Kind::Leave(_)) {
                let n = self.turns.run_length(it.me, it.to, now);
                let listening = self.engagement_of(it.me, it.to).filter(|_| self.organic.listening);
                let Some(why) = crate::turns::leaving_with_listening(it.me, it.to, &gm.ground(), n, listening) else { continue };
                it.kind = Kind::Leave(why);
            }
            let text = match it.kind {
                Kind::Decline if !asleep && self.turns.walking(it.me, it.to, now) => lingua::english::lead::Response::Later.words(),
                Kind::Parting { thanks } if !asleep && self.turns.walking(it.me, it.to, now) =>
                    lingua::english::lead::parting(thanks).to_owned(),
                Kind::Decline | Kind::Parting { .. } => continue,
                Kind::Woken if asleep && !self.turns.was_woken(it.me, now) => lingua::english::lead::woken().to_string(),
                Kind::Woken => continue,
                _ if asleep || ended => continue,
                Kind::Prompt => lingua::english::lead::prompt().to_string(),
                Kind::Which => crate::turns::WHICH_PRODUCT.to_string(),
                Kind::Undone(what) => crate::turns::undone_text(what).to_string(),
                Kind::Close => lingua::english::lead::closing().to_string(),
                Kind::After => {
                    let (Some(item), Some(qty)) = (it.topic, it.qty) else { continue };
                    if self.turns.shared_stock(it.me, it.to, item, qty, now.day())
                        || crate::turns::stock_count(it.me, item, &gm.ground()) != Some(qty) {
                        continue;
                    }
                    it.text.clone()
                }
                Kind::Return => lingua::english::lead::returned(&it.text, it.topic),
                Kind::Leave(why) => lingua::english::lead::leaving(why).to_string(),
                // Still owed, and still asked about: said only while the duty stands open or the request is open.
                Kind::Remind(id) => {
                    let Some(duty) = self.duties.all().iter().find(|d| d.id == id && d.status == crate::norms::DutyStatus::Open) else { continue };
                    let Some(words) = crate::turns::remind_text(duty, it.me) else { continue };
                    words
                }
                Kind::Check(id) => {
                    let g = gm.ground();
                    let Some(r) = g.requests.iter().find(|r| r.id == id && r.open()) else { continue };
                    let Some(words) = crate::turns::check_text(r, it.to, it.me) else { continue };
                    words
                }
            };
            let id = self.fresh_id();
            let line = Utter { id, speaker: it.me, from: me_at, text, volume: Volume::Say, to: Some(it.to) };
            let plan = crate::turns::plan_of(it.kind);
            let deliveries = {
                let g = gm.ground();
                self.route(line.clone(), now, &g, false, None)
            };
            match it.kind {
                Kind::Woken => self.turns.note_woken(it.me, now),
                Kind::After if deliveries.iter().any(|d| d.listener == it.to && d.reach == Reach::Attentive) => {
                    if let (Some(item), Some(qty)) = (it.topic, it.qty) {
                        self.turns.note_stock(it.me, it.to, item, qty, now.day());
                    }
                }
                Kind::Leave(why) => {
                    self.turns.note_gone(it.me, why);
                    if let Some(i) = self.conv_of(it.me, it.to) {
                        self.convs[i].closed = true;
                        if self.organic.episodes {
                            let cid = self.convs[i].id;
                            self.episodes.left(cid, it.me);
                        }
                    }
                    self.turns.walk_on(it.me, it.to, now.plus(crate::turns::WALKED_FOR), why);
                    self.pending.retain(|p| !(p.me == it.me && p.speaker == it.to));
                }
                _ => {}
            }
            self.count_act(&plan.utt.act);
            out.push((Spoken { utter: line, plan, because: it.because, delivered_parts: Vec::new() }, deliveries));
        }
        out
    }

    /// The moment of the game as a memory notes it.
    fn memory_when(now: GameTime) -> crate::memory::When {
        crate::memory::When { day: now.day() as u32, minute: (now.second_of_day() / 60) as u16 }
    }

    pub(crate) fn remember_witnesses(&mut self, deed: &world::Deed, witnesses: &know::Witnessed, now: GameTime, world: &world::World) {
        use crate::memory::{Ev, Profile};
        use world::About;
        let Some(event) = witnesses.event.filter(|_| self.organic.memory) else { return };
        let when = Self::memory_when(now);
        let profile = |who: PersonId| world.people.get(who.index()).map_or_else(Profile::plain, Profile::of);
        if let Some(gist) = deed.gist() {
            for (who, how) in [(gist.doer(), Ev::Did), (gist.done_to(), Ev::Got)] {
                if let Some(who) = who {
                    self.memory.note_deed(who, event, when, &profile(who), how, deed.message.clone());
                }
            }
        }
        for (&who, seen) in witnesses.seen.iter().zip(&witnesses.took) {
            self.memory.note_deed(who, event, when, &profile(who), Ev::Saw, seen.message().clone());
        }
    }

    /// What the two who talk owe each other, for the answers (`speech/obligations.rs` reads the records).
    fn debts_between(&self, me: PersonId, other: PersonId, now: GameTime, living: Option<&Living>) -> Vec<crate::answers::families::Debt> {
        use crate::answers::families::{Debt, DebtKind, DebtState};
        use obligations::{OwedKind, OwedState};
        let mut debts: Vec<Debt> = self.between(me, other, now, living).into_iter().filter_map(|owed| Some(Debt {
            kind: match owed.kind { OwedKind::Return => DebtKind::Loan, OwedKind::Goods | OwedKind::Coins => DebtKind::Promise },
            what: owed.what,
            by: owed.by,
            to: owed.to,
            due_day: owed.due_day,
            state: match owed.state {
                OwedState::Open => DebtState::Open,
                OwedState::Due => DebtState::Due,
                OwedState::Overdue => DebtState::Overdue,
                OwedState::Kept => DebtState::Kept,
                // Settled and taken off the books: nothing is owed any more.
                OwedState::Broken => return None,
            },
        })).collect();
        // With `norms`, the open duties of a promise to give or bring a thing are owed as well; one with no thing to name, or
        // one the old records hold already, is left out (the answers read `tr.duties` for the rest).
        if self.norms_on() {
            let today = now.day() as u32;
            for d in self.duties.between(me, other) {
                let Some(lingua::mcl::Node::Ev { concept, roles, .. }) = d.content.nodes.first() else { continue };
                if !matches!(lingua::mcl::legend::name_of(*concept), "Give" | "Bring") || d.condition.is_some() {
                    continue;
                }
                let thing = roles.iter().find(|(r, _)| *r == lingua::mcl::Role::Theme)
                    .and_then(|(_, id)| d.content.nodes.get(usize::from(id.0)));
                let Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept: what, .. })) = thing else { continue };
                if lingua::concepts::from_mcl(*what).is_none() {
                    continue;
                }
                let debt = Debt {
                    kind: DebtKind::Promise,
                    what: Some(*what),
                    by: d.debtor,
                    to: d.creditor,
                    due_day: d.due_day.unwrap_or(today),
                    state: if d.due_day.is_some_and(|due| due <= today) { DebtState::Due } else { DebtState::Open },
                };
                if !debts.iter().any(|x| x.kind == debt.kind && x.what == debt.what && x.by == debt.by && x.to == debt.to) {
                    debts.push(debt);
                }
            }
        }
        debts
    }

    /// What residents did with their own hands in the day's pass: what they made, the wood they cut, what they ate.
    /// The town's books hold such rows for everybody; a resident remembers only its own.
    pub(crate) fn remember_work(&mut self, rows: &[crate::ledger::Entry], now: GameTime, world: &world::World) {
        use crate::ledger::Entry;
        use world::things::Kind;
        if !self.organic.memory {
            return;
        }
        let mut sums: std::collections::BTreeMap<(PersonId, &'static str, Kind), u16> = std::collections::BTreeMap::new();
        let mut add = |who: PersonId, verb: &'static str, kind: Kind, qty: u16| {
            let n = sums.entry((who, verb, kind)).or_default();
            *n = n.saturating_add(qty);
        };
        for row in rows {
            match row {
                Entry::Made { by, outputs, .. } => outputs.iter().for_each(|&(kind, qty)| add(*by, "Make", kind, qty)),
                Entry::Felled { by, wood, .. } => add(*by, "Cut", Kind::Wood, *wood),
                Entry::Eaten { by, kind, qty } => add(*by, "Eat", *kind, *qty),
                _ => {}
            }
        }
        let when = Self::memory_when(now);
        for ((who, verb, kind), qty) in sums {
            let (Some(person), Some(item)) = (world.people.get(who.index()), reply::concept_of(kind)) else { continue };
            let name = lingua::mcl::legend::name_of(item.mcl());
            self.memory.note_work(who, verb, name, qty, when, &crate::memory::Profile::of(person));
        }
    }

    /// A sale into the memory of both sides (a visitor has the plain profile).
    #[allow(clippy::too_many_arguments)]
    fn remember_sale(&mut self, seller: PersonId, buyer: PersonId, item: &str, qty: u16, coins: u32, now: GameTime, world: &world::World) {
        let when = Self::memory_when(now);
        for (holder, other, sold) in [(seller, buyer, true), (buyer, seller, false)] {
            let profile = world.people.get(holder.index()).map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
            if let Some(m) = crate::memory::trade(holder, other, sold, item, qty, coins, when, &profile) {
                self.memory.note(holder, m);
            }
        }
    }

    /// A line answered: the resident's talk with the speaker, and the line it heard as the reader made a message of it.
    fn remember_talk(&mut self, p: &Pending, now: GameTime, world: &world::World) -> [Option<u64>; 2] {
        let Some(person) = world.people.get(p.me.index()) else { return [None; 2] };
        let profile = crate::memory::Profile::of(person);
        let when = Self::memory_when(now);
        let heard = p.heard.readings.first().filter(|_| p.understood).map(|r| lingua::english::speech::heard(r).0);
        let topic = heard.as_ref().and_then(crate::memory::topic_of);
        if let Some(m) = crate::memory::talk(p.me, p.speaker, topic, when, &profile) {
            self.memory.note(p.me, m);
        }
        // A question about the memory is not itself something to be remembered and asked about again.
        let earlier = p.before.question.as_deref().and_then(|(a, _)| a.readings.first())
            .map(|r| lingua::english::speech::heard(r).0);
        let mut questions = [None; 2];
        for (i, message) in [earlier, heard].into_iter().enumerate() {
            let Some(message) = message.filter(|m| p.report == Report::None &&
                !crate::answers::recall::asks(world, p.me, p.speaker, m) && p.dialogue != reply::Dialogue::UnresolvedRecall)
                else { continue };
            let clarity = self.engagement_of(p.me, p.speaker).unwrap_or(100);
            if let Some(m) = crate::memory::heard(p.me, p.speaker, &message, clarity, when, &profile) {
                questions[i] = matches!(m.msg.act, lingua::mcl::Act::AskIf | lingua::mcl::Act::AskWh | lingua::mcl::Act::Request).then_some(m.fp);
                self.memory.note(p.me, m);
            }
        }
        questions
    }

    /// Each awake resident notes everyone else in sight, once a game minute: in the same place, or both outdoors within
    /// the resident's sight. A record is one per person, place and day; `n` counts arrivals into sight.
    fn remember_sights(&mut self, now: GameTime, gm: &GroundMut) {
        if !self.memory.begin_pass(now.0 / 60) {
            return;
        }
        self.impressions.expire(now);
        let world = gm.sim.world();
        let bodies = gm.sim.bodies();
        let when = Self::memory_when(now);
        for a in gm.stands.iter().filter(|s| s.who.index() < bodies.len()) {
            if bodies[a.who.index()].activity == world::Activity::Sleep {
                continue;
            }
            let Some(person) = world.people.get(a.who.index()) else { continue };
            let profile = crate::memory::Profile::of(person);
            for b in gm.stands.iter().filter(|b| b.who != a.who) {
                let distance = (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs());
                let near = match (a.place, b.place) {
                    (Some(x), Some(y)) => x == y,
                    (None, None) => distance <= i32::from(profile.sight_tiles),
                    _ => false,
                };
                if !near {
                    continue;
                }
                let arrival = self.memory.saw(a.who, b.who);
                if let Some(m) = crate::memory::sight(a.who, b.who, b.place, distance, arrival, when, &profile) {
                    self.memory.note(a.who, m);
                }
            }
        }
        self.memory.end_pass();
    }

    /// A gift: the receiver, a resident, reads it by its own view of the giver: warmth by taste, or
    /// suspicion when the giver may want something. The effects are applied at the next look.
    fn read_gift(&mut self, receiver: PersonId, giver: PersonId, kind: world::things::Kind, qty: u32, thing: ThingId, gm: &GroundMut) {
        use overmind::{kind_of, GiftContext, TasteKind};
        if !self.tastes.enabled() || receiver.index() >= gm.sim.bodies().len() {
            return;
        }
        let now = gm.sim.now();
        let role = gm.sim.world().person(receiver).work.0;
        let rel = gm.soc.minds.relation(receiver, giver);
        let mut relation = overmind::affect::Relation::stranger();
        relation.trust = kernel::Fx(i32::from(rel.trust) * 65536 / 100);
        relation.liking = kernel::Fx(i32::from(rel.liking) * 65536 / 100);
        let ctx = GiftContext {
            event: u64::from(thing.0) << 32 | self.next_id,
            day: now.day() as u32,
            relation,
            pending_request: self.motives.open_request(giver, receiver, now),
            recent_refusal: self.motives.recent_refusal(giver, receiver, now),
            size: qty.min(255) as u8,
            usual: 3,
        };
        // A thing with no taste of its own is read against a kind the receiver has no feeling for.
        let taste = reply::item_of(kind).and_then(kind_of).unwrap_or_else(|| {
            const ALL: [TasteKind; 8] = [TasteKind::Sweets, TasteKind::Ale, TasteKind::Bread, TasteKind::Meat, TasteKind::Tonic, TasteKind::Flowers, TasteKind::Gossip, TasteKind::Praise];
            ALL.into_iter().find(|&k| self.tastes.valence(receiver, role, k) == 0).unwrap_or(TasteKind::Praise)
        });
        let a = self.tastes.receive_gift(receiver, role, taste, &ctx);
        let pct = |f: kernel::Fx| (i64::from(f.0) * 100 / 65536) as i32;
        let (liking, suspicion) = (pct(a.liking_delta), pct(a.suspicion_delta));
        if liking != 0 || suspicion != 0 {
            self.motives.note_gift(receiver, giver, liking, suspicion, now);
        }
    }

    /// Loans and promises whose day has passed are settled.
    fn settle_days(&mut self, now: GameTime, gm: &mut GroundMut) {
        let today = now.day() as u32;
        for l in std::mem::take(&mut self.loans) {
            if l.due_day >= today {
                self.loans.push(l);
                continue;
            }
            let thing = gm.living.as_deref().and_then(|v| v.things.get(l.thing));
            let back = thing.is_some_and(|t| t.at == At::Held(l.lender));
            if back {
                self.counters.loans_returned += 1;
            } else {
                self.counters.loans_overdue += 1;
            }
            if self.mode == SpeechMode::Organic {
                self.motives.note_kept(l.lender, l.borrower, back);
                self.appraise_outcome(l.lender, l.borrower, Some(l.item), back, now, gm);
            }
            // The lender sees whether the thing came back: that is theirs to learn from.
            if let (Some(m), Some(d)) = (gm.minds.as_deref_mut(), l.decision) {
                let value = if back { kernel::Fx::ONE } else { -kernel::Fx::ONE };
                let id = crate::minds::outcome_id(crate::minds::LOAN_RESULT | u64::from(l.thing.0) << 8, l.lender, l.borrower, l.due_day);
                m.observe(l.lender, d, id, value, today);
            }
        }
        for p in std::mem::take(&mut self.promised) {
            if p.due_day >= today {
                self.promised.push(p);
                continue;
            }
            let kept = p.fulfilled(gm.living.as_deref());
            if kept {
                self.counters.promises_kept += 1;
            } else {
                self.counters.promises_broken += 1;
            }
            if self.mode == SpeechMode::Organic {
                self.motives.note_kept(p.me, p.speaker, kept);
                self.appraise_outcome(p.me, p.speaker, p.specific(), kept, now, gm);
            }
            // Only the one the goods were promised to sees whether they came.
            if let (Some(m), Some(d)) = (gm.minds.as_deref_mut(), p.decision) {
                let value = if kept { kernel::Fx::ONE } else { -kernel::Fx::ONE };
                let id = crate::minds::outcome_id(crate::minds::PROMISE_RESULT, p.me, p.speaker, p.due_day);
                m.observe(p.me, d, id, value, today);
            }
        }
    }

    /// Who pledged to which project in talk.
    pub fn supports(&self) -> &[(u32, PersonId)] {
        &self.supports
    }

    /// Feeds everything the chat holds into a hash.
    pub fn hash_into(&self, h: &mut Hash64) {
        self.hash_with_vocab(h, false);
    }

    pub(super) fn hash_with_vocab(&self, h: &mut Hash64, before_steal: bool) {
        // Only the consumed keys affect future execution.
        for &(line, actor, addressee) in self.receipts.keys() {
            h.u8(0xd1).u64(line).u32(actor).u32(addressee);
        }
        h.u64(self.next_id).u32(self.next_conv).u64(self.convs.len() as u64);
        for c in &self.convs {
            h.u32(c.id).u64(c.last_at.0).u8(c.closed as u8);
            c.ctx.digest(h);
            for m in &c.members {
                h.u32(m.who.0).u8(m.engagement).u64(m.last.0);
            }
            for n in &c.newest {
                h.u32(n.0 .0).u64(n.1);
            }
            for r in &c.refs {
                h.u32(r.id).u16(r.concept as u16);
            }
            if let Some(q) = &c.quote {
                h.u8(1).u32(q.thing.0).u16(q.qty).u32(q.coins);
            }
            for q in &c.open {
                h.u8(2).u32(q.thing.0).u16(q.qty).u32(q.coins);
            }
            for &(by, to, topic) in &c.locations {
                h.u8(0x6C).u32(by.0).u32(to.0).u32(topic.place().0);
            }
            if self.organic.memory {
                h.u8(0x53).u64(c.started.0);
                if let Some(e) = &c.exchange {
                    h.u8(0x57).u32(e.by.0).u32(e.to.0).u8(e.latest as u8)
                        .u64(e.question).u8(e.in_focus as u8);
                    if let Some(answer) = &e.answer { h.bytes(&answer.to_bytes()); }
                    h.bytes(e.words.as_bytes());
                    if let Some((fp, line)) = &e.pair { h.u8(0x66).u64(*fp).bytes(line.as_bytes()); }
                }
            }
            if let Some((pred, message)) = &c.follow_topic {
                h.u8(0x63).u16(*pred as u16).bytes(&message.to_bytes());
            }
            if let Some(asked) = &c.asked {
                h.u8(0x68).u64(asked.fingerprint());
            }
            if c.anchor != interpret::Anchor::None {
                h.u8(0x61).bytes(format!("{:?}", c.anchor).as_bytes());
            }
            if let Some(s) = &c.story {
                h.u8(0x6B).u64(s.day).u64(s.at.0).u8(s.aside as u8).u64(s.told.len() as u64);
                for source in s.told.iter().chain(&s.recent) { h.u64(*source); }
            }
            if let Some((by, to, source)) = c.dispute {
                h.u8(0x70).u32(by.0).u32(to.0).u64(source);
            }
            if let Some(s) = &c.suspended {
                h.u8(0x6A).bytes(format!("{:?}", s.anchor).as_bytes()).u64(s.at.0).u8(s.asides);
            }
            if let Some(q) = &c.claim {
                h.u8(0x65).u32(q.by.0).u32(q.to.0).u8(q.lied as u8).u8(q.interrupted as u8).u8(q.reminded as u8);
                if let Some(m) = &q.proposition { h.u8(0x67).u64(m.fingerprint()); }
                if let Some(fp) = q.question { h.u8(0x66).u64(fp); }
            }
            for id in &c.reports { h.u8(0x64).u64(*id); }
            if let Some(q) = &c.clarification {
                h.u8(0x54).u32(q.player.0).u32(q.listener.0).bytes(q.original.as_bytes());
                match &q.trouble.kind {
                    Gap::Open { slot, .. } => { h.u8(*slot as u8); }
                    Gap::Unknown { span, class } => { h.u8(0xff).u64(span.0 as u64).u64(span.1 as u64).bytes(class.as_bytes()); }
                    Gap::Unexpected { .. } => {}
                }
            }
        }
        h.u64(self.pending.len() as u64);
        for p in &self.pending {
            h.u32(p.conv).u32(p.me.0).u32(p.speaker.0).u64(p.because).u64(p.due.0);
            // With the memory of events on, "now" in a question is the moment it was heard; else only the day counts.
            if self.organic.memory || p.heard_at.day() != p.due.day() {
                h.u8(0x48).u64(p.heard_at.0);
            }
            if p.looking {
                h.u8(0x4C);
            }
            if self.organic.memory {
                h.u8(p.understood as u8);
                match p.report {
                    Report::None => { h.u8(0); }
                    Report::Question => { h.u8(1); }
                    Report::Pair { question } => { h.u8(3).u64(question); }
                    Report::Answer { question, explicit_report } => { h.u8(2).u64(question).u8(explicit_report as u8); }
                }
            }
            if p.before.greet { h.u8(0x63); }
            if p.before.denies { h.u8(0x69); }
            if let Some(work) = p.work {
                use crate::answers::frames_q::Work;
                let (kind, node, goods) = match work {
                    Work::Who(n) => (1, n, None),
                    Work::Needs(n) => (2, n, None),
                    Work::TradeNeeds(n, goods) => (3, n, goods),
                    Work::Origin(n) => (4, n, None),
                };
                h.u8(0xd2).u8(kind).u32(u32::from(node)).u32(goods.map_or(u32::MAX, u32::from));
            }
            if p.before.information_only { h.u8(0x65); }
            if let Some(binding) = p.before.binding { h.u8(0x66).u8(binding as u8); }
            if let Some((thing, qty, coins)) = p.before.sale { h.u32(thing.0).u16(qty).u32(coins); }
            if let Some((a, d)) = p.before.question.as_deref() {
                h.u8(0x64).bytes(format!("{d:?}").as_bytes());
                if let Some(r) = a.readings.first() { h.u64(lingua::english::speech::heard(r).0.fingerprint()); }
            }
            for (a, d) in &p.before.extra_questions {
                h.u8(0x67).bytes(format!("{d:?}").as_bytes());
                if let Some(r) = a.readings.first() { h.u64(lingua::english::speech::heard(r).0.fingerprint()); }
            }
            if p.dialogue != reply::Dialogue::Ordinary || p.gap.is_some() {
                h.u8(0x62).bytes(format!("{:?}{:?}", p.dialogue, p.gap).as_bytes());
            }
            if let Some(line) = &p.completed {
                h.u8(0x55).bytes(line.as_bytes());
            }
        }
        for w in &self.watches {
            h.u32(w.me.0).u32(w.speaker.0).u64(w.decision).u64(w.at.0);
        }
        for (id, who, at) in &self.history {
            h.u64(*id).u32(who.0).u64(at.0);
        }
        h.u64(self.vocab.len() as u64);
        for (who, v) in &self.vocab {
            // Only native vocabularies have the appended constant in both lists.
            let (knows, says) = match (v.knows.as_slice(), v.says.as_slice()) {
                ([a @ .., Concept::Steal], [b @ .., Concept::Steal]) if before_steal && self.organic.native_vocab => (a, b),
                lists => lists,
            };
            h.u32(*who).u64(knows.len() as u64).u64(says.len() as u64);
            for c in knows {
                h.u16(*c as u16);
            }
            for c in says {
                h.u16(*c as u16);
            }
            for (c, n) in &v.heard {
                h.u16(*c as u16).u8(*n);
            }
        }
        for l in &self.loans {
            h.u32(l.thing.0).u32(l.lender.0).u32(l.borrower.0).u32(l.due_day);
            h.u16(l.item.0);
            if let Some(d) = l.decision {
                h.u64(d);
            }
        }
        for p in &self.promised {
            h.u32(p.id).u32(p.me.0).u32(p.speaker.0).u32(p.due_day).u64(p.mark as u64);
            h.u16(p.item.0).u8(u8::from(p.delivered));
            if let Some(d) = p.decision {
                h.u64(d);
            }
        }
        self.duties.hash_into(h);
        for (pr, who) in &self.supports {
            h.u32(*pr).u32(who.0);
        }
        let c = &self.counters;
        for n in [
            c.lines, c.replies, c.cancelled, c.sales, c.loans, c.loans_returned, c.loans_overdue, c.promises,
            c.promises_kept, c.promises_broken, c.supports, c.learnt,
        ] {
            h.u32(n);
        }
        if self.mode == SpeechMode::Organic {
            repertoire::hash_all(&self.repertoires, h);
            self.floor.hash_into(h);
            h.u8(0xC5).u64(self.open_greets.len() as u64);
            for g in &self.open_greets {
                h.u32(g.from.0).u32(g.to.map_or(u32::MAX, |p| p.0)).u64(g.at.0).u8(g.v.id);
            }
            for (who, v) in &self.last_item {
                h.u32(*who).u8(v.id);
            }
        }
        if self.organic.idiolect {
            h.u8(0x1D).u64(self.idioms.len() as u64);
            for (who, i) in &self.idioms {
                h.u32(*who).u8(i.opener).u8(i.yes).u8(i.no).u8(i.thanks).u8(i.farewell).u8(i.hedge);
            }
        }
        self.facts.hash_into(h);
        if self.organic.episodes {
            self.episodes.hash_into(h);
        }
        if self.organic.turns {
            self.turns.hash_into(h);
        }
        if self.organic.memory {
            h.u8(0x4D);
            self.memory.hash_into(h);
            self.impressions.hash_into(h);
        }
        if !self.given_names.is_empty() {
            h.u8(0x4E).u64(self.given_names.len() as u64);
            for ((a, b), n) in &self.given_names {
                h.u32(*a).u32(*b);
                for byte in n.bytes() {
                    h.u8(byte);
                }
            }
        }
    }
}

/// Resolves known `Ent::Name` nodes into `Ent::Person` or `Ent::Place` before `Context::ingest_message` (`Organic.focus`).
fn resolve_names_for_focus(
    msg: &mut lingua::mcl::Message,
    listener: PersonId,
    speaker: PersonId,
    spoken_by_resident: bool,
    g: &Ground,
) {
    use lingua::mcl::{Ent, Node};
    let world = g.sim.world();
    let known = crate::hear::met(&world.people, &g.soc.minds, listener);
    for i in 0..msg.nodes.len() {
        let Node::En(Ent::Name(k)) = msg.nodes[i] else {
            continue;
        };
        let Some(name) = msg.names.get(usize::from(k)).cloned() else {
            continue;
        };
        if let Some(pl) = world.places.iter().find(|pl| pl.name.eq_ignore_ascii_case(&name)) {
            msg.nodes[i] = Node::En(Ent::Place(pl.id.0));
            continue;
        }
        let person = if spoken_by_resident {
            world
                .people
                .iter()
                .find(|p| {
                    p.id != listener
                        && p.id != speaker
                        && (p.name.eq_ignore_ascii_case(&name)
                            || p.name
                                .split_whitespace()
                                .next()
                                .is_some_and(|f| f.eq_ignore_ascii_case(&name)))
                })
                .map(|p| p.id)
        } else {
            known(&name).filter(|&pid| pid != listener && pid != speaker)
        };
        if let Some(pid) = person {
            msg.nodes[i] = Node::En(Ent::Person(pid.0));
        }
    }
}

/// A line of a trade: a price or a stock said, a price asked, a price taken or called too much.
fn trade_line(p: &SpeechPlan) -> bool {
    let clause = p.utt.content.is_some();
    match p.utt.act {
        Act::Assert => crate::line::has_pred(p, &[Concept::Cost, Concept::Have]),
        Act::AskWh(lingua::english::Wh::HowMuch) => true,
        Act::Accept => !clause,
        Act::Refuse => crate::line::has_pred(p, &[Concept::Buy]),
        _ => false,
    }
}

fn concepts_of(c: &Content, out: &mut Vec<Concept>) {
    out.push(c.pred);
    for a in [&c.agent, &c.patient, &c.thing, &c.owner, &c.place] {
        if let Arg::Thing { concept, .. } = a {
            out.push(*concept);
        }
    }
    if let Some(r) = &c.reason {
        concepts_of(r, out);
    }
}

/// The price a plan quotes, as an open offer between two.
fn quote_of(plan: &SpeechPlan, me: PersonId, asker: PersonId) -> Option<Quote> {
    let c = plan.utt.content.as_ref()?;
    if plan.utt.act != Act::Assert || c.pred != Concept::Cost || c.neg {
        return None;
    }
    let Arg::Thing { referent: Some(id), .. } = c.thing else { return None };
    Some(Quote { me, asker, thing: ThingId(id), qty: c.qty.unwrap_or(1).min(u32::from(u16::MAX)) as u16, coins: c.coins? })
}

/// `text` with `name` added to its first sentence: "Hello." becomes "Hello, Ada."
fn call_by_name(text: &str, name: &str) -> String {
    match text.find(['.', '!', '?']) {
        Some(at) => format!("{}, {name}{}", &text[..at], &text[at..]),
        None => format!("{text}, {name}"),
    }
}

/// The name before the last stop of the text, for a farewell that closes a turn of several parts.
fn call_by_name_at_end(text: &str, name: &str) -> String {
    let body = text.trim_end();
    match body.rfind(['.', '!', '?']).filter(|&at| at + 1 == body.len()) {
        Some(at) => format!("{}, {name}{}", &body[..at], &body[at..]),
        None => format!("{body}, {name}"),
    }
}

const SHORT_LINES: [&str; 6] = ["I didn't catch that.", "Say that again?", "Sorry?", "Come again?", "I don't follow.", "Hm?"];

/// The short lines when the trouble is named (switch `repair`): the part that was lost is asked for.
const SHORT_LINES_NAMED: [&str; 5] = lingua::english::clarify::SHORT_NAMED;

/// What is said to a line that cannot be read once the question for it was asked: a short line, by a
/// draw keyed by the seed and the line.
fn short_line(seed: u64, line: u64, named: bool) -> String {
    if named {
        return SHORT_LINES_NAMED[draw_below(seed, stream::TALK, line, SHORT_SALT, 0, SHORT_LINES_NAMED.len() as u32) as usize].to_string();
    }
    SHORT_LINES[draw_below(seed, stream::TALK, line, SHORT_SALT, 0, SHORT_LINES.len() as u32) as usize].to_string()
}

const SHORT_SALT: u64 = 0x5348_4F52;

/// Whether one standing at `at` and looking `facing` has `to` in front of them (the same tile counts).
fn faces_toward(facing: sim::Facing, at: &Stand, to: &Stand) -> bool {
    let (dx, dy) = (to.tile.x - at.tile.x, to.tile.y - at.tile.y);
    match facing {
        sim::Facing::Right => dx > 0 || (dx == 0 && dy == 0),
        sim::Facing::Left => dx < 0 || (dx == 0 && dy == 0),
        sim::Facing::Down => dy > 0 || (dx == 0 && dy == 0),
        sim::Facing::Up => dy < 0 || (dx == 0 && dy == 0),
    }
}

/// The name a line gives for its own speaker ("My name is Ada", "I'm Ada", "Call me Ada").
fn given_name(r: Option<&Utterance>) -> Option<String> {
    let r = r.filter(|r| r.act == Act::Assert)?;
    let c = r.content.as_ref().filter(|c| c.pred == Concept::Name && c.owner == Arg::Speaker)?;
    let Arg::Name(n) = &c.thing else { return None };
    let n = n.trim();
    let ok = !n.is_empty() && n.chars().count() <= 24 && n.chars().all(|ch| ch.is_alphabetic() || matches!(ch, '\'' | '-' | ' '));
    ok.then(|| n.to_string())
}

/// The part of the day a greeting or a farewell is worded for.
fn daypart(now: GameTime) -> lingua::english::Daypart {
    use lingua::english::Daypart;
    match (now.0 % GameTime::DAY) / GameTime::HOUR {
        5..=10 => Daypart::Morning,
        11..=16 => Daypart::Day,
        17..=20 => Daypart::Evening,
        _ => Daypart::Night,
    }
}

#[cfg(test)]
mod tests;
