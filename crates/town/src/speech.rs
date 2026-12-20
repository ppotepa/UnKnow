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

mod attention;
mod expect;
mod interpret;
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

#[cfg(test)]
#[test]
fn sale_needs_current_stock_funds_and_consent() {
    for stock in [false, true] {
        for funds in [None, Some(false), Some(true)] {
            for consent in [false, true] {
                assert_eq!(sale_contract(stock, funds, consent), stock && funds == Some(true) && consent);
            }
        }
    }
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

    /// The game reports whether the terms of a request (`Deed::TakeUp`, `Deed::Accept`) were written. Only a `Queued`
    /// receipt of one of those deeds changes, once; any other id or deed changes nothing and returns false.
    pub(crate) fn settle_terms(&mut self, id: OrderId, written: bool) -> bool {
        let Some(record) = self.receipts.get_mut(&id)
            .filter(|r| r.outcome == DeedOutcome::Queued && matches!(r.deed, Deed::TakeUp { .. } | Deed::Accept { .. })) else { return false };
        let outcome = if written { DeedOutcome::Applied } else { DeedOutcome::Rejected };
        record.outcome = outcome;
        let settled = record.clone();
        if !written {
            self.turns.undone(PersonId(id.1), PersonId(id.2), id.0, crate::turns::Undone::Terms);
        }
        if let Some(lab) = &mut self.lab {
            let mut found = false;
            for t in lab.deeds.iter_mut().filter(|t| (t.trigger, t.actor.0, t.addressee.0) == id && t.outcome == DeedOutcome::Queued) {
                t.outcome = outcome;
                found = true;
            }
            // The trace was read before the consumer reported: the settlement is an entry of its own.
            if !found {
                lab.deeds.push(settled);
            }
        }
        true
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

    /// The game reports what became of a queued gift of meat. Only a `Queued` receipt of a `TakeMeat` changes, once;
    /// a second report, or a report of a line never queued, changes nothing and returns false.
    pub(crate) fn settle_meat(&mut self, id: OrderId, result: Result<(), MeatRefusal>) -> bool {
        let Some(record) = self.receipts.get_mut(&id)
            .filter(|r| r.outcome == DeedOutcome::Queued && matches!(r.deed, Deed::TakeMeat)) else { return false };
        let outcome = if result.is_ok() { DeedOutcome::Applied } else { DeedOutcome::Rejected };
        record.outcome = outcome;
        record.why = result.err();
        let why = record.why;
        let settled = record.clone();
        if outcome == DeedOutcome::Rejected {
            // The resident agreed and thanked; it now says that it did not work (the actor of a gift is the one who takes it).
            self.turns.undone(PersonId(id.1), PersonId(id.2), id.0, crate::turns::Undone::Meat);
        }
        if let Some(lab) = &mut self.lab {
            let mut found = false;
            for t in lab.deeds.iter_mut().filter(|t| (t.trigger, t.actor.0, t.addressee.0) == id && t.outcome == DeedOutcome::Queued) {
                t.outcome = outcome;
                t.why = why;
                found = true;
            }
            if !found {
                lab.deeds.push(settled);
            }
        }
        true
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
        let mut taught: Option<lingua::english::lead::Response> = None;
        let mut told_word: Option<(String, crate::basis::Basis)> = None;
        let mut asking: Option<Guess> = None;
        match self.learn_step(&p, ci, now, gm) {
            Some(Step::Reply(response)) => taught = Some(response),
            Some(Step::Asking(response, guess)) => {
                taught = Some(response);
                asking = Some(guess);
            }
            Some(Step::Told(words, basis)) => told_word = Some((words, basis)),
            Some(Step::Reread(heard, line)) => {
                p.heard = heard;
                p.line = line;
                p.work = None;
                p.completed = None;
                p.understood = true;
                p.gap = None;
                p.dialogue = reply::Dialogue::Ordinary;
            }
            None => {}
        }
        let mut framed = p.work.filter(|_| !p.looking && taught.is_none() && told_word.is_none()
            && self.mode == SpeechMode::Organic && self.organic.worldgraph)
            .and_then(|work| crate::answers::frames_q::plan(work, p.me, &gm.ground(), Register::Plain));
        // With `intent`: a fragment ("Tom") that answers a question of the resident's own goes on as the full message.
        if taught.is_none() && self.mode == SpeechMode::Organic && self.organic.intent && p.dialogue == reply::Dialogue::Ordinary
            && p.speaker.index() >= gm.sim.bodies().len() && !expect::trades(self.convs[ci].anchor)
        {
            if let Some(first) = p.heard.readings.first() {
                let fragment = lingua::english::speech::heard(first).0;
                let confidence = first.confidence;
                // Keep the live queue intact until the listener can use the entire answer.
                let mut proposed = self.convs[ci].opens.clone();
                if let Some(full) = expect::bind(&mut proposed, &fragment, now) {
                    let retained = |plan: &lingua::english::SpeechPlan| {
                        let (back, loss) = lingua::english::speech::said(plan);
                        loss.0.is_empty() && back.canonical() == full.canonical()
                    };
                    if let Some(plan) = lingua::english::speech::plan_of_message(&full, Register::Plain).filter(retained) {
                        self.convs[ci].opens = proposed;
                        p.heard.readings[0] = lingua::english::Reading { utt: plan.utt, confidence, certainty: plan.certainty };
                        p.understood = true;
                        self.turns.answered(p.me, p.speaker);
                    }
                }
            }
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
            let suspicion = if organic { self.motives.suspicion(p.me, p.speaker, now) } else { 0 };
            let again_plan = self.convs[ci].last_said.as_ref().filter(|l| l.0 == p.me).map(|l| l.1.clone());
            let listening = self.organic.listening.then(|| {
                self.convs[ci].members.iter().find(|m| m.who == p.me).map_or(100, |m| m.engagement)
            });
            let debts = self.debts_between(p.me, p.speaker, now, g.living);
            let tr = reply::Trade { guard_sales: self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(p.speaker), organic, infer: organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known: self.known_names.as_deref(), facts: self.facts.of(p.me, p.speaker), again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening, memory: self.organic.memory.then_some(&self.memory), heard: Some(p.heard_at), told: self.convs[ci].story.as_ref().map_or(&[][..], |s| s.told.as_slice()), recent: self.convs[ci].story.as_ref().map_or(&[][..], |s| s.recent.as_slice()), since: self.organic.memory.then_some(self.convs[ci].started), last_question: self.convs[ci].exchange.as_ref().map(|e| e.question), debts: &debts, chain: self.chain.as_deref(), episodes: self.organic.episodes.then_some(&self.episodes), assertion: self.convs[ci].claim.as_ref().filter(|c| c.shared(p.me, p.speaker)).and_then(|c| c.proposition.as_deref()), reports: &self.convs[ci].reports, recalled: None, aside: self.convs[ci].story.as_ref().is_some_and(|s| s.aside), beside: None, modes: self.family_modes, family_trace: family_trace.as_ref(), dispute: self.convs[ci].dispute.filter(|&(by, to, _)| by == p.me && to == p.speaker).map(|(_, _, source)| source), intent: organic && self.organic.intent, canon: organic && self.organic.canon, norms: organic && self.organic.norms, learning: organic && self.organic.learning, basis: organic && self.organic.basis, worldgraph: organic && self.organic.worldgraph, peel: organic && self.organic.peel, trace: stage_trace.as_ref() };
            // Only the reply to the line itself is traced, not the answers owed to its earlier questions.
            let tr_earlier = reply::Trade { trace: None, ..tr };
            // Organic: what cannot be acted on is asked about, never guessed at.
            let mut hush = false;
            let day = now.day() as u32;
            use lingua::plan::{ClarificationStyle, ClarificationWords};
            let language = &*self.language;
            let request = lingua::english::clarify::request;
            let repairing = if organic && p.dialogue == reply::Dialogue::Ordinary { lingua::english::repair(&p.heard, &reply::open_offers(&open, &g2)) } else { None };
            // An unknown word is asked about once for each speaker and day; after that, silence.
            let repairing = repairing.filter(|r| match r {
                lingua::english::Repair::UnknownWord(_) | lingua::english::Repair::ClassWord(_) => {
                    let Some(words) = language.clarify(surface, request(Some(r)), ClarificationStyle::Standard) else {
                        return true;
                    };
                    let key = repertoire::word_key(&words.text);
                    let rep = self.repertoires.entry(p.me.0).or_default();
                    hush = !rep.ask(p.speaker.0, key, day);
                    // With `learning`, the word asked about is kept: a fragment as the next answer teaches it.
                    if !hush && self.organic.learning {
                        if let Some(word) = lingua::english::learn::asked_word(&words.text) {
                            rep.wonder(p.speaker.0, &word, day);
                        }
                    }
                    !hush
                }
                _ => true,
            });
            let repair = if organic && p.dialogue == reply::Dialogue::Ordinary && self.organic.repair && !hush {
                // Packet OF: the trouble is named (answers/fallback.rs).
                let have = p.heard.readings.first().is_some_and(|r| {
                    matches!(r.utt.act, Act::AskIf | Act::Request) && r.utt.content.as_ref().is_some_and(|c| matches!(c.pred, Concept::Have | Concept::Sell | Concept::Buy))
                });
                let gap = request(repairing.as_ref());
                let style = if have && language.unmodelled_goods(surface, gap) {
                    ClarificationStyle::NoStock
                } else {
                    ClarificationStyle::NameGap { variant: g.sim.world().params.seed ^ p.because }
                };
                language.clarify(surface, gap, style)
            } else if organic {
                language.clarify(surface, request(repairing.as_ref()), ClarificationStyle::Standard)
            } else {
                None
            };
            // A line cut short is asked about by its open slot ("Where is what?", docs/lingua.md 20.7); where the trouble
            // is less sure, the question waits for a reply that would be a bare "Sorry, what do you mean?".
            let from_player = p.speaker.index() >= g.sim.bodies().len();
            let mut repair = repair;
            if organic && self.organic.grammar && from_player && !hush && !p.looking && p.completed.is_none() {
                if let Some(t) = p.gap.clone() {
                    if let Some(words) = &repair {
                        // The older reader can ask about the same unknown argument first.
                        // A stock denial ("I don't have ...") leaves no question open.
                        if let (Some(lingua::english::Repair::UnknownWord(span)), Gap::Unknown { span: missing, .. }) = (&repairing, &t.kind) {
                            if span == missing && words.asks {
                                gap = Some(t);
                            }
                        }
                    } else if let Some(question) = graph::verdict::question(&t, surface) {
                        if t.certain {
                            repair = Some(ClarificationWords { text: question, clause: true, asks: true });
                            gap = Some(t);
                        } else {
                            vague = Some((question, t));
                        }
                    }
                }
            }
            let clarify = |content: bool| if content { Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).plan() } else { Say::bare(Act::Clarify).plan() };
            let seed = g.sim.world().params.seed;
            // Both questions were bound before the line entered memory.
            // Decide against today's ground, and never perform a deed
            // from a subordinate part of a coordinated question.
            let earlier = p.before.question.as_deref().into_iter().chain(&p.before.extra_questions)
                .filter(|_| repair.is_none() && !hush && !p.looking && taught.is_none() && told_word.is_none() && framed.is_none())
                .filter_map(|(a, d)| reply::respond_to(*d, p.me, a, &mut ctx.clone(), &g2, now, p.bias, &tr_earlier))
                .collect::<Vec<_>>();
            let planned: Option<reply::Turn> = match repair {
                // A word taught, or a guess about a new form asked about: a fixed answer, whatever else was unclear.
                _ if taught.is_some() => {
                    let response = taught.take()?;
                    let plan = response.plan(Register::Plain);
                    said = Some(response.words());
                    Some(reply::Turn::of(vec![plan], 0, None, 0))
                }
                // A word taught, asked about: what the player told, said as a statement resting on the one who told it.
                _ if told_word.is_some() => {
                    let (words, basis) = told_word.take()?;
                    said = Some(words);
                    Some(reply::Turn::of(vec![Say::bare(Act::Assert).plan()], 0, None, 0).with_basis(basis))
                }
                // A question about work the reader could not read, answered from the frames of the graph: a message, worded as any plan.
                _ if framed.is_some() => {
                    let (plan, basis) = framed.take()?;
                    Some(reply::Turn::of(vec![plan], 0, None, 0).with_basis(basis))
                }
                Some(words) => {
                    said = Some(words.text);
                    Some(reply::Turn::of(vec![clarify(words.clause)], 0, None, 0))
                }
                // The word was asked about already today: never silence, a short line that asks again.
                None if hush => {
                    said = Some(short_line(seed, p.because, self.organic.repair));
                    Some(reply::Turn::of(vec![clarify(false)], 0, None, 0))
                }
                None if p.looking => Some(reply::Turn::of(vec![looking_plan()], 0, None, 0)),
                None => reply::respond_to(p.dialogue, p.me, &p.heard, &mut ctx, &g2, now, p.bias, &tr)
                    .map(|t| if tr.basis { crate::answers::news::grounded(t, p.me, p.speaker, &g2, now) } else { t }),
            };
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
        let mut receipt = None;
        if let Some(deed) = turn.deed() {
            let std::collections::btree_map::Entry::Vacant(slot) = self.receipts.entry(key) else { return None };
            slot.insert(DeedTrace { trigger: p.because, actor: p.me, addressee: p.speaker,
                deed: deed.clone(), outcome: DeedOutcome::Suppressed, why: None, understood: None });
            receipt = Some(key);
        }
        let ambiguous_action = turn.deed().is_some_and(|d| p.before.information_only
            || p.before.binding.is_some_and(|binding| !binding.permits(d, p.before.sale)))
            || earlier.iter().any(|part| part.deed().is_some() || part.recalled.is_some());
        if ambiguous_action {
            turn = reply::Turn::of(vec![Say::bare(Act::Clarify).plan()], 0, None, turn.latency);
        }
        // Check the binding again at delivery. The language can quote a
        // past act, but cannot reissue the deed or the offer it contained.
        let mut quoted_pair = None;
        if let Report::Answer { question, .. } | Report::Pair { question } = p.report {
            let e = self.convs[ci].exchange.as_ref().filter(|e|
                e.by == p.me && e.to == p.speaker && e.question == question);
            let quote = e.and_then(|e| {
                if let Some((first, original)) = &e.pair {
                    let records = self.memory.of(p.me);
                    if ![*first, question].iter().all(|fp| records.iter().any(|r| r.fp == *fp)) { return None; }
                    if matches!(p.report, Report::Pair { .. }) {
                        quoted_pair = Some(question);
                        return Some((Say::bare(Act::Assert).plan(), format!("You asked, \"{original}\"")));
                    }
                }
                if !matches!(p.report, Report::Answer { .. }) { return None; }
                let plan = e.answer.as_ref().and_then(lingua::english::lead::report_plan)
                    .or_else(|| e.pair.as_ref().map(|_| Say::bare(Act::Assert).plan()))?;
                Some((plan, lingua::english::lead::reported_answer(&e.words)))
            });
            let (report, words) = match quote {
                Some(quote) => quote,
                None => (Say::bare(Act::Assert).certainty(lingua::english::Certainty::DontKnow).plan(),
                    lingua::english::lead::Response::NoRecord.words()),
            };
            let print = turn.print;
            turn = reply::Turn::of(vec![report], 0, None, turn.latency);
            turn.print = print;
            said = Some(words);
        }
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
        let mut sold = None;
        if let Some(d) = &deed {
            let authorized = match d {
                Deed::Gift { thing, qty } => {
                    p.understood && p.me != p.speaker && *qty > 0 &&
                    reply::in_stock(&gm.ground(), p.me, *thing, *qty) &&
                    p.heard.readings.first().is_some_and(|r| r.utt.act == Act::Request &&
                        r.utt.content.as_ref().is_some_and(|c| !c.neg && c.link.is_none() &&
                            c.pred == Concept::Bring && c.patient == Arg::Speaker))
                }
                Deed::Sell { thing, qty, coins } => {
                    let stock = reply::in_stock(&gm.ground(), p.me, *thing, *qty);
                    let funds = gm.living.as_deref().map(|l|
                        l.ledger.coins(crate::ledger::Account::Person(p.speaker)) >= *coins);
                    let consent = p.understood && p.me != p.speaker && p.heard.readings.first().is_some_and(|r| {
                        let c = r.utt.content.as_ref();
                        if c.is_some_and(|c| c.neg || c.link.is_some()) { return false; }
                        match r.utt.act {
                            Act::Accept => true,
                            Act::Promise => c.is_some_and(|c| c.agent == Arg::Speaker &&
                                (c.pred == Concept::Take || c.pred == Concept::Give && c.coins == Some(*coins))),
                            Act::Propose => c.is_some_and(|c| c.pred == Concept::Pay && c.coins == Some(*coins)),
                            _ => false,
                        }
                    });
                    sale_contract(stock, funds, consent)
                }
                _ => true,
            };
            let applied = authorized && self.apply(d, p.me, p.speaker, key, gm);
            if let Some(record) = self.receipts.get_mut(&key) {
                // A gift of meat is only queued here: the game settles it (`Chat::settle_meat`).
                record.outcome = match (applied, d) {
                    (false, _) => DeedOutcome::Rejected,
                    (true, Deed::TakeMeat | Deed::TakeUp { .. } | Deed::Accept { .. }) => DeedOutcome::Queued,
                    (true, _) => DeedOutcome::Applied,
                };
            }
            if applied {
                if let Deed::Sell { thing, .. } | Deed::Gift { thing, .. } = d {
                    sold = Some(*thing);
                }
                // A promise binds: the line the speaker said becomes a duty (`norms.rs`).
                if matches!(d, Deed::Promise { .. }) && self.norms_on() {
                    let said = p.heard.readings.first().filter(|_| p.understood).map(|r| lingua::english::speech::heard(r).0);
                    if let Some(said) = said {
                        self.duties.promised(p.speaker, p.me, &said, now);
                    }
                }
            } else {
                plan = Say::bare(Act::Apologize).register(plan.register).certainty(plan.certainty).plan();
                parts = vec![reply::ReplyPart::main(apology(&plan, parts.get(main).map(|part| &part.said)))];
            }
        }
        let mut cx = {
            let g = gm.ground();
            self.lang(p.me, p.speaker, &g)
        };
        cx.speaker_name = gm.ground().name(p.me);
        cx.addressee_name = gm
            .ground()
            .name(p.speaker)
            .filter(|_| self.nameable(p.speaker))
            .or_else(|| self.given_name(p.me, p.speaker).map(str::to_string));
        let (mut var, mut lv) = self.vary(p.me, &plan);
        // A greeting that is a part of a longer turn is worded by its own variant.
        if plan.utt.act != Act::Greet {
            if let Some(gp) = parts.iter().map(|part| &part.said.plan).find(|plan| plan.utt.act == Act::Greet) {
                let (v2, lv2) = self.vary(p.me, gp);
                var.greeting = v2.greeting;
                lv.greeting = lv2.greeting;
            }
        }
        let at = main.min(parts.len() - 1);
        // How the speaker says it (packet 4S10): a rattled or low speaker says the same message
        // shortly or broken. The message, the plan and the deed are not touched; the whole manner
        // (a calm speaker, or the affect model off) leaves the text exactly as it was.
        if self.mode == SpeechMode::Organic && said.is_none() && parts.len() == 1 {
            let manner = reply::Mood::of(p.me, &gm.ground()).manner(plan.register);
            let mut part = parts.pop().expect("single reply part");
            part.said = part.said.in_manner(manner);
            parts.push(part);
        }
        let sources: Vec<_> = parts.iter().map(|part| {
            let usual = part.said.wording_source();
            if said.is_some() || part.response.is_some() { answer::Via::Text } else { usual }
        }).collect();
        let kept_parts: Vec<crate::said_record::Part> = if self.keep_said {
            parts.iter().zip(&sources).filter_map(|(part, &source)| crate::said_record::Part::of(&part.said, source)).collect()
        } else {
            Vec::new()
        };
        let counted = if said.is_some() { vec![answer::Via::Text] } else { sources };
        // A typed Response supplies its own wording. That is still the
        // answer to this question, unlike an improvised repair or report.
        let repaired = said.is_some() && !worded;
        let plain = parts.len() == 1 && !repaired;
        let report = parts.get(at).map(|part| &part.said).filter(|answer| {
            said.is_some() && answer.lost.is_empty() && matches!(p.report, Report::Answer { .. })
        }).and_then(|answer| {
            match &answer.op {
                lingua::mcl::Operation::Say { message, manner, .. } if message.act == lingua::mcl::Act::Report =>
                    Some((message, *manner)),
                _ => None,
            }
        });
        let output = if let Some(text) = said {
            let native = parts.get(at).filter(|part| {
                part.response.as_ref().is_some_and(|response| response.complete) && part.said.lost.is_empty()
            }).and_then(|part| match &part.said.op {
                lingua::mcl::Operation::Say { message, manner, .. } => Some((message, *manner)),
                _ => None,
            });
            let text = report.or(native).and_then(|(message, manner)| wording::contextual_words(&*self.language, message, manner))
                .unwrap_or(text);
            // A typed price check states the amount of the active lot.
            let price = if revises_price { quote_of(&plan, p.me, p.speaker) } else { None };
            let parts = if text.trim().is_empty() {
                Vec::new()
            } else {
                vec![wording::WordedPart { id: at, complete: price.is_some() || explicit_complete, price }]
            };
            wording::Wording { text, parts }
        } else {
            let limit = if joined || worded {
                parts.len()
            } else {
                reply::PLAN_CAP
            };
            let prepared = parts.iter().take(limit).enumerate().map(|(id, part)| {
                let answer = &part.said;
                let native = Some(answer).filter(|answer| answer.lost.is_empty()).and_then(|answer| {
                    let lingua::mcl::Operation::Say { message, manner, .. } = &answer.op else { return None };
                    Some((
                        message,
                        lingua::mcl::Manner { register: manner.register, ..lingua::english::manner::WHOLE },
                    ))
                });
                wording::Part {
                    id,
                    plan: &answer.plan,
                    words: part.response.as_ref().map(|response| (response.text.as_str(), response.complete)),
                    can_quote: joined || id == main || parts.len() == 1,
                    native,
                    link: part.link,
                }
            });
            let mannered = if parts.len() == 1 {
                parts[0].said.mannered()
            } else {
                None
            };
            let language = lingua::english::port::English::new(&cx).with_variation(var);
            wording::realise(prepared, &*self.language, &language, &cx, var, (p.me, p.speaker), mannered)
        };
        let wording::Wording { mut text, parts: worded_parts } = output;
        // A name the player gave is used when a turn opens or closes with a greeting or a farewell.
        if let Some(name) = self.given_name(p.me, p.speaker) {
            let opens = matches!(parts[0].said.plan.utt.act, Act::Greet | Act::Farewell);
            let closes = parts.last().is_some_and(|x| x.said.plan.utt.act == Act::Farewell);
            if !text.contains(name) {
                if opens {
                    text = call_by_name(&text, name);
                } else if closes {
                    text = call_by_name_at_end(&text, name);
                }
            }
        }
        if let (Some(lab), Some(mut done)) = (self.lab.as_mut(), stages.take()) {
            done.push("text", text.clone());
            lab.trace = Some(done);
        }
        let mut episode = None;
        if self.organic.episodes && !text.trim().is_empty() {
            // The resident remembers this talk, and words the line as one who remembers the last.
            self.settle_episodes(now);
            let (mut mentions, haggled, closed) = (self.convs[ci].mentions.clone(), self.convs[ci].haggled, self.convs[ci].closed);
            lingua::english::reference::note(&mut mentions, &plan.utt);
            let heard = p.heard.readings.first().map(|r| &r.utt);
            let open_promise = self.promised.iter().any(|x| x.me == p.me && x.speaker == p.speaker && !x.fulfilled(gm.living.as_deref()));
            let direct = plain && recalled.is_none() && p.report == Report::None && deed.is_none();
            let reply = (direct && !gm.ground().resident(p.speaker)
                && matches!(plan.utt.act, Act::Assert | Act::Refuse) && (plan.utt.content.is_some() || worded)
                && !heard.is_some_and(|u| crate::answers::talk::asks(u.act, u.content.as_ref())))
                .then(|| {
                    let mut h = Hash64::new();
                    if let Some(question) = p.heard.readings.first().filter(|r| matches!(r.utt.act, Act::AskIf | Act::AskWh(_))) {
                        let meaning = lingua::english::speech::heard(question).0;
                        if matches!(meaning.nodes.first(), Some(lingua::mcl::Node::Ev { roles, .. })
                            if roles.iter().any(|(role, _)| *role == lingua::mcl::Role::Place)) {
                            h.bytes(&meaning.to_bytes());
                        }
                    }
                    h.bytes(&lingua::english::speech::said(&plan).0.to_bytes()).bytes(text.as_bytes());
                    h.finish()
                });
            let (worded, pending) = self.episodes.word(crate::episodes::Turn {
                conv: p.conv,
                me: p.me,
                other: p.speaker,
                now,
                place: from.place,
                seed: gm.ground().sim.world().params.seed,
                intent: self.organic.intent,
                line: &p.line,
                heard: heard.map(|u| u.act),
                heard_promise: heard.and_then(crate::episodes::promise_in),
                said: plan.utt.act,
                said_promise: crate::episodes::promise_in(&plan.utt),
                plain: direct,
                mentions,
                closed,
                haggled,
                open_promise,
                // asked "again" (docs/lingua.md 22.18): the asker says themself that they asked before, so nobody reminds them of it
                corrected: p.before.denies || p.heard.marks.iter().any(|m| m.kind == lingua::english::peel::Kind::Again),
                name: cx.addressee_name.as_deref(),
                key: self.organic.memory.then(|| p.heard.readings.first().and_then(|r| crate::episodes::meaning_key(&lingua::english::speech::heard(r).0))).flatten(),
                reply,
                text,
            });
            text = worded;
            episode = Some(pending);
        }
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
        let mut delivered_greeting = None;
        if p.before.greet && !repaired && !text.trim().is_empty() {
            let greeting = Say::bare(Act::Greet).register(plan.register).plan();
            let (meaning, _) = lingua::english::speech::said(&greeting);
            let manner = lingua::mcl::Manner {
                register: crate::answer::manner_register(greeting.register),
                ..lingua::english::manner::WHOLE
            };
            let part = wording::Part { id: 0, plan: &greeting, words: None, can_quote: false, native: Some((&meaning, manner)), link: lingua::plan::Link::First };
            let compatible = lingua::english::port::English::new(&cx).with_variation(var);
            let prefix = wording::realise([part], &*self.language, &compatible, &cx, var, (p.me, p.speaker), None);
            if !prefix.text.is_empty() {
                text = format!("{} {text}", prefix.text);
                if prefix.parts.iter().any(|part| part.complete) {
                    delivered_greeting = Some((parts.len(), meaning));
                }
            }
        }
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
        let conv = &mut self.convs[ci];
        conv.last_at = now;
        if self.mode == SpeechMode::Organic {
            // A question keeps prices open. An explicit withdrawal ends
            // negotiations between this pair, including in the episode.
            if matches!(p.dialogue, reply::Dialogue::Payment(lingua::english::dialogue::Payment::Withdraw) | reply::Dialogue::DeclineItem(_)) {
                conv.open.retain(|q| {
                    if q.me != p.me || q.asker != p.speaker { return true; }
                    match p.dialogue {
                        reply::Dialogue::DeclineItem(item) => gm.living.as_deref().and_then(|l| l.things.get(q.thing))
                            .is_some_and(|t| Some(t.kind) != reply::kind_of(item)),
                        _ => false,
                    }
                });
                conv.quote = conv.open.last().copied();
            }
            if let Some(t) = sold {
                conv.open.retain(|o| o.thing != t);
                conv.quote = conv.open.last().copied();
            }
        }
        if matches!(deed, Some(Deed::Leave)) {
            conv.closed = true;
        }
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
        let complete_parts = || worded_parts.iter().filter(|part| fresh && part.complete)
            .map(|part| (part, &parts[part.id].said));
        let complete_main = complete_parts().find(|(part, _)| part.id == at).map(|(_, answer)| answer);
        let visible_main = worded_parts.iter().any(|part| part.id == at);
        let complete_plans = || complete_parts().map(|(_, answer)| answer.plan.clone()).collect::<Vec<_>>();
        let main_meaning = || {
            let lingua::mcl::Operation::Say { message, .. } = &complete_main?.op else { return None };
            Some(message.clone())
        };
        // What the resident said, and what it decided and why, is remembered as well (`Organic.basis` with `Organic.memory`):
        // the meaning of each part delivered whole, and the decision of a part that carries its reason.
        if self.organic.basis && self.organic.memory && fresh {
            if let Some(person) = g.sim.world().people.get(p.me.index()) {
                let (profile, when) = (crate::memory::Profile::of(person), Self::memory_when(now));
                let mut noted: Vec<crate::memory::Mem> = Vec::new();
                for part in worded_parts.iter().filter(|part| part.complete) {
                    let delivered = &parts[part.id];
                    let lingua::mcl::Operation::Say { message, .. } = &delivered.said.op else { continue };
                    noted.extend(crate::memory::said(p.me, p.speaker, message, when, &profile));
                    noted.extend(delivered.why.as_ref().and_then(|why| crate::memory::decision(p.me, p.speaker, message, why, when, &profile)));
                }
                for record in noted {
                    self.memory.note(p.me, record);
                }
            }
        }
        if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
            if received && visible_main {
                c.last_said = Some((p.me, plan.clone()));
            }
            if received {
                let topic = if !lied && self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent {
                    main_meaning().and_then(|m| g.sim.world().people.get(p.me.index())
                        .and_then(|person| interpret::LocationTopic::delivered(&m, person, now)))
                } else { None };
                c.note_location(p.me, p.speaker, topic);
            }
            if fresh {
                c.ctx.next_turn(p.me);
                for (_, answer) in complete_parts() {
                    let plan = &answer.plan;
                    if self.organic.focus {
                        if let lingua::mcl::Operation::Say { message, .. } = &answer.op {
                            let mut message = message.clone();
                            resolve_names_for_focus(&mut message, p.me, p.speaker, true, &g);
                            c.ctx.ingest_message(&message, p.me);
                        }
                    }
                    lingua::english::reference::note(&mut c.mentions, &plan.utt);
                    c.last = Some(plan.utt.clone());
                    if let Some(content) = &plan.utt.content {
                        for arg in [&content.thing, &content.agent] {
                            if let Arg::Thing { concept, referent: Some(id), .. } = arg {
                                c.ctx.mention(RefKind::Thing(*id));
                                c.refs.retain(|r| r.id != *id);
                                c.refs.push(Referent { id: *id, concept: *concept, person: false, name: None });
                                if c.refs.len() > 6 {
                                    c.refs.remove(0);
                                }
                            }
                        }
                    }
                }
            }
            let fresh_prices = complete_parts().filter_map(|(part, _)| part.price)
                .filter(|q| reply::in_stock(&g, q.me, q.thing, q.qty));
            if self.mode == SpeechMode::Organic {
                for q in fresh_prices {
                    c.open.retain(|o| o.thing != q.thing);
                    c.open.push(q);
                    if c.open.len() > 4 {
                        c.open.remove(0);
                    }
                    c.quote = Some(q);
                }
                if self.organic.episodes {
                    self.episodes.keep_quotes(p.conv, p.me, &c.open);
                }
            } else {
                c.quote = fresh_prices.last();
            }
            if let Some(question) = remembered {
                let answer = if !received || p.report != Report::None || g.resident(p.speaker) || deed.is_some() {
                    None
                } else if plain && plan.utt.content.is_some() && matches!(plan.utt.act, Act::Assert | Act::Refuse) {
                    main_meaning()
                } else if !repaired && !worded && !reminder && parts.len() > 1 {
                    lingua::english::speech::asserted_together(&complete_plans())
                } else { None };
                let pair = first_question.filter(|_| answered_both && received && p.report == Report::None && !g.resident(p.speaker)
                    && !repaired && !reminder && deed.is_none() && parts.len() > 1 && complete_parts().count() == parts.len()
                    && parts.iter().all(|s| matches!(s.said.plan.utt.act, Act::Assert | Act::Refuse | Act::Offer)))
                    .map(|first| (first, p.line.clone()));
                c.exchange = (answer.is_some() || pair.is_some()).then(|| Exchange { by: p.me, to: p.speaker, latest: true, pair,
                    question, answer, words: line.text.clone(), in_focus: false });
            } else if let Some(e) = c.exchange.as_mut() {
                e.latest &= received && matches!(p.report, Report::Answer { explicit_report: false, .. });
            }
        }
        if received {
            if self.mode == SpeechMode::Organic && self.organic.grammar && self.organic.intent && !g.resident(p.speaker) {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    let assertion = p.report == Report::None && plan.utt.act == Act::Assert && (plan.utt.content.is_some() || worded)
                        && !reminder && !matches!(p.dialogue, reply::Dialogue::Challenge { .. } | reply::Dialogue::UnresolvedRecall);
                    c.claim = if assertion {
                        let proposition = if plain {
                            main_meaning()
                        } else if !repaired && !worded {
                            lingua::english::speech::asserted_together(&complete_plans())
                        } else { None };
                        Some(interpret::Claim { by: p.me, to: p.speaker, question: remembered, lied, interrupted: false,
                            reminded: false, proposition: proposition.map(Box::new) })
                    } else {
                        c.claim.take().filter(|last| last.shared(p.me, p.speaker))
                            .and_then(|last| last.after(p.dialogue, recalled_question, c.anchor == interpret::Anchor::Dispute))
                    };
                    let repeated_place = matches!(p.report, Report::Answer { explicit_report: false, .. }) &&
                        matches!(c.anchor, interpret::Anchor::Place { .. });
                    if !repeated_place && visible_main {
                        if let Some(part) = worded_parts.iter().find(|part| fresh && part.complete && part.id == main) {
                            let said = &parts[part.id].said.plan;
                            c.dispute = parts[part.id].source.filter(|_| crate::line::has_pred(said, &[Concept::Quarrel, Concept::Attack]))
                                .map(|source| (p.me, p.speaker, source));
                        }
                        let before = c.anchor;
                        c.anchor = interpret::Anchor::delivered(before, p.dialogue, &plan, lied, loan_ground);
                        let settled = matches!(p.dialogue, reply::Dialogue::DeclineItem(_))
                            || p.understood && p.heard.readings.first().is_some_and(|r| matches!(r.utt.act, Act::Refuse | Act::Farewell));
                        let telling = match p.dialogue {
                            reply::Dialogue::DayAccount(Some(day)) => Some((day, true)),
                            reply::Dialogue::DayMore(day) => Some((day, false)),
                            _ => None,
                        };
                        let mut heard = worded_parts.iter().filter(|part| fresh && part.complete).filter_map(|part| parts[part.id].source);
                        if let Some((day, anew)) = telling {
                            c.story = story::Story::after(c.story.take(), day, heard, anew, now);
                        } else if let Some(story) = c.story.as_mut() {
                            if matches!(p.dialogue, reply::Dialogue::Story(lingua::english::dialogue::Story::Stop)) { c.story = None; }
                            else if matches!(p.dialogue, reply::Dialogue::Story(_) | reply::Dialogue::StoryOf(_)) { story.asked(heard.next(), now); }
                            else { story.aside = true; }
                        }
                        c.suspended = expect::Suspended::after(c.suspended, before, c.anchor, settled, now);
                    }
                    let sharing = matches!(p.dialogue, reply::Dialogue::Notice(_)) ||
                        p.heard.readings.first().is_some_and(|r| crate::answers::news::asks(r.utt.act, r.utt.content.as_ref()));
                    if sharing && plan.utt.act == Act::Assert && plan.utt.content.is_some() {
                        let id = crate::answers::news::report_id(&plan);
                        if !c.reports.contains(&id) {
                            if c.reports.len() == 8 { c.reports.remove(0); }
                            c.reports.push(id);
                        }
                    }
                    if p.understood && p.before.question.is_none() {
                        // Only the question just answered can have been taken for the wrong one of the two.
                        c.asked = match p.heard.sentences.as_slice() {
                            [r] if matches!(r.utt.act, Act::AskIf | Act::AskWh(_)) && r.utt.content.is_some() =>
                                Some(lingua::english::speech::heard(r).0),
                            _ => None,
                        };
                    }
                    c.follow_topic = if self.organic.focus && p.understood && plan.utt.act != Act::Clarify {
                        interpret::follow_topic(&p.heard, reminder)
                    } else { None };
                }
            }
            if let Some(fp) = recalled_question {
                if let Some(e) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed).and_then(|c| c.exchange.as_mut()) {
                    e.in_focus = e.question == fp || e.pair.as_ref().is_some_and(|(first, _)| *first == fp);
                }
            }
            if let Some(trouble) = gap {
                if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                    c.clarification = Some(Clarification { player: p.speaker, listener: p.me, original: p.line.clone(), trouble });
                }
            }
        }
        if received && self.organic.turns && self.mode == SpeechMode::Organic && !g.resident(p.speaker) {
            // Counts can be the main answer or one part of it. Only what was delivered is shared.
            for (_, answer) in complete_parts() {
                let part = &answer.plan;
                if part.utt.act != Act::Assert { continue; }
                let Some(c) = part.utt.content.as_ref() else { continue };
                if c.pred == Concept::Have && c.agent == Arg::Speaker {
                    let count = match (c.neg, c.qty) {
                        (true, None) if part.certainty == lingua::english::Certainty::Sure => Some(0),
                        (false, qty) => qty,
                        _ => None,
                    };
                    if let (Some(item), Some(qty)) = (crate::line::thing_concept(part), count) {
                        if reply::kind_of(item).is_none() { continue; }
                        self.turns.note_stock(p.me, p.speaker, item, qty, now.day());
                    }
                }
            }
            self.turns_replied(&p, &line, &plan, now, &g);
        }
        if let Some(decision) = p.decision {
            self.watches.push(Watch { me: p.me, speaker: p.speaker, decision, at: now });
        }
        self.counters.replies += 1;
        self.counters.refusals += u32::from(plan.utt.act == Act::Refuse);
        self.count_act(&plan.utt.act);
        self.counters.curt += u32::from(plan.register == Register::Curt);
        let delivered_parts = if self.lab.is_some() {
            let delivered_report = report.filter(|_| understood).map(|(message, _)| (at, message.clone()));
            delivered_greeting.filter(|_| received).into_iter().chain(delivered_report).chain(complete_parts().filter_map(|(part, answer)| {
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

    /// Does a reply's deed, through the ledger or the handling rules.
    fn apply(&mut self, d: &Deed, me: PersonId, asker: PersonId, key: OrderId, gm: &mut GroundMut) -> bool {
        match d {
            Deed::Leave => true,
            // Queued only: the game moves the meat and reports through `Life::settle_meat_gift`, which turns the
            // receipt (`DeedOutcome::Queued`) into Applied or Rejected.
            Deed::TakeMeat => {
                self.meat.push(MeatOrder { id: key, giver: asker, taker: me });
                true
            }
            Deed::TakeUp { .. } | Deed::Accept { .. } => {
                self.taken_up.push((key, asker, me, d.clone()));
                true
            }
            // The resident gave its name back to one who told theirs: familiarity grows by 10, once for the name.
            Deed::Named => {
                self.note_bond(me, asker, 10, 0, 0);
                true
            }
            Deed::Support(pr) => {
                self.supports.push((pr.0, me));
                self.counters.supports += 1;
                true
            }
            Deed::Gift { thing, qty } => {
                let Some(l) = gm.living.as_deref_mut() else { return false };
                let Some(t) = l.things.get(*thing) else { return false };
                if t.owner != world::things::Owner::Person(me) { return false; }
                let kind = t.kind;
                let Ok(moved) = l.ledger.gift(gm.sim.world(), &mut l.things, *thing, *qty, me, asker) else { return false };
                if self.mode == SpeechMode::Organic {
                    if let Some(concept) = reply::concept_of(kind) {
                        for who in [asker, me] {
                            self.perceive(who, concept, false, &gm.ground());
                        }
                    }
                    self.read_gift(asker, me, kind, u32::from(*qty), moved, gm);
                }
                true
            }
            Deed::Sell { thing, qty, coins } => {
                let Some(l) = gm.living.as_deref_mut() else { return false };
                let kind = l.things.get(*thing).map(|t| t.kind);
                let place_goods = l.things.get(*thing).is_some_and(|t| matches!(t.owner, world::things::Owner::Place(_)));
                let ok = if place_goods {
                    reply::sell_from_place(l, gm.sim.world(), &gm.stands, *thing, *qty, me, asker, *coins, self.next_id as u32)
                } else {
                    {
                        let seller = reply::seller_of_stock(l, *thing, me);
                        l.ledger.sell(gm.sim.world(), &mut l.things, *thing, *qty, seller, asker, *coins, self.next_id as u32).is_ok()
                    }
                };
                self.counters.sales += ok as u32;
                if ok && self.organic.memory {
                    let item = kind.and_then(reply::concept_of).map_or("Thing".to_string(), |c| format!("{c:?}"));
                    self.remember_sale(me, asker, &item, *qty, *coins, gm.sim.now(), gm.sim.world());
                }
                if ok && self.mode == SpeechMode::Organic {
                    self.note_trade_words([asker, me], true);
                }
                if let (true, true, Some(kind)) = (ok, self.mode == SpeechMode::Organic, kind) {
                    self.motives.note_sold(asker, me, kind, u32::from(*qty), *coins, !place_goods, gm.sim.now());
                    if let Some(concept) = reply::concept_of(kind) {
                        // both sides saw the item change hands
                        for who in [asker, me] {
                            self.perceive(who, concept, *coins > 0, &gm.ground());
                        }
                    }
                }
                ok
            }
            Deed::Lend { thing, until_day } => {
                let others: Vec<Stand> = gm.stands.iter().filter(|s| s.who != me).copied().collect();
                let mine = gm.stands.iter().find(|s| s.who == me).copied();
                let (Some(mine), Some(l)) = (mine, gm.living.as_deref_mut()) else { return false };
                let Some(item) = l.things.get(*thing).map(|t| crate::concepts::mcl_of_thing(t.kind)) else { return false };
                let ok = handle::act(gm.sim.world(), &mut l.things, &mine, &others, &handle::Deed::Give(*thing, asker)).is_ok();
                if ok {
                    let today = gm.sim.now().day() as u32;
                    let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Offer, 50, today, *until_day + 2));
                    self.loans.push(Loan { thing: *thing, item, lender: me, borrower: asker, due_day: *until_day, decision });
                    self.counters.loans += 1;
                    if self.organic.memory {
                        let when = Self::memory_when(gm.sim.now());
                        for (holder, other, lent) in [(me, asker, true), (asker, me, false)] {
                            let profile = gm.sim.world().people.get(holder.index())
                                .map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
                            let name = lingua::mcl::legend::name_of(item);
                            if let Some(record) = crate::memory::loan(holder, other, lent, name, when, &profile) {
                                self.memory.note(holder, record);
                            }
                        }
                    }
                }
                ok
            }
            Deed::Promise { what, due_day } => {
                // Acknowledge the words, but only judge a delivery the engine can recognise.
                self.counters.promises += 1;
                // A promise of another verb (norms) is a duty only (made where the deed is applied), never a delivery to watch for.
                if !matches!(what.pred, Concept::Bring | Concept::Give) {
                    return true;
                }
                let Arg::Thing { concept, .. } = &what.thing else { return true };
                let item = concept.mcl();
                if crate::concepts::things_of_mcl(item).is_empty() && crate::concepts::item_of_mcl(item).is_none() {
                    return true;
                }
                let mark = gm.living.as_deref().map_or(0, |l| l.ledger.entries().len());
                let id = self.next_promise;
                self.next_promise += 1;
                let today = gm.sim.now().day() as u32;
                let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Request, 60, today, *due_day + 2));
                self.promised.push(Promised { id, me, speaker: asker, item, delivered: false, due_day: *due_day, mark, decision });
                true
            }
        }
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
mod tests {
    #[test]
    fn a_bare_count_reads_its_number_container_and_good() {
        let read = |line: &str| Chat::bare_quantity(line);
        // The line gives a count in a container, or of a good, or no count at all.
        assert_eq!(read("Five bags."), Some((5, Some(Concept::Bag), None)));
        let (qty, unit, named) = read("Five loaves.").expect("a count of a good");
        assert_eq!((qty, unit), (5, None));
        assert!(named.is_some());
        assert_eq!(read("Some flour."), None, "no count is no quantity");
    }

    #[test]
    fn the_daypart_follows_the_clock() {
        use super::{daypart, GameTime};
        use lingua::english::Daypart;
        let at = |h: u64| GameTime(h * GameTime::HOUR);
        assert_eq!(daypart(at(6)), Daypart::Morning);
        assert_eq!(daypart(at(12)), Daypart::Day);
        assert_eq!(daypart(at(18)), Daypart::Evening);
        assert_eq!(daypart(at(23)), Daypart::Night);
        assert_eq!(daypart(at(2)), Daypart::Night);
    }

    use super::*;
    use crate::{Board, Ctx, Life};
    use kernel::Unit;
    use lingua::english::Certainty;
    use overmind::Persona;
    use world::things::{Kind, Owner};
    use world::{Params, PlaceKind, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        }
    }

    struct Fix {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
        inn: kernel::PlaceId,
        host: PersonId,
        visitor: PersonId,
    }

    #[test]
    fn a_witness_and_a_participant_remember_one_occurrence_but_a_teller_does_not_create_another() {
        use crate::memory::{Ev, Kind};
        use lingua::mcl::edit::{self, Val};
        let mut f = Fix::new();
        f.life.chat.organic.memory = true;
        let (actor, recipient, observer, hearer) = (PersonId(0), PersonId(1), PersonId(2), PersonId(3));
        let now = f.sim.now();
        let msg = world::social::deed_message("Attack", actor, &edit::person(recipient.0), &Val::Absent, f.inn, now.day() as u32);
        let mut deed = world::Deed::new(msg.clone(), Pos::new(0, 0));
        deed.event = Some(kernel::EventId(17));
        let onlooker = know::Onlooker { who: observer, steps: 0, senses: 100, busy: false };
        let witnessed = f.soc.minds.witness_held(&deed, &[onlooker], false, 1, now);
        assert_eq!(witnessed.event, deed.event);
        let claim = know::claim::Claim::of(&msg);
        f.soc.minds.tell_held(observer, hearer, &claim, now);
        f.life.chat.remember_witnesses(&deed, &witnessed, now, f.sim.world());
        f.life.chat.remember_witnesses(&deed, &witnessed, now, f.sim.world());

        let mut identity = None;
        for (person, evidence) in [(actor, Ev::Did), (recipient, Ev::Got), (observer, Ev::Saw)] {
            let records = f.life.chat.memory.of(person);
            let occurrences: Vec<_> = records.into_iter().filter(|r| r.kind == Kind::Deed).collect();
            assert_eq!(occurrences.len(), 1);
            let occurrence = occurrences[0];
            assert_eq!((occurrence.n, occurrence.ev), (1, evidence));
            assert_eq!(*identity.get_or_insert(occurrence.fp), occurrence.fp);
        }
        assert!(f.life.chat.memory.of(hearer).iter().all(|r| r.kind != Kind::Deed));
    }

    #[test]
    fn news_after_a_witnessed_deed_requires_the_residents_evidence() {
        use crate::memory::{Ev, Kind};
        use lingua::mcl::edit::{self, Val};

        for (retain_claim, retain_memory) in [(true, true), (true, false), (false, true), (false, false)] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let _ = only(tell_host(&mut f, "Hi."));
            let mut others = (0..f.sim.world().people.len() as u32).map(PersonId).filter(|id| *id != f.host);
            let actor = others.next().unwrap();
            let recipient = others.next().unwrap();
            let now = f.sim.now();
            let meaning = world::social::deed_message("Attack", actor, &edit::person(recipient.0), &Val::Absent, f.inn, now.day() as u32);
            let mut deed = world::Deed::new(meaning.clone(), f.host_stand().tile);
            deed.event = Some(kernel::EventId(17));
            let pre_event = (f.soc.minds.clone(), f.life.chat.memory.clone());
            let witness = know::Onlooker { who: f.host, steps: 0, senses: 100, busy: false };
            let witnessed = f.soc.minds.witness_held(&deed, &[witness], false, 1, now);
            assert_eq!(witnessed.event, deed.event);
            f.life.chat.remember_witnesses(&deed, &witnessed, now, f.sim.world());
            assert!(f.life.chat.memory.of(f.host).iter().any(|r| r.kind == Kind::Deed && r.ev == Ev::Saw && r.msg == meaning));

            if !retain_claim {
                f.soc.minds = pre_event.0;
            }
            if !retain_memory {
                f.life.chat.memory = pre_event.1;
            }
            assert_eq!(f.life.chat.memory.of(f.host).iter().any(|r| r.kind == Kind::Deed), retain_memory);
            let answer = only(tell_host(&mut f, "Any news?"));
            let words = &answer.utter.text;
            let actor_name = &f.sim.world().people[actor.index()].name;
            let recipient_name = &f.sim.world().people[recipient.index()].name;
            assert_eq!(words.contains(actor_name) && words.contains(recipient_name), retain_claim, "{words}");
            assert_eq!(answer.delivered_parts.iter().any(|(_, message)| {
                message.nodes.iter().any(|node| matches!(node, lingua::mcl::Node::Ev { concept, .. }
                    if lingua::mcl::legend::name_of(*concept) == "Attack"))
            }), retain_claim, "{words}");
            assert!(f.life.take_deed_trace().is_empty());
            if retain_claim && retain_memory {
                let deeds = |f: &Fix| {
                    let mut recorded = Vec::new();
                    for who in [f.host, actor, recipient, f.visitor] {
                        recorded.extend(f.life.chat.memory.of(who).into_iter().filter(|r| r.kind == Kind::Deed)
                            .map(|r| (who, r.fp, r.n, r.ev)));
                    }
                    recorded
                };
                let before = deeds(&f);
                let report = only(tell_host(&mut f, "What did you say?"));
                assert!(report.delivered_parts.iter().any(|(_, message)| {
                    message.act == lingua::mcl::Act::Report && message.spell().contains("Ev Attack")
                }), "{:?}", report.delivered_parts);
                assert_eq!(deeds(&f), before);
                assert!(f.life.take_deed_trace().is_empty());
            }
        }
    }

    impl Fix {
        fn new() -> Fix {
            Fix::seeded(7)
        }

        fn seeded(seed: u64) -> Fix {
            let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
            let board = Board::on_square(&world);
            let jobs: Vec<kernel::PlaceId> = world.people.iter().map(|p| p.work).collect();
            let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
            let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
            let visitor = PersonId(world.people.len() as u32);
            let mut sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let mut life = Life::new(&sim, &mut soc);
            life.set_living(&sim);
            life.one_purse(&mut soc);
            // Wait until the host is at work in the inn.
            for _ in 0..(24 * 60) {
                if sim.bodies()[host.index()].inside == Some(inn) {
                    break;
                }
                sim.advance(60);
            }
            assert_eq!(sim.bodies()[host.index()].inside, Some(inn), "the host reaches the inn");
            let mut f = Fix { sim, soc, board, life, inn, host, visitor };
            f.place_visitor(Some(inn), None);
            f
        }

        fn host_stand(&self) -> Stand {
            speech_stand(&self.sim, self.host)
        }

        /// The visitor stands at a place, by default where the host stands.
        fn place_visitor(&mut self, place: Option<kernel::PlaceId>, tile: Option<Pos>) {
            let tile = tile.unwrap_or(self.host_stand().tile);
            self.life.set_visitors(vec![Stand { who: self.visitor, place, tile }], 50);
        }

        fn visitor_stand(&self) -> Stand {
            self.life.chat().visitors()[0]
        }

        fn say(&mut self, text: &str, volume: Volume, to: Option<PersonId>) -> Vec<Delivery> {
            let id = self.life.chat.fresh_id();
            let u = Utter { id, speaker: self.visitor, from: self.visitor_stand(), text: text.to_string(), volume, to };
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.say(u, &mut cx)
        }

        /// Lets game seconds pass, a second at a time, and returns the replies spoken.
        fn wait(&mut self, seconds: u32) -> Vec<Spoken> {
            let mut out = Vec::new();
            for _ in 0..seconds {
                self.sim.advance(1);
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                self.life.tick(&mut cx);
                out.extend(self.life.take_speech().into_iter().map(|s| s.0));
            }
            out
        }

        fn ask_host(&mut self, text: &str) -> (Vec<Delivery>, Vec<Spoken>) {
            let to = Some(self.host);
            let d = self.say(text, Volume::Say, to);
            let s = self.wait(12);
            println!("{text:?} -> {:?}", s.iter().map(|x| (x.plan.utt.act, x.utter.text.clone())).collect::<Vec<_>>());
            (d, s)
        }

        fn things(&mut self) -> &mut crate::living::Living {
            self.life.living.as_mut().expect("living")
        }
    }

    const EIGHT: [&str; 8] = [
        "Good day.",
        "What is your name?",
        "Do you have wood?",
        "How much is the wood?",
        "Can I borrow an axe?",
        "Good day.",
        "How much is the bread?",
        "Thank you.",
    ];

    /// The eight lines said to the host in turn, one in two addressed; what came of each (the
    /// seconds until the reply, and its act), and the hash of the town afterwards.
    fn eight_lines(seed: u64, cfg: Option<crate::minds::Config>, affect: bool) -> (Vec<Option<(u32, Act)>>, u64, Fix) {
        let mut f = Fix::seeded(seed);
        if affect {
            f.life.set_affect(true, &mut f.soc);
        }
        if let Some(cfg) = cfg {
            let n = f.sim.world().people.len();
            f.life.set_minds(crate::minds::Minds::new(cfg, seed, n));
        }
        let mut out = Vec::new();
        for (i, text) in EIGHT.iter().enumerate() {
            let to = (i % 2 == 0).then_some(f.host);
            f.say(text, Volume::Say, to);
            let mut got = None;
            for sec in 1..=12u32 {
                let s = f.wait(1);
                if let Some(x) = s.first() {
                    got = Some((sec, x.plan.utt.act));
                    break;
                }
            }
            f.wait(30);
            out.push(got);
        }
        let h = f.life.hash();
        (out, h, f)
    }

    fn cfg(mode: crate::minds::Mode, mask: mind::Mask) -> crate::minds::Config {
        crate::minds::Config { mode, profile: mind::Profile::P64, learner: mind::Learner::Off, mask, net_max: 20, weights: None }
    }

    /// The eight lines on seeds 1 to 3 without a mind, taken before the speak decision existed.
    /// The hashes are in golden/town-eight-lines.txt.

    #[test]
    fn rules_and_no_minds_keep_the_eight_lines() {
        use crate::minds::Mode;
        let mut seen = String::new();
        for seed in 1..=3u64 {
            let (plain, h, _) = eight_lines(seed, None, true);
            seen.push_str(&format!("seed {seed}: {h:#018x}\n"));
            assert!(plain.iter().all(|r| r.is_some()), "{plain:?}");
            let (rules, _, f) = eight_lines(seed, Some(cfg(Mode::Rules, mind::Mask::none())), true);
            assert_eq!(rules, plain, "seed {seed}: Rules mode answers as before");
            assert!(f.life.minds().is_some_and(|m| m.last_speak().is_none()));
            // Compare records what the net would do and changes no answer or delay.
            let (cmp, _, f) = eight_lines(seed, Some(cfg(Mode::Compare, mind::Mask::none())), true);
            assert_eq!(cmp, plain, "seed {seed}: Compare mode changes nothing");
            assert!(f.life.minds().is_some_and(|m| m.last_speak().is_some_and(|n| !n.applied && n.fin == n.rule)));
        }
        golden::check("town-eight-lines", &seen);
    }

    /// Lines whose answer or delay changed from the rules', over seeds 1 to 3, and how many
    /// lines there were; and the same count of speak decisions the net moved at all.
    fn share(mode: crate::minds::Mode, mask: mind::Mask) -> (u32, u32, u32) {
        let (mut changed, mut lines, mut moved) = (0, 0, 0);
        for seed in 1..=3u64 {
            let (plain, _, _) = eight_lines(seed, None, true);
            let (net, _, f) = eight_lines(seed, Some(cfg(mode, mask)), true);
            lines += plain.len() as u32;
            changed += plain.iter().zip(&net).filter(|(a, b)| a != b).count() as u32;
            let note = f.life.minds().and_then(|m| m.last_speak().copied());
            println!("seed {seed} last speak decision {note:?}");
            moved += u32::from(note.is_some_and(|n| n.net != 0 || n.delay != 0));
        }
        (changed, lines, moved)
    }

    #[test]
    fn the_net_moves_whether_and_how_fast_a_resident_answers() {
        use crate::minds::Mode;
        use mind::{Mask, Module};
        let full = share(Mode::Net, Mask::none());
        let no_exec = share(Mode::Net, Mask::none().off(Module::Executive));
        let no_social = share(Mode::Net, Mask::none().off(Module::Social));
        println!("SHARE net {full:?}; executive off {no_exec:?}; social off {no_social:?}");
        assert!(full.0 > 0, "some decisions differ from the rules: {full:?}");
        assert_eq!(no_exec.0, 0, "with the readout off the net adds nothing: {no_exec:?}");
        assert_ne!(full.0, no_exec.0);
        assert_eq!(share(Mode::Net, Mask::none()), full, "deterministic");
    }

    #[test]
    fn a_follow_up_within_two_minutes_credits_the_answer() {
        use crate::minds::Mode;
        let mut c = cfg(Mode::Net, mind::Mask::none());
        c.learner = mind::Learner::Bandit { rate: kernel::Fx(1 << 14) };
        let (_, _, f) = eight_lines(1, Some(c), true);
        let host = f.host;
        let st = f.life.minds().and_then(|m| m.state(host)).expect("the host has a mind");
        // Seven of the eight lines were followed by the next within two minutes, each crediting the reply before it.
        assert!(st.credited().len() >= 5, "credited {}", st.credited().len());
    }

    fn speech_stand(sim: &Sim, who: PersonId) -> Stand {
        resident_stands(sim)[who.index()]
    }

    fn content(s: &Spoken) -> &Content {
        s.plan.utt.content.as_ref().expect("a plan with content")
    }

    fn only(spoken: Vec<Spoken>) -> Spoken {
        assert_eq!(spoken.len(), 1, "exactly one reply: {spoken:?}");
        spoken.into_iter().next().unwrap()
    }

    #[test]
    fn speech_into_empty_space_gets_no_answer_and_whisper_is_private() {
        let mut f = Fix::new();
        f.sim.advance(2 * 3600);
        // Nobody is addressed and nobody is engaged: nothing answers.
        f.place_visitor(None, Some(Pos::new(0, 0)));
        let d = f.say("Hello, is anyone here?", Volume::Call, None);
        assert!(d.iter().all(|d| d.reach != Reach::Responding));
        assert!(f.wait(30).is_empty());
        // Outdoors, by hand: two near, a third far.
        let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
            .collect();
        let (a, b) = (awake[0], awake[1]);
        let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
            .map(|i| Stand { who: PersonId(i), place: None, tile: Pos::new(80 + i as i32 * 20, 80) })
            .collect();
        stands[a.index()].tile = Pos::new(11, 10);
        stands[b.index()].tile = Pos::new(12, 10);
        let me = Stand { who: f.visitor, place: None, tile: Pos::new(10, 10) };
        stands.push(me);
        let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living(), projects: f.life.projects(), stands, quote: None, requests: &[] };
        let mut chat = Chat::new();
        let line = |chat: &mut Chat, v| Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Good morning".into(), volume: v, to: Some(a) };
        let u = line(&mut chat, Volume::Say);
        let say = chat.say(u, f.sim.now(), &g);
        let reach = |d: &[Delivery], who| d.iter().find(|d| d.listener == who).unwrap().reach;
        assert_eq!(reach(&say, a), Reach::Responding);
        assert!(matches!(reach(&say, b), Reach::Understood | Reach::Heard));
        let u = line(&mut chat, Volume::Whisper);
        let whisper = chat.say(u, f.sim.now(), &g);
        assert_ne!(reach(&whisper, a), Reach::OutOfRange);
        assert_eq!(reach(&whisper, b), Reach::OutOfRange);
        assert!(whisper.iter().find(|d| d.listener == b).unwrap().heard.is_empty());
    }

    #[test]
    fn the_eight_lines_at_the_inn_get_grounded_answers() {
        let mut f = Fix::new();
        let host = f.host;
        let name = f.sim.world().people[host.index()].name.to_lowercase();

        // 1. A greeting is greeted back.
        let (d, s) = f.ask_host("Hello \u{1F642}");
        assert_eq!(d.iter().find(|d| d.listener == host).unwrap().reach, Reach::Responding);
        assert_eq!(only(s).plan.utt.act, Act::Greet);
        assert_eq!(f.life.chat().engaged(f.visitor), Some(host));

        // 2. A name is told, or deflected; nothing else.
        let (_, s) = f.ask_host("What's your name?");
        let s = only(s);
        match s.plan.utt.act {
            Act::Assert => assert!(s.utter.text.to_lowercase().contains(first_word(&name)), "{}", s.utter.text),
            act => assert_eq!(act, Act::Refuse),
        }

        // 3. Whose notebook: only an owner or their household says.
        let book = {
            let l = f.things();
            l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Notebook)).expect("a notebook")
        };
        let stranger = (0..f.sim.world().people.len() as u32)
            .map(PersonId)
            .find(|&p| p != host && f.sim.world().people[p.index()].home != f.sim.world().people[host.index()].home)
            .unwrap();
        f.things().things.set_owner(book, Owner::Person(stranger)).unwrap();
        let other = f.sim.world().people[stranger.index()].name.to_lowercase();
        let (_, s) = f.ask_host("Whose notebook is on this table?");
        let s = only(s);
        assert_eq!(s.plan.certainty, Certainty::DontKnow, "{}", s.utter.text);
        assert!(!s.utter.text.to_lowercase().contains(first_word(&other)));
        f.things().things.set_owner(book, Owner::Person(host)).unwrap();
        let (_, s) = f.ask_host("Whose notebook is on this table?");
        let s = only(s);
        assert_eq!(s.plan.certainty, Certainty::Sure);
        assert_eq!(content(&s).agent, Arg::Speaker);

        // 4. Stock and price; the price is what the keeper asks for the real stock.
        let stock = f.stock_of(host, Kind::Loaf);
        assert!(stock > 0, "the host sells bread");
        let (_, s) = f.ask_host("Do you have bread?");
        let s = only(s);
        assert!(!content(&s).neg);
        assert_eq!(content(&s).qty, Some(stock));
        let said = s.utter.text.to_lowercase();
        assert!(!said.contains("just so you know") && !said.starts_with("well,"), "{said}");
        let (_, s) = f.ask_host("How much is it?");
        let s = only(s);
        let want = overmind::ask(
            world::items::Item::Bread,
            1,
            stock as u16,
            f.soc.minds.relation(host, f.visitor),
            f.sim.tension(host),
        )
        .unwrap();
        assert_eq!(content(&s).coins, Some(want));
        // Taking it moves goods and coins together.
        let vis = f.visitor;
        let before = f.things().ledger.coins(crate::ledger::Account::Person(vis));
        let (_, s) = f.ask_host("I'll take it");
        assert_eq!(only(s).plan.utt.act, Act::Accept);
        let (visitor, host_id) = (f.visitor, f.host);
        let l = f.things();
        assert_eq!(l.ledger.coins(crate::ledger::Account::Person(visitor)), before - want);
        assert!(l.things.held_by(visitor).iter().any(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)));
        assert!(l.things.check().is_ok());
        // The loaf that changed hands is the buyer's own, and the sale is in the ledger.
        let loaf = l.things.held_by(visitor).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
        assert_eq!(l.things.get(loaf).unwrap().owner, Owner::Person(visitor));
        assert!(l.ledger.entries().iter().any(|e| matches!(e, crate::ledger::Entry::Moved { id, to: Owner::Person(t), .. } if *id == loaf && *t == visitor)));
        let _ = host_id;

        // 5. A loan: a stranger is refused, a trusted friend is lent the axe.
        let axe = {
            let l = f.things();
            let axe = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Axe)).expect("an axe");
            l.things.move_to(axe, At::Held(host)).unwrap();
            l.things.set_owner(axe, Owner::Person(host)).unwrap();
            axe
        };
        f.place_visitor(Some(f.inn), None);
        let (_, s) = f.ask_host("Can I borrow your axe until tomorrow?");
        assert_eq!(only(s).plan.utt.act, Act::Refuse);
        assert_eq!(f.things().things.get(axe).unwrap().at, At::Held(host));
        f.soc.minds.adjust(host, f.visitor, 60, 40, 40);
        let (_, s) = f.ask_host("Can I borrow your axe until tomorrow?");
        assert_eq!(only(s).plan.utt.act, Act::Accept);
        let vis = f.visitor;
        assert_eq!(f.things().things.get(axe).unwrap().at, At::Held(vis));
        assert_eq!(f.life.chat().counters().loans, 1);

        // 6. A road: agreement is a pledge to a real project; otherwise a reason.
        let (_, s) = f.ask_host("Why don't we build a road through the forest?");
        let s = only(s);
        if s.plan.utt.act == Act::Accept {
            assert!(!f.life.chat().supports().is_empty());
        } else {
            assert!(f.life.chat().supports().is_empty());
            assert_eq!(s.plan.utt.act, Act::Assert, "an opinion, not an offer: {}", s.utter.text);
            let said = s.utter.text.to_lowercase();
            assert!(said.contains("because") && !said.contains("shall i"), "an opinion with its reason: {said}");
        }

        // 7. A promise is accepted and remembered with its day.
        let (_, s) = f.ask_host("I can bring wood tomorrow.");
        assert_eq!(only(s).plan.utt.act, Act::Thank);
        assert_eq!(f.life.chat().counters().promises, 1);

        // 8. A farewell is answered and the talk is over at once.
        let to = Some(f.host);
        f.say("Goodbye.", Volume::Say, to);
        assert_eq!(f.life.chat().engaged(f.visitor), None);
        assert_eq!(f.life.chat().engaged(f.host), None);
        assert_eq!(only(f.wait(12)).plan.utt.act, Act::Farewell);
    }

    #[test]
    fn a_question_that_parses_is_answered_and_only_nonsense_is_not_understood() {
        let mut f = Fix::new();
        let (_, s) = f.ask_host("How goes the road?");
        let s = only(s);
        assert_ne!(s.plan.utt.act, Act::Clarify, "{}", s.utter.text);
        assert_eq!(s.utter.text, "I don't know of a road.");
        let (_, s) = f.ask_host("Qzx blorf wibble?");
        assert_eq!(only(s).plan.utt.act, Act::Clarify);
    }

    #[test]
    fn a_resident_quotes_and_sells_the_places_stock_only_while_working_there_inside() {
        use crate::ledger::Account;
        let mut f = Fix::new();
        let (host, inn, visitor) = (f.host, f.inn, f.visitor);
        // The counter's loaves belong to the place itself.
        let loaf = {
            let l = f.things();
            let loaf = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf && matches!(l.things.root(i), At::Room(p, _) if p == inn))).unwrap();
            l.things.set_owner(loaf, Owner::Place(inn)).unwrap();
            loaf
        };
        let qty = f.things().things.get(loaf).unwrap().qty;
        let mut stands = resident_stands(&f.sim);
        stands.push(Stand { who: visitor, place: Some(inn), tile: stands[host.index()].tile });
        let stock = |f: &mut Fix, stands: &[Stand], who: PersonId| {
            let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects, stands: stands.to_vec(), quote: None, requests: &[] };
            crate::reply::own_things(&g, who, Kind::Loaf).iter().map(|m| u32::from(m.1)).sum::<u32>()
        };
        // The host works at the inn and stands in it: the stock is quotable.
        let mut here = stands.clone();
        here[host.index()].place = Some(inn);
        assert_eq!(stock(&mut f, &here, host), u32::from(qty));
        // Outdoors, or standing in another room, the same host quotes none of it.
        let mut away = here.clone();
        away[host.index()].place = None;
        assert_eq!(stock(&mut f, &away, host), 0);
        // Someone who works elsewhere, standing in the inn, quotes none of it either.
        let other = (0..f.sim.world().people.len() as u32).map(PersonId).find(|&p| f.sim.world().people[p.index()].work != inn).unwrap();
        let mut guest = here.clone();
        guest[other.index()].place = Some(inn);
        assert_eq!(stock(&mut f, &guest, other), 0);
        // A sale outside refuses and changes nothing; inside it moves the goods and pays the place.
        let world = f.sim.world().clone();
        let coins = f.things().ledger.coins(Account::Person(visitor));
        {
            let l = f.life.living.as_mut().unwrap();
            assert!(!crate::reply::sell_from_place(l, &world, &away, loaf, 1, host, visitor, 2, 0));
            assert_eq!((l.things.get(loaf).unwrap().qty, l.ledger.coins(Account::Place(inn))), (qty, 0));
            assert!(crate::reply::sell_from_place(l, &world, &here, loaf, 1, host, visitor, 2, 0));
            assert_eq!(l.ledger.coins(Account::Place(inn)), 2);
            assert_eq!(l.ledger.coins(Account::Person(visitor)), coins - 2);
            assert_eq!(l.things.get(loaf).unwrap().qty, qty - 1);
            assert!(l.things.held_by(visitor).iter().any(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf && t.owner == Owner::Person(visitor))));
            l.reconcile().unwrap();
        }
    }

    fn first_word(s: &str) -> &str {
        s.split_whitespace().next().unwrap_or("")
    }

    impl Fix {
        fn stock_of(&mut self, who: PersonId, kind: Kind) -> u32 {
            let l = self.things();
            l.things
                .ids()
                .into_iter()
                .filter_map(|i| l.things.get(i))
                .filter(|t| t.kind == kind && (t.at == At::Held(who) || t.owner == Owner::Person(who)))
                .map(|t| u32::from(t.qty))
                .sum()
        }

        /// Settles the days of the chat as if `days` more had passed.
        fn later(&mut self, days: u64) {
            let now = self.sim.now().plus(days * GameTime::DAY);
            let mut gm = GroundMut {
                sim: &self.sim,
                soc: &self.soc,
                requests: &[],
                living: self.life.living.as_mut(),
                projects: &self.life.projects,
                stands: Vec::new(),
                minds: self.life.minds.as_mut(),
            };
            self.life.chat.tick(now, &mut gm);
        }
    }

    #[test]
    fn a_promise_is_kept_or_broken_by_what_was_handed_over() {
        for keep in [true, false] {
            let mut f = Fix::new();
            let (host, visitor) = (f.host, f.visitor);
            let (_, s) = f.ask_host("I can bring wood tomorrow.");
            assert_eq!(only(s).plan.utt.act, Act::Thank);
            if keep {
                let world = f.sim.world();
                let l = f.life.living.as_mut().expect("living");
                let wood = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
                l.ledger.sell(world, &mut l.things, wood, 2, visitor, host, 0, 0).expect("a gift through the ledger");
            }
            f.later(3);
            let c = f.life.chat().counters();
            assert_eq!((c.promises_kept, c.promises_broken), if keep { (1, 0) } else { (0, 1) });
        }
    }

    /// A promise of wood, kept or not, with the host's mind on: the host's state afterwards,
    /// and the state of someone who was not in it, before and after.
    fn promise_run(keep: bool, mode: crate::minds::Mode, learner: mind::Learner) -> (mind::MindState, mind::MindState, mind::MindState, mind::MindState) {
        let mut f = Fix::new();
        let (host, visitor) = (f.host, f.visitor);
        let cfg = crate::minds::Config { mode, profile: mind::Profile::P64, learner, mask: mind::Mask::none(), net_max: 20, weights: None };
        f.life.set_minds(crate::minds::Minds::new(cfg, 7, f.sim.world().people.len()));
        let bystander = PersonId((host.0 + 1) % 16);
        if let Some(m) = f.life.minds.as_mut() {
            m.stir(host);
            m.stir(bystander);
        }
        let snap = |f: &Fix, who: PersonId| f.life.minds().and_then(|m| m.state(who).cloned()).unwrap_or_else(|| mind::MindState::new(&mind::Topology::build(mind::Profile::P64, 7), 7, mind::MindId(0)));
        let (host0, by0) = (snap(&f, host), snap(&f, bystander));
        let (_, s) = f.ask_host("I can bring wood tomorrow.");
        assert_eq!(only(s).plan.utt.act, Act::Thank);
        if keep {
            let world = f.sim.world();
            let l = f.life.living.as_mut().expect("living");
            let wood = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
            l.ledger.sell(world, &mut l.things, wood, 2, visitor, host, 0, 0).expect("a gift through the ledger");
        }
        f.later(3);
        f.later(6);
        (host0, snap(&f, host), by0, snap(&f, bystander))
    }

    #[test]
    fn a_kept_promise_teaches_plus_one_to_the_one_promised_and_a_broken_one_minus_one() {
        let bandit = mind::Learner::Bandit { rate: kernel::Fx(1 << 14) };
        let (h0, kept, b0, by) = promise_run(true, crate::minds::Mode::Net, bandit);
        assert_eq!(kept.updates(), h0.updates() + 1, "credited once, though settled twice");
        assert_ne!(kept.deltas(), h0.deltas());
        assert_eq!(by, b0, "nobody else learns from it");
        let (_, broken, _, _) = promise_run(false, crate::minds::Mode::Net, bandit);
        assert_eq!(broken.updates(), kept.updates());
        assert_ne!(broken.deltas(), kept.deltas(), "the other sign moves the other way");
        // Learner off, and no minds (Rules): nothing moves.
        let (h0, off, _, _) = promise_run(true, crate::minds::Mode::Net, mind::Learner::Off);
        assert_eq!(off.deltas(), h0.deltas());
        let (h0, rules, _, _) = promise_run(true, crate::minds::Mode::Rules, bandit);
        assert_eq!(rules.deltas(), h0.deltas());
    }

    #[test]
    fn a_pending_reply_is_cancelled_when_the_asker_walks_away() {
        let mut f = Fix::new();
        let to = Some(f.host);
        let d = f.say("Do you have bread?", Volume::Say, to);
        assert_eq!(d.iter().find(|d| d.listener == f.host).unwrap().reach, Reach::Responding);
        // Out of the door before the answer is due.
        f.place_visitor(None, Some(Pos::new(0, 0)));
        assert!(f.wait(15).is_empty());
        assert_eq!(f.life.chat().counters().cancelled, 1);
        assert_eq!(f.life.chat().counters().replies, 0);
    }

    #[test]
    fn a_newer_line_replaces_the_reply_not_yet_spoken() {
        let mut f = Fix::new();
        let to = Some(f.host);
        f.say("Do you have bread?", Volume::Say, to);
        f.say("Hello", Volume::Say, to);
        let s = only(f.wait(12));
        assert_eq!(s.plan.utt.act, Act::Greet);
    }

    #[test]
    fn two_listeners_with_different_words_understand_one_line_differently() {
        let mut f = Fix::new();
        f.sim.advance(2 * 3600);
        let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
            .collect();
        let (a, b) = (awake[0], awake[1]);
        let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
            .map(|i| Stand { who: PersonId(i), place: None, tile: Pos::new(80 + i as i32 * 20, 80) })
            .collect();
        stands[a.index()].tile = Pos::new(11, 10);
        stands[b.index()].tile = Pos::new(12, 10);
        let me = Stand { who: f.visitor, place: None, tile: Pos::new(10, 10) };
        stands.push(me);
        let all: Vec<Concept> = Concept::ALL.to_vec();
        let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Axe).collect();
        let mut chat = Chat::new();
        chat.set_vocab(a, &all, &all);
        chat.set_vocab(b, &without, &without);
        let mut replies = Vec::new();
        for who in [a, b] {
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
            let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Can I borrow your axe until tomorrow?".into(), volume: Volume::Say, to: Some(who) };
            let d = chat.say(u, f.sim.now(), &g);
            let mine = d.iter().find(|d| d.listener == who).unwrap();
            assert_eq!(mine.reach, Reach::Responding);
            let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), requests: &[], stands: stands.clone(), minds: None };
            let out = chat.tick(f.sim.now().plus(30), &mut gm);
            replies.push(out.into_iter().next().expect("a reply").0);
        }
        // One reads a loan request and answers about the axe; the other asks what was meant.
        assert_ne!(replies[0].plan.utt.act, Act::Clarify);
        assert_eq!(replies[1].plan.utt.act, Act::Clarify);
    }

    #[test]
    fn a_word_heard_understood_three_times_is_learnt() {
        let mut f = Fix::new();
        let host = f.host;
        let all: Vec<Concept> = Concept::ALL.to_vec();
        let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Axe).collect();
        f.life.chat.set_vocab(host, &without, &without);
        for _ in 0..3 {
            f.ask_host("Do you have an axe?");
        }
        let v = f.life.chat.vocab.get(&host.0).unwrap();
        assert!(v.knows.contains(&Concept::Axe));
        assert!(!v.says.contains(&Concept::Axe));
        assert_eq!(f.life.chat().counters().learnt, 1);
    }


    #[test]
    fn the_price_of_bread_a_resident_does_not_hold_is_not_unknown() {
        let mut f = Fix::new();
        // The host holds bread: the price is given.
        let (_, s) = f.ask_host("How much is the bread?");
        assert_eq!(only(s).utter.text, "The bread costs 2 coins.");
        // A thing the host does not hold, named by the language: "I don't have ...", not "I don't know."
        let (_, s) = f.ask_host("How much is the axe?");
        let s = only(s);
        assert_eq!(s.utter.text, "I don't have axes.");
    }

    #[test]
    fn can_i_have_bread_is_the_price_not_a_refusal() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let (_, s) = f.ask_host("Can I have some bread?");
        let s = only(s);
        assert_ne!(s.plan.utt.act, Act::Refuse);
        assert!(s.utter.text.contains("bread"), "{}", s.utter.text);
    }

    #[test]
    fn the_name_told_is_told_back() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let (_, s) = f.ask_host("My name is Ada.");
        let _ = only(s);
        let (_, s) = f.ask_host("What is my name?");
        let said = only(s).utter.text;
        assert!(said.contains("Ada"), "{said}");
        let mut g = Fix::new();
        g.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let (_, s) = g.ask_host("What is my name?");
        assert_eq!(only(s).utter.text, "I don't know.");
    }

    #[test]
    fn the_trade_told_is_told_back() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let (_, s) = f.ask_host("I am a cook.");
        let _ = only(s);
        let (_, s) = f.ask_host("What do I do for a living?");
        let said = only(s).utter.text;
        assert!(said.contains("cook"), "{said}");
    }

    #[test]
    fn only_a_short_purse_can_explain_a_loan_refusal() {
        use crate::ledger::Account;
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let host = f.host;
        let held = f.things().ledger.coins(Account::Person(host));
        assert!(held >= 10);
        for requested in [10, held, held + 1] {
            let (_, s) = f.ask_host(&format!("Lend me {requested} coins."));
            let s = only(s);
            assert_eq!(s.plan.utt.act, Act::Refuse);
            let reason = s.plan.utt.content.as_ref().unwrap().reason.as_deref();
            assert_eq!(reason.and_then(|c| c.coins), (held < requested).then_some(held));
            assert_eq!(s.utter.text.contains("because"), held < requested, "{}", s.utter.text);
            assert_eq!(f.things().ledger.coins(Account::Person(host)), held);
        }
    }

    #[test]
    fn taking_the_cheaper_one_with_nothing_to_compare_asks_which() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        f.ask_host("How much is the axe?");
        let (_, s) = f.ask_host("I will take the cheaper one.");
        let s = only(s);
        assert_eq!(s.plan.utt.act, Act::Clarify);
        assert_eq!(s.utter.text, "Which one do you mean?");
    }

    #[test]
    fn an_unaddressed_greeting_or_second_person_question_is_noticed_a_statement_is_not() {
        let mut f = Fix::new();
        let d = f.say("It is a fine day.", Volume::Say, None);
        assert!(d.iter().all(|d| d.reach != Reach::Responding));
        let d = f.say("Hello \u{1F642}", Volume::Say, None);
        assert_eq!(d.iter().filter(|d| d.reach == Reach::Responding).count(), 1);
        assert_eq!(only(f.wait(12)).plan.utt.act, Act::Greet);
        assert_eq!(f.life.chat().engaged(f.visitor), Some(f.host));
    }
    #[test]
    fn the_same_script_gives_the_same_hash_and_silence_changes_nothing() {
        let run = || {
            let mut f = Fix::new();
            f.ask_host("Hello");
            f.ask_host("Do you have bread?");
            f.ask_host("How much is it?");
            f.ask_host("Goodbye.");
            f.life.hash()
        };
        assert_eq!(run(), run());
        let quiet = Fix::new();
        assert!(!quiet.life.chat().used());
        let mut loud = Fix::new();
        loud.ask_host("Hello");
        assert_ne!(quiet.life.hash(), loud.life.hash());
    }

    // --- Organic speech, packet D1 (fixtures T08-T12) ---

    const LONG: &str = "Good morning to all of you, I have fresh bread and cheese here today";

    /// A fixture in organic mode, with the speaker and three visitors standing outdoors far from the
    /// townsfolk, at 2, 5 and 9 tiles from the speaker.
    fn organic_yard() -> (Fix, [PersonId; 3]) {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let base = f.visitor.0;
        let at = |i: u32, x: i32| Stand { who: PersonId(base + i), place: None, tile: Pos::new(-900 + x, -900) };
        f.life.set_visitors(vec![at(0, 0), at(1, 2), at(2, 5), at(3, 9)], 0);
        (f, [PersonId(base + 1), PersonId(base + 2), PersonId(base + 3)])
    }

    fn heard_by(f: &Fix, who: PersonId) -> Vec<crate::organic::HeardSpeech> {
        f.life.chat().heard_log().iter().filter(|h| h.listener == who).cloned().collect()
    }

    #[test]
    fn t08_hello_into_empty_space_one_emission_no_delivery() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        f.place_visitor(None, Some(Pos::new(-900, -900)));
        let d = f.say("Hello", Volume::Call, None);
        assert_eq!(f.life.chat().emissions().len(), 1);
        assert!(f.life.chat().heard_log().is_empty());
        assert!(d.iter().all(|d| d.reach == Reach::OutOfRange && d.heard.is_empty()));
        assert!(!f.life.chat().waiting(), "no forced reply");
        // The residents have their own reasons to speak now; none of them answers the call.
        let visitor = f.visitor;
        assert!(f.wait(30).iter().all(|s| s.utter.to != Some(visitor)));
    }

    #[test]
    fn t09_near_and_far_listener() {
        let (mut f, [near, far, beyond]) = organic_yard();
        f.say(LONG, Volume::Say, None);
        let n = heard_by(&f, near);
        let m = heard_by(&f, far);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].perceived_surface, LONG, "a near listener hears all of it");
        assert_eq!(m.len(), 1);
        assert!(m[0].clarity < n[0].clarity);
        assert!(m[0].perceived_surface.contains("..."), "the far one misses words: {}", m[0].perceived_surface);
        assert!(heard_by(&f, beyond).is_empty(), "past the reach nothing arrives");
        // the same again in a second run gives the same
        let (mut g, _) = organic_yard();
        g.say(LONG, Volume::Say, None);
        assert_eq!(f.life.chat().heard_log(), g.life.chat().heard_log());
        assert_eq!(f.life.chat().emissions(), g.life.chat().emissions());
    }

    #[test]
    fn t10_whisper_overheard_only_within_reach() {
        let (mut f, [near, far, _]) = organic_yard();
        f.say("meet me at the old mill tonight", Volume::Whisper, None);
        assert_eq!(heard_by(&f, near).len(), 1, "two tiles is within a whisper");
        assert!(heard_by(&f, far).is_empty(), "five tiles is not");
        assert_eq!(f.life.chat().emissions().len(), 1);
    }

    #[test]
    fn t11_a_speaker_indoors_is_not_heard_outside() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let tile = f.host_stand().tile;
        let inn = f.inn;
        f.place_visitor(Some(inn), Some(tile));
        let outside = PersonId(f.visitor.0 + 1);
        let mut v = f.life.chat().visitors().to_vec();
        v.push(Stand { who: outside, place: None, tile });
        f.life.set_visitors(v, 0);
        f.say("Is anyone there?", Volume::Call, None);
        assert!(heard_by(&f, outside).is_empty(), "no door state yet: another place is walled off");
        assert!(!heard_by(&f, f.host).is_empty(), "the room hears");
    }

    #[test]
    fn t12_partial_hearing_goes_to_the_listener_as_a_gap() {
        let (mut f, [_, far, _]) = organic_yard();
        f.say(LONG, Volume::Say, None);
        let h = heard_by(&f, far);
        let said: Vec<&str> = LONG.split_whitespace().collect();
        let got: Vec<&str> = h[0].perceived_surface.split_whitespace().collect();
        assert_eq!(said.len(), got.len());
        assert!(said.iter().zip(&got).all(|(s, g)| s == g || *g == "..."));
        let d = f.life.chat().recent().last().expect("seen").deliveries.iter().find(|d| d.listener == far).expect("delivery").clone();
        assert_eq!(d.heard, h[0].perceived_surface, "the delivery is the perceived surface");
    }

    #[test]
    fn one_emission_per_id_and_old_mode_emits_nothing() {
        let (mut f, _) = organic_yard();
        for text in ["Hello", "Is it a fine day?", "Good day."] {
            f.say(text, Volume::Say, None);
        }
        let ids: Vec<u64> = f.life.chat().emissions().iter().map(|e| e.id.0).collect();
        assert_eq!(ids.len(), 3);
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted, ids, "ids are unique and in emission order");
        let mut old = Fix::new();
        old.say("Hello", Volume::Say, None);
        assert!(old.life.chat().emissions().is_empty() && old.life.chat().heard_log().is_empty());
    }

    // --- Packet F2b: the trade for grain, answered ------------------------------------------

    /// An organic fixture where the visitor has twenty coins; the host keeps the inn's grain.
    fn grain_fix() -> Fix {
        use crate::ledger::Account;
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let visitor = f.visitor;
        let l = f.things();
        l.ledger.mint(Account::Person(visitor), 20, 0);
        f
    }

    fn grain_of(f: &mut Fix, who: PersonId) -> u32 {
        if who != f.host {
            return f.stock_of(who, Kind::Grain);
        }
        let inn = f.inn;
        let l = f.things();
        l.things.ids().into_iter().filter_map(|i| l.things.get(i)).filter(|t| t.kind == Kind::Grain && t.owner == Owner::Place(inn)).map(|t| u32::from(t.qty)).sum()
    }

    /// Coins of a person; the host sells the inn's grain, so its coins are the inn's.
    fn coins_of(f: &mut Fix, who: PersonId) -> u32 {
        let acct = if who == f.host { crate::ledger::Account::Place(f.inn) } else { crate::ledger::Account::Person(who) };
        f.things().ledger.coins(acct)
    }

    fn cost_of(s: &Spoken) -> Option<u32> {
        let c = s.plan.utt.content.as_ref()?;
        (s.plan.utt.act == Act::Assert && c.pred == Concept::Cost).then_some(c.coins?)
    }

    /// The host says the price of one measure of grain.
    fn quoted(f: &mut Fix) -> u32 {
        let (_, s) = f.ask_host("Do you have grain?");
        let have = only(s);
        let c = have.plan.utt.content.as_ref().expect("a have");
        let stock = grain_of(f, f.host);
        assert_eq!((c.pred, c.qty, c.neg), (Concept::Have, Some(stock), false));
        let (_, s) = f.ask_host("How much is it?");
        cost_of(&only(s)).expect("a price")
    }

    #[test]
    fn flour_is_not_the_inns_grain_and_cannot_price_or_sell_it() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        let stock = grain_of(&mut f, host);
        assert!(stock > 0);
        let (_, s) = f.ask_host("Do you have flour?");
        let have = only(s);
        let c = have.plan.utt.content.as_ref().unwrap();
        assert_eq!((c.pred, c.neg), (Concept::Have, true));
        assert!(matches!(c.thing, Arg::Thing { concept: Concept::Flour, .. }));
        let (_, s) = f.ask_host("How much is it?");
        assert!(cost_of(&only(s)).is_none());
        f.ask_host("I'll take it.");
        assert_eq!(grain_of(&mut f, host), stock);
        assert_eq!(grain_of(&mut f, visitor), 0);
        assert_eq!(f.life.chat.counters().sales, 0);
    }

    #[test]
    fn t22_grain_how_much_end_to_end() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        assert_eq!(quoted(&mut f), reply::GRAIN_UNIT);
        let before = grain_of(&mut f, host);
        let (_, s) = f.ask_host("I'll take it");
        let sale = only(s);
        assert_eq!(sale.plan.utt.act, Act::Accept);
        assert_eq!(grain_of(&mut f, visitor), 1);
        assert_eq!(grain_of(&mut f, host), before - 1);
        assert_eq!((coins_of(&mut f, visitor), coins_of(&mut f, host)), (v0 - 3, h0 + 3));
        f.things().reconcile().unwrap();
    }

    #[test]
    fn t24_unknown_item_is_asked_about_not_invented() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        let (_, s) = f.ask_host("Do you have zorbleberries?");
        let ask = only(s);
        assert_eq!((ask.plan.utt.act, ask.plan.utt.content.is_none()), (Act::Clarify, true));
        assert_eq!(ask.utter.text, "What is a zorbleberry?");
        assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0, v0, 0));
    }

    #[test]
    fn an_unknown_word_is_asked_about_once_a_day_then_met_with_a_short_line() {
        let mut f = grain_fix();
        let (_, first) = f.ask_host("Do you have zorbleberries?");
        assert_eq!(only(first).utter.text, "What is a zorbleberry?");
        let (_, again) = f.ask_host("Do you have zorbleberries?");
        let again = only(again).utter.text;
        assert!(SHORT_LINES.contains(&again.as_str()), "the same word from the same speaker the same day is not asked twice: {again:?}");
        let (_, other) = f.ask_host("Do you have quixels?");
        assert_eq!(only(other).utter.text, "What is a quixel?");
    }

    /// 5L5: the reader's records of what was spoken of, through a conversation that is live.
    #[test]
    fn the_cheaper_one_is_the_bread_not_the_newest_quote() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        assert_eq!(cost_of(&only(f.ask_host("How much is the bread?").1)), Some(2));
        f.ask_host("Do you have grain?");
        assert_eq!(cost_of(&only(f.ask_host("How much?").1)), Some(30));
        let sale = only(f.ask_host("I'll take the cheaper one.").1);
        assert_eq!(sale.plan.utt.act, Act::Accept);
        let sold = sale.plan.utt.content.as_ref().map(|c| c.thing.clone());
        assert!(matches!(sold, Some(Arg::Thing { concept: Concept::Bread, .. })), "the bread is sold: {sold:?}");
        assert_eq!(coins_of(&mut f, visitor), v0 - 2);
        let _ = (host, h0);
        f.things().reconcile().unwrap();
    }


    #[test]
    fn why_not_asks_for_the_reason_of_the_last_refusal() {
        let mut f = grain_fix();
        f.ask_host("Good day.");
        let no = only(f.ask_host("Will you sell me the house?").1);
        assert_eq!(no.plan.utt.act, Act::Refuse);
        // the reason of a refusal is asked, not accepted: the villager has none to give
        let why = only(f.ask_host("Why not?").1);
        assert_eq!((why.plan.utt.act, why.utter.text.as_str()), (Act::Assert, "I don't know."));
    }

    #[test]
    fn and_you_is_answered_as_the_question_it_repeats() {
        let mut f = grain_fix();
        let how = only(f.ask_host("How are you?").1).utter.text;
        let and = only(f.ask_host("And you?").1).utter.text;
        assert_eq!(how, and);
    }


    #[test]
    fn t32_two_offers_yes_asks_which_no_transfer() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        quoted(&mut f);
        let (_, s) = f.ask_host("How much is the bread?");
        assert!(cost_of(&only(s)).is_some());
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        let (_, s) = f.ask_host("Yes");
        let ask = only(s);
        assert_eq!(ask.plan.utt.act, Act::Clarify);
        assert_eq!(ask.plan.utt.content.as_ref().map(|c| c.thing.clone()), Some(Arg::Asked));
        assert_eq!(ask.utter.text, "Which one do you mean?");
        assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0, v0, 0));
        // Both offers are still open: nothing was dropped by the question.
        assert_eq!(f.life.chat().convs[0].open.len(), 2);
    }

    #[test]
    fn t33_counter_offer_below_floor_moves_nothing() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        assert_eq!(quoted(&mut f), 3);
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        let (_, s) = f.ask_host("How about 1 coin?");
        let r = only(s);
        // met halfway, never under the floor of two: a new price, not a sale
        assert_eq!(cost_of(&r), Some(2));
        assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0, v0, 0));
    }

    #[test]
    fn too_much_lowers_by_a_bounded_step_then_holds() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        assert_eq!(quoted(&mut f), 3);
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        let (_, s) = f.ask_host("That is too expensive");
        assert_eq!(cost_of(&only(s)), Some(2));
        let (_, s) = f.ask_host("Too much");
        assert_eq!(cost_of(&only(s)), Some(2), "at the floor the seller holds");
        assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor)), (h0, v0));
        // the lowered price stands when the buyer takes it
        let (_, s) = f.ask_host("OK, deal");
        assert_eq!(only(s).plan.utt.act, Act::Accept);
        assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0 + 2, v0 - 2, 1));
    }

    #[test]
    fn counter_offer_accepted_moves_both_atomically() {
        let mut f = grain_fix();
        let (host, visitor) = (f.host, f.visitor);
        assert_eq!(quoted(&mut f), 3);
        let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
        let (_, s) = f.ask_host("How about 2 coins?");
        assert_eq!(only(s).plan.utt.act, Act::Accept);
        assert_eq!(coins_of(&mut f, visitor), v0 - 2);
        let _ = (host, h0);
        assert_eq!(grain_of(&mut f, visitor), 1);
        f.things().reconcile().unwrap();
        // a buyer without the coins gets no grain and loses none
        let mut g = grain_fix();
        let v = g.visitor;
        let (have, inn) = (coins_of(&mut g, v), g.inn);
        g.things().ledger.pay(crate::ledger::Account::Person(v), crate::ledger::Account::Place(inn), have, 0).unwrap();
        quoted(&mut g);
        let (_, s) = g.ask_host("How about 3 coins?");
        assert_ne!(only(s).plan.utt.act, Act::Accept);
        assert_eq!((coins_of(&mut g, v), grain_of(&mut g, v)), (0, 0));
    }

    #[test]
    fn quantity_answer_is_admitted_belief() {
        use crate::admit::stock_key;
        use know::state::Stability;
        let mut f = grain_fix();
        let host = f.host;
        // no belief: "I don't know"
        let (_, s) = f.ask_host("How much wheat do you have?");
        assert_eq!(only(s).plan.certainty, Certainty::DontKnow);
        // a stale belief of four is said as four, though six lie there
        let now = f.sim.now();
        let old = GameTime(now.0.saturating_sub(3 * GameTime::DAY));
        f.soc.minds.observe_state(host, stock_key(Kind::Grain, host.0), 4, old, old, Stability::Mutable);
        let (_, s) = f.ask_host("How much wheat do you have?");
        let said = only(s);
        let c = said.plan.utt.content.as_ref().expect("a claim");
        assert_eq!((said.plan.utt.act, c.pred, c.qty, c.neg), (Act::Assert, Concept::Have, Some(4), false));
        assert_eq!(said.plan.certainty, Certainty::Sure);
    }
    #[test]
    fn the_same_stock_belief_cannot_sell_a_lot_that_left_the_inn() {
        use crate::admit::stock_key;
        use know::state::Stability;

        let mut previous_reading = None;
        for available in [true, false] {
            let mut f = grain_fix();
            let (host, buyer) = (f.host, f.visitor);
            f.life.chat.set_lab(true);
            let now = f.sim.now();
            let old = GameTime(now.0.saturating_sub(3 * GameTime::DAY));
            f.soc.minds.observe_state(host, stock_key(Kind::Grain, host.0), 4, old, old, Stability::Mutable);
            let reading = only(f.ask_host("How much wheat do you have?").1);
            let claim = reading.plan.utt.content.as_ref().expect("a stock claim");
            assert_eq!((claim.pred, claim.qty, claim.neg), (Concept::Have, Some(4), false));
            assert!(!reading.delivered_parts.is_empty());
            if let Some(expected) = &previous_reading {
                assert_eq!(&reading.delivered_parts, expected);
            }
            previous_reading = Some(reading.delivered_parts);

            assert_eq!(cost_of(&only(f.ask_host("How much is it?").1)), Some(reply::GRAIN_UNIT));
            let conversation = f.life.chat.conv_of(host, buyer).unwrap();
            let quote = f.life.chat.convs[conversation].quote.expect("an open price");
            if !available {
                let other = PersonId((host.0 + 1) % 16);
                assert_ne!(other, buyer);
                let items = &mut f.things().things;
                items.set_owner(quote.thing, Owner::Person(other)).unwrap();
                items.move_to(quote.thing, At::Held(other)).unwrap();
            }
            let (seller_coins, buyer_coins) = (coins_of(&mut f, host), coins_of(&mut f, buyer));
            let sales = f.life.chat.counters().sales;
            f.ask_host("I'll take it.");
            let operations = f.life.take_deed_trace();
            let applied: Vec<_> = operations.iter().filter(|op| {
                op.outcome == DeedOutcome::Applied && matches!(op.deed, Deed::Sell { .. })
            }).collect();
            let sold = u32::from(available);
            assert_eq!(applied.len(), sold as usize);
            assert_eq!(f.life.chat.counters().sales, sales + sold);
            assert_eq!(grain_of(&mut f, buyer), sold);
            assert_eq!(coins_of(&mut f, host), seller_coins + sold * reply::GRAIN_UNIT);
            assert_eq!(coins_of(&mut f, buyer), buyer_coins - sold * reply::GRAIN_UNIT);
            f.things().reconcile().unwrap();
        }
    }

    #[test]
    fn answer_owed_to_another_survives_a_new_line() {
        // L4: b asks a; before a answers, a greets b. The greeting supersedes b's reply to a, not
        // the answer a owes b.
        let f = Fix::new();
        let (a, b) = (PersonId(0), PersonId(1));
        let stands = vec![
            Stand { who: a, place: None, tile: Pos::new(11, 10) },
            Stand { who: b, place: None, tile: Pos::new(12, 10) },
        ];
        let all: Vec<Concept> = Concept::ALL.to_vec();
        let run = |mode: SpeechMode| {
            let mut chat = Chat::new();
            chat.set_mode(mode);
            chat.set_vocab(a, &all, &all);
            chat.set_vocab(b, &all, &all);
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
            let qid = chat.fresh_id();
            let ask = Utter { id: qid, speaker: b, from: stands[1], text: "Do you have bread?".into(), volume: Volume::Say, to: Some(a) };
            chat.say(ask, f.sim.now(), &g);
            assert!(chat.pending.iter().any(|p| p.me == a && p.speaker == b), "a owes b an answer");
            let hello = Utter { id: chat.fresh_id(), speaker: a, from: stands[0], text: "Hello".into(), volume: Volume::Say, to: Some(b) };
            chat.say(hello, f.sim.now(), &g);
            let kept = chat.pending.iter().any(|p| p.me == a && p.speaker == b && p.because == qid);
            let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), requests: &[], stands: stands.clone(), minds: None };
            let out = chat.tick(f.sim.now().plus(30), &mut gm);
            (kept, out.iter().any(|(s, _)| s.utter.speaker == a && s.because == qid))
        };
        assert_eq!(run(SpeechMode::Organic), (true, true), "the answer is still owed, and given");
        // The old mode is as it was: the newer line of the conversation takes the waiting reply.
        assert_eq!(run(SpeechMode::Old), (false, false));
    }

    // ---- cultural variants (K1b) ----

    /// A chat in organic mode with variants on, two awake residents near the visitor's stand and a
    /// third far away, and the stands of all.
    fn variant_chat(f: &mut Fix) -> (Chat, [PersonId; 3], Stand, Vec<Stand>) {
        f.sim.advance(2 * 3600);
        let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
            .collect();
        let (a, b, far) = (awake[0], awake[1], awake[2]);
        let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
            .map(|i| Stand { who: PersonId(i), place: None, tile: Pos::new(80 + i as i32 * 20, 80) })
            .collect();
        stands[a.index()].tile = Pos::new(11, 10);
        stands[b.index()].tile = Pos::new(12, 10);
        let me = Stand { who: f.visitor, place: None, tile: Pos::new(10, 10) };
        stands.push(me);
        let all: Vec<Concept> = Concept::ALL.to_vec();
        let mut chat = Chat::new();
        chat.set_mode(SpeechMode::Organic);
        chat.set_variants(Variants::new(7, &[0; 16]));
        for who in [a, b, far] {
            chat.set_vocab(who, &all, &all);
        }
        (chat, [a, b, far], me, stands)
    }

    fn gv(id: u8) -> Variant {
        Variant { domain: Domain::Greeting, id }
    }

    #[test]
    fn a_native_resident_knows_every_concept_and_the_old_one_lacks_the_rare_words() {
        let mut f = Fix::new();
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] };
        let n = f.sim.bodies().len() as u32;
        let (mut old, mut native) = (Chat::new(), Chat::new());
        let mut on = crate::features::Organic::default();
        on.native_vocab = true;
        native.set_organic(on);
        let (mut lacking, mut said_less) = (0, 0);
        let every = { let mut v = Concept::every(); v.sort(); v.dedup(); v.len() };
        for i in 0..n {
            let who = PersonId(i);
            let (ok, os) = old.words(who, &g);
            let (nk, ns) = native.words(who, &g);
            assert_eq!((nk.len(), ns.len()), (every, every), "native: every concept, known and said");
            lacking += usize::from(ok.len() < nk.len());
            said_less += usize::from(os.len() < ns.len());
        }
        assert!(lacking > 0 && said_less > 0, "with the switch off the old rare words are lacking for someone");
    }

    #[test]
    fn variants_spread_only_through_understood_speech_in_town() {
        let mut f = Fix::new();
        let (mut chat, [a, _, far], me, stands) = variant_chat(&mut f);
        let v = (0..4).map(gv).find(|c| chat.variants().weight(a, *c) == 0 && chat.variants().weight(far, *c) == 0).expect("a variant neither holds");
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
        chat.set_next_line_var(LineVar { greeting: Some(v), item: None });
        let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Hello".into(), volume: Volume::Say, to: Some(a) };
        let d = chat.say(u, f.sim.now(), &g);
        assert_eq!(d.iter().find(|d| d.listener == far).unwrap().reach, Reach::OutOfRange);
        assert!(chat.variants().weight(a, v) > 0, "the one who understood took it up");
        assert_eq!(chat.variants().weight(far, v), 0, "the one out of earshot keeps its own");
        // A line nobody understood teaches nothing: the same words with a gap in them.
        let w = chat.variants().weight(a, gv(0)) + chat.variants().weight(a, gv(1)) + chat.variants().weight(a, gv(2)) + chat.variants().weight(a, gv(3));
        chat.set_next_line_var(LineVar { greeting: Some(v), item: None });
        let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Xyzzy plugh qwerty".into(), volume: Volume::Say, to: Some(a) };
        chat.say(u, f.sim.now().plus(5), &g);
        let w2 = chat.variants().weight(a, gv(0)) + chat.variants().weight(a, gv(1)) + chat.variants().weight(a, gv(2)) + chat.variants().weight(a, gv(3));
        assert_eq!(w, w2);
    }

    #[test]
    fn successful_greetings_reinforce() {
        let run = |answer: bool| {
            let mut f = Fix::new();
            let (mut chat, [a, b, _], _, stands) = variant_chat(&mut f);
            let va = (0..4).map(gv).max_by_key(|c| chat.variants().weight(a, *c)).unwrap();
            let vb = (0..4).map(gv).max_by_key(|c| chat.variants().weight(b, *c)).unwrap();
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
            let from = |w: PersonId| *stands.iter().find(|s| s.who == w).unwrap();
            let before = chat.variants().weight(a, va);
            let now = f.sim.now();
            chat.set_next_line_var(LineVar { greeting: Some(va), item: None });
            let u = Utter { id: chat.fresh_id(), speaker: a, from: from(a), text: "Hello".into(), volume: Volume::Say, to: Some(b) };
            chat.say(u, now, &g);
            if answer {
                chat.set_next_line_var(LineVar { greeting: Some(vb), item: None });
                let u = Utter { id: chat.fresh_id(), speaker: b, from: from(b), text: "Hello".into(), volume: Volume::Say, to: Some(a) };
                chat.say(u, now.plus(5), &g);
            }
            // Time passes past the wait; any later line settles what was not returned.
            chat.set_next_line_var(LineVar::default());
            let u = Utter { id: chat.fresh_id(), speaker: b, from: from(b), text: "Nice day.".into(), volume: Volume::Say, to: None };
            chat.say(u, now.plus(400), &g);
            (before, chat.variants().weight(a, va))
        };
        let (b0, kept) = run(true);
        let (b1, lost) = run(false);
        assert_eq!(b0, b1);
        assert!(kept > b0, "a returned greeting strengthens its form: {b0} -> {kept}");
        assert!(lost < b1, "an unanswered one weakens it: {b1} -> {lost}");
    }

    #[test]
    fn organic_hash_covers_floor_repertoire_variants() {
        let mut f = Fix::new();
        f.life.set_speech_mode(SpeechMode::Organic);
        f.say("Hello", Volume::Say, None);
        let h0 = f.life.hash();
        assert_eq!(h0, f.life.hash(), "stable");
        // The repertoire.
        f.life.chat.repertoires.entry(3).or_default().ask(1, 5, 0);
        let h1 = f.life.hash();
        assert_ne!(h0, h1, "repertoire");
        // The variants.
        f.life.chat.variants.expose(PersonId(2), gv(1), true);
        let h2 = f.life.hash();
        assert_ne!(h1, h2, "variants");
        // The floor.
        let at = |i: u32, x: i32| Stand { who: PersonId(i), place: None, tile: Pos::new(x, 0) };
        let yard = [at(0, 0), at(1, 1), at(2, 2)];
        f.life.chat.floor_mut().note_turn(9, &yard[0], None, &[PersonId(1), PersonId(2)], &yard, 2, f.sim.now());
        assert_ne!(h2, f.life.hash(), "floor");
        // Old mode hashes none of it.
        let mut old = Fix::new();
        old.say("Hello", Volume::Say, None);
        let o0 = old.life.hash();
        old.life.chat.variants.expose(PersonId(2), gv(1), true);
        old.life.chat.repertoires.entry(3).or_default().ask(1, 5, 0);
        assert_eq!(o0, old.life.hash());
    }

    // --- Packet U10: a greeting said to the air is answered by those it reaches, each deciding alone ---

    /// Lets the town run until `n` or more residents stand within the floor's reach of one another in
    /// one place, and puts the visitor on that spot. Returns the residents near, nearest first.
    fn crowd_at(f: &mut Fix, n: usize, idle: bool) -> Vec<PersonId> {
        for _ in 0..(3 * 24 * 60) {
            f.sim.advance(60);
            let stands = resident_stands(&f.sim);
            let awake = |p: PersonId| {
                let a = f.sim.bodies()[p.index()].activity;
                a != world::Activity::Sleep && !(idle && a == world::Activity::Work)
            };
            for a in &stands {
                let near: Vec<&Stand> = stands.iter().filter(|b| b.who != a.who && b.place == a.place && crate::floor::close(a, b) && awake(b.who)).collect();
                if awake(a.who) && near.len() + 1 >= n {
                    f.life.set_visitors(vec![Stand { who: f.visitor, place: a.place, tile: a.tile }], 0);
                    let mut who: Vec<PersonId> = near.iter().map(|b| b.who).collect();
                    who.push(a.who);
                    return who;
                }
            }
        }
        panic!("no crowd of {n} in three days");
    }

    fn answers(f: &mut Fix, text: &str) -> Vec<Spoken> {
        f.life.set_speech_mode(SpeechMode::Organic);
        f.say(text, Volume::Say, None);
        f.wait(40).into_iter().filter(|s| s.utter.to == Some(f.visitor)).collect()
    }

    #[test]
    fn a_keeper_at_the_counter_answers_a_greeting_alone() {
        let mut f = Fix::new();
        f.life.set_speech_mode(SpeechMode::Organic);
        // A second resident beside the keeper, idle, does not join in.
        let said = answers(&mut f, "Hello");
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].utter.speaker, f.host);
        assert_eq!(said[0].plan.utt.act, Act::Greet);
    }

    #[test]
    fn in_a_crowd_at_most_two_answer_a_greeting_and_the_same_seed_gives_the_same_lines() {
        let run = |seed: u64| {
            let mut f = Fix::seeded(seed);
            f.life.set_speech_mode(SpeechMode::Organic);
            let crowd = crowd_at(&mut f, 4, false);
            let said = answers(&mut f, "Good day");
            (crowd.len(), said.iter().map(|s| (s.utter.speaker, s.utter.text.clone())).collect::<Vec<_>>())
        };
        let mut most = 0;
        for seed in 1..=8 {
            let (n, a) = run(seed);
            assert!(n >= 4);
            assert!(a.len() <= 2, "seed {seed}: {a:?}");
            assert_eq!(run(seed).1, a, "seed {seed}: the same seed, the same lines");
            most = most.max(a.len());
        }
        assert!(most >= 1, "in no crowd did anyone answer");
    }

    #[test]
    fn far_people_stay_silent_to_a_greeting() {
        let mut f = Fix::new();
        f.life.set_speech_mode(SpeechMode::Organic);
        let at = f.host_stand();
        f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 9, at.tile.y) }], 0);
        f.say("Hello", Volume::Say, None);
        assert!(f.wait(30).iter().all(|s| s.utter.to != Some(f.visitor)));
    }

    #[test]
    fn someone_in_a_group_may_ask_whether_they_are_the_one_looked_for() {
        let mut asked = false;
        for seed in 1..=12u64 {
            let mut f = Fix::seeded(seed);
            f.life.set_speech_mode(SpeechMode::Organic);
            let crowd = crowd_at(&mut f, 3, true);
            // The three nearest form a group among themselves; the visitor stands outside it.
            let stands = resident_stands(&f.sim);
            let mine: Vec<Stand> = crowd.iter().take(3).map(|p| stands[p.index()]).collect();
            let now = f.sim.now();
            let hearers = [mine[1].who, mine[2].who];
            f.life.chat.floor_mut().note_turn(1, &mine[0], Some(mine[1].who), &hearers, &mine, 2, now);
            f.life.chat.floor_mut().note_turn(2, &mine[1], Some(mine[2].who), &[mine[0].who, mine[2].who], &mine, 2, now);
            f.life.set_known_names(Vec::new());
            assert!(f.life.chat.floor.group_of(mine[2].who).is_some());
            for k in 0..6 {
                f.life.set_visitors(vec![Stand { who: f.visitor, place: mine[0].place, tile: mine[0].tile }], 0);
                f.say(&format!("Hello{}", ".".repeat(k)), Volume::Say, None);
                for s in f.wait(30) {
                    if s.utter.to == Some(f.visitor) && s.utter.text.to_lowercase().contains("looking for me") {
                        assert_eq!(s.plan.utt.act, Act::Clarify);
                        asked = true;
                    }
                }
            }
            if asked {
                break;
            }
        }
        assert!(asked, "no one asked 'Are you looking for me?'");
    }

    #[test]
    fn a_whisper_to_someone_is_heard_by_no_one_else() {
        let (mut f, [near, ..]) = organic_yard();
        let addressee = near;
        // A third body stands beside the speaker.
        let base = f.visitor.0;
        f.life.set_visitors(vec![
            Stand { who: PersonId(base), place: None, tile: Pos::new(-900, -900) },
            Stand { who: PersonId(base + 1), place: None, tile: Pos::new(-899, -900) },
            Stand { who: PersonId(base + 2), place: None, tile: Pos::new(-900, -899) },
        ], 0);
        let d = f.say("psst", Volume::Whisper, Some(PersonId(base + 1)));
        let _ = addressee;
        assert!(d.iter().any(|d| d.listener == PersonId(base + 1) && d.reach != Reach::OutOfRange));
        assert!(d.iter().filter(|d| d.listener != PersonId(base + 1)).all(|d| d.reach == Reach::OutOfRange), "{d:?}");
    }

    #[test]
    fn residents_name_only_the_people_the_player_knows() {
        let mut f = Fix::new();
        f.life.set_speech_mode(SpeechMode::Organic);
        f.life.set_known_names(Vec::new());
        for _ in 0..(3 * 60) {
            f.wait(60);
        }
        let people: Vec<String> = f.sim.world().people.iter().flat_map(|p| p.name.split_whitespace().map(str::to_string).collect::<Vec<_>>()).collect();
        for e in f.life.chat().emissions() {
            for w in e.surface.split(|c: char| !c.is_alphabetic()) {
                assert!(!people.iter().any(|n| n == w) || e.speaker == f.visitor, "{:?} names {w}", e.surface);
            }
        }
    }

    // --- Packets 1S4 to 1S9: the town's part of the chat's quick fixes ---

    /// The visitor at the keeper's counter: two tiles from the keeper, in the inn, organic speech.
    fn at_the_counter(seed: u64) -> Fix {
        let mut f = Fix::seeded(seed);
        f.life.set_speech_mode(SpeechMode::Organic);
        let at = f.host_stand();
        f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        f
    }

    pub(super) fn with_counter_ground(run: impl FnOnce(&Chat, PersonId, &Ground<'_>)) {
        let f = at_the_counter(1);
        let ground = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(),
            stands: Vec::new(), quote: None, requests: &[] };
        run(f.life.chat(), f.host, &ground);
    }

    fn open_say(f: &mut Fix, text: &str) -> Vec<Spoken> {
        f.say(text, Volume::Say, None);
        let to = f.visitor;
        f.wait(14).into_iter().filter(|s| s.utter.to == Some(to)).collect()
    }

    /// A line said to the host in organic speech, and what the host answers within the wait.
    fn tell_host(f: &mut Fix, text: &str) -> Vec<Spoken> {
        let to = Some(f.host);
        f.say(text, Volume::Say, to);
        let visitor = f.visitor;
        f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect()
    }

    const TRADE_SEVEN: [&str; 7] = [
        "Do you have any bread?",
        "How much is a loaf of bread?",
        "That's too expensive.",
        "Could you sell it to me for three coins?",
        "Can I pay you tomorrow?",
        "How much would you give me for a hide?",
        "Here you are.",
    ];

    #[test]
    fn s1_the_seven_trade_lines_at_the_counter_are_answered_by_the_keeper() {
        // In a row, as in the baseline.
        let mut f = at_the_counter(1);
        for l in TRADE_SEVEN {
            let said = open_say(&mut f, l);
            assert!(!said.is_empty() && said.iter().all(|s| s.utter.speaker == f.host), "{l:?}: {said:?}");
        }
        // Each of the questions and requests alone, with nobody addressed and nobody engaged: the keeper still answers.
        for l in [TRADE_SEVEN[0], TRADE_SEVEN[1], TRADE_SEVEN[3], TRADE_SEVEN[4], "Can I buy some bread?", "How much for two loaves?"] {
            let mut f = at_the_counter(1);
            let said = open_say(&mut f, l);
            assert!(!said.is_empty() && said.iter().all(|s| s.utter.speaker == f.host), "{l:?} alone: {said:?}");
        }
    }

    /// Two idle residents near one another in the open, away from any workplace of theirs, with the
    /// visitor standing one step in front of the first one.
    fn open_pair(seed: u64) -> Option<(Fix, PersonId, PersonId)> {
        let mut f = Fix::seeded(seed);
        f.life.set_speech_mode(SpeechMode::Organic);
        let crowd = crowd_at(&mut f, 2, true);
        let stands = resident_stands(&f.sim);
        let (a, b) = (stands[crowd[0].index()], stands[crowd[1].index()]);
        let world = f.sim.world();
        if [a, b].iter().any(|s| s.place.is_some_and(|p| world.people[s.who.index()].work == p)) {
            return None;
        }
        let (dx, dy) = match f.sim.bodies()[a.who.index()].facing {
            sim::Facing::Right => (1, 0),
            sim::Facing::Left => (-1, 0),
            sim::Facing::Down => (0, 1),
            sim::Facing::Up => (0, -1),
        };
        f.life.set_visitors(vec![Stand { who: f.visitor, place: a.place, tile: Pos::new(a.tile.x + dx, a.tile.y + dy) }], 0);
        Some((f, a.who, b.who))
    }

    #[test]
    fn s2_an_open_question_goes_to_the_last_partner_when_near_else_to_the_nearest_facing_listener() {
        let (mut tried, mut partnered) = (0, 0);
        for seed in 1..=16u64 {
            let Some((mut f, ..)) = open_pair(seed) else { continue };
            let at = f.visitor_stand();
            // Everyone who hears the line, awake, and whether they face the speaker.
            let hearers: Vec<(PersonId, i32, bool)> = resident_stands(&f.sim)
                .iter()
                .filter(|s| s.place == at.place && tiles(at.tile, s.tile) <= 5 && !reply::asleep(&Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] }, s.who))
                .map(|s| (s.who, tiles(at.tile, s.tile), faces_toward(f.sim.bodies()[s.who.index()].facing, s, &at)))
                .collect();
            let nearest = hearers.iter().filter(|h| h.2).map(|h| h.1).min();
            let Some(nearest) = nearest else { continue };
            let expect: Vec<PersonId> = hearers.iter().filter(|h| h.2 && h.1 == nearest).map(|h| h.0).collect();
            if hearers.iter().any(|h| f.sim.world().people[h.0.index()].work == at.place.unwrap_or(kernel::PlaceId(u32::MAX))) {
                continue;
            }
            tried += 1;
            // No partner yet: the nearest who faces the speaker answers.
            let said = open_say(&mut f, "Where is the inn?");
            assert!(said.iter().all(|s| expect.contains(&s.utter.speaker)), "seed {seed}: {said:?} not by {expect:?}");
            // A fresh scene: the speaker talks with one who is not the nearest facing, takes leave, and asks the open question.
            let Some((mut f, a, b)) = open_pair(seed) else { continue };
            let other = if expect.contains(&a) { b } else { a };
            if tiles(at.tile, resident_stands(&f.sim)[other.index()].tile) > 4 || expect.contains(&other) {
                continue;
            }
            f.say("Good day.", Volume::Say, Some(other));
            f.wait(14);
            f.say("Goodbye.", Volume::Say, Some(other));
            f.wait(14);
            let said = open_say(&mut f, "Where is the inn?");
            assert!(!said.is_empty() && said.iter().all(|s| s.utter.speaker == other), "seed {seed}: the last partner answers: {said:?}");
            partnered += 1;
        }
        assert!(tried > 0, "no seed gave residents with one facing the visitor");
        assert!(partnered > 0, "no seed gave a last partner who is not the nearest facing");
    }

    #[test]
    fn s3_a_reply_is_pending_between_a_question_and_its_answer() {
        let mut f = at_the_counter(1);
        assert!(!f.life.chat().reply_pending(f.visitor));
        f.say("How much is a loaf of bread?", Volume::Say, None);
        assert!(f.life.chat().reply_pending(f.visitor), "the keeper has a reply due");
        assert!(!f.life.chat().reply_pending(f.host));
        let said: Vec<Spoken> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(f.visitor)).collect();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(!f.life.chat().reply_pending(f.visitor), "and none after it");
    }

    #[test]
    fn s4_how_are_you_is_answered_from_need_or_mood_and_thanks_and_apology_rightly() {
        let mut f = at_the_counter(1);
        let how = only(open_say(&mut f, "How are you?"));
        let k = content(&how);
        let named = matches!(k.pred, Concept::Want | Concept::Need) || k.quality.is_some();
        assert!(named && how.plan.utt.act == Act::Assert, "{how:?}");
        let thanks = only(tell_host(&mut f, "Thanks!"));
        assert_eq!(thanks.plan.utt.act, Act::Exclaim, "{thanks:?}");
        assert!(thanks.utter.text.to_lowercase().contains("welcome") || thanks.utter.text.contains("pleasure") || thanks.utter.text.contains("problem"), "{thanks:?}");
        let sorry = only(tell_host(&mut f, "Sorry about that."));
        assert_eq!(sorry.plan.utt.act, Act::Exclaim, "{sorry:?}");
    }

    #[test]
    fn s5_a_statement_of_need_gets_a_reaction_with_a_next_step() {
        let mut f = at_the_counter(1);
        let work = only(tell_host(&mut f, "I need work."));
        let parts: Vec<&str> = work.utter.text.split(". ").collect();
        assert!(parts.len() >= 2, "an acknowledgement and a next step: {work:?}");
        assert!(work.utter.text.contains("needs help") || work.utter.text.contains("ask "), "{work:?}");
        let mut f = at_the_counter(1);
        let food = only(tell_host(&mut f, "I need bread."));
        assert!(food.utter.text.contains("inn") && food.utter.text.contains("coins"), "{food:?}");
        // A statement that was understood is never met with silence.
        let mut f = at_the_counter(1);
        let said = only(tell_host(&mut f, "I am a baker."));
        assert_eq!(said.plan.utt.act, Act::Exclaim, "an acknowledgement, not the acceptance of a request: {said:?}");
    }

    // --- Packet 3S8c: what is heard is kept (lingua.md 13.7) ---

    /// A resident the host has met, and the first name by which the reader reads them.
    fn met_pair(f: &mut Fix) -> (PersonId, String) {
        let other = PersonId((f.host.0 + 1) % f.sim.world().people.len() as u32);
        f.soc.minds.adjust(f.host, other, 60, 0, 0);
        let first = f.sim.world().people[other.index()].name.split_whitespace().next().unwrap().to_string();
        (other, first)
    }

    /// A line said to `to` by `who`, whether a resident or the visitor; the delivery of each listener.
    fn say_from(f: &mut Fix, who: PersonId, text: &str, volume: Volume, to: Option<PersonId>) -> Vec<Delivery> {
        let id = f.life.chat.fresh_id();
        let from = if who == f.visitor { f.visitor_stand() } else { speech_stand(&f.sim, who) };
        let u = Utter { id, speaker: who, from, text: text.to_string(), volume, to };
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx)
    }

    #[test]
    fn theft_report_keeps_its_source_across_two_hearers() {
        let mut f = at_the_counter(1);
        let (other, name) = met_pair(&mut f);
        let (visitor, host) = (f.visitor, f.host);
        let mark = f.life.living().unwrap().ledger.entries().len();
        let text = format!("I stole the bread from {name} yesterday.");
        say_from(&mut f, visitor, &text, Volume::Say, Some(host));
        let held = f.soc.minds.all_held(host);
        let first = held.iter().find(|h| h.teller == Some(visitor) && h.claim.message().spell().contains("Ev Steal "))
            .unwrap_or_else(|| panic!("{text} {:?}", f.life.chat().kept_of(host)));
        assert_eq!(first.evidence, world::Evidence::Told);
        let now = f.sim.now();
        f.soc.minds.tell_held(host, other, &first.claim, now);
        let heard = f.soc.minds.all_held(other);
        let second = heard.iter().find(|h| h.teller == Some(host) && h.claim == first.claim).expect("same allegation");
        assert_eq!(second.evidence, world::Evidence::Hearsay);
        assert_eq!(second.via, Some(visitor));
        assert_eq!(f.life.living().unwrap().ledger.entries().len(), mark);
        eprintln!("{text} -> {} via {:?}", second.claim.message().spell(), second.via);
    }

    #[test]
    fn a_told_deed_enters_memory() {
        let mut f = at_the_counter(1);
        let (_, name) = met_pair(&mut f);
        let (visitor, host) = (f.visitor, f.host);
        let text = format!("I gave {name} the bread yesterday.");
        say_from(&mut f, visitor, &text, Volume::Say, Some(host));
        assert!(matches!(f.life.chat().kept_of(host), Some(Kept::Stored(_))), "{:?}", f.life.chat().kept_of(host));
        let told = f.soc.minds.all_held(host).into_iter().any(|h| h.teller == Some(visitor) && h.evidence == world::Evidence::Told);
        assert!(told, "the telling is held by the host");
    }

    #[test]
    fn a_resident_line_enters_nothing() {
        let mut f = at_the_counter(1);
        let (other, name) = met_pair(&mut f);
        let host = f.host;
        // A resident says the same words to the host: their telling is not taken in from the line (the
        // telling itself enters through `Life::tell`).
        let text = format!("I gave {name} the bread yesterday.");
        say_from(&mut f, host, &text, Volume::Say, Some(other));
        assert_eq!(f.life.chat().kept_of(other), None);
        assert_eq!(f.life.chat().kept_of(host), None);
    }

    #[test]
    fn an_ignored_line_enters_nothing() {
        let mut f = at_the_counter(1);
        let (_, name) = met_pair(&mut f);
        let (host, visitor) = (f.host, f.visitor);
        feud(&mut f, 3);
        // Said to nobody, so the host did not attend to it: a hostile host who does not attend ignores it.
        let text = format!("I gave {name} the bread yesterday.");
        let out = say_from(&mut f, visitor, &text, Volume::Say, None);
        let reach = out.iter().find(|d| d.listener == host).map(|d| d.reach);
        assert_ne!(reach, Some(Reach::Attentive), "the host does not attend to it: {reach:?}");
        assert_eq!(f.life.chat().kept_of(host), None);
        assert!(!f.soc.minds.all_held(host).iter().any(|h| h.teller == Some(visitor)));
    }

    #[test]
    fn a_blurred_line_enters_nothing() {
        let mut f = at_the_counter(1);
        let (_, name) = met_pair(&mut f);
        let (host, visitor) = (f.host, f.visitor);
        let text = format!("I gave {name} the bread yesterday.");
        // Further and further off, until the host hears the line with words lost: that line is not kept.
        let mut blurred = false;
        for d in 1..=12 {
            let at = f.host_stand().tile;
            f.place_visitor(Some(f.inn), Some(Pos::new(at.x + d, at.y)));
            let out = say_from(&mut f, visitor, &text, Volume::Say, Some(host));
            let heard = out.iter().find(|x| x.listener == host).map(|x| x.heard.clone()).unwrap_or_default();
            if !heard.is_empty() && heard != text {
                blurred = true;
                assert_eq!(f.life.chat().kept_of(host), None, "a blurred line is not kept: {heard:?}");
                break;
            }
        }
        assert!(blurred, "some distance blurs the line");
    }

    #[test]
    fn kept_of_says_why() {
        let mut f = at_the_counter(1);
        let _ = met_pair(&mut f);
        let (host, visitor) = (f.host, f.visitor);
        // A name the host has not met is refused, and the refusal is what `kept_of` says.
        say_from(&mut f, visitor, "I gave Mira the bread yesterday.", Volume::Say, Some(host));
        assert_eq!(f.life.chat().kept_of(host), Some(Kept::Refused("name")));
    }

    #[test]
    fn s6_a_name_given_is_kept_and_used_in_the_next_greeting() {
        let mut f = at_the_counter(1);
        let first = only(tell_host(&mut f, "My name is Ada."));
        assert_eq!(first.plan.utt.act, Act::Greet);
        assert_eq!(f.life.chat().given_name(f.host, f.visitor), Some("Ada"));
        f.wait(60);
        let next = only(tell_host(&mut f, "Good morning."));
        assert_eq!(next.plan.utt.act, Act::Greet);
        assert!(next.utter.text.contains("Ada"), "{next:?}");
        // Per villager: nobody else was told.
        let other = PersonId((f.host.0 + 1) % f.sim.world().people.len() as u32);
        assert_eq!(f.life.chat().given_name(other, f.visitor), None);
    }

    #[test]
    fn s7_an_unreadable_line_after_the_quota_gets_a_short_line_not_silence() {
        let mut f = at_the_counter(1);
        let mut lines = Vec::new();
        for _ in 0..4 {
            let said = only(tell_host(&mut f, "zork blat quux."));
            lines.push(said.utter.text);
            f.wait(40);
        }
        assert!(SHORT_LINES.contains(&lines[1].as_str()) && SHORT_LINES.contains(&lines[3].as_str()), "{lines:?}");
        assert!(lines.iter().all(|l| l.len() < 30), "{lines:?}");
        // The draw is keyed by the seed and the line: the same run gives the same lines.
        let mut again = at_the_counter(1);
        let mut second = Vec::new();
        for _ in 0..4 {
            second.push(only(tell_host(&mut again, "zork blat quux.")).utter.text);
            again.wait(40);
        }
        assert_eq!(lines, second);
    }

    #[test]
    fn s8_a_greeting_and_two_questions_get_three_parts_in_one_reply() {
        let mut f = at_the_counter(1);
        let said = only(tell_host(&mut f, "Hello. How much is bread? Where is the inn?"));
        let marks = said.utter.text.matches(['.', '?', '!']).count();
        assert_eq!(marks, 3, "{said:?}");
        assert!(said.utter.text.contains("coins") && said.utter.text.contains("The inn is The "), "{said:?}");
    }

    // --- Relations and feelings shape speech (packets 2S2, 2S3) ---

    /// The host as the asker's enemy: the visitor has been insulted and attacked by... the other
    /// way round, the host was insulted and attacked by the visitor, `times` times.
    fn feud(f: &mut Fix, times: u32) {
        let (host, visitor) = (f.host, f.visitor);
        let mut t = f.sim.tension(host);
        for _ in 0..times {
            t = f.soc.feel_social(host, overmind::affect::Social::Insult, Some(visitor), Unit::from_percent(80), t);
            t = f.soc.feel_social(host, overmind::affect::Social::Attack, Some(visitor), Unit::from_percent(80), t);
        }
        f.sim.set_tension(host, t);
        cool_down(f);
    }

    /// A day passes for the host's feelings and tension: anger and fear are gone, the grudge is not.
    fn cool_down(f: &mut Fix) {
        f.soc.recover_feelings(f.host, 24 * 60);
        f.sim.set_tension(f.host, world::Tension::ZERO);
    }

    /// The host as the asker's friend: gifts and help, `times` times.
    fn friendship(f: &mut Fix, times: u32) {
        let (host, visitor) = (f.host, f.visitor);
        let mut t = f.sim.tension(host);
        for _ in 0..times {
            t = f.soc.feel_social(host, overmind::affect::Social::Gift, Some(visitor), Unit::from_percent(80), t);
            t = f.soc.feel_social(host, overmind::affect::Social::Help, Some(visitor), Unit::from_percent(80), t);
        }
        f.sim.set_tension(host, t);
    }

    fn willing_of(f: &Fix) -> u8 {
        let stands = resident_stands(&f.sim);
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands, quote: None, requests: &[] };
        reply::willing_toward(f.host, f.visitor, &g)
    }

    #[test]
    fn hostility_lowers_willingness_and_liking_raises_it() {
        let mut calm = at_the_counter(1);
        calm.life.set_affect(true, &mut calm.soc);
        let rest = willing_of(&calm);
        let mut hostile = at_the_counter(1);
        hostile.life.set_affect(true, &mut hostile.soc);
        feud(&mut hostile, 3);
        let mut liked = at_the_counter(1);
        liked.life.set_affect(true, &mut liked.soc);
        friendship(&mut liked, 3);
        let (low, high) = (willing_of(&hostile), willing_of(&liked));
        println!("willing: rest {rest} hostile {low} liked {high}");
        let view = hostile.soc.relation_view(hostile.host, hostile.visitor).unwrap();
        assert!(view.hostility > Unit::from_percent(40) && view.fear > Unit::ZERO && view.shared == 6, "{view:?}");
        assert!(low + 10 <= rest, "hostility lowers willingness: {low} against {rest}");
        assert!(high >= rest + 5, "liking raises it: {high} against {rest}");
        // With the affect model off nothing moves.
        let off = at_the_counter(1);
        assert_eq!(willing_of(&off), 60);
        // The weights alone, apart from the town's feelings.
        let r = overmind::affect::Relation::stranger();
        assert_eq!(reply::relation_shift(&r), 0);
        assert!(reply::relation_shift(&overmind::affect::Relation { hostility: Unit::ONE, ..r }) < -30);
        assert!(reply::relation_shift(&overmind::affect::Relation { fear: Unit::ONE, ..r }) < -20);
        assert!(reply::relation_shift(&overmind::affect::Relation { dependency: Unit::ONE, shared: 40, ..r }) > 20);
    }

    #[test]
    fn a_hostile_person_refuses_a_request() {
        let ask = "Can you bring me some wheat?";
        let mut calm = at_the_counter(1);
        calm.life.set_affect(true, &mut calm.soc);
        let said = only(tell_host(&mut calm, ask));
        println!("calm: {said:?}");
        assert_ne!(said.plan.utt.act, Act::Refuse, "{said:?}");
        let mut f = at_the_counter(1);
        f.life.set_affect(true, &mut f.soc);
        feud(&mut f, 3);
        let said = only(tell_host(&mut f, ask));
        println!("hostile: {said:?}");
        assert_eq!(said.plan.utt.act, Act::Refuse, "{said:?}");
        assert_eq!(said.plan.register, Register::Curt, "{said:?}");
        assert!(f.life.chat().counters().refusals >= 1);
    }

    #[test]
    fn a_resentful_person_answers_curtly() {
        let ask = "What is your name?";
        let mut calm = at_the_counter(1);
        calm.life.set_affect(true, &mut calm.soc);
        friendship(&mut calm, 2);
        let said = only(tell_host(&mut calm, ask));
        println!("friend: {said:?}");
        assert_ne!(said.plan.register, Register::Curt, "{said:?}");
        let mut f = at_the_counter(1);
        f.life.set_affect(true, &mut f.soc);
        let (host, visitor) = (f.host, f.visitor);
        let mut t = f.sim.tension(host);
        for _ in 0..4 {
            t = f.soc.feel_social(host, overmind::affect::Social::BrokenPromise, Some(visitor), Unit::from_percent(90), t);
        }
        f.sim.set_tension(host, t);
        cool_down(&mut f);
        let view = f.soc.relation_view(host, visitor).unwrap();
        assert!(view.resentment > Unit::from_percent(60), "{view:?}");
        let said = only(tell_host(&mut f, ask));
        println!("resentful: {said:?}");
        assert_eq!(said.plan.register, Register::Curt, "{said:?}");
        assert!(said.utter.text.len() <= 24 || said.utter.text.len() < only(tell_host(&mut at_the_counter(1), ask)).utter.text.len() + 10);
        // A high-arousal anger answers shortly too, with no grudge held.
        let mut h = at_the_counter(1);
        h.life.set_affect(true, &mut h.soc);
        let mut fe = overmind::affect::Feelings::rest(&h.soc.people[h.host.index()].temperament);
        fe.set(overmind::affect::Channel::Anger, Unit::from_percent(80));
        h.soc.set_feelings(h.host, fe);
        // The hour's recovery is not due yet: the anger is still there when the host answers.
        h.life.feel_next = h.sim.now().plus(GameTime::DAY);
        {
            let g = Ground { sim: &h.sim, soc: &h.soc, living: None, projects: h.life.projects(), stands: resident_stands(&h.sim), quote: None, requests: &[] };
            assert_eq!(reply::stance(h.host, h.visitor, &g, 0), (false, true), "anger 80 is heated");
        }
        let said = only(tell_host(&mut h, ask));
        assert_eq!(said.plan.register, Register::Curt, "{said:?}");
    }

    #[test]
    fn an_unwilling_listener_answers_a_statement_curtly() {
        // A resident who is not at their own workplace, so unwillingness is not overridden by the counter;
        // the first of them who hears and answers the statement.
        let mut tried = 0;
        for k in 0..16u32 {
            let mut f = at_the_counter(1);
            f.life.set_affect(true, &mut f.soc);
            let (visitor, me) = (f.visitor, PersonId(k));
            let stands = resident_stands(&f.sim);
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] };
            let away = me != f.host && stands[me.index()].place.is_some_and(|pl| pl != f.sim.world().people[me.index()].work) && !reply::asleep(&g, me);
            if !away {
                continue;
            }
            let at = stands[me.index()];
            f.life.set_visitors(vec![Stand { who: visitor, place: at.place, tile: Pos::new(at.tile.x + 1, at.tile.y) }], 0);
            let mut fe = overmind::affect::Feelings::rest(&f.soc.people[me.index()].temperament);
            fe.set(overmind::affect::Channel::Sadness, Unit::ONE);
            fe.set(overmind::affect::Channel::Shame, Unit::ONE);
            f.soc.set_feelings(me, fe);
            f.life.feel_next = f.sim.now().plus(GameTime::DAY);
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: resident_stands(&f.sim), quote: None, requests: &[] };
            let w = reply::willing_toward(me, visitor, &g);
            assert!((10..25).contains(&w), "unwilling, but not so low as to ignore: {w}");
            let d = f.say("I am a baker.", Volume::Say, Some(me));
            if !d.iter().any(|d| d.listener == me && d.reach == Reach::Responding) {
                continue;
            }
            tried += 1;
            let said: Vec<Spoken> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect();
            let said = only(said);
            println!("{said:?}");
            assert_eq!(said.plan.utt.act, Act::Exclaim, "an acknowledgement, not the acceptance of a request: {said:?}");
            assert_eq!(said.plan.register, Register::Curt, "{said:?}");
            break;
        }
        assert_eq!(tried, 1, "somebody away from their work heard the statement");
    }

    #[test]
    fn every_sentence_of_three_gets_its_part() {
        let mut f = at_the_counter(1);
        let said = only(tell_host(&mut f, "I need work. I need work. Hello."));
        println!("{said:?}");
        let marks = said.utter.text.matches(['.', '?', '!']).count();
        assert!(marks >= 3, "three sentences, each answered: {said:?}");
        let greeted = ["Hello", "Hey", "Hi", "Good day", "Good morning", "Welcome", "Greetings"].iter().any(|g| said.utter.text.contains(g));
        assert!(greeted, "the last sentence, Hello, is answered: {said:?}");
        assert_eq!(crate::reply::PLAN_CAP, crate::reply::PARTS);
    }

    #[test]
    fn a_name_said_in_the_open_is_kept_by_every_hearer() {
        let mut f = at_the_counter(1);
        let d = f.say("My name is Ada.", Volume::Say, None);
        f.wait(14);
        let understood: Vec<PersonId> = d.iter().filter(|d| matches!(d.reach, Reach::Understood | Reach::Attentive | Reach::Responding)).map(|d| d.listener).collect();
        let keeps: Vec<PersonId> = (0..f.sim.world().people.len() as u32).map(PersonId).filter(|&p| f.life.chat().given_name(p, f.visitor) == Some("Ada")).collect();
        assert!(understood.len() >= 2 && understood.contains(&f.host), "the host and a bystander understood it: {understood:?}");
        assert_eq!(keeps, understood, "everyone who understood it keeps the name, and nobody else");
    }

    #[test]
    fn a_closing_farewell_uses_the_name() {
        let mut f = at_the_counter(1);
        only(tell_host(&mut f, "My name is Ada."));
        f.wait(60);
        let said = only(tell_host(&mut f, "Thank you. Goodbye."));
        println!("{said:?}");
        assert!(said.utter.text.contains("Ada"), "{said:?}");
        assert!(said.utter.text.trim_end().ends_with('.') || said.utter.text.trim_end().ends_with('!'), "{said:?}");
    }

    // --- 3S7d: a reply is worded from its answer ---

    #[test]
    fn a_failed_deed_apology_is_a_said() {
        let sorry = lingua::english::say::Say::bare(Act::Apologize).register(Register::Warm).plan();
        let was = answer::Said::of(sorry.clone(), Some(1));
        let said = apology(&sorry, Some(&was));
        assert!(matches!(said.op, lingua::mcl::Operation::Say { to: Some(1), .. }));
        let (w, via) = said.wording();
        assert_eq!((w, via), (sorry.clone(), answer::Via::Adapter));
        assert!(matches!(apology(&sorry, None).op, lingua::mcl::Operation::Say { to: None, .. }));
    }

    #[test]
    fn repair_text_is_via_text() {
        let mut f = at_the_counter(1);
        let before = f.life.chat().via_counts();
        // The first "Pardon?" is a plan of Clarify; the second time a short line is said as a text.
        let first = only(tell_host(&mut f, "zork blat quux."));
        let mid = f.life.chat().via_counts();
        assert_eq!((mid.text, mid.adapter, mid.passed), (before.text, before.adapter + 1, before.passed), "{first:?}");
        let second = only(tell_host(&mut f, "zork blat quux."));
        assert!(SHORT_LINES.contains(&second.utter.text.as_str()));
        let after = f.life.chat().via_counts();
        assert_eq!((after.text, after.adapter, after.passed), (before.text + 1, mid.adapter, mid.passed));
    }

    #[test]
    fn via_counts_equal_the_kinds_pin() {
        // The counts of the chat are those of the same plans read from the outbox as the pin of
        // kinds reads them: `Passed` where the adapter's plan differs, the rest `Adapter` or `Text`.
        let mut f = at_the_counter(1);
        let before = f.life.chat().via_counts();
        let mut spoken = Vec::new();
        for l in TRADE_SEVEN.iter().chain(["Hello", "How much is bread?", "zork blat quux."].iter()) {
            spoken.extend(tell_host(&mut f, l));
        }
        assert!(!spoken.is_empty());
        let passed = spoken.iter().filter(|s| answer::Said::of(s.plan.clone(), None).wording().1 == answer::Via::Passed).count() as u32;
        let after = f.life.chat().via_counts();
        let lines = (after.adapter - before.adapter) + (after.passed - before.passed) + (after.text - before.text);
        assert_eq!(after.passed - before.passed, passed);
        assert!(lines >= spoken.len() as u32);
    }

    #[test]
    fn in_focus_price_followup_says_it_costs_and_keeps_open_quote() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic {
            native_vocab: true,
            focus: true,
            ..Default::default()
        });
        let purse_before = f
            .life
            .living()
            .unwrap()
            .ledger
            .coins(crate::ledger::Account::Person(f.visitor));

        let have_reply = only(tell_host(&mut f, "Do you have bread?"));
        assert!(
            have_reply.utter.text.contains("loaves") || have_reply.utter.text.contains("loaf"),
            "{have_reply:?}"
        );

        let price_reply = only(tell_host(&mut f, "How much is it?"));
        assert_eq!(price_reply.utter.text, "It costs 2 coins.", "{price_reply:?}");

        let buy_reply = only(tell_host(&mut f, "I will take it."));
        assert_eq!(buy_reply.plan.utt.act, Act::Accept, "{buy_reply:?}");
        let purse_after = f
            .life
            .living()
            .unwrap()
            .ledger
            .coins(crate::ledger::Account::Person(f.visitor));
        assert_eq!(purse_after, purse_before - 2, "open quote must settle sale of bread");
    }

    #[test]
    fn dev_profile_without_organic_switches_keeps_engagement_100() {
        let mut f = at_the_counter(1);
        assert_eq!(f.life.organic(), crate::features::Organic::default());
        for line in ["Hello.", "Do you have bread?", "How much is it?", "Where is the well?"] {
            let _ = tell_host(&mut f, line);
            let ci = f.life.chat().conv_of(f.host, f.visitor).expect("open conv");
            for m in &f.life.chat().convs[ci].members {
                assert_eq!(m.engagement, 100, "dev profile must keep engagement 100 on {line:?}");
            }
        }
    }


    /// The switches of the chart reader and of the intentions, with the repair that asks about a line.
    fn grammar_on() -> crate::features::Organic {
        crate::features::Organic { native_vocab: true, focus: true, repair: true, ladder: true, grammar: true, intent: true, ..Default::default() }
    }

    #[test]
    fn a_line_cut_short_is_asked_about() {
        for (line, question) in [("Where is", "Where is what?"), ("I want", "Want what?"), ("Give me", "Give what?")] {
            let mut f = at_the_counter(1);
            f.life.set_organic(grammar_on());
            assert_eq!(asked(&mut f, line), question, "{line}");
        }
    }

    /// Word choice and disclosure depend on focus and trust. Compare the listener's
    /// meaning with that of the complete line in exactly the same conversation.
    fn heard_as(f: &mut Fix, fragment: &str, whole: &str) -> String {
        f.life.chat.set_lab(true);
        let answer = asked(f, fragment);
        let trace = f.life.chat.take_lab().into_iter()
            .find(|r| r.listener == f.host && r.text == fragment).unwrap();
        let direct = Engine.analyze(whole, &trace.cx);
        let message = |a: &Analysis| lingua::english::speech::heard(a.readings.first().unwrap()).0.spell();
        assert_eq!(message(&trace.analysis), message(&direct), "{fragment} should mean {whole}");
        answer
    }

    #[test]
    fn clarification_completes_the_question_but_keeps_the_players_words() {
        let mut f = at_the_counter(1);
        f.life.set_organic(grammar_on());
        let q = asked(&mut f, "What is your proffession?");
        assert_eq!(q, "Did you mean my profession?");
        let answer = heard_as(&mut f, "Profession?", "What is your profession?");
        assert!(!answer.is_empty() && !answer.ends_with('?'), "{answer}");
        assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
    }

    #[test]
    fn clarification_fills_a_slot_once_without_selling_anything() {
        for (start, fragment, whole) in [
            ("I want", "Bread.", "I want bread."),
            ("Where is the", "Inn.", "Where is the inn?"),
        ] {
            let mut f = at_the_counter(1);
            f.life.set_organic(grammar_on());
            let question = asked(&mut f, start);
            assert!(question.ends_with('?'), "{question}");
            let answer = heard_as(&mut f, fragment, whole);
            assert!(!answer.is_empty() && !answer.ends_with('?'), "{whole}: {answer}");
            if fragment == "Bread." {
                assert!(answer.contains("2 coins"), "{answer}");
            }
            assert_eq!(f.life.chat.counters().sales, 0);
            assert_eq!(f.life.chat.counters().promises, 0);
            assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
        }
    }

    #[test]
    fn clarification_is_spent_on_a_new_subject_or_another_addressee() {
        for elsewhere in [false, true] {
            let mut f = at_the_counter(1);
            f.life.set_organic(grammar_on());
            assert_eq!(asked(&mut f, "I want"), "Want what?");
            assert!(f.life.chat.convs.iter().any(|c| c.clarification.is_some()));
            if elsewhere {
                let other = PersonId((f.host.0 + 1) % f.visitor.0);
                f.say("Bread.", Volume::Whisper, Some(other));
            } else {
                heard_as(&mut f, "How old are you?", "How old are you?");
            }
            assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
        }
    }

    #[test]
    fn a_private_aside_does_not_settle_another_listeners_question() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
        let other = PersonId((f.host.0 + 1) % f.visitor.0);
        let now = f.sim.now();
        f.life.chat.turns.asked(f.host, f.visitor, now, 12, "Do you want bread?", Some(Concept::Bread), (20, 40));
        let delivered = f.say("How old are you?", Volume::Whisper, Some(other));
        assert!(delivered.iter().any(|d| d.listener == f.host && d.reach == Reach::OutOfRange));
        let owed = f.life.chat.turns.items();
        assert_eq!(owed.len(), 2);
        assert!(owed.iter().all(|i| i.me == f.host && i.kind != crate::turns::Kind::Return));
        f.say("Yes.", Volume::Say, Some(f.host));
        assert!(f.life.chat.turns.items().iter().all(|i| i.me != f.host));
    }

    #[test]
    fn a_partly_audible_reply_defers_once_without_teaching_a_fact() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
        let at = f.host_stand();
        f.place_visitor(at.place, Some(Pos::new(at.tile.x + 5, at.tile.y)));
        f.life.chat.turns.asked(f.host, f.visitor, f.sim.now(), 12, "Do you want bread?", Some(Concept::Bread), (20, 40));
        let delivered = f.say(LONG, Volume::Say, Some(f.host));
        let d = delivered.iter().find(|d| d.listener == f.host).unwrap();
        assert!(d.heard.contains("...") && d.heard.chars().any(char::is_alphabetic), "{d:?}");
        assert!(!d.understood);
        let pending = f.life.chat.turns.items().iter().filter(|i| i.me == f.host).collect::<Vec<_>>();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].kind, crate::turns::Kind::Return);
        assert_eq!(pending[0].topic, Some(Concept::Bread));
        f.place_visitor(at.place, Some(at.tile));
        f.say("Yes.", Volume::Say, Some(f.host));
        assert!(f.life.chat.turns.items().iter().all(|i| i.me != f.host));
    }

    #[test]
    fn a_closed_exchange_leaves_no_active_referent_when_episodes_are_off() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { episodes: false, ..grammar_on() });
        let _ = asked(&mut f, "How much is the bread?");
        let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        assert!(f.life.chat.convs[ci].last.is_some());
        f.life.chat.convs[ci].closed = true;
        f.life.chat.set_lab(true);
        f.say("How much is it?", Volume::Say, Some(f.host));
        let trace = f.life.chat.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        assert!(trace.cx.last.is_none() && trace.cx.mentions.is_empty() && trace.cx.referents.is_empty());
    }

    #[test]
    fn clarification_does_not_prompt_again_after_a_change_of_topic() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
        assert_eq!(asked(&mut f, "I want"), "Want what?");
        let _ = asked(&mut f, "How old are you?");
        assert!(f.wait(90).iter().all(|s| !s.utter.text.contains("Want what?")));
    }

    #[test]
    fn a_stock_count_given_with_a_price_is_not_an_afterthought() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
        let line = asked(&mut f, "Do you have bread?");
        assert!(line.contains("eight loaves") && line.contains("2 coins"), "{line}");
        assert_eq!(line.matches("eight loaves").count(), 1);
        assert!(f.life.chat.turns.shared_stock(f.host, f.visitor, Concept::Bread, 8, f.sim.now().day()));
    }

    #[test]
    fn a_clear_no_stock_answer_supersedes_a_previous_count() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
        let day = f.sim.now().day();
        f.life.chat.turns.note_stock(f.host, f.visitor, Concept::Hammer, 2, day);
        let said = asked(&mut f, "Do you have a hammer?");
        assert!(f.life.chat.turns.shared_stock(f.host, f.visitor, Concept::Hammer, 0, day), "{said}");
        assert!(!f.life.chat.turns.shared_stock(f.host, f.visitor, Concept::Hammer, 2, day));
    }

    #[test]
    fn clarification_does_not_survive_expiry_or_a_disabled_reader() {
        let mut f = at_the_counter(1);
        f.life.set_organic(grammar_on());
        assert_eq!(asked(&mut f, "I want"), "Want what?");
        assert!(f.life.chat.convs.iter().any(|c| c.clarification.is_some()));
        f.life.chat.expire(f.sim.now().plus(STALE + 1));
        assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
        f.life.set_organic(crate::features::Organic { grammar: false, ..grammar_on() });
        let _ = asked(&mut f, "What is your proffession?");
        assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
    }

    #[test]
    fn with_grammar_off_a_line_cut_short_is_answered_as_before() {
        for (line, question) in [("Where is", "Where is what?"), ("I want", "Want what?"), ("Give me", "Give what?")] {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { grammar: false, ..grammar_on() });
            let said = asked(&mut f, line);
            assert_ne!(said, question, "{line}");
        }
    }

    #[test]
    fn a_wish_for_a_thing_the_host_sells_is_answered_as_a_wish_to_buy() {
        for (wish, buy) in [("I want bread.", "Can I buy bread?"), ("I would like two loaves.", "Can I buy two loaves?")] {
            let mut a = at_the_counter(1);
            a.life.set_organic(grammar_on());
            let mut b = at_the_counter(1);
            b.life.set_organic(grammar_on());
            assert_eq!(asked(&mut a, wish), asked(&mut b, buy), "{wish}");
        }
    }

    #[test]
    fn with_intent_off_the_wish_is_answered_as_before() {
        for (wish, buy) in [("I want bread.", "Can I buy bread?"), ("I would like two loaves.", "Can I buy two loaves?")] {
            let off = crate::features::Organic { intent: false, ..grammar_on() };
            let mut a = at_the_counter(1);
            a.life.set_organic(off);
            let mut b = at_the_counter(1);
            b.life.set_organic(off);
            assert_ne!(asked(&mut a, wish), asked(&mut b, buy), "{wish}");
        }
    }

    #[test]
    fn a_whole_line_is_not_asked_about() {
        for line in ["Hello.", "How are you?", "Do you have bread?", "Where is the well?"] {
            let mut f = at_the_counter(1);
            f.life.set_organic(grammar_on());
            let said = asked(&mut f, line);
            assert!(!said.ends_with(" what?"), "{line}: {said}");
        }
    }

    fn memory_on() -> crate::features::Organic {
        crate::features::Organic { native_vocab: true, focus: true, memory: true, ..Default::default() }
    }

    /// The three lines of a sale at the counter: asked, priced, taken.
    fn buy_bread(f: &mut Fix) {
        for line in ["Do you have bread?", "How much is it?", "I will take it."] {
            let _ = tell_host(f, line);
        }
    }

    #[test]
    fn a_sale_is_a_trade_record_did_for_the_seller_and_got_for_the_buyer() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let before = f.life.living().unwrap().ledger.coins(crate::ledger::Account::Person(f.visitor));
        buy_bread(&mut f);
        let paid = before - f.life.living().unwrap().ledger.coins(crate::ledger::Account::Person(f.visitor));
        assert!(paid > 0, "the bread was sold");
        let mem = f.life.chat().memory();
        let sale = |who| mem.of(who).into_iter().find(|m| m.kind == crate::memory::Kind::Trade).cloned();
        let (seller, buyer) = (sale(f.host).expect("the host keeps the sale"), sale(f.visitor).expect("the buyer keeps the sale"));
        assert_eq!((seller.ev, buyer.ev), (crate::memory::Ev::Did, crate::memory::Ev::Got));
        for m in [&seller, &buyer] {
            let text = m.msg.spell();
            assert!(text.contains("Ev Sell") && text.contains("D Bread x") && text.contains(&format!("Nu {paid}c")), "{text}");
            assert!(text.contains(&format!("En P{}", f.host.0)) && text.contains(&format!("En P{}", f.visitor.0)), "{text}");
        }
        assert_eq!(seller.msg, buyer.msg);
        assert_eq!(seller.strength, crate::memory::Profile::of(&f.sim.world().people[f.host.index()]).gain[crate::memory::Kind::Trade as usize]);
        // The talk and the lines heard are kept too.
        assert!(mem.of(f.host).iter().any(|m| m.kind == crate::memory::Kind::Talk && m.n >= 3));
        assert!(mem.of(f.host).iter().any(|m| m.kind == crate::memory::Kind::Move && m.ev == crate::memory::Ev::Heard));
    }

    #[test]
    fn with_the_switch_off_a_sale_leaves_no_record_and_the_hash_has_no_memory_in_it() {
        // `rules_and_no_minds_keep_the_eight_lines` pins the hash of the chat with every switch off.
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { memory: false, ..memory_on() });
        buy_bread(&mut f);
        assert!(f.life.chat().memory().people().is_empty());
        let mut h = Hash64::new();
        f.life.chat().hash_into(&mut h);
        let mut g = at_the_counter(1);
        g.life.set_organic(memory_on());
        buy_bread(&mut g);
        assert!(!g.life.chat().memory().people().is_empty());
        let mut h2 = Hash64::new();
        g.life.chat().hash_into(&mut h2);
        assert_ne!(h.finish(), h2.finish(), "the records are in the hash when the switch is on");
    }

    #[test]
    fn a_visitor_in_the_hosts_place_is_one_sight_record_and_walking_out_and_back_is_two_arrivals() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let sights = |f: &Fix| -> Vec<crate::memory::Mem> {
            f.life.chat().memory().of(f.host).into_iter().filter(|m| m.kind == crate::memory::Kind::Sight && m.msg.spell().contains(&format!("n2 En P{}", f.visitor.0)) ).cloned().collect()
        };
        f.wait(300);
        let first = sights(&f);
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(first[0].first < first[0].last, "{:?}", first[0]);
        assert_eq!((first[0].n, first[0].ev), (1, crate::memory::Ev::Saw));
        assert!(first[0].msg.spell().contains(&format!("En L{}", f.inn.0)));
        f.place_visitor(None, Some(Pos::new(200, 200)));
        f.wait(180);
        assert_eq!(sights(&f)[0].n, 1);
        let at = f.host_stand();
        f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        f.wait(180);
        let again = sights(&f);
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].n, 2, "{:?}", again[0]);
        assert!(again[0].last > first[0].last);
    }

    fn texts(spoken: Vec<Spoken>) -> Vec<String> {
        spoken.into_iter().map(|s| s.utter.text).collect()
    }

    /// The visitor asks the host a line; what the host says back, whole.
    fn asked(f: &mut Fix, line: &str) -> String {
        texts(tell_host(f, line)).join(" | ")
    }

    fn conversation_on() -> crate::features::Organic {
        crate::features::Organic { memory: true, listening: true, ..grammar_on() }
    }

    #[test]
    fn a_bound_sale_cannot_change_the_previewed_lot_quantity_or_total() {
        let binding = interpret::Binding::Quote;
        let sale = Some((ThingId(3), 2, 5));
        for (lot, qty, coins) in [(3, 2, 5), (4, 2, 5), (3, 1, 5), (3, 2, 6)] {
            let deed = Deed::Sell { thing: ThingId(lot), qty, coins };
            assert_eq!(binding.permits(&deed, sale), (lot, qty, coins) == (3, 2, 5));
            assert!(!binding.permits(&deed, None));
            assert!(!interpret::Binding::Lender.permits(&deed, sale));
        }
        assert!(!binding.permits(&Deed::TakeMeat, sale));
    }

    #[test]
    fn the_deed_trace_keeps_a_suppressed_sale_and_an_applied_sale() {
        for outcome in [DeedOutcome::Suppressed, DeedOutcome::Applied] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
            let before = f.life.chat.counters.sales;
            f.say("I'll take both.", Volume::Say, Some(f.host));
            let pending = f.life.chat.pending.iter_mut().find(|p| p.me == f.host && p.speaker == f.visitor)
                .expect("a sale answer is pending");
            let trigger = pending.because;
            pending.before.information_only = outcome == DeedOutcome::Suppressed;
            f.wait(14);

            let trace = f.life.take_deed_trace();
            assert_eq!(trace.len(), 1, "{trace:?}");
            let record = &trace[0];
            assert_eq!((record.trigger, record.actor, record.addressee, record.outcome),
                (trigger, f.host, f.visitor, outcome));
            assert!(matches!(record.deed, Deed::Sell { qty: 2, coins: 3, .. }));
            assert!(record.understood.is_some());
            assert_eq!(f.life.chat.receipts.get(&(trigger, f.host.0, f.visitor.0)), Some(record));
            assert_eq!(f.life.chat.counters.sales - before, u32::from(outcome == DeedOutcome::Applied));
            assert!(f.life.take_deed_trace().is_empty());
        }
    }

    #[test]
    fn a_replayed_source_cannot_charge_the_buyer_twice() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        f.say("I'll take both.", Volume::Say, Some(f.host));
        let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).unwrap();
        let key = (p.because, p.me.0, p.speaker.0);
        let (thing, qty, coins) = p.before.sale.unwrap();
        let previous = DeedTrace { trigger: p.because, actor: p.me, addressee: p.speaker,
            deed: Deed::Sell { thing, qty, coins }, outcome: DeedOutcome::Applied, why: None, understood: Some(false) };
        let sales = f.life.chat.counters.sales;
        f.life.chat.receipts.insert(key, previous.clone());
        f.wait(14);
        assert_eq!(f.life.chat.counters.sales, sales);
        assert_eq!(f.life.chat.receipts.get(&key), Some(&previous));
    }

    /// A gift of meat as `apply` leaves it: a `Queued` receipt and the order for the game.
    fn queue_meat(chat: &mut Chat, line: u64) -> OrderId {
        let (giver, taker) = (PersonId(7), PersonId(3));
        let id = (line, taker.0, giver.0);
        chat.receipts.insert(id, DeedTrace { trigger: line, actor: taker, addressee: giver, deed: Deed::TakeMeat,
            outcome: DeedOutcome::Queued, why: None, understood: Some(true) });
        chat.meat.push(MeatOrder { id, giver, taker });
        id
    }

    #[test]
    fn a_gift_of_meat_the_game_could_not_move_is_rejected_not_applied() {
        for why in [MeatRefusal::NoPermission, MeatRefusal::NotDone, MeatRefusal::NotPlayer] {
            let mut chat = Chat::default();
            let id = queue_meat(&mut chat, 11);
            assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued), "queued is not applied");
            let orders = chat.take_meat_orders();
            assert_eq!(orders.iter().map(|o| (o.id, o.giver, o.taker)).collect::<Vec<_>>(), vec![(id, PersonId(7), PersonId(3))]);
            // the giver lost reach (or the operation was not done) before the game ran it
            assert!(chat.settle_meat(id, Err(why)));
            let r = chat.receipt(id).unwrap();
            assert_eq!((r.outcome, r.why), (DeedOutcome::Rejected, Some(why)));
            assert_eq!(chat.counters.sales, 0);
        }
    }

    #[test]
    fn a_gift_of_meat_the_game_moved_is_applied_once() {
        let mut chat = Chat::default();
        let id = queue_meat(&mut chat, 12);
        assert_eq!(chat.take_meat_orders().len(), 1);
        assert!(chat.take_meat_orders().is_empty(), "drained once");
        assert!(chat.settle_meat(id, Ok(())));
        assert_eq!(chat.receipt(id).map(|r| (r.outcome, r.why)), Some((DeedOutcome::Applied, None)));
        // a second report of the same operation (a re-delivery) cannot settle it again, or turn it over
        assert!(!chat.settle_meat(id, Ok(())));
        assert!(!chat.settle_meat(id, Err(MeatRefusal::NotDone)));
        assert_eq!(chat.receipt(id).map(|r| (r.outcome, r.why)), Some((DeedOutcome::Applied, None)));
        // an operation that was never queued is not settled
        assert!(!chat.settle_meat((99, 3, 7), Ok(())));
        // the receipt stays after the order was spent, so a second delivery of the line is refused at `Vacant`
        assert!(chat.receipts.contains_key(&id));
    }

    /// Terms of a request as `apply` leaves them: a `Queued` receipt and the order in `taken_up`.
    fn queue_terms(chat: &mut Chat, line: u64, deed: Deed) -> OrderId {
        let (asker, me) = (PersonId(7), PersonId(3));
        let id = (line, me.0, asker.0);
        chat.receipts.insert(id, DeedTrace { trigger: line, actor: me, addressee: asker, deed: deed.clone(),
            outcome: DeedOutcome::Queued, why: None, understood: Some(true) });
        chat.taken_up.push((id, asker, me, deed));
        id
    }

    #[test]
    fn terms_of_a_request_that_were_not_written_are_rejected_not_applied() {
        for deed in [Deed::TakeUp { id: 4, ask: 10, answer: crate::report::Answer::Agree, reward: 10 }, Deed::Accept { id: 4 }] {
            let mut chat = Chat::default();
            let id = queue_terms(&mut chat, 21, deed);
            assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued), "queued is not applied");
            let orders = chat.take_taken_up();
            assert_eq!(orders.iter().map(|o| (o.0, o.1, o.2)).collect::<Vec<_>>(), vec![(id, PersonId(7), PersonId(3))]);
            assert!(chat.take_taken_up().is_empty(), "drained once");
            // the request was closed, or the asked one no longer backs it: nothing was written
            assert!(chat.settle_terms(id, false));
            assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Rejected));
        }
    }

    #[test]
    fn terms_of_a_request_that_were_written_are_applied_once() {
        for deed in [Deed::TakeUp { id: 4, ask: 10, answer: crate::report::Answer::Agree, reward: 10 }, Deed::Accept { id: 4 }] {
            let mut chat = Chat::default();
            let id = queue_terms(&mut chat, 22, deed);
            assert!(chat.settle_terms(id, true));
            assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Applied));
            // a second report cannot settle it again or turn it over
            assert!(!chat.settle_terms(id, true));
            assert!(!chat.settle_terms(id, false));
            assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Applied));
            // an operation never queued, and a deed that is not terms, are not settled
            assert!(!chat.settle_terms((99, 3, 7), true));
        }
        let mut chat = Chat::default();
        let id = queue_meat(&mut chat, 23);
        assert!(!chat.settle_terms(id, true));
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued));
    }

    /// What the resident owes the other after a deed was rejected: one honest line, and none after an applied one.
    fn owed(chat: &Chat, me: u32, to: u32) -> Vec<(crate::turns::Kind, String)> {
        chat.turns.items().iter().filter(|i| i.me.0 == me && i.to.0 == to).map(|i| (i.kind, i.text.clone())).collect()
    }

    #[test]
    fn a_rejected_gift_of_meat_is_owned_up_to_and_an_applied_one_is_not() {
        use crate::turns::{Kind, Undone};
        let mut chat = Chat::default();
        let id = queue_meat(&mut chat, 31);
        assert!(owed(&chat, 3, 7).is_empty(), "nothing is said while the order is only queued");
        chat.take_meat_orders();
        assert!(chat.settle_meat(id, Err(MeatRefusal::NotDone)));
        let said = owed(&chat, 3, 7);
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].0, Kind::Undone(Undone::Meat));
        assert!(said[0].1.contains("meat") && !said[0].1.contains("Thank"), "{:?}", said[0].1);
        // a second report of the same operation does not make the resident say it twice
        assert!(!chat.settle_meat(id, Err(MeatRefusal::NotDone)));
        assert_eq!(owed(&chat, 3, 7).len(), 1);
        let mut chat = Chat::default();
        let id = queue_meat(&mut chat, 32);
        assert!(chat.settle_meat(id, Ok(())));
        assert!(owed(&chat, 3, 7).is_empty(), "a gift that was moved needs no apology");
    }

    #[test]
    fn terms_that_were_not_written_are_owned_up_to_and_written_ones_are_not() {
        use crate::turns::{Kind, Undone};
        for deed in [Deed::TakeUp { id: 4, ask: 10, answer: crate::report::Answer::Agree, reward: 10 }, Deed::Accept { id: 4 }] {
            let mut chat = Chat::default();
            let id = queue_terms(&mut chat, 41, deed.clone());
            assert!(chat.settle_terms(id, false));
            let said = owed(&chat, 3, 7);
            assert_eq!(said.len(), 1, "{said:?}");
            assert_eq!(said[0].0, Kind::Undone(Undone::Terms));
            assert!(said[0].1.contains("did not work"), "{:?}", said[0].1);
            assert!(!chat.settle_terms(id, false));
            assert_eq!(owed(&chat, 3, 7).len(), 1);
            let mut chat = Chat::default();
            let id = queue_terms(&mut chat, 42, deed);
            assert!(chat.settle_terms(id, true));
            assert!(owed(&chat, 3, 7).is_empty());
        }
    }

    #[test]
    fn a_deed_that_is_not_a_gift_of_meat_is_not_settled_as_one() {
        let mut chat = Chat::default();
        let id = (5, 3, 7);
        chat.receipts.insert(id, DeedTrace { trigger: 5, actor: PersonId(3), addressee: PersonId(7),
            deed: Deed::Leave, outcome: DeedOutcome::Queued, why: None, understood: None });
        assert!(!chat.settle_meat(id, Ok(())));
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued));
    }

    #[test]
    fn leaving_before_the_quote_is_delivered_cannot_authorize_a_purchase() {
        for leaves in [false, true] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let (host, buyer) = (f.host, f.visitor);
            let stand = f.visitor_stand();
            let coins = coins_of(&mut f, buyer);
            let stock = f.stock_of(buyer, Kind::Loaf);

            f.say("How much for two loaves?", Volume::Say, Some(host));
            assert!(f.life.chat.pending.iter().any(|p| p.me == host && p.speaker == buyer));
            if leaves {
                let far = Stand { tile: Pos::new(stand.tile.x + 40, stand.tile.y), ..stand };
                f.life.set_visitors(vec![far], 0);
            }
            let replies = f.wait(14);
            let received_price = replies.iter().any(|line| line.utter.to == Some(buyer) && !line.delivered_parts.is_empty() && cost_of(line) == Some(3));
            assert_eq!(received_price, !leaves, "{replies:?}");
            let has_offer = f.life.chat.conv_of(host, buyer).is_some_and(|id| !f.life.chat.convs[id].open.is_empty());
            assert_eq!(has_offer, !leaves);
            let remembered = f.life.chat.conv_of(host, buyer).and_then(|id| f.life.chat.convs[id].last_said.as_ref());
            assert_eq!(remembered.is_some(), !leaves, "an unheard reply cannot become the last shared answer");

            f.life.set_visitors(vec![stand], 0);
            let _ = asked(&mut f, "I'll take it.");
            let purchased = u32::from(!leaves);
            assert_eq!(f.life.chat.counters.sales, purchased);
            assert_eq!(f.stock_of(buyer, Kind::Loaf), stock + 2 * purchased);
            assert_eq!(coins_of(&mut f, buyer), coins - 3 * purchased);
            assert_eq!(f.life.take_deed_trace().iter()
                .filter(|op| matches!(op.deed, Deed::Sell { .. }) && op.outcome == DeedOutcome::Applied).count(),
                purchased as usize);
        }
    }

    #[test]
    fn accepting_a_price_after_the_conversation_expires_moves_nothing() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let (host, buyer) = (f.host, f.visitor);
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        let i = f.life.chat.conv_of(host, buyer).unwrap();
        let price = f.life.chat.convs[i].quote.expect("an open price");
        let (coins, loaves) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf));
        let lot = *f.things().things.get(price.thing).unwrap();

        // Advance the clock before saying the next line, which runs normal expiry.
        f.sim.advance(STALE as u32 + 1);
        let at = f.host_stand();
        f.life.set_visitors(vec![Stand {
            who: buyer, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y),
        }], 0);
        let _ = asked(&mut f, "I'll take it.");
        assert_eq!((coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (coins, loaves));
        assert_eq!(*f.things().things.get(price.thing).unwrap(), lot);
        assert_eq!(f.life.chat.counters.sales, 0);
        assert!(!f.life.take_deed_trace().iter().any(|op| {
            op.outcome == DeedOutcome::Applied && matches!(op.deed, Deed::Sell { .. })
        }));
    }

    #[test]
    fn a_combined_stock_reply_says_both_prices() {
        for (item, kind, price) in [("bread", Kind::Loaf, 2), ("grain", Kind::Grain, 3)] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            let words = asked(&mut f, "Do you have bread and do you have grain?");
            assert!(words.contains("bread costs 2 coins"), "{words}");
            assert!(words.contains("grain costs 3 coins"), "{words}");
            let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
            assert_eq!(f.life.chat.convs[i].open.len(), 2);
            let _ = asked(&mut f, "I'll take it.");
            assert_eq!(f.life.chat.counters.sales, 0);
            let buyer = f.visitor;
            let (before, coins) = (f.stock_of(buyer, kind), coins_of(&mut f, buyer));
            let _ = asked(&mut f, &format!("I'll take the {item}."));
            assert_eq!(f.life.chat.counters.sales, 1);
            assert_eq!(f.stock_of(buyer, kind), before + 1);
            assert_eq!(coins_of(&mut f, buyer), coins - price);
        }
    }

    #[test]
    fn a_greeting_does_not_replace_the_question_or_its_answer_in_memory() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        // A reserved host only discloses an age to a familiar visitor.
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        let years = f.sim.world().people[f.host.index()].age.to_string();
        let age = asked(&mut f, "Hi, could you tell me how old you are?");
        assert!(age.contains(&years), "{age}");
        let recalled = asked(&mut f, "What did I ask you?");
        assert!(recalled.contains("how old I am") && !recalled.contains("a year"), "{recalled}");
        let reported = asked(&mut f, "And what did you say?");
        assert!(reported.contains(&years), "{reported}");
    }

    #[test]
    fn the_selected_language_handles_age_location_and_clarification_in_the_live_reply() {
        use lingua::mcl::{Context, Ent, Manner, Message, Node};
        use lingua::plan::{Clarification, ClarificationStyle, ClarificationWords, LanguagePort, Readings, Wording};

        struct Alternate { custom_words: bool }
        impl LanguagePort for Alternate {
            fn read(&self, line: &str, _: &Context) -> Readings {
                let meaning = match line {
                    "Your years count?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 En asked",
                    "The well lies where?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 | n1 En D Well given | n2 En asked",
                    "Your occupation, please?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked",
                    "Family, if I may ask?" => "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Family",
                    "Ena kora?" | "Hello, how old are you?" => "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 | n1 En addressee | n2 En D Bread",
                    _ => return Readings::default(),
                };
                let meaning = Message::parse(meaning).unwrap();
                Readings { candidates: vec![lingua::plan::Candidate { source: 0..line.len(), meaning, confidence: 90 }], gaps: Vec::new() }
            }

            fn word(&self, message: &Message, _: &Context, _: Manner) -> Option<Wording> {
                if message.act == lingua::mcl::Act::Greet {
                    return Some(Wording { text: "Friend, hail.".into(), lost: Vec::new() });
                }
                if message.nodes.iter().any(|node| matches!(node, Node::En(Ent::Desc { concept, .. })
                    if lingua::mcl::legend::entry(*concept).class == lingua::mcl::legend::Class::Trade)) {
                    return self.custom_words.then(|| Wording { text: "My occupation is so recorded.".into(), lost: Vec::new() });
                }
                if message.act == lingua::mcl::Act::Assert && message.nodes.iter().any(|node| {
                    matches!(node, Node::En(Ent::Desc { concept, .. }) if matches!(
                        lingua::mcl::legend::name_of(*concept), "Family" | "Spouse" | "Child"
                    ))
                }) {
                    return self.custom_words.then(|| Wording { text: "My household is so recorded.".into(), lost: Vec::new() });
                }
                let years = message.nodes.iter().find_map(|node| match node {
                    Node::En(Ent::Desc { concept, count: Some(n), .. })
                        if lingua::mcl::legend::name_of(*concept) == "Year" => Some(n),
                    _ => None,
                })?;
                Some(Wording { text: format!("Years lived: {years}."), lost: Vec::new() })
            }

            fn clarify(&self, line: &str, request: Clarification<'_>, _: ClarificationStyle) -> Option<ClarificationWords> {
                let Clarification::Word { start, end, .. } = request else { return None };
                let word = line.get(start..end)?;
                Some(ClarificationWords { text: format!("That word, {word}?"), clause: false, asks: true })
            }
        }

        let run = |alternate, custom_words| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            if alternate {
                f.life.chat.language = Box::new(Alternate { custom_words });
            }
            f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
            let age = only(tell_host(&mut f, if alternate { "Your years count?" } else { "How old are you?" }));
            let mixed = only(tell_host(&mut f, "Hi, how old are you?"));
            let route = only(tell_host(&mut f, if alternate { "The well lies where?" } else { "Where is the well?" }));
            let follow = only(tell_host(&mut f, "Is it nearby?"));
            let occupation = only(tell_host(&mut f, if alternate { "Your occupation, please?" } else { "What do you do?" }));
            let family = only(tell_host(&mut f, if alternate { "Family, if I may ask?" } else { "Do you have a family?" }));
            let repair = asked(&mut f, "Do you have any zorbleberries?");
            assert!(f.life.take_deed_trace().is_empty());
            let years = f.sim.world().people[f.host.index()].age;
            (age, mixed, route, follow, occupation, family, repair, years)
        };
        let (english, english_mixed, english_route, english_follow, english_occupation, english_family, _, years) = run(false, false);
        let (alternate, mixed, route, follow, occupation, family, repair, _) = run(true, true);
        let (_, _, _, _, fallback, family_fallback, _, _) = run(true, false);
        assert_eq!(alternate.utter.text, format!("Years lived: {years}."));
        assert_eq!(mixed.utter.text, format!("Friend, hail. Years lived: {years}."));
        assert_eq!(mixed.delivered_parts, english_mixed.delivered_parts);
        assert_eq!(mixed.delivered_parts.len(), 2);
        assert_eq!(mixed.delivered_parts[0].1.act, lingua::mcl::Act::Greet);
        assert_eq!(alternate.delivered_parts, english.delivered_parts);
        assert!(route.utter.text.to_ascii_lowercase().contains("well"), "{}", route.utter.text);
        assert!(!route.delivered_parts.is_empty());
        assert_eq!(route.delivered_parts, english_route.delivered_parts);
        assert_eq!(follow.utter.text, english_follow.utter.text);
        assert!(!occupation.delivered_parts.is_empty());
        assert_eq!(occupation.delivered_parts, english_occupation.delivered_parts);
        assert_eq!(occupation.utter.text, "My occupation is so recorded.");
        assert_eq!(fallback.utter.text, english_occupation.utter.text);
        assert_eq!(fallback.delivered_parts, english_occupation.delivered_parts);
        assert!(!family.delivered_parts.is_empty());
        assert_eq!(family.delivered_parts, english_family.delivered_parts);
        assert_eq!(family.utter.text, "My household is so recorded.");
        assert_eq!(family_fallback.utter.text, english_family.utter.text);
        assert_eq!(family_fallback.delivered_parts, english_family.delivered_parts);
        assert_eq!(repair, "That word, zorbleberries?");
        let ask_liking = |line: &str, alternate| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
            if alternate {
                f.life.chat.language = Box::new(Alternate { custom_words: false });
            }
            let answer = only(tell_host(&mut f, line));
            assert!(f.life.take_deed_trace().is_empty());
            assert_eq!(answer.plan.utt.content.as_ref().map(|content| content.pred), Some(Concept::Like));
            (answer.utter.text, answer.delivered_parts)
        };
        let english_liking = ask_liking("Do you like bread?", false);
        assert_eq!(ask_liking("Ena kora?", true), english_liking);
        assert_eq!(ask_liking("Hello, how old are you?", true), english_liking);
    }

    #[test]
    fn projected_embedded_preference_preserves_the_direct_answer() {
        let run = |line: &str| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
            let answer = only(tell_host(&mut f, line));
            assert_eq!(answer.plan.utt.content.as_ref().map(|content| content.pred), Some(Concept::Like));
            assert!(!answer.delivered_parts.is_empty());
            assert!(f.life.take_deed_trace().is_empty());
            answer.delivered_parts
        };
        let embedded = "Could you tell me whether you like bread?";
        let parsed = lingua::english::composition::parse(embedded).expect("embedded construction");
        let question = &parsed.questions[0];
        assert_eq!(&embedded[question.span.0..question.span.1], "whether you like bread");
        assert_eq!(question.surface(embedded), Some("whether you like bread"));
        let direct = "Do you like bread?";
        let standalone = lingua::english::graph::read(direct, &LanguageContext::everything()).unwrap();
        let meaning = |reading| lingua::english::speech::heard(reading).0.canonical();
        assert_eq!(meaning(question.reading().unwrap()), meaning(&standalone.readings[0]));
        assert_eq!(run(embedded), run(direct));
        for line in [
            "Do you know whether it is open?",
            "Do you know whether you like it?",
            "Do you know whether you want to sell bread?",
        ] {
            let turn = lingua::english::composition::parse(line).expect("compatibility construction");
            assert!(turn.questions[0].analysis().is_none(), "{line}");
        }
    }

    struct DecliningLanguage;

    impl lingua::plan::LanguagePort for DecliningLanguage {
        fn read(&self, _: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
            lingua::plan::Readings::default()
        }

        fn word(&self, _: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner)
            -> Option<lingua::plan::Wording> { None }
    }

    #[test]
    fn deferred_embedded_preference_keeps_its_topic_and_role_in_both_ports() {
        use lingua::mcl::{Ent, Node, Role};

        let run = |line: &str, alternate| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
            if alternate { f.life.chat.language = Box::new(DecliningLanguage); }
            only(tell_host(&mut f, "Do you have bread?"));
            f.life.set_lab(true);
            let answer = only(tell_host(&mut f, line));
            let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            let [reading] = report.analysis.readings.as_slice() else { panic!("{:?}", report.analysis.readings); };
            let (meaning, loss) = lingua::english::speech::heard(reading);
            assert!(loss.0.is_empty(), "{line}: {loss:?}");
            let content = reading.utt.content.as_ref().unwrap();
            assert_eq!(content.agent, lingua::english::Arg::Addressee);
            let object = match &content.patient {
                lingua::english::Arg::None => &content.thing,
                patient => patient,
            };
            let lingua::english::Arg::Thing { concept, referent, .. } = object else {
                panic!("expected a thing as the object of liking: {content:?}");
            };
            assert_eq!(*concept, Concept::Bread);
            let Node::Ev { roles, .. } = &meaning.nodes[0] else { panic!("expected a liking question"); };
            let patient = roles.iter().find(|(role, _)| *role == Role::Patient).unwrap().1;
            let patient = &meaning.nodes[usize::from(patient.0)];
            if line.contains("like it") {
                let id = referent.expect("a resolved reference to the bread in the previous exchange");
                assert_eq!(*patient, Node::En(Ent::Thing(id)));
            } else {
                assert!(matches!(patient, Node::En(Ent::Desc { concept, .. }) if *concept == Concept::Bread.mcl()));
            }
            assert!(f.life.take_deed_trace().is_empty());
            let spans: Vec<_> = report.child_spans.iter().map(|&(i, j)| line[i..j].to_owned()).collect();
            (meaning.canonical(), answer.utter.text, answer.delivered_parts, spans)
        };

        let (_, text, parts, _) = run("Do you like bread?", false);
        let embedded = "Do you know whether you like it?";
        let turn = lingua::english::composition::parse(embedded).unwrap();
        let [question] = turn.questions.as_slice() else { panic!("expected a deferred child"); };
        assert!(question.analysis().is_none());
        let (start, end) = question.span;
        assert_eq!(&embedded[start..end], "whether you like it");
        let english = run(embedded, false);
        assert_eq!(english.3, ["whether you like it"]);
        assert_eq!(english.1, text);
        assert_eq!(english.2, parts);
        assert_eq!(run(embedded, true), english);
    }

    #[test]
    fn projected_embedded_hours_use_the_direct_site_policy() {
        use lingua::english::{composition, dialogue};

        struct Alternate;
        impl lingua::plan::LanguagePort for Alternate {
            fn read(&self, _: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
                lingua::plan::Readings::default()
            }

            fn word(
                &self, message: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner,
            ) -> Option<lingua::plan::Wording> {
                use lingua::mcl::{Ent, Node, Role};
                let [Node::Ev { roles, .. }, ..] = message.nodes.as_slice() else { return None };
                let (_, site) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
                if !matches!(message.nodes[site.0 as usize], Node::En(Ent::Place(_))) { return None; }
                let Some((_, until)) = roles.iter().find(|(role, _)| *role == Role::Until) else {
                    return Some(lingua::plan::Wording {
                        text: "Here is the current schedule.".into(), lost: Vec::new(),
                    });
                };
                let Node::En(Ent::Desc { concept, count: Some(hour), .. }) = &message.nodes[until.0 as usize]
                    else { return None };
                if lingua::mcl::legend::name_of(*concept) != "ClockHour" { return None; }
                Some(lingua::plan::Wording {
                    text: format!("At night, the inn stays open until {hour}:00."), lost: Vec::new(),
                })
            }
        }

        let run = |line: &str, alternate: bool| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            if alternate { f.life.chat.language = Box::new(Alternate); }
            let contextual = line.contains("whether it is open");
            if contextual {
                let _ = only(tell_host(&mut f, "Where is the inn?"));
                f.life.take_lab();
                assert!(f.life.take_deed_trace().is_empty());
            }
            let answer = only(tell_host(&mut f, line));
            let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            let form = if contextual { "opening-there" } else { "opening" };
            assert_eq!(report.graph.as_deref(), Some(form), "{line}: {}", answer.utter.text);
            if contextual {
                use lingua::mcl::{Ent, Node, Role};
                let [(start, end)] = report.child_spans.as_slice() else { panic!("expected one child"); };
                assert_eq!(&line[*start..*end], "whether it is open");
                let reading = report.analysis.readings.first().expect("bound hours reading");
                let selected = lingua::english::speech::heard(reading).0;
                let Node::Ev { roles, .. } = &selected.nodes[0] else { panic!("expected the bound question"); };
                let theme = roles.iter().find(|(role, _)| *role == Role::Theme).unwrap().1;
                assert!(matches!(&selected.nodes[theme.0 as usize], Node::En(Ent::Desc { concept, .. })
                    if *concept == Concept::Inn.mcl()), "{selected:?}");
            }
            assert!(f.life.take_deed_trace().is_empty());
            let inn = f.sim.world().person(f.host).work;
            let [(_, message)] = answer.delivered_parts.as_slice() else {
                panic!("{line}: {:?}", answer.delivered_parts);
            };
            assert!(message.nodes.iter().any(|node| matches!(node,
                lingua::mcl::Node::En(lingua::mcl::Ent::Place(id)) if *id == inn.0)), "{message:?}");
            if line.contains("at night") {
                let (_, closes) = crate::public_hours(f.sim.world(), &f.soc, inn).unwrap();
                assert!(message.nodes.iter().any(|node| matches!(node,
                    lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, count: Some(hour), .. })
                        if lingua::mcl::legend::name_of(*concept) == "ClockHour" && *hour == u16::from(closes)
                )), "{message:?}");
                let quote = only(tell_host(&mut f, "And what did you say?"));
                assert_eq!(quote.utter.text, lingua::english::lead::reported_answer(&answer.utter.text));
                let expected = lingua::english::lead::report_plan(message).expect("reportable schedule");
                let [(_, delivered_report)] = quote.delivered_parts.as_slice() else {
                    panic!("{line}: {:?}", quote.delivered_parts);
                };
                let expected = expected.utt.content.and_then(|c| c.frame).and_then(|f| f.message)
                    .expect("reported schedule meaning");
                assert_eq!(delivered_report, expected.as_ref());
                assert!(f.life.take_deed_trace().is_empty());
            }
            (answer.utter.text, answer.delivered_parts)
        };
        for (embedded, child, direct) in [
            ("Do you know whether the inn is open?", "whether the inn is open", "Is the inn open?"),
            ("Do you know whether the inn is open at night?", "whether the inn is open at night", "Is the inn open at night?"),
        ] {
            let turn = composition::parse(embedded).expect("embedded hours construction");
            let [question] = turn.questions.as_slice() else { panic!("{embedded}"); };
            assert_eq!(question.surface(embedded), Some(child));
            assert!(question.analysis().is_some());
            assert_eq!(question.form.as_ref().map(|(_, form)| form.clone()), dialogue::construction(direct));
            assert_eq!(run(embedded, false), run(direct, false));
        }
        let line = "Is the inn open at night?";
        let (words, delivered) = run(line, true);
        assert!(words.starts_with("At night, the inn stays open until "), "{words}");
        assert_eq!(delivered, run(line, false).1);
        let line = "Is the inn open?";
        let (words, delivered) = run(line, true);
        assert_eq!(words, "Here is the current schedule.");
        assert_eq!(delivered, run(line, false).1);
        let line = "Do you know whether it is open?";
        let (words, delivered) = run(line, true);
        assert_eq!(words, "Here is the current schedule.");
        assert_eq!(delivered, run(line, false).1);
    }

    #[test]
    fn embedded_workplace_question_preserves_the_direct_answer() {
        let run = |line: &str| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let name = f.sim.world().place(f.sim.world().person(f.host).work).name.clone();
            let spoken = only(tell_host(&mut f, line));
            assert!(spoken.utter.text.contains(name.as_str()), "{}: {}", line, spoken.utter.text);
            assert!(!spoken.delivered_parts.is_empty());
            assert!(f.life.take_deed_trace().is_empty());
            spoken.delivered_parts
        };
        assert_eq!(run("Where do you work?"), run("Do you know where you work?"));
    }

    #[test]
    fn the_language_port_can_word_a_farewell_while_town_closes_the_conversation() {
        use lingua::mcl::{Context, Manner, Message};
        use lingua::plan::{LanguagePort, Readings, Wording};
        struct Alternate;

        impl LanguagePort for Alternate {
            fn read(&self, text: &str, context: &Context) -> Readings {
                if text != "I bid you adieu." { return Readings::default(); }
                let english = lingua::english::port::English::without_settings();
                let mut readings = english.read_direct("Goodbye.", context);
                for candidate in &mut readings.candidates {
                    candidate.source = 0..text.len();
                }
                readings
            }

            fn word(&self, meaning: &Message, _: &Context, _: Manner) -> Option<Wording> {
                (meaning.act == lingua::mcl::Act::Farewell).then(|| Wording {
                    text: "Fare thee well.".into(), lost: Vec::new(),
                })
            }
        }

        let run = |alternate| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            let _ = asked(&mut f, "Hello.");
            f.life.set_lab(true);
            if alternate { f.life.chat.language = Box::new(Alternate); }
            let spoken = only(tell_host(&mut f, if alternate { "I bid you adieu." } else { "Goodbye." }));
            let operations = f.life.take_deed_trace();
            assert!(matches!(operations.as_slice(), [DeedTrace { deed: Deed::Leave, outcome: DeedOutcome::Applied, .. }]));
            assert!(f.life.chat.convs.iter().any(|conversation| conversation.closed));
            assert!(spoken.delivered_parts.iter().any(|(_, meaning)| meaning.act == lingua::mcl::Act::Farewell));
            spoken
        };
        let english = run(false);
        let alternate = run(true);
        assert_eq!(alternate.utter.text, "Fare thee well.");
        assert_eq!(alternate.delivered_parts, english.delivered_parts);
    }

    #[test]
    fn the_visitors_age_is_neither_the_residents_age_nor_an_item() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let answer = asked(&mut f, "Can you tell me how old I am?");
        assert!(answer.contains("know") && !answer.contains("year") && !answer.contains("41"), "{answer}");
    }

    #[test]
    fn a_repeated_age_question_is_answered_once_but_distinct_subjects_are_both_answered() {
        for (line, distinct) in [
            ("How old are you and how old are you?", false),
            ("How old are you and how old am I?", true),
        ] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
            let years = f.sim.world().people[f.host.index()].age.to_string();
            let answer = asked(&mut f, line);
            assert_eq!(answer.matches(&years).count(), 1, "{line}: {answer}");
            assert_eq!(answer.contains("know"), distinct, "{line}: {answer}");
            let trace = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            assert_eq!(trace.child_spans.len(), 2);
            assert_eq!(trace.earlier.is_some(), distinct);
        }
    }

    #[test]
    fn two_questions_keep_local_answers_and_a_later_recall_can_find_the_first() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let answer = asked(&mut f, "Do you have bread and where can I sleep?");
        assert!(answer.contains("loaves") && answer.contains("sleep"), "{answer}");
        let remember = asked(&mut f, "Did I ask you about bread?");
        assert!(remember.contains("Yes") || remember.contains("ago") || remember.contains("think so"), "{remember}");
    }

    #[test]
    fn projected_locations_use_the_same_route_policy_under_an_opening_or_request() {
        let run = |line: &str| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let spoken = only(tell_host(&mut f, line));
            let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            assert_eq!(report.graph.as_deref(), Some("locate-place"));
            assert!(spoken.utter.text.to_ascii_lowercase().contains("well"), "{}", spoken.utter.text);
            let mut meanings = spoken.delivered_parts.into_iter().map(|(_, meaning)| meaning);
            if line.starts_with("Hi,") {
                assert_eq!(meanings.next().unwrap().act, lingua::mcl::Act::Greet);
            }
            let route = meanings.next().expect("a delivered route answer");
            assert!(meanings.next().is_none());
            route
        };
        assert_eq!(run("Hi, where is the well?"), run("Do you know where the well is?"));
    }

    #[test]
    fn a_coordinated_hours_reference_uses_the_site_of_its_first_child() {
        let run = |line: &str| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let answer = only(tell_host(&mut f, line));
            assert!(f.life.take_deed_trace().is_empty());
            assert_eq!(answer.delivered_parts.len(), 2, "{}", answer.utter.text);
            let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            assert_eq!(report.child_spans.len(), 2);
            let tail = report.child_spans[1];
            (answer.delivered_parts, line[tail.0..tail.1].to_owned())
        };
        let (bound, tail) = run("Where is the inn and is it open?");
        assert_eq!(tail, "is it open");
        let (explicit, _) = run("Where is the inn and is the inn open?");
        assert_eq!(bound, explicit);
    }

    #[test]
    fn a_coordinated_nearby_question_uses_its_own_destination() {
        let run = |line: &str| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            only(tell_host(&mut f, "Where is the inn?"));
            f.life.set_lab(true);
            let answer = only(tell_host(&mut f, line));
            let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            assert_eq!(report.child_spans.len(), 2);
            let (start, end) = report.child_spans[1];
            assert!(f.life.take_deed_trace().is_empty());
            (answer.delivered_parts, line[start..end].to_owned())
        };
        let (bound, tail) = run("Where is the well and is it nearby?");
        let (explicit, _) = run("Where is the well and is the well nearby?");
        assert_eq!(tail, "is it nearby");
        assert_eq!(bound.len(), 2);
        assert_eq!(bound, explicit);
    }

    #[test]
    fn a_projected_name_question_keeps_its_pending_completion() {
        let line = "Could you tell me what your name is?";
        let turn = lingua::english::composition::parse(line).unwrap();
        let [question] = turn.questions.as_slice() else { panic!("expected one child"); };
        assert!(question.analysis().is_some());
        assert_eq!(question.surface(line), Some("what your name is"));

        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.say(line, Volume::Say, Some(f.host));
        let pending = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor)
            .expect("the keeper has a reply due");
        assert_eq!(pending.completed.as_deref(), Some("What is your name?"));
    }

    #[test]
    fn an_unbound_hours_child_requests_clarification_without_a_deed() {
        let run = |alternate| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            if alternate { f.life.chat.language = Box::new(DecliningLanguage); }
            let answer = only(tell_host(&mut f, "Do you know whether it is open?"));
            let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            let [reading] = report.analysis.readings.as_slice() else {
                panic!("expected one repair reading, got {:?}", report.analysis.readings);
            };
            assert_eq!(reading.utt.act, Act::Clarify);
            assert!(reading.utt.content.is_none());
            assert!(answer.utter.text.ends_with('?'), "{}", answer.utter.text);
            assert!(f.life.take_deed_trace().is_empty());
            (answer.utter.text, answer.delivered_parts)
        };
        assert_eq!(run(false), run(true));
    }

    #[test]
    fn projected_sleep_questions_deliver_the_same_place_without_a_deed() {
        let run = |line: &str| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let answer = only(tell_host(&mut f, line));
            assert!(answer.utter.text.contains("sleep"), "{}", answer.utter.text);
            assert!(f.life.take_deed_trace().is_empty());
            let mut meanings = answer.delivered_parts.into_iter().map(|(_, meaning)| meaning);
            let meaning = meanings.next().expect("delivered sleep answer");
            assert!(meanings.next().is_none());
            (answer.utter.text, meaning)
        };
        assert_eq!(run("Where can I sleep?"), run("Would you tell me where I can sleep?"));
    }

    #[test]
    fn the_last_pair_and_its_whole_answer_can_be_quoted() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        let years = f.sim.world().people[f.host.index()].age.to_string();
        let original = "Hi, how old are you and where do you work?";
        let answer = asked(&mut f, original);
        assert!(answer.contains(&years) && answer.contains("work"), "{answer}");
        let question = asked(&mut f, "What did I ask you?");
        assert!(question.contains(original), "{question}");
        assert_eq!(asked(&mut f, "And what did you say?"), lingua::english::lead::reported_answer(&answer));
    }

    #[test]
    fn explicit_goods_questions_share_stock_and_price_policy_when_embedded() {
        use lingua::mcl::{Context, Manner, Message};
        use lingua::plan::{LanguagePort, Readings, Wording};

        struct Alternate { words: bool }
        impl LanguagePort for Alternate {
            fn read(&self, line: &str, _: &Context) -> Readings {
                let meaning = match line {
                    "Bread count, please?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Bread given | n3 En asked",
                    "Your loaf rate?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Bread given | n2 En asked",
                    _ => return Readings::default(),
                };
                let meaning = Message::parse(meaning).expect("alternate goods question");
                Readings { candidates: vec![lingua::plan::Candidate { source: 0..line.len(), meaning, confidence: 90 }], gaps: Vec::new() }
            }

            fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
                if !self.words { return None; }
                let settings = LanguageContext::everything();
                let mut wording = lingua::english::port::English::new(&settings).word(message, context, manner)?;
                wording.text = format!("At this counter: {}", wording.text);
                Some(wording)
            }
        }

        let run = |line: &str, alternate: Option<bool>| {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            if let Some(words) = alternate {
                f.life.chat.language = Box::new(Alternate { words });
            }
            let spoken = only(tell_host(&mut f, line));
            assert!(!spoken.delivered_parts.is_empty(), "{}", spoken.utter.text);
            assert!(f.life.take_deed_trace().is_empty());
            assert_eq!(f.life.chat.counters.sales, 0);
            let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
            assert_eq!(spoken.utter.text.starts_with("At this counter: "), alternate == Some(true));
            let offers = f.life.chat.convs[i].open.clone();
            if let [offer] = offers.as_slice() {
                let visitor = f.visitor;
                let before = (coins_of(&mut f, visitor), f.stock_of(visitor, Kind::Loaf));
                let _ = asked(&mut f, "I'll take it.");
                assert_eq!(f.life.chat.counters.sales, 1);
                assert_eq!((coins_of(&mut f, visitor), f.stock_of(visitor, Kind::Loaf)),
                    (before.0 - offer.coins, before.1 + u32::from(offer.qty)));
            }
            (spoken.delivered_parts, offers)
        };
        for (direct, embedded, alternate) in [
            ("How many loaves do you have?", "Do you know how many loaves you have?", "Bread count, please?"),
            ("What do you charge for a loaf?", "Do you know how much a loaf costs?", "Your loaf rate?"),
        ] {
            let expected = run(direct, None);
            assert_eq!(expected, run(embedded, None), "{direct}");
            assert_eq!(expected, run(alternate, Some(true)), "{alternate}");
            assert_eq!(expected, run(alternate, Some(false)), "{alternate} fallback");
        }
    }

    #[test]
    fn two_projected_questions_cannot_make_a_loan() {
        for (line, loans) in [
            ("Can I borrow your axe?", 1),
            ("Can I borrow your axe and what time is it?", 0),
            ("What time is it and can I borrow your axe?", 0),
            ("Do you know if I can borrow your axe?", 0),
            ("I wonder if I can borrow your axe.", 0),
        ] {
            let mut f = at_the_counter(7);
            f.place_visitor(Some(f.inn), None);
            f.life.set_organic(conversation_on());
            let (who, visitor) = (f.host, f.visitor);
            let l = f.things();
            let id = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).unwrap();
            f.soc.minds.adjust(who, visitor, 60, 40, 40);
            let answer = asked(&mut f, line);
            assert!(!answer.is_empty(), "{line}");
            assert_eq!(f.life.chat.counters.loans, loans, "{line}: {answer}");
            let holder = if loans == 1 { visitor } else { who };
            assert_eq!(f.things().things.get(id).unwrap().at, At::Held(holder), "{line}: {answer}");
        }
    }

    #[test]
    fn a_past_loan_question_never_asks_the_visitor_to_borrow() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let loans = f.life.chat.counters.loans;
        let answer = asked(&mut f, "Did you lend me a hammer today?");
        assert!(answer.contains("No,") && !answer.contains('?'), "{answer}");
        assert_eq!(f.life.chat.counters.loans, loans);
        let profile = crate::memory::Profile::plain();
        let when = Chat::memory_when(f.sim.now());
        let record = crate::memory::loan(f.host, f.visitor, true, "Hammer", when, &profile).unwrap();
        f.life.chat.memory.note(f.host, record);
        let yes = asked(&mut f, "Did you lend me the hammer today?");
        assert!(yes.contains("ago") || yes.contains("Yes"), "{yes}");
        let sale = asked(&mut f, "Did I buy the hammer today?");
        assert!(sale.contains("No,"), "{sale}");
        assert_eq!(f.life.chat.counters.loans, loans);
    }

    #[test]
    fn a_repair_confirmation_cannot_settle_an_earlier_price() {
        for answer in ["Yes.", "No.", "Profession?"] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            assert!(asked(&mut f, "How much is bread?").contains("coins"));
            let sales = f.life.chat.counters.sales;
            let check = asked(&mut f, "What is your proffession?");
            assert!(check.contains("mean my profession?"), "{check}");
            let reply = asked(&mut f, answer);
            assert!(if answer == "No." { reply.contains("Go on") } else { reply.contains("host") }, "{answer} => {reply}");
            assert_eq!(f.life.chat.counters.sales, sales);
        }
    }

    #[test]
    fn a_price_is_not_authority_to_sell_after_the_subject_changes() {
        for line in ["I'll take it.", "Yes.", "I'll give you three coins.", "Would you take two coins?", "OK, deal."] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            assert!(asked(&mut f, "How much is bread?").contains("coins"));
            let sales = f.life.chat.counters.sales;
            let place = asked(&mut f, "Where is the inn?");
            let reply = asked(&mut f, line);
            assert_eq!(f.life.chat.counters.sales, sales, "{place} / {line} => {reply}");
            assert!(!reply.contains("Here you are"), "{reply}");
        }
    }

    #[test]
    fn a_negative_stock_answer_displaces_the_previous_price() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much is bread?").contains("coins"));
        let sales = f.life.chat.counters.sales;
        assert!(asked(&mut f, "Do you sell flour?").contains("flour"));
        let no = asked(&mut f, "How much is it?");
        assert!(no.contains("flour") && !no.contains("coin"), "{no}");
        let _ = asked(&mut f, "I'll take it.");
        assert_eq!(f.life.chat.counters.sales, sales);
        let _ = asked(&mut f, "I'll take the bread.");
        assert_eq!(f.life.chat.counters.sales, sales + 1);
    }

    #[test]
    fn a_private_closed_chest_is_not_a_sale_lot_but_the_inns_own_chest_is() {
        let mut f = at_the_counter(1);
        let (me, inn) = (f.host, f.inn);
        let mut stand = f.host_stand();
        stand.place = Some(inn);
        let l = f.things();
        let chest = l.things.spawn(Kind::Chest, At::Room(inn, stand.tile), 1, Owner::Person(me)).unwrap();
        let loaves = l.things.spawn(Kind::Loaf, At::In(chest), 4, Owner::Person(me)).unwrap();
        let stocked = |f: &Fix| {
            let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects,
                stands: vec![stand], quote: None, requests: &[] };
            reply::in_stock(&g, me, loaves, 2)
        };
        assert!(stocked(&f));
        f.things().things.set_open(chest, false).unwrap();
        assert!(!stocked(&f));
        f.things().things.set_owner(chest, Owner::Place(inn)).unwrap();
        f.things().things.set_owner(loaves, Owner::Place(inn)).unwrap();
        assert!(stocked(&f));
    }

    #[test]
    fn a_quote_cannot_follow_a_lot_to_another_owner_or_spend_a_different_lot() {
        use crate::ledger::Account;
        for line in ["I'll take the bread.", "I'll take both.", "Is that for one loaf?", "Would you take three coins?"] {
            for shrink in [false, true] {
                let mut f = at_the_counter(1);
                f.life.set_organic(crate::features::Organic { episodes: true, ..conversation_on() });
                let (me, buyer) = (f.host, f.visitor);
                assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
                let ci = f.life.chat.conv_of(me, buyer).unwrap();
                let q = f.life.chat.convs[ci].quote.unwrap();
                let sales = f.life.chat.counters.sales;
                let other = PersonId((me.0 + 1) % 16);
                let l = f.things();
                let coins = l.ledger.coins(Account::Person(buyer));
                let replacement = l.ledger.import(&mut l.things, Kind::Loaf, 5, At::Held(me), Owner::Person(me)).unwrap();
                if shrink {
                    let n = l.things.get(q.thing).unwrap().qty;
                    l.things.consume(q.thing, n - 1).unwrap();
                } else {
                    l.things.set_owner(q.thing, Owner::Person(other)).unwrap();
                    l.things.move_to(q.thing, At::Held(other)).unwrap();
                }
                let before = *l.things.get(q.thing).unwrap();
                let answer = asked(&mut f, line);
                assert_eq!(f.life.chat.counters.sales, sales, "{line} => {answer}");
                assert!(!answer.contains("Here you are") && !answer.contains("coins"), "{line} => {answer}");
                let l = f.things();
                assert_eq!(l.ledger.coins(Account::Person(buyer)), coins);
                assert_eq!(*l.things.get(q.thing).unwrap(), before);
                assert_eq!(l.things.get(replacement).unwrap().qty, 5);
            }
        }
    }

    #[test]
    fn plural_commitments_are_about_one_delivered_offer_and_transfer_only_once() {
        for line in ["I'll take both.", "I'll take them."] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
            let sales = f.life.chat.counters.sales;
            let bought = asked(&mut f, line);
            assert_eq!(f.life.chat.counters.sales, sales + 1, "{line} => {bought}");
            let recall = asked(&mut f, "Did I buy anything from you?");
            assert!(recall.contains("ago") || recall.contains("loaves"), "{recall}");
            let _ = asked(&mut f, line);
            assert_eq!(f.life.chat.counters.sales, sales + 1);
        }
    }

    #[test]
    fn wrong_quantities_ambiguous_offers_and_withdrawals_never_settle_a_purchase() {
        for (price, extra) in [
            ("How much for one loaf?", ""),
            ("How much for three loaves?", ""),
            ("How much for two loaves?", "No, thanks."),
            ("How much for two loaves?", "What is your name?"),
        ] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            let sales = f.life.chat.counters.sales;
            let _ = asked(&mut f, price);
            if !extra.is_empty() { let _ = asked(&mut f, extra); }
            if extra == "No, thanks." {
                let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
                assert!(f.life.chat.convs[i].open.is_empty() && f.life.chat.convs[i].quote.is_none());
            }
            let said = asked(&mut f, "I'll take both.");
            assert!(said.contains("Which item"), "{price} {extra} => {said}");
            assert_eq!(f.life.chat.counters.sales, sales);
        }
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "How much for two loaves?");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let q = f.life.chat.convs[i].quote.unwrap();
        f.life.chat.convs[i].open.push(Quote { thing: ThingId(q.thing.0 + 1), ..q });
        let sales = f.life.chat.counters.sales;
        assert!(asked(&mut f, "I'll take them.").contains("Which item"));
        assert_eq!(f.life.chat.counters.sales, sales);
    }

    #[test]
    fn a_recall_check_is_not_the_event_it_asks_about() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        for line in ["Did i ask about bread?", "Did I ask you about bread?", "Did I ask about bread today?"] {
            assert_eq!(asked(&mut f, line), "No, I don't think so.", "{line}");
        }
        assert!(f.life.chat.memory.of(f.host).iter().all(|m| m.kind != crate::memory::Kind::Move));
        let stock = asked(&mut f, "Do you have wood?");
        let yes = asked(&mut f, "Did I ask about wood?");
        assert!(yes.contains("moment ago"), "{stock} / {yes}");
        let own = asked(&mut f, "And what did you say?");
        assert!(own.starts_with("I said,") && (own.contains("wood") || own.contains("timber")), "{stock} / {own}");
        assert_eq!(asked(&mut f, "Did I ask about wood yesterday?"), "No, I don't think so.");
        assert_eq!(asked(&mut f, "Did I ask about bread?"), "No, I don't think so.");
    }

    #[test]
    fn a_topic_fragment_inherits_a_recent_memory_question_including_its_day() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Do you have wood?");
        let _ = asked(&mut f, "Did I ask about bread yesterday?");
        let answer = heard_as(&mut f, "And wood?", "Did I ask you about wood yesterday?");
        assert_eq!(answer, "No, I don't think so.");
        let today = asked(&mut f, "Did I ask about wood today?");
        assert!(today.contains("moment ago"), "{today}");
        let other = heard_as(&mut f, "What about bread?", "Did I ask you about bread today?");
        assert_eq!(other, "No, I don't think so.");
        let _ = asked(&mut f, "Do you have bread?");
        let stock = heard_as(&mut f, "And wood?", "Do you have wood?");
        assert!(!stock.contains("moment ago"), "{stock}");
    }

    #[test]
    fn a_superseded_turn_cannot_change_the_delivered_question() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Did I ask about bread yesterday?");
        f.say("And iron?", Volume::Say, Some(f.host));
        assert!(f.life.chat.pending.iter().any(|p| p.me == f.host));
        let answer = heard_as(&mut f, "And wood?", "Did I ask you about wood yesterday?");
        assert_eq!(answer, "No, I don't think so.");
        assert!(f.life.chat.memory.of(f.host).iter().all(|m| m.kind != crate::memory::Kind::Move));
    }

    #[test]
    fn a_different_recipient_or_an_unresolved_time_cannot_supply_a_local_question() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        for line in ["Did I ask the smith about bread?", "Did I ask Wina about bread and wood?",
            "Did I ask Wina about bread at 9?", "Did I ask about bread before yesterday?",
            "Did I ask you about bread before yesterday?", "Did I ask you about bread earlier?", "What did I last ask you?"] {
            assert_eq!(asked(&mut f, line), "I don't remember that.", "{line}");
        }
        assert_eq!(asked(&mut f, "Did I ask you about bread?"), "No, I don't think so.");
        f.life.set_organic(grammar_on());
        assert_eq!(asked(&mut f, "Did I ask about wood?"), "I don't remember that.");
    }

    #[test]
    fn a_challenge_tracks_the_previous_claim_without_assuming_deceit() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "Did you lie to me?").starts_with("Which part"));
        let _ = asked(&mut f, "Do you have wood?");
        assert!(asked(&mut f, "Did you lie to me?").starts_with("No."));
        assert_eq!(asked(&mut f, "Why do you lie?"), "I wasn't trying to mislead you.");
        assert!(asked(&mut f, "Every single one.").starts_with("All of it?"));
        assert!(asked(&mut f, "I mean that...").starts_with("Go on."));
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        f.life.chat.convs[i].claim.as_mut().unwrap().lied = true;
        assert_eq!(asked(&mut f, "Were you lying?"), "I'd rather not discuss that.");
        let _ = asked(&mut f, "Every single one.");
        let _ = asked(&mut f, "I mean that...");
        assert_eq!(asked(&mut f, "Why do you lie?"), "I'd rather not discuss that.");
    }

    #[test]
    fn a_daily_question_delivers_two_grounded_destinations() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let world = f.sim.world();
        let places: Vec<_> = world.places.iter()
            .filter(|p| matches!(p.kind, world::PlaceKind::Square | world::PlaceKind::Well))
            .map(|p| (p.id, p.name.clone()))
            .collect();
        assert_eq!(places.len(), 2);
        let profile = crate::memory::Profile::plain();
        for (place, _) in &places {
            f.life.chat.memory.note_arrival(f.host, *place, f.sim.now(), &profile);
        }
        let said = asked(&mut f, "What did you do today?");
        for (_, place) in &places {
            assert!(said.contains(place), "{place}: {said}");
        }
        assert_eq!(said.matches("I went ").count(), 2, "{said}");
    }

    #[test]
    fn where_binds_an_addressed_work_destination_and_spends_it() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Hi.");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let world = f.sim.world();
        let host = &world.people[f.host.index()];
        let work = host.work;
        let work_time = host.routine.iter().find(|slot| slot.activity == world::Activity::Work && slot.place == work)
            .expect("an ordinary work period");
        let plan = crate::answers::own::going_to_work(Register::Plain);
        let (meaning, _) = lingua::english::speech::said(&plan);
        let topic = interpret::LocationTopic::delivered(&meaning, host, GameTime(u64::from(work_time.minute) * 60));
        assert_eq!(topic, Some(interpret::LocationTopic::OwnWork(work)), "{}", meaning.spell());
        let expected = world.place(work).name.clone();
        f.life.chat.convs[i].note_location(f.host, f.visitor, topic);
        assert!(asked(&mut f, "Where?").contains(&expected), "{expected}");
        assert!(f.life.chat.convs[i].location_topic(f.host, f.visitor).is_none());
    }

    #[test]
    fn a_bystanders_location_topic_cannot_answer_for_the_addressee() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Hi.");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let host = &f.sim.world().people[f.host.index()];
        let workplace = f.sim.world().place(host.work).name.clone();
        let bystander = f.sim.world().people.iter().find(|person| person.id != f.host).unwrap();
        f.life.chat.convs[i].note_location(bystander.id, f.visitor, Some(interpret::LocationTopic::OwnWork(bystander.work)));
        assert!(f.life.chat.convs[i].location_topic(f.host, f.visitor).is_none());
        assert!(!asked(&mut f, "Where?").contains(&workplace));
    }

    #[test]
    fn a_referral_requires_the_trade_of_the_delivered_suggestion() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let suggestion = Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(Concept::Smith)).command().plan();
        let anchor = interpret::Anchor::delivered(interpret::Anchor::None, reply::Dialogue::Ordinary, &suggestion, false, None);
        let _ = asked(&mut f, "Hi.");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        f.life.chat.convs[i].anchor = anchor;
        assert_eq!(asked(&mut f, "Why?"), "I thought the smith might know.");
        f.life.chat.convs[i].anchor = anchor;
        assert_eq!(asked(&mut f, "Why the smith?"), "I thought the smith might know.");
        f.life.chat.convs[i].anchor = anchor;
        assert_eq!(asked(&mut f, "Why clerk?"), "What do you mean about the clerk?");
        assert_eq!(asked(&mut f, "Why smith?"), "What do you mean about the smith?");
    }

    #[test]
    fn a_negative_kin_answer_cannot_supply_a_group_to_a_residence_question() {
        let negative = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Child)).no().plan();
        let anchor = interpret::Anchor::delivered(interpret::Anchor::None,
            reply::Dialogue::Kin(lingua::english::dialogue::Kin::Children, Concept::Child),
            &negative, false, None);
        assert_eq!(anchor, interpret::Anchor::AbsentKin(Concept::Child));
    }

    #[test]
    fn a_correction_can_interrupt_a_claim_once_without_refreshing_it_forever() {
        let claim = interpret::Claim { proposition: None, by: PersonId(1), to: PersonId(2), question: Some(41), lied: true, reminded: false, interrupted: false };
        let interrupt = reply::Dialogue::Referral { trade: Concept::Clerk, matched: false };
        let once = claim.clone().after(interrupt, None, false).unwrap();
        assert!(once.interrupted && once.lied);
        assert_eq!(once.clone().after(interrupt, None, false), None);
        assert!(!once.shared(PersonId(2), PersonId(1)));
        assert_eq!(claim.clone().after(reply::Dialogue::Ordinary, Some(99), false), None);
        assert_eq!(claim.clone().after(reply::Dialogue::Ordinary, None, false), None);
        let recalled = claim.after(reply::Dialogue::Ordinary, Some(41), false).unwrap();
        assert!(recalled.clone().after(interrupt, None, false).unwrap().lied);
        assert_eq!(recalled.after(reply::Dialogue::Ordinary, Some(41), false), None);
    }

    #[test]
    fn a_change_of_destination_keeps_the_new_bearing_and_loses_it_on_topic_change() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Show me the way to the inn.");
        let way = asked(&mut f, "And the well?");
        assert!(way.contains("well"), "{way}");
        let follow = asked(&mut f, "Which way from here?");
        assert_eq!(way, follow);
        let _ = asked(&mut f, "How old are you?");
        let lost = asked(&mut f, "Which way from here?");
        assert!(lost.contains("Which place"), "{lost}");
    }

    #[test]
    fn a_recent_sale_can_be_recalled_by_name_but_another_seller_never_matches() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "How much is a loaf of bread?");
        let _ = asked(&mut f, "I'll take it.");
        assert_eq!(f.life.chat.counters.sales, 1);
        let name = f.sim.world().people[f.host.index()].name.clone();
        let answer = asked(&mut f, &format!("Did I buy any from {name}?"));
        assert!(answer.starts_with("Yes,") && answer.contains("loaf"), "{answer}");
        for seller in ["Unknown Name", "Other Seller"] {
            let answer = asked(&mut f, &format!("Did I buy any from {seller}?"));
            assert!(!answer.starts_with("Yes,") && !answer.contains("loaf"), "{answer}");
        }
        assert_eq!(f.life.chat.counters.sales, 1);
    }

    #[test]
    fn a_recent_direction_can_be_repeated_and_followed_up() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let way = asked(&mut f, "Where is the well?");
        assert!(way.contains("well"), "{way}");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let e = f.life.chat.convs[i].exchange.as_ref().unwrap();
        let answer = e.answer.as_ref().expect("a typed answer about a place");
        assert!(answer.validate().is_ok() && answer.spell().contains("place:"), "{}", answer.spell());
        assert_eq!(asked(&mut f, "Say that again."), lingua::english::lead::reported_answer(&way));
        let next = asked(&mut f, "How far is it?");
        assert!(!next.contains("Which place") && !next.is_empty(), "{next}");
    }

    #[test]
    fn a_repeated_stock_and_price_reports_both_facts_without_making_an_offer() {
        struct ReportLanguage;

        impl lingua::plan::LanguagePort for ReportLanguage {
            fn read(&self, text: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
                if text != "Your earlier answer, please?" { return lingua::plan::Readings::default(); }
                let meaning = lingua::mcl::Message::parse("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 t:past | n1 En addressee | n2 En asked")
                    .expect("alternate question about a previous answer");
                lingua::plan::Readings {
                    candidates: vec![lingua::plan::Candidate { source: 0..text.len(), meaning, confidence: 90 }], gaps: Vec::new(),
                }
            }

            fn word(
                &self, message: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner,
            ) -> Option<lingua::plan::Wording> {
                (message.act == lingua::mcl::Act::Report).then(|| lingua::plan::Wording {
                    text: "I already told you the stock and the price.".into(), lost: Vec::new(),
                })
            }
        }

        for (line, alternate) in [("What did you say?", false), ("Say that again.", false), ("And what did you say?", true), ("Your earlier answer, please?", true)] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            let first = asked(&mut f, "Do you have bread?");
            assert!(first.contains("loaves") && first.contains("coins"), "{first}");
            let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
            let e = f.life.chat.convs[i].exchange.as_ref().expect("a compound answer");
            let answer = e.answer.as_ref().expect("both assertions");
            let expected = lingua::english::speech::said(&lingua::english::lead::report_plan(answer).unwrap()).0;
            let meaning = answer.spell();
            assert!(meaning.contains("Op And") && meaning.contains("Ev Have") && meaning.contains("Ev Cost"), "{meaning}");
            if line.starts_with("And") {
                assert!(asked(&mut f, "What did I ask you?").contains("bread"));
            }
            f.life.chat.convs[i].open.clear();
            f.life.chat.convs[i].quote = None;
            f.life.set_lab(true);
            if alternate {
                f.life.chat.language = Box::new(ReportLanguage);
            }
            let quoted = only(tell_host(&mut f, line));
            let words = if alternate { "I already told you the stock and the price.".into() }
                else { lingua::english::lead::reported_answer(&first) };
            assert_eq!(quoted.utter.text, words, "{line}");
            assert_eq!(quoted.delivered_parts, [(0, expected)], "{line}");
            assert!(f.life.take_deed_trace().is_empty());
            let c = &f.life.chat.convs[i];
            let (report, _) = lingua::english::speech::said(&c.last_said.as_ref().unwrap().1);
            let text = report.spell();
            assert!(report.validate().is_ok() && text.contains("Op Says") && text.contains("Op And")
                && text.contains("Ev Have") && text.contains("Ev Cost"), "{text}");
            assert!(c.open.is_empty() && c.quote.is_none());
            let _ = asked(&mut f, "I'll take it.");
            assert_eq!(f.life.chat.counters.sales, 0);
        }
    }

    #[test]
    fn a_report_of_the_last_price_cannot_reopen_it() {
        for line in ["Say that again.", "What did you say?"] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            let price = asked(&mut f, "How much is the bread?");
            assert!(price.contains("coins"));
            let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
            f.life.chat.convs[i].open.clear();
            f.life.chat.convs[i].quote = None;
            let words = asked(&mut f, line);
            assert_eq!(words, lingua::english::lead::reported_answer(&price), "{line}");
            let plan = &f.life.chat.convs[i].last_said.as_ref().unwrap().1;
            let msg = lingua::english::speech::said(plan).0;
            assert!(msg.validate().is_ok() && msg.spell().contains("Op Says"), "{}", msg.spell());
            assert!(f.life.chat.convs[i].open.is_empty() && f.life.chat.convs[i].quote.is_none());
            assert_eq!(f.life.chat.counters.sales, 0);
        }
    }

    #[test]
    fn a_measured_bid_and_a_future_delivery_leave_no_record_of_payment() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "Do you buy wheat?").contains("wheat"));
        let price = asked(&mut f, "How much would you pay for it?");
        let lot = asked(&mut f, "Would you buy two measures for three coins?");
        assert!(lot.contains("wheat") && price != lot, "{price} | {lot}");
        let later = asked(&mut f, "I can bring them tomorrow.");
        assert!(later.contains("wheat") || later.contains("goods"), "{later}");
        let memory = asked(&mut f, "Did you buy any from me today?");
        assert!(memory.contains("No,"), "{memory}");
        assert_eq!(f.life.chat.counters.sales, 0);
        assert_eq!(f.life.chat.counters.promises, 0);
    }

    #[test]
    fn a_worded_answer_is_remembered_across_different_requests() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { episodes: true, ..conversation_on() });
        let first = asked(&mut f, "How can I earn money?");
        let second = asked(&mut f, "Any work?");
        let third = asked(&mut f, "I need a job.");
        assert!(first.contains("job"), "{first}");
        // the wording of a lead-in is picked by the seed and the talks held: any of its wordings is the lead-in
        assert!(["As I said", "As I told you", "I told you already"].iter().any(|w| second.contains(w)), "{first} | {second} | {third}");
        assert!(["Like I said", "As you heard"].iter().any(|w| third.contains(w)), "{first} | {second} | {third}");
        let new = asked(&mut f, "Are you hiring?");
        assert!(new.contains("for you") && !new.contains("I said"), "{new}");
    }

    #[test]
    fn a_conditional_delivery_keeps_both_events_and_spends_nothing() {
        for line in ["If I bought it, would you deliver it?", "If I bought flour, would you deliver it?"] {
            let mut f = at_the_counter(1);
            f.life.set_organic(conversation_on());
            f.life.set_lab(true);
            let answer = asked(&mut f, line);
            let report = f.life.chat.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
            let message = lingua::english::speech::heard(&report.analysis.readings[0]).0.spell();
            assert!(message.contains("AskIf") && message.contains("If.unlikely")
                && message.contains("Ev Buy") && message.contains("Ev Bring"), "{message}");
            assert!(f.life.take_deed_trace().is_empty(), "{answer}");
        }
    }

    #[test]
    fn asking_whether_a_sum_would_do_never_pays_it() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "Can I give you two coins?").contains("Which item"));
        let _ = asked(&mut f, "How much for two loaves?");
        let low = asked(&mut f, "May I pay one coin?");
        assert!(low.contains("No") && low.contains("2 coins"), "{low}");
        let yes = asked(&mut f, "Can I give you two coins?");
        assert!(yes.contains("Yes") && yes.contains("2 coins"), "{yes}");
        assert_eq!(f.life.chat.counters.sales, 0);
        let _ = asked(&mut f, "I'll take them.");
        assert_eq!(f.life.chat.counters.sales, 1);
        assert!(asked(&mut f, "How much did I pay?").contains("2 coins"));
    }

    #[test]
    fn a_lot_check_keeps_but_cannot_issue_or_change_the_quote() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let quotes = f.life.chat.convs[i].open.clone();
        assert_eq!(quotes.len(), 1);
        for (line, start) in [("Is that for one loaf?", "No"), ("Is that for two loaves?", "Yes")] {
            let reply = asked(&mut f, line);
            assert!(reply.contains(start), "{reply}");
            assert_eq!(f.life.chat.convs[i].open, quotes);
            assert_eq!(f.life.chat.counters.sales, 0);
        }
        let _ = asked(&mut f, "I'll take them.");
        assert_eq!(f.life.chat.counters.sales, 1);
        assert!(f.life.chat.convs[i].open.is_empty());
        let _ = asked(&mut f, "Is that for two loaves?");
        let _ = asked(&mut f, "I'll take them.");
        assert_eq!(f.life.chat.counters.sales, 1);
    }

    #[test]
    fn ownership_and_hours_retain_the_requested_asset() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let mill = asked(&mut f, "Are you the owner of the mill?");
        assert!(mill.contains("owns the mill"), "{mill}");
        let inn = asked(&mut f, "Who is the owner of this inn?");
        assert!(inn.contains("owns the inn"), "{inn}");
        let own = asked(&mut f, "What time does it open?");
        assert!(own.contains("opens at 10:00"), "{own}");
        let other = asked(&mut f, "What about the forge?");
        assert!(other.contains("forge") && other.contains("open"), "{other}");
        let other = asked(&mut f, "Is it open at night?");
        assert!(other.contains("forge") && other.contains("open"), "{other}");
    }

    #[test]
    fn opening_hours_keep_a_specific_address_and_do_not_confuse_it_with_the_shift() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Where do you work?");
        let answer = asked(&mut f, "What time does it open?");
        assert!(answer.contains("opens at 10:00"), "{answer}");
        let _ = asked(&mut f, "Where is the inn?");
        let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let interpret::Anchor::Place { id: Some(id), destination, query } = f.life.chat.convs[ci].anchor
            else { panic!("no specific place in the direction") };
        assert_eq!(id, f.inn.0);
        // A second inn of the same kind is not the one the speaker works at.
        f.life.chat.convs[ci].anchor = interpret::Anchor::Place { destination, query, id: Some(id + 1) };
        let elsewhere = asked(&mut f, "Is it open?");
        assert!(elsewhere.contains("don't know") && elsewhere.contains("inn"), "{elsewhere}");
    }

    #[test]
    fn opening_hours_need_the_place_being_discussed() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "Is it open?").contains("Which place"));
        let _ = asked(&mut f, "Where is the shop?");
        let other = asked(&mut f, "Is it open?");
        let shop = &f.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).unwrap().name;
        assert!(other.contains(shop) && (other.contains("open") || other.contains("closed")), "{other}");
        let _ = asked(&mut f, "Where is the inn?");
        let here = asked(&mut f, "Is it open at night?");
        assert!(here.contains("night") && here.contains("23:00"), "{here}");
    }

    #[test]
    fn a_named_meeting_requires_a_talk_with_that_person_on_the_requested_day() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let (day, place) = next_day(&mut f);
        let person = f.sim.world().people.iter().find(|p| p.trade == "keeper").unwrap();
        let (id, name) = (person.id, person.name.clone());
        let profile = host_profile(&f);
        let yesterday = when(day - 1, 600);
        let memory = f.life.chat.memory_mut();
        memory.note(f.host, crate::memory::talk(f.host, f.visitor, Some(crate::memory::Topic::Person(id)), yesterday, &profile).unwrap());
        memory.note(f.host, crate::memory::sight(f.host, id, place, 1, true, yesterday, &profile).unwrap());
        let question = format!("Did you meet {name} yesterday?");
        let unknown = asked(&mut f, &question);
        assert!(unknown.contains("don't remember"), "{unknown}");
        f.life.chat.memory_mut().note(f.host, crate::memory::talk(f.host, id, None, yesterday, &profile).unwrap());
        let met = asked(&mut f, &question);
        assert!(met.contains("yesterday"), "{met}");
        let other_day = asked(&mut f, &format!("Did you meet {name} today?"));
        assert!(other_day.contains("don't remember"), "{other_day}");
        let who = asked(&mut f, "Did you meet Wina Brantham yesterday?");
        assert!(who.contains("don't remember"), "{who}");
    }

    #[test]
    fn a_named_site_supplies_its_own_schedule_and_cannot_default_to_the_speakers_work() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let site = f.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).unwrap();
        let shop = site.name.clone();
        let (open, _) = crate::public_hours(f.sim.world(), &f.soc, site.id).unwrap();
        let when = asked(&mut f, &format!("What time does {shop} open?"));
        assert!(when.contains(&format!("{shop} opens at {open}:00")), "{when}");
        let now = asked(&mut f, "Is it open?");
        assert!(now.contains(&shop), "{now}");
        let not_here = asked(&mut f, "What time does Briar Ford Inn open?");
        assert!(not_here.contains("don't know") && !not_here.contains(&shop), "{not_here}");
        let inn = f.sim.world().place(f.inn).name.clone();
        let today = asked(&mut f, &format!("Is {inn} open now?"));
        assert!(today.contains(&inn), "{today}");
    }

    #[test]
    fn a_decline_of_bread_preserves_a_grain_quote_but_cannot_buy_it() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much is the grain?").contains("coins"));
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let grain = f.life.chat.convs[i].open.clone();
        assert_eq!(grain.len(), 1);
        let _ = asked(&mut f, "How much is the bread?");
        assert_eq!(f.life.chat.convs[i].open.len(), 2);
        let _ = asked(&mut f, "I won't buy bread today.");
        assert_eq!(f.life.chat.convs[i].open, grain);
        let _ = asked(&mut f, "I'll take it.");
        let _ = asked(&mut f, "I can pay three coins tomorrow.");
        assert_eq!(f.life.chat.counters.sales, 0);
    }

    #[test]
    fn a_trade_invitation_does_not_take_an_outstanding_offer() {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "Can I buy some bread?").contains("coins"));
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let quotes = f.life.chat.convs[i].open.clone();
        assert!(!quotes.is_empty());
        for line in ["Do you want to trade?", "Barter?", "Can we trade?"] {
            let reply = asked(&mut f, line);
            assert!(!reply.is_empty() && !reply.contains("mean") && !reply.contains("Here you are"), "{line} / {reply}");
            assert_eq!(f.life.chat.convs[i].open, quotes);
        }
    }

    #[test]
    fn focus_helps_the_next_turn_and_memory_keeps_that_turns_attention() {
        let run = |focus| {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { focus, listening: true, ..memory_on() });
            let _ = asked(&mut f, "Do you have bread?");
            let first = f.life.chat.engagement_of(f.host, f.visitor).unwrap();
            let _ = asked(&mut f, "How much is the bread?");
            let second = f.life.chat.engagement_of(f.host, f.visitor).unwrap();
            let moves = f.life.chat.memory.of(f.host).into_iter().filter(|m| m.kind == crate::memory::Kind::Move).collect::<Vec<_>>();
            assert!(moves.iter().any(|m| m.clarity == second), "{moves:?}");
            (first, second)
        };
        let plain = run(false);
        let focused = run(true);
        assert_eq!(focused.0, plain.0, "a line cannot boost its own relevance");
        assert!(focused.1 > plain.1 && focused.1 <= plain.1 + 8, "{plain:?} / {focused:?}");
    }

    #[test]
    fn a_recent_understood_topic_returns_to_attention_after_an_interruption() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { focus: false, ..conversation_on() });
        let bread = "Do you have bread?";
        assert!(asked(&mut f, bread).contains("bread") || f.life.chat.memory.of(f.host).iter().any(|r| r.kind == crate::memory::Kind::Move));
        assert!(asked(&mut f, "Where is the well?").contains("well"));
        let level = |f: &Fix, speaker, text: &str, now| {
            let g = Ground {
                sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects,
                stands: vec![f.host_stand(), f.visitor_stand()], quote: None, requests: &[],
            };
            let a = Engine.analyze(text, &LanguageContext::everything());
            let u = Utter { id: 0, speaker, from: f.visitor_stand(), text: text.into(), volume: Volume::Say, to: Some(f.host) };
            f.life.chat.player_listening(f.host, &u, &a, true, true, &g, now)
        };
        let now = f.sim.now();
        let other = f.sim.world().people.iter().find(|p| p.id != f.host).unwrap().id;
        let remembered = level(&f, f.visitor, bread, now);
        let faded = level(&f, f.visitor, bread, GameTime(now.0 + 10 * GameTime::MINUTE));
        let unrelated = level(&f, f.visitor, "Do you have an axe?", now);
        let other_speaker = level(&f, other, bread, now);
        f.life.chat.organic.memory = false;
        let plain = level(&f, f.visitor, bread, now);
        assert!(remembered > plain && remembered - plain <= 6, "{remembered} / {plain}");
        assert_eq!(faded, plain);
        assert_eq!(unrelated, level(&f, f.visitor, "Do you have an axe?", now));
        assert_eq!(other_speaker, level(&f, other, bread, now));
    }

    fn concern(f: &Fix, other: PersonId, text: &str, now: GameTime) -> (bool, u8, u8) {
        let g = Ground {
            sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects,
            stands: vec![f.host_stand(), f.visitor_stand()], quote: None, requests: &[],
        };
        let a = Engine.analyze(text, &LanguageContext::everything());
        let msg = lingua::english::speech::heard(&a.readings[0]).0;
        msg.validate().unwrap();
        let turn = crate::listening::ListenTurn {
            listener: f.host, speaker: other, prev: None, addressed: true, streak: 1,
            msg: Some(&msg), profile_reads: true, has_unknown: false, g: &g,
        };
        let s = f.life.chat.stakes(&turn, now);
        let level = crate::listening::selective(&turn, &[], None, now, s);
        (s.unfinished, s.emotional, level)
    }

    #[test]
    fn hunger_competes_with_an_open_promise_on_the_same_wood_question() {
        let run = |open, hunger| {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { focus: false, listening: true, ..memory_on() });
            let host = f.host;
            let visitor = f.visitor;
            let _ = asked(&mut f, if open { "I can bring wood tomorrow." } else { "Hi." });
            // Stay below the general low-attention threshold of 70.
            f.things().set_hunger(host, hunger);
            let line = "Do you have wood?";
            let now = f.sim.now();
            let stakes = concern(&f, visitor, line, now);
            assert_eq!(stakes.0, open);
            f.life.set_lab(true);
            let _ = only(tell_host(&mut f, line));
            assert!(f.life.take_deed_trace().is_empty());
            stakes.2
        };

        let rested = i16::from(run(true, 0)) - i16::from(run(false, 0));
        let hungry = i16::from(run(true, 69)) - i16::from(run(false, 69));
        assert!(hungry < rested && hungry > 0, "attention from the promise: {rested} / {hungry}");
    }

    #[test]
    fn attention_to_a_promise_tracks_delivery_then_the_personal_outcome() {
        let run = |keep: bool, memory: bool| {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { focus: false, listening: true, memory, ..memory_on() });
            let (who, other) = (f.host, f.visitor);
            let wood = "Do you have wood?";
            let plain = concern(&f, other, wood, f.sim.now());
            let _ = asked(&mut f, "I can bring wood tomorrow.");
            assert_eq!(f.life.chat.counters().promises, 1);
            let now = f.sim.now();
            let open = concern(&f, other, wood, now);
            assert!(open.0 && open.1 == 0 && open.2 > plain.2, "{plain:?} / {open:?}");
            assert!(!concern(&f, other, "Do you have bread?", now).0);
            if keep {
                let l = f.life.living.as_mut().unwrap();
                let id = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(other), Owner::Person(other)).unwrap();
                l.ledger.sell(f.sim.world(), &mut l.things, id, 2, other, who, 0, 0).unwrap();
                let mut bytes = Vec::new();
                l.ledger.encode(&mut bytes);
                l.ledger = crate::ledger::Ledger::decode(&bytes).unwrap();
                l.ledger.discard(&mut l.things, id, 2).unwrap();
                assert!(l.things.get(id).is_none());
                assert!(!concern(&f, other, wood, now).0, "delivered before the deadline");
            }
            f.later(3);
            assert_eq!(f.life.chat.counters().promises_kept, u32::from(keep));
            assert_eq!(f.life.chat.counters().promises_broken, u32::from(!keep));
            let settled = now.plus(3 * GameTime::DAY);
            let result = concern(&f, other, wood, settled);
            assert!(!result.0);
            assert_eq!(concern(&f, other, "Do you have bread?", settled).1, 0);
            assert_eq!(concern(&f, PersonId((who.0 + 1) % 16), wood, settled).1, 0);
            assert_eq!(concern(&f, other, wood, now).1, 0);
            let half = concern(&f, other, wood, settled.plus(GameTime::DAY / 2));
            let gone = concern(&f, other, wood, settled.plus(GameTime::DAY));
            assert_eq!((half.1, gone.1), (result.1 / 2, 0));
            assert_eq!(result.2 > gone.2, memory, "{result:?} / {gone:?}");
            result.1
        };
        let (kept, broken) = (run(true, true), run(false, true));
        assert!((8..=14).contains(&kept) && (8..=14).contains(&broken));
        assert_eq!(run(false, false), 0);
    }

    #[test]
    fn a_wheat_promise_can_be_met_with_the_crop_but_not_with_flour() {
        for kind in [Kind::Grain, Kind::Flour] {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
            let (who, other) = (f.host, f.visitor);
            let _ = asked(&mut f, "I can bring wheat tomorrow.");
            assert_eq!(f.life.chat.counters().promises, 1);
            assert!(concern(&f, other, "Do you have wheat?", f.sim.now()).0);
            f.life.note_delivery(other, who, crate::concepts::mcl_of_thing(kind), f.sim.now());
            f.later(3);
            assert_eq!(f.life.chat.counters().promises_kept, u32::from(kind == Kind::Grain));
        }
    }

    #[test]
    fn attention_to_a_category_promise_allows_a_matching_delivery_without_an_item_reminder() {
        for kind in [Kind::Grain, Kind::Flour, Kind::Wood] {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
            let (who, other) = (f.host, f.visitor);
            let _ = asked(&mut f, "I can bring food tomorrow.");
            assert_eq!(f.life.chat.counters().promises, 1);
            assert!(!concern(&f, other, "Do you have food?", f.sim.now()).0);
            f.life.note_delivery(other, who, crate::concepts::mcl_of_thing(kind), f.sim.now());
            f.later(3);
            assert_eq!(f.life.chat.counters().promises_kept, u32::from(kind != Kind::Wood));
        }
    }

    #[test]
    fn attention_to_a_gift_requires_a_successful_transfer_to_the_listener() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
        let (who, other) = (f.host, f.visitor);
        let _ = asked(&mut f, "I can bring bread tomorrow.");
        let now = f.sim.now();
        let bread = "Do you have bread?";
        let mut done = overmind::Done {
            op: overmind::Op::Give { from: other, to: who, item: world::items::Item::Bread, n: 1 },
            note: overmind::Note::Dropped, change: None, told: None,
        };
        f.life.observe_gift(&done, &f.sim, &f.soc);
        let rejected = concern(&f, other, bread, now);
        assert!(rejected.0 && rejected.1 == 0, "{rejected:?}");
        done.note = overmind::Note::Done;
        f.life.observe_gift(&done, &f.sim, &f.soc);
        let given = concern(&f, other, bread, now);
        assert!(!given.0 && given.1 > 0, "{given:?}");
        assert_eq!(concern(&f, other, "Do you have wood?", now).1, 0);
        f.later(3);
        assert_eq!(f.life.chat.counters().promises_kept, 1);
    }

    #[test]
    fn attention_to_a_loan_ends_on_return_and_only_the_lender_remembers_the_outcome() {
        let mut f = at_the_counter(7);
        f.place_visitor(Some(f.inn), None);
        f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
        let (who, other) = (f.host, f.visitor);
        let l = f.things();
        let id = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).unwrap();
        f.soc.minds.adjust(who, other, 60, 40, 40);
        let answer = asked(&mut f, "Can I borrow your axe until tomorrow?");
        let now = f.sim.now();
        assert_eq!(f.life.chat.counters().loans, 1, "{answer}");
        let loan = f.life.chat.loans.iter().find(|loan| loan.thing == id).unwrap();
        assert_eq!((loan.lender, loan.borrower, loan.due_day), (who, other, now.day() as u32 + 1));
        let living = f.life.living.as_mut().unwrap();
        let held = living.things.get(id).unwrap();
        assert_eq!((held.at, held.owner), (At::Held(other), Owner::Person(who)));
        let mark = living.ledger.entries().len();
        assert_eq!(living.ledger.sell(f.sim.world(), &mut living.things, id, 1, other, who, 1, 0), Err(crate::ledger::No::NotYours));
        assert_eq!(living.ledger.entries().len(), mark);
        let mut gift = at_the_counter(7);
        let l = gift.things();
        let same = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).unwrap();
        assert_eq!(same, id);
        let l = gift.life.living.as_mut().unwrap();
        let moved = l.ledger.gift(gift.sim.world(), &mut l.things, same, 1, who, other).unwrap();
        let received = l.things.get(moved).unwrap();
        assert_eq!((received.at, received.owner), (At::Held(other), Owner::Person(other)));
        assert!(gift.life.chat.loans.is_empty());
        let axe = "Do you have an axe?";
        assert!(concern(&f, other, axe, now).0);
        f.things().things.move_to(id, At::Held(who)).unwrap();
        assert!(!concern(&f, other, axe, now).0);
        f.later(3);
        assert_eq!(f.life.chat.counters().loans_returned, 1);
        let settled = now.plus(3 * GameTime::DAY);
        assert!(concern(&f, other, axe, settled).1 > 0);
        f.host = PersonId((who.0 + 1) % 16);
        assert_eq!(concern(&f, other, axe, settled).1, 0);
    }

    #[test]
    fn equal_recall_weights_favour_the_question_in_the_current_exchange() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
        let _ = asked(&mut f, "How old are you?");
        let original = asked(&mut f, "Do you have wood?");
        let recalled = asked(&mut f, "What did I ask you?");
        assert!(recalled.contains("wood") || recalled.contains("timber"), "{original} | {recalled}");
        let answer = asked(&mut f, "And what did you say?");
        assert_eq!(answer, lingua::english::lead::reported_answer(&original));
    }

    #[test]
    fn a_recalled_question_can_be_followed_by_its_answer_without_a_new_offer() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let price = asked(&mut f, "Can I buy some bread?");
        assert!(price.contains("2 coins"), "{price}");
        let question = asked(&mut f, "What did I ask you?");
        assert!(question.contains("about bread"), "{question}");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        f.life.chat.convs[i].open.clear();
        f.life.chat.convs[i].quote = None;
        let answer = asked(&mut f, "And what did you say?");
        assert_eq!(answer, lingua::english::lead::reported_answer(&price));
        assert!(f.life.chat.convs[i].open.is_empty() && f.life.chat.convs[i].quote.is_none());
    }

    #[test]
    fn a_request_to_repeat_the_recall_repeats_the_question_not_its_price() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let _ = asked(&mut f, "Can I buy some bread?");
        let prior = asked(&mut f, "What did I ask you?");
        let again = asked(&mut f, "I didn't hear you.");
        assert_eq!(again, prior);
        assert!(asked(&mut f, "And what did you say?").contains("2 coins"));
    }

    #[test]
    fn a_new_subject_breaks_the_link_to_a_recalled_answer() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let _ = asked(&mut f, "Can I buy some bread?");
        let _ = asked(&mut f, "What did I ask you?");
        let _ = asked(&mut f, "How old are you?");
        let answer = asked(&mut f, "And what did you say?");
        assert!(!answer.contains("2 coins"), "{answer}");
    }

    #[test]
    fn a_question_asked_is_remembered_and_what_was_asked_is_named() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let _ = tell_host(&mut f, "Do you have any apples?");
        let said = asked(&mut f, "Did I ask you about apples?");
        assert!(said.starts_with("Yes, a moment ago."), "{said}");
        let what = asked(&mut f, "What did I ask you?");
        assert!(what.contains("apples") && what.contains("asked"), "{what}");
        // Never asked about bread: no false memory.
        let none = asked(&mut f, "Did I ask you about bread?");
        assert_eq!(none, "No, I don't think so.", "{none}");
    }

    #[test]
    fn a_resident_who_saw_the_visitor_says_so_and_one_who_never_did_says_no() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        f.wait(240);
        let said = asked(&mut f, "Did you see me today?");
        assert!(said.starts_with("Yes, "), "{said}");
        // The visitor stood far away, out of sight, and has only now come up to the host.
        let mut g = Fix::seeded(1);
        g.life.set_speech_mode(SpeechMode::Organic);
        g.life.set_organic(memory_on());
        g.place_visitor(None, Some(Pos::new(200, 200)));
        g.wait(240);
        let at = g.host_stand();
        g.life.set_visitors(vec![Stand { who: g.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        let said = asked(&mut g, "Did you see me this morning?");
        assert_eq!(said, "No, I don't think so.", "{said}");
    }

    #[test]
    fn a_sale_is_remembered_by_the_seller_and_one_not_made_is_not() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        buy_bread(&mut f);
        let said = asked(&mut f, "Did you sell me bread?");
        assert!(said.starts_with("Yes, ") && said.contains("sold you") && said.contains("bread") || said.starts_with("Yes, ") && said.contains("loaf") || said.starts_with("Yes, ") && said.contains("loaves"), "{said}");
        let none = asked(&mut f, "Did you sell me an axe?");
        assert_eq!(none, "No, I don't think so.", "{none}");
    }

    #[test]
    fn a_first_talk_has_no_earlier_meeting_and_the_next_day_it_is_yesterdays() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let first = asked(&mut f, "Have we met before?");
        assert_eq!(first, "No, I don't think so.", "{first}");
        let _ = tell_host(&mut f, "Hello.");
        f.sim.advance(86_400);
        let _ = f.wait(1);
        let _ = tell_host(&mut f, "Hello.");
        let next = asked(&mut f, "Have we met before?");
        assert!(next.starts_with("Yes, yesterday"), "{next}");
    }



    /// The visitor in the host's place, a fresh day on: the clock is moved a day and the visitor put by the host again.
    fn next_day(f: &mut Fix) -> (u32, Option<kernel::PlaceId>) {
        f.sim.advance(86_400);
        let _ = f.wait(1);
        let at = f.host_stand();
        f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        (f.sim.now().day() as u32, at.place)
    }

    fn host_profile(f: &Fix) -> crate::memory::Profile {
        crate::memory::Profile::of(&f.sim.world().people[f.host.index()])
    }

    fn when(day: u32, minute: u16) -> crate::memory::When {
        crate::memory::When { day, minute }
    }

    #[test]
    fn when_and_where_the_host_saw_the_visitor_are_said_from_the_sight_and_a_record_with_no_place_gives_only_the_time() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        f.wait(240);
        assert_eq!(asked(&mut f, "When did you see me?"), "A moment ago.");
        assert_eq!(asked(&mut f, "Where did you see me?"), "At the Ember Plow, a moment ago.");
        assert_eq!(asked(&mut f, "Have you seen me before?"), "Yes, a moment ago.");
        // A sight outdoors holds no place: the time alone is said.
        let mut g = Fix::seeded(1);
        g.life.set_speech_mode(SpeechMode::Organic);
        g.life.set_organic(memory_on());
        g.place_visitor(None, Some(Pos::new(200, 200)));
        g.wait(240);
        let now = g.sim.now();
        let p = host_profile(&g);
        let sight = crate::memory::sight(g.host, g.visitor, None, 1, true, when(now.day() as u32, (now.second_of_day() / 60) as u16 - 90), &p).unwrap();
        g.life.chat.memory_mut().note(g.host, sight);
        let at = g.host_stand();
        g.life.set_visitors(vec![Stand { who: g.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        assert_eq!(asked(&mut g, "Where did you see me?"), "This morning.");
        // Never seen: no false memory, and the time is not made up.
        let mut h = Fix::seeded(1);
        h.life.set_speech_mode(SpeechMode::Organic);
        h.life.set_organic(memory_on());
        h.place_visitor(None, Some(Pos::new(200, 200)));
        h.wait(240);
        let at = h.host_stand();
        h.life.set_visitors(vec![Stand { who: h.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        assert_eq!(asked(&mut h, "Where did you see me?"), "I don't remember.");
        assert_eq!(asked(&mut h, "Have you seen me before?"), "No, I don't think so.");
    }

    #[test]
    fn the_last_talk_the_visit_of_yesterday_and_how_often_the_visitor_comes_are_said_from_the_records_of_days() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        let (day, place) = next_day(&mut f);
        let p = host_profile(&f);
        let mem = f.life.chat.memory_mut();
        mem.note(f.host, crate::memory::talk(f.host, f.visitor, None, when(day - 1, 600), &p).unwrap());
        for d in 1..=2 {
            mem.note(f.host, crate::memory::sight(f.host, f.visitor, place, 1, true, when(day - d, 600), &p).unwrap());
        }
        f.wait(240);
        assert_eq!(asked(&mut f, "When did we last talk?"), "Yesterday morning.");
        assert_eq!(asked(&mut f, "Was I here yesterday?"), "Yes, yesterday morning.");
        assert_eq!(asked(&mut f, "Was I here today?"), "Yes, a moment ago.");
        assert_eq!(asked(&mut f, "How often do I come here?"), "You come here now and then.");
        assert_eq!(asked(&mut f, "Do I come here often?"), "Now and then.");
        assert_eq!(asked(&mut f, "I was here yesterday."), "Yes, I remember.");
        assert_eq!(asked(&mut f, "We talked yesterday."), "Yes, I remember.");
        // A day with no sight at the place: no.
        let mut g = at_the_counter(1);
        g.life.set_organic(memory_on());
        let _ = next_day(&mut g);
        g.wait(240);
        assert_eq!(asked(&mut g, "Was I here yesterday?"), "No, I don't think so.");
        assert_eq!(asked(&mut g, "I was here yesterday."), "No, I don't think so.");
        assert_eq!(asked(&mut g, "We talked yesterday."), "No, I don't think so.");
        assert_eq!(asked(&mut g, "When did we last talk?"), "I don't remember.");
        assert_eq!(asked(&mut g, "How often do I come here?"), "You come here once before, I think.".replace("You come here once before", "Once before"));
        // Six days before and today: every day.
        let mut h = at_the_counter(1);
        h.life.set_organic(memory_on());
        let (day, place) = next_day(&mut h);
        let p = host_profile(&h);
        for d in 1..=7 {
            h.life.chat.memory_mut().note(h.host, crate::memory::sight(h.host, h.visitor, place, 1, true, when(day - d.min(day), 600), &p).unwrap());
        }
        h.wait(240);
        assert_eq!(asked(&mut h, "How often do I come here?"), "You come here every day.");
    }

    #[test]
    fn who_was_seen_and_where_a_named_person_was_are_said_from_the_sights_and_a_person_never_seen_is_a_no() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        f.wait(240);
        assert_eq!(asked(&mut f, "Who did you see today?"), "Lemon Marler, a moment ago.");
        assert_eq!(asked(&mut f, "Did you see Lemon today?"), "Yes, a moment ago.");
        assert_eq!(asked(&mut f, "Where was Lemon this morning?"), "At the Ember Plow, a moment ago.");
        assert_eq!(asked(&mut f, "Who was at the inn this morning?"), "Lemon Marler, a moment ago.");
        assert_eq!(asked(&mut f, "Who was at the market this morning?"), "Nobody that I remember.");
        let never = f.sim.world().people.iter().map(|p| p.name.split(' ').next().unwrap().to_string()).find(|n| {
            let held = f.life.chat().memory().of(f.host);
            f.sim.world().people.iter().filter(|p| p.name.starts_with(n.as_str())).count() == 1
                && f.sim.world().people.iter().filter(|p| p.id != f.host && p.name.starts_with(n.as_str())).all(|p| !held.iter().any(|m| m.kind == crate::memory::Kind::Sight && m.msg.spell().contains(&format!("n2 En P{}", p.id.0))))
                && f.sim.world().people.iter().any(|p| p.id != f.host && p.name.starts_with(n.as_str()))
        });
        let never = never.expect("a person the host never saw");
        assert_eq!(asked(&mut f, &format!("Did you see {never} today?")), "No, I don't think so.");
        assert_eq!(asked(&mut f, &format!("Where was {never} this morning?")), "I don't remember.");
        // A day on, with nothing seen yesterday: nobody is named.
        let mut g = at_the_counter(1);
        g.life.set_organic(memory_on());
        let _ = next_day(&mut g);
        assert_eq!(asked(&mut g, "Who did you see yesterday?"), "Nobody that I remember.");
    }

    #[test]
    fn what_was_bought_who_bought_when_how_much_was_paid_and_what_is_owed_are_said_from_the_sale() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        f.wait(240);
        buy_bread(&mut f);
        f.wait(120);
        assert_eq!(asked(&mut f, "Who bought bread today?"), "You, a moment ago.");
        assert_eq!(asked(&mut f, "What did I buy from you?"), "You bought one loaf for 2 coins.");
        assert_eq!(asked(&mut f, "When did I buy bread?"), "A moment ago.");
        assert_eq!(asked(&mut f, "How much did I pay?"), "2 coins.");
        assert_eq!(asked(&mut f, "Did I pay you?"), "Yes, a moment ago. You paid me 2 coins.");
        assert_eq!(asked(&mut f, "Do I owe you anything?"), "No, you don't owe me anything.");
        // No sale: nothing bought, nothing paid, nobody named.
        let mut g = at_the_counter(1);
        g.life.set_organic(memory_on());
        assert_eq!(asked(&mut g, "Who bought bread today?"), "Nobody that I remember.");
        assert_eq!(asked(&mut g, "What did I buy from you?"), "I don't remember.");
        assert_eq!(asked(&mut g, "How much did I pay?"), "I don't remember.");
        assert_eq!(asked(&mut g, "Did I pay you?"), "No, I don't think so.");
        assert_eq!(asked(&mut g, "When did I buy bread?"), "I don't remember.");
        assert_eq!(asked(&mut g, "Do I owe you anything?"), "No, you don't owe me anything.");
    }

    #[test]
    fn a_statement_about_a_shared_past_is_confirmed_only_by_a_record_and_a_stated_detail_it_misses_is_a_no() {
        let mut f = at_the_counter(1);
        f.life.set_organic(memory_on());
        f.wait(240);
        buy_bread(&mut f);
        assert_eq!(asked(&mut f, "You sold me bread today."), "Yes, I remember.");
        assert_eq!(asked(&mut f, "I bought one loaf from you."), "Yes, I remember.");
        assert_eq!(asked(&mut f, "I bought two loaves from you."), "No, I don't think so.");
        assert_eq!(asked(&mut f, "You sold me an axe today."), "No, I don't think so.");
        assert_eq!(asked(&mut f, "You sold me bread yesterday."), "No, I don't think so.");
        assert_eq!(asked(&mut f, "We talked today."), "Yes, I remember.");
        // The host was not seen by the visitor in its own memory: it cannot confirm that.
        assert_eq!(asked(&mut f, "I saw you at the well this morning."), "Did I? I don't remember that.");
        // A sale that did not happen.
        let mut g = at_the_counter(1);
        g.life.set_organic(memory_on());
        assert_eq!(asked(&mut g, "You sold me bread today."), "No, I don't think so.");
        assert_eq!(asked(&mut g, "I bought two loaves from you."), "No, I don't think so.");
    }

    #[test]
    fn with_the_memory_off_the_questions_and_statements_of_the_past_are_answered_as_before() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { memory: false, ..memory_on() });
        f.wait(240);
        buy_bread(&mut f);
        for line in ["Where did you see me?", "Who did you see today?", "Who bought bread today?", "What did I buy from you?", "How much did I pay?", "Do I owe you anything?", "How often do I come here?"] {
            let said = asked(&mut f, line);
            assert!(!said.contains("a moment ago") && !said.contains("You bought") && !said.contains("don't owe me") && !said.contains("Nobody that I remember") && !said.starts_with("You come here"), "{line}: {said}");
        }
        for line in ["You sold me bread today.", "We talked today."] {
            let said = asked(&mut f, line);
            assert!(said != "Yes, I remember." && said != "No, I don't think so.", "{line}: {said}");
        }
        assert!(f.life.chat().memory().people().is_empty());
    }

    #[test]
    fn with_the_memory_off_a_question_about_the_past_is_answered_as_before() {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { memory: false, ..memory_on() });
        let _ = tell_host(&mut f, "Do you have any apples?");
        let said = asked(&mut f, "Did I ask you about apples?");
        assert!(!said.starts_with("Yes, a moment ago") && !said.contains("don't think so"), "{said}");
    }
    include!("h3_tests.rs");
    include!("speech/learning_order_tests.rs");
}
