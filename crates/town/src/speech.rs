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
use lingua::english::{
    Act, Analysis, Arg, Concept, Content, Engine, LanguageContext, LanguageEngine, Referent, Register, SpeechPlan, Utterance,
};
use overmind::Society;
use sim::Sim;
use world::things::{At, Owner, ThingId};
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
}

struct Pending {
    conv: u32,
    me: PersonId,
    speaker: PersonId,
    because: u64,
    due: GameTime,
    volume: Volume,
    heard: Analysis,
    /// The words the analysis was made from.
    line: String,
    /// The willingness points the net added when the reply was decided.
    bias: i8,
    /// The speak decision the reply's outcome is credited to.
    decision: Option<u64>,
    /// The reply is "Are you looking for me?" to a greeting said to nobody in particular.
    looking: bool,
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
    kind: Option<world::things::Kind>,
    due_day: u32,
    mark: usize,
    /// The decision of `me` that accepted the promise, when `me` has a mind.
    decision: Option<u64>,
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
    pub line: u64,
    pub listener: PersonId,
    pub text: String,
    pub conv: bool,
    pub cx: LanguageContext,
    pub analysis: Analysis,
}

pub struct Chat {
    used: bool,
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
    supports: Vec<(u32, PersonId)>,
    counters: Counters,
    /// How the lines of replies were worded (3S7d); in no hash and in no output.
    via: ViaCounts,
    /// The records of the lines said (3S9), kept only when asked for; in no hash.
    keep_said: bool,
    /// The dialogue lab (`dialogs`): what the reader got for each line, kept only when asked for; in no hash.
    lab: Option<Vec<ReadTrace>>,
    /// The switches of organic talk (`features.rs`), set by `Life::set_organic`; an option, in no hash.
    organic: crate::features::Organic,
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
    /// The claims the listeners took in from the line of the player, for `Life::say_inner` to store; drained
    /// there, and in no hash.
    heard: Vec<(PersonId, crate::hear::Heard)>,
    /// What each listener made of the line just routed (`kept_of`); in no hash.
    kept: Vec<(PersonId, Kept)>,
    /// What bystanders kept of lines not told to them (packet OA, `overhear`); in no hash.
    pub(crate) overheard: crate::overhear::Log,
    /// The lies residents told (packet OG, switch `deceit`); in no hash.
    pub(crate) lies: crate::deceit::Log,
}

impl Default for Chat {
    fn default() -> Self {
        Chat::new()
    }
}

impl Chat {
    pub fn new() -> Chat {
        Chat {
            used: false,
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
            supports: Vec::new(),
            counters: Counters::default(),
            via: ViaCounts::default(),
            keep_said: false,
            lab: None,
            organic: crate::features::Organic::default(),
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
            heard: Vec::new(),
            kept: Vec::new(),
            overheard: Default::default(),
            lies: Default::default(),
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
        self.lab = on.then(Vec::new);
    }

    /// The reads kept since the last call; drained.
    pub fn take_lab(&mut self) -> Vec<ReadTrace> {
        self.lab.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// The thread between two people as it stands: referents, the last reading, the mentions
    /// (newest first) and whether it is closed. None when they have none (never met, or stale).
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
    fn is_resident(&self, who: PersonId) -> bool {
        !self.visitors.iter().any(|v| v.who == who)
    }

    fn conv_of(&self, a: PersonId, b: PersonId) -> Option<usize> {
        self.convs.iter().position(|c| c.members.iter().any(|m| m.who == a) && c.members.iter().any(|m| m.who == b))
    }

    fn lang(&mut self, listener: PersonId, speaker: PersonId, g: &Ground) -> LanguageContext {
        let (knows, says) = {
            let v = self.vocab_of(listener, g);
            (v.knows.clone(), v.says.clone())
        };
        let (mut refs, last, mut mentions) = match self.conv_of(listener, speaker) {
            Some(i) => (self.convs[i].refs.clone(), self.convs[i].last.clone(), self.convs[i].mentions.clone()),
            None => (Vec::new(), None, Vec::new()),
        };
        if self.organic.focus {
            if let Some(i) = self.conv_of(listener, speaker) {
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
        LanguageContext { knows, says, referents: refs, last, mentions, speaker_name: g.name(speaker), addressee_name: g.name(listener), daypart: Some(daypart(g.sim.now())) }
    }

    fn expire(&mut self, now: GameTime) {
        self.expire_greets(now);
        self.note_unspoken();
        let pending = &self.pending;
        self.convs.retain(|c| now.since(c.last_at) <= STALE || pending.iter().any(|p| p.conv == c.id));
        self.settle_episodes(now);
    }

    /// A talk the player has had with a resident who has not spoken in it yet is kept for the episode as well.
    fn note_unspoken(&mut self) {
        if !self.organic.episodes {
            return;
        }
        for c in &self.convs {
            for a in c.members.iter().filter(|m| !self.visitors.iter().any(|v| v.who == m.who)) {
                for b in c.members.iter().filter(|m| self.visitors.iter().any(|v| v.who == m.who)) {
                    self.episodes.heard(c.id, a.who, b.who, c.last_at, &c.mentions);
                }
            }
        }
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
        if self.organic.turns && self.mode == SpeechMode::Organic && g.resident(u.speaker) {
            self.turns_asked(&u, now, g);
        }
        self.route(u, now, g, true, minds)
    }

    fn route(&mut self, u: Utter, now: GameTime, g: &Ground, may_answer: bool, mut minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.expire(now);
        self.heard.clear();
        self.kept.clear();
        if may_answer {
            self.follow_up(&u, now, minds.as_deref_mut());
        }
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
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, heard: String::new() });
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
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, heard: String::new() });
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
                    out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, heard: String::new() });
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
                out.push(Delivery { listener: s.who, reach, heard: text });
                continue;
            }
            // Someone addressed does not pretend not to hear because of a grudge: they answer (and may refuse),
            // so only their own state decides to ignore them; a passer-by's also weighs the asker.
            let willing = reply::willing_toward(s.who, u.speaker, g);
            let unwilling = (!attention && willing < 20) || reply::willing(s.who, g) < 10;
            if reply::asleep(g, s.who) || unwilling {
                out.push(Delivery { listener: s.who, reach: Reach::Ignored, heard: text });
                continue;
            }
            let cx = self.lang(s.who, u.speaker, g);
            let a = Engine.analyze(&text, &cx);
            let reads = {
                let profile = self.vocab_of(s.who, g).profile;
                a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_deref()).is_none_or(|m| profile.reads(m))
            };
            if self.lab.is_some() {
                let conv = self.conv_of(s.who, u.speaker).is_some();
                if let Some(l) = self.lab.as_mut() {
                    l.push(ReadTrace { line: u.id, listener: s.who, text: text.clone(), conv, cx: cx.clone(), analysis: a.clone() });
                }
            }
            let clear = reads && a.readings.first().is_some_and(|r| r.confidence >= 50)
                && a.unknown.is_empty() && a.class_only.is_empty()
                && a.unsupported.is_none();
            if organic && clear && !blurred {
                self.motives.note_heard(s.who, u.speaker, &a, now);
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
            let third = organic && self.organic.overhear && u.to.is_some_and(|t| t != s.who);
            let of_resident = g.resident(u.speaker);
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
                if organic && clear && !g.resident(u.speaker) && !third {
                    self.hear_player(s.who, u.speaker, &a, g, now);
                }
            }
            let reach = match (clear, attention) {
                (true, true) => Reach::Attentive,
                (true, false) => Reach::Understood,
                _ => Reach::Heard,
            };
            heard_by.push((s.who, Delivery { listener: s.who, reach, heard: text }, Some(a)));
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
            let analysis = heard_by[i].2.clone().unwrap_or_else(|| Engine.analyze(&u.text, &everything));
            let line = heard_by[i].1.heard.clone();
            if self.engage(me, &u, now, g, analysis, line, minds.as_deref_mut()) {
                heard_by[i].1.reach = Reach::Responding;
                // Those who answer a greeting do so in turn, a few seconds apart, never together.
                if let Some(p) = self.pending.last_mut().filter(|p| p.me == me && p.because == u.id) {
                    p.looking = looking;
                    p.due = p.due.plus(GREET_TURN * turn as u64);
                }
            }
        }
        out.extend(heard_by.into_iter().map(|h| h.1));
        out.sort_by_key(|d| d.listener.0);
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

    /// A line of the player that a resident attended and heard clearly (lingua.md 13.7, step 3S8c): the
    /// reader's reading, normalised, is kept for the listener (`take_heard`), or its refusal is (`kept_of`).
    fn hear_player(&mut self, listener: PersonId, speaker: PersonId, a: &Analysis, g: &Ground, now: GameTime) {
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
        let h = crate::hear::Hearing { listener, speaker, trust, now, known: &known };
        for said in crate::player_facts::read(r, given_name(Some(&r.utt))) {
            self.facts.keep(listener, speaker, said, trust, now);
        }
        let listening_lvl = if self.organic.listening {
            match self.conv_of(listener, speaker).filter(|&i| !self.convs[i].closed && self.convs[i].ctx.turn > 0) {
                Some(i) => self.convs[i].members.iter().find(|m| m.who == listener).map_or(100, |m| m.engagement),
                None => {
                    let (msg, _) = lingua::english::speech::heard(r);
                    crate::listening::compute(&crate::listening::ListenTurn {
                        listener,
                        speaker,
                        prev: None,
                        addressed: true,
                        streak: 1,
                        msg: Some(&msg),
                        profile_reads: true,
                        has_unknown: !a.unknown.is_empty() || !a.class_only.is_empty(),
                        g,
                    })
                }
            }
        } else {
            100
        };
        match crate::hear::normalise_with(r, &h, self.organic.wide_memory, listening_lvl) {
            Ok(heard) => {
                self.kept.push((listener, Kept::Stored(Box::new(heard.clone()))));
                self.heard.push((listener, heard));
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
    fn engage(&mut self, me: PersonId, u: &Utter, now: GameTime, g: &Ground, analysis: Analysis, line: String, minds: Option<&mut Minds>) -> bool {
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
                });
                self.convs.len() - 1
            }
        };
        let listener_profile = self.organic.listening.then(|| self.vocab_of(me, g).profile);
        let heard_mcl = (self.organic.focus || self.organic.listening)
            .then(|| analysis.readings.first().map(|r| lingua::english::speech::heard(r).0))
            .flatten();
        let conv = &mut self.convs[at];
        let prev_listening = (conv.ctx.turn > 0)
            .then(|| conv.members.iter().find(|m| m.who == me).map_or(100, |m| m.engagement));
        conv.last_at = now;
        conv.ctx.next_turn(u.speaker);
        let streak = conv.ctx.turn.div_ceil(2).max(1);
        let listening_lvl = listener_profile.map(|prof| {
            let addressed = u.to == Some(me) || g.name(me).is_some_and(|n| names_in(&line, &n));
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
        let g2 = g.with_quote(conv.quote);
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
        if self.mode == SpeechMode::Organic && !g.resident(u.speaker) {
            if let Some(name) = given_name(reading.as_ref()) {
                self.given_names.insert((me.0, u.speaker.0), name);
            }
        }
        let known = self.known_names.as_deref();
        let facts = self.facts.of(me, u.speaker);
        let again_plan = self.convs[at].last_said.as_ref().filter(|l| l.0 == me).map(|l| l.1.clone());
        let tr = reply::Trade { organic: self.mode == SpeechMode::Organic, infer: self.mode == SpeechMode::Organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known, facts, again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening: listening_lvl };
        let planned = reply::respond(me, &analysis, &mut ctx, &g2, now, speak.score, &tr);
        let conv = &mut self.convs[at];
        if let Some(r) = &reading {
            lingua::english::reference::note(&mut conv.mentions, r);
        }
        conv.last = reading;
        let cid = conv.id;
        // A newer line of the same speaker replaces any reply still waiting.
        if farewell {
            conv.closed = true;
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
                let latency = turn.latency;
                // The pace of the one who answers (2S2): patience and fear move the delay; a long
                // line is cut into by one who is ready to, and the answer then comes at once.
                let paced = if self.mode == SpeechMode::Organic { reply::pace(me, u.speaker, g, line.split_whitespace().count()) } else { reply::Pace { delay: 0, cut_in: false } };
                self.counters.cut_in += u32::from(paced.cut_in);
                let wait = if paced.cut_in { 0 } else { i64::from(latency) + i64::from(speak.delay_secs) + i64::from(paced.delay) };
                self.pending.push(Pending {
                    conv: cid,
                    me,
                    speaker: u.speaker,
                    because: u.id,
                    due: now.plus(wait.max(0) as u64),
                    volume: u.volume,
                    heard: analysis,
                    line,
                    bias: speak.score,
                    decision,
                    looking: false,
                });
                true
            }
        }
    }

    /// The speaker of a line goes on within two minutes of a reply to them: the answering
    /// decision of the one who replied is credited +1 (once: the id is the decision's own).
    fn follow_up(&mut self, u: &Utter, now: GameTime, minds: Option<&mut Minds>) {
        if self.organic.turns && self.mode == SpeechMode::Organic && !self.is_resident(u.speaker) {
            // What is owed to the speaker is settled by this line; a line to a sleeper is owed a curt answer.
            let asks = matches!(crate::turns::act_of(&u.text), Some(Act::AskIf | Act::AskWh(_)));
            self.turns.heard(u.speaker, asks, now);
            if let Some(to) = u.to.filter(|&t| self.is_resident(t)) {
                self.turns.woke(to, u.speaker, now, u.id);
            }
        }
        let Some(m) = minds else { return };
        let (hit, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches)
            .into_iter()
            .partition(|w| w.speaker == u.speaker && now.since(w.at) <= FOLLOW_UP);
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

    /// Whether a reply is waiting for its deadline.
    pub fn waiting(&self) -> bool {
        !self.pending.is_empty() || self.motives.off_grid() || self.turns.owes()
    }

    /// Whether any reply or promise could be due.
    pub fn due(&self, now: GameTime) -> bool {
        self.pending.iter().any(|p| p.due <= now) || !self.promised.is_empty() || !self.loans.is_empty() || self.turns.due(now)
    }

    /// Spoken replies whose time has come; each is reconsidered against the
    /// world as it is now, and cancelled if what it rested on has changed.
    pub fn tick(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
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
        if self.organic.episodes && self.mode == SpeechMode::Organic {
            self.restore_quotes(ci, p.me, p.speaker, now);
        }
        let mut said: Option<String> = None;
        let (planned, from) = {
            let g = gm.ground();
            let me_at = g.stands.iter().find(|s| s.who == p.me).copied();
            let from_at = g.stands.iter().find(|s| s.who == p.speaker).copied();
            let in_range = matches!((me_at, from_at), (Some(m), Some(f)) if hearing(&f, &m, p.volume, true).is_some());
            let newest = self.convs[ci].newest.iter().find(|n| n.0 == p.speaker).map(|n| n.1);
            if !in_range || newest != Some(p.because) {
                self.counters.cancelled += 1;
                return None;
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
            let tr = reply::Trade { organic, infer: organic && self.organic.infer, og: crate::deceit::Og::of(self.organic, &self.lies, &self.overheard), open: &open, suspicion, known: self.known_names.as_deref(), facts: self.facts.of(p.me, p.speaker), again: again_plan.as_ref(), ladder: self.organic.ladder, repair: self.organic.repair, wide_memory: self.organic.wide_memory, focus_on: self.organic.focus, listening };
            // Organic: what cannot be acted on is asked about, never guessed at.
            let mut hush = false;
            let day = now.day() as u32;
            let repairing = if organic { lingua::english::repair(&p.heard, &reply::open_offers(&open, &g2)) } else { None };
            // An unknown word is asked about once for each speaker and day; after that, silence.
            let repairing = repairing.filter(|r| match r {
                lingua::english::Repair::UnknownWord(_) | lingua::english::Repair::ClassWord(_) => {
                    let key = repertoire::word_key(&lingua::english::repair_question(r, &p.line));
                    hush = !self.repertoires.entry(p.me.0).or_default().ask(p.speaker.0, key, day);
                    !hush
                }
                _ => true,
            });
            let repair = if organic && self.organic.repair && !hush {
                // Packet OF: the trouble is named (answers/fallback.rs).
                let have = p.heard.readings.first().is_some_and(|r| {
                    matches!(r.utt.act, Act::AskIf | Act::Request) && r.utt.content.as_ref().is_some_and(|c| matches!(c.pred, Concept::Have | Concept::Sell | Concept::Buy))
                });
                let is_clause = |r: &lingua::english::Repair| !matches!(r, lingua::english::Repair::UnknownWord(_) | lingua::english::Repair::ClassWord(_));
                let named = crate::answers::fallback::repair(repairing.as_ref(), &p.line, have, g.sim.world().params.seed ^ p.because);
                named.map(|(w, c)| (w, c && repairing.as_ref().is_none_or(is_clause)))
            } else if organic {
                repairing.map(|r| {
                    let words = lingua::english::repair_question(&r, &p.line);
                    let content = !matches!(r, lingua::english::Repair::UnknownWord(_) | lingua::english::Repair::ClassWord(_));
                    (words, content)
                })
            } else {
                None
            };
            let clarify = |content: bool| if content { Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).plan() } else { Say::bare(Act::Clarify).plan() };
            let seed = g.sim.world().params.seed;
            let planned: Option<reply::Turn> = match repair {
                Some((words, content)) => {
                    said = Some(words);
                    Some(reply::Turn::of(vec![clarify(content)], 0, None, 0))
                }
                // The word was asked about already today: never silence, a short line that asks again.
                None if hush => {
                    said = Some(short_line(seed, p.because, self.organic.repair));
                    Some(reply::Turn::of(vec![clarify(false)], 0, None, 0))
                }
                None if p.looking => Some(reply::Turn::of(vec![looking_plan()], 0, None, 0)),
                None => reply::respond(p.me, &p.heard, &mut ctx, &g2, now, p.bias, &tr),
            };
            self.convs[ci].ctx = ctx;
            (planned, me_at?)
        };
        let Some(turn) = planned else {
            self.counters.cancelled += 1;
            return None;
        };
        let reply::Turn { plans: mut parts, main, deed, said: mut answers, print, lies, .. } = turn;
        self.lies_told(lies);
        let mut plan = parts[main].clone();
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
            if self.apply(d, p.me, p.speaker, gm) {
                if let Deed::Sell { thing, .. } = d {
                    sold = Some(*thing);
                }
            } else {
                plan = Say::bare(Act::Apologize).register(plan.register).certainty(plan.certainty).plan();
                parts = vec![plan.clone()];
                answers = vec![apology(&plan, answers.get(main))];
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
            if let Some(gp) = parts.iter().find(|x| x.utt.act == Act::Greet) {
                let (v2, lv2) = self.vary(p.me, gp);
                var.greeting = v2.greeting;
                lv.greeting = lv2.greeting;
            }
        }
        let at = main.min(parts.len() - 1);
        parts[at] = plan.clone();
        // How the speaker says it (packet 4S10): a rattled or low speaker says the same message
        // shortly or broken. The message, the plan and the deed are not touched; the whole manner
        // (a calm speaker, or the affect model off) leaves the text exactly as it was.
        if self.mode == SpeechMode::Organic && said.is_none() && answers.len() == 1 && parts.len() == 1 {
            let manner = reply::Mood::of(p.me, &gm.ground()).manner(plan.register);
            answers = answers.into_iter().map(|a| a.in_manner(manner)).collect();
        }
        // The plans are worded as the answer gives them: each part's `wording()` (equal to the plan
        // of the decision, so the realizer is handed what it was handed before).
        let wording: Vec<(SpeechPlan, answer::Via)> = if answers.len() == parts.len() {
            answers.iter().map(|a| a.wording()).collect()
        } else {
            parts.iter().map(|p| (p.clone(), answer::Via::Passed)).collect()
        };
        debug_assert!(wording.iter().zip(&parts).all(|(w, p)| w.0 == *p), "the answer says the plan of the decision");
        let counted = if said.is_some() { vec![answer::Via::Text] } else { wording.iter().map(|w| w.1).collect() };
        let kept_parts: Vec<crate::said_record::Part> = if self.keep_said && answers.len() == wording.len() {
            let text_said = said.is_some();
            answers.iter().zip(&wording).filter_map(|(a, w)| crate::said_record::Part::of(a, if text_said { answer::Via::Text } else { w.1 })).collect()
        } else {
            Vec::new()
        };
        let repaired = said.is_some();
        let mut text = said.unwrap_or_else(|| {
            if parts.len() > 1 {
                let planned: Vec<SpeechPlan> = wording.iter().map(|w| w.0.clone()).collect();
                Engine.realize_many(&planned, &cx, var).text
            } else {
                // A line the realizer words from its plan with a name or a greeting variant in it
                // keeps that wording; the manner clips the rest (only a plain clause, and only
                // when the realizer's own text is a clause of the message).
                let whole = Engine.realize_varied(&wording[0].0, &cx, var);
                match answers.first().and_then(|a| a.mannered()) {
                    Some(t) if whole.lost.is_empty() && !matches!(wording[0].0.utt.act, Act::Greet | Act::Farewell) => t,
                    _ => whole.text,
                }
            }
        });
        // A name the player gave is used when a turn opens or closes with a greeting or a farewell.
        if let Some(name) = self.given_name(p.me, p.speaker) {
            let opens = matches!(parts[0].utt.act, Act::Greet | Act::Farewell);
            let closes = parts.last().is_some_and(|x| x.utt.act == Act::Farewell);
            if !text.contains(name) {
                if opens {
                    text = call_by_name(&text, name);
                } else if closes {
                    text = call_by_name_at_end(&text, name);
                }
            }
        }
        if self.organic.episodes && !text.trim().is_empty() {
            // The resident remembers this talk, and words the line as one who remembers the last.
            self.settle_episodes(now);
            let (mut mentions, haggled, closed) = (self.convs[ci].mentions.clone(), self.convs[ci].haggled, self.convs[ci].closed);
            lingua::english::reference::note(&mut mentions, &plan.utt);
            let heard = p.heard.readings.first().map(|r| &r.utt);
            let open_promise = self.promised.iter().any(|x| x.me == p.me && x.speaker == p.speaker);
            text = self.episodes.turn(crate::episodes::Turn {
                conv: p.conv,
                me: p.me,
                other: p.speaker,
                now,
                place: from.place,
                line: &p.line,
                heard: heard.map(|u| u.act),
                heard_promise: heard.and_then(crate::episodes::promise_in),
                said: plan.utt.act,
                said_promise: crate::episodes::promise_in(&plan.utt),
                plain: !repaired && parts.len() == 1,
                mentions,
                closed,
                haggled,
                open_promise,
                name: cx.addressee_name.as_deref(),
                text,
            });
        }
        if text.trim().is_empty() {
            self.counters.cancelled += 1;
            return None;
        }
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
        // Remember what was said, for "it" and for the next line.
        let focus_ground = self.organic.focus.then(|| gm.ground());
        let conv = &mut self.convs[ci];
        conv.ctx.next_turn(p.me);
        if let Some(fg) = focus_ground.as_ref() {
            for a in &answers {
                if let lingua::mcl::Operation::Say { message, .. } = &a.op {
                    let mut sm = message.clone();
                    resolve_names_for_focus(&mut sm, p.me, p.speaker, true, fg);
                    conv.ctx.ingest_message(&sm, p.me);
                }
            }
        }
        lingua::english::reference::note(&mut conv.mentions, &plan.utt);
        conv.last = Some(plan.utt.clone());
        conv.last_said = Some((p.me, plan.clone()));
        conv.last_at = now;
        let said_price = quote_of(&plan, p.me, p.speaker);
        if self.mode == SpeechMode::Organic {
            // Every price said stays open until its thing is sold; a question about a line keeps them.
            if let Some(q) = said_price {
                conv.open.retain(|o| o.thing != q.thing);
                conv.open.push(q);
                if conv.open.len() > 4 {
                    conv.open.remove(0);
                }
                conv.quote = Some(q);
            }
            if let Some(t) = sold {
                conv.open.retain(|o| o.thing != t);
                conv.quote = conv.open.last().copied();
            }
        } else {
            conv.quote = said_price;
        }
        if self.organic.episodes && self.mode == SpeechMode::Organic {
            let open = conv.open.clone();
            self.episodes.keep_quotes(p.conv, p.me, &open);
        }
        if let Some(c) = &plan.utt.content {
            for a in [&c.thing, &c.agent] {
                if let Arg::Thing { concept, referent: Some(r), .. } = a {
                    conv.ctx.mention(RefKind::Thing(*r));
                    conv.refs.retain(|x| x.id != *r);
                    conv.refs.push(Referent { id: *r, concept: *concept, person: false, name: None });
                    if conv.refs.len() > 6 {
                        conv.refs.remove(0);
                    }
                }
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
        if self.organic.turns && self.mode == SpeechMode::Organic {
            self.turns_replied(&p, &line, &plan, now, &g);
        }
        if let Some(decision) = p.decision {
            self.watches.push(Watch { me: p.me, speaker: p.speaker, decision, at: now });
        }
        self.counters.replies += 1;
        self.counters.refusals += u32::from(plan.utt.act == Act::Refuse);
        self.count_act(&plan.utt.act);
        self.counters.curt += u32::from(plan.register == Register::Curt);
        Some((Spoken { utter: line, plan, because: p.because }, deliveries))
    }

    /// The prices of the last talk of the pair come back with its topics when it reopens within the day (packet OB).
    fn restore_quotes(&mut self, ci: usize, me: PersonId, asker: PersonId, now: GameTime) {
        if !self.convs[ci].open.is_empty() || self.convs[ci].quote.is_some() {
            return;
        }
        self.settle_episodes(now);
        let kept = self.episodes.recent_quotes(me, asker, now).map(<[Quote]>::to_vec);
        if let Some(open) = kept {
            let c = &mut self.convs[ci];
            c.quote = open.last().copied();
            c.open = open;
        }
    }

    /// A resident asked a visitor something: if it goes unanswered the resident prompts and closes it (packet OC).
    fn turns_asked(&mut self, u: &Utter, now: GameTime, g: &Ground) {
        let Some(to) = u.to.filter(|&t| !g.resident(t)) else { return };
        if !u.text.trim_end().ends_with('?') {
            return;
        }
        let waits = crate::turns::waits(u.speaker, to, g);
        self.turns.asked(u.speaker, to, now, u.id, &u.text, crate::turns::topic_of(&u.text), waits);
    }

    /// A reply was said to a visitor: a question in it is owed an answer, what the resident holds
    /// more on the topic may follow it, and a run of replies may be the last (packet OC).
    fn turns_replied(&mut self, p: &Pending, line: &Utter, plan: &SpeechPlan, now: GameTime, g: &Ground) {
        if g.resident(p.speaker) {
            return;
        }
        if matches!(plan.utt.act, Act::AskIf | Act::AskWh(_)) || (plan.utt.act == Act::Clarify && plan.utt.content.is_some()) {
            self.turns_asked(line, now, g);
        }
        let closed = self.convs.iter().any(|c| c.id == p.conv && c.closed) || plan.utt.act == Act::Farewell;
        let n = self.turns.replied(p.me, p.speaker, p.conv, now);
        if closed {
            return;
        }
        let listening_lvl = self.organic.listening.then(|| {
            self.convs
                .iter()
                .find(|c| c.id == p.conv)
                .and_then(|c| c.members.iter().find(|m| m.who == p.me))
                .map_or(100, |m| m.engagement)
        });
        if listening_lvl.is_none_or(|l| l >= 60) {
            if let Some((concept, rest)) = crate::turns::more(p.me, &plan.utt, g) {
                let gossip = g.sim.world().people.get(p.me.index()).map_or(50, |x| x.character.gossip);
                self.turns.plan_more(p.me, p.speaker, now, line.id, concept, rest, g.sim.world().params.seed, gossip);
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
        for it in self.turns.take_due(now) {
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
            let text = match it.kind {
                Kind::Woken if asleep && !self.turns.was_woken(it.me, now) => lingua::english::lead::woken().to_string(),
                Kind::Woken => continue,
                _ if asleep || ended => continue,
                Kind::Prompt => lingua::english::lead::prompt().to_string(),
                Kind::Close => lingua::english::lead::closing().to_string(),
                Kind::After => it.text.clone(),
                Kind::Return => lingua::english::lead::returned(&it.text, it.topic),
                Kind::Leave(why) => lingua::english::lead::leaving(why).to_string(),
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
                Kind::Leave(why) => {
                    self.turns.note_gone(it.me, why);
                    if let Some(i) = self.conv_of(it.me, it.to) {
                        self.convs[i].closed = true;
                        if self.organic.episodes {
                            let cid = self.convs[i].id;
                            self.episodes.left(cid, it.me);
                        }
                    }
                    self.turns.walk_on(it.me, it.to, now.plus(crate::turns::WALKED_FOR));
                    self.pending.retain(|p| !(p.me == it.me && p.speaker == it.to));
                }
                _ => {}
            }
            self.count_act(&plan.utt.act);
            out.push((Spoken { utter: line, plan, because: it.because }, deliveries));
        }
        out
    }

    /// Does a reply's deed, through the ledger or the handling rules.
    fn apply(&mut self, d: &Deed, me: PersonId, asker: PersonId, gm: &mut GroundMut) -> bool {
        match d {
            Deed::Leave => true,
            Deed::Support(pr) => {
                self.supports.push((pr.0, me));
                self.counters.supports += 1;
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
                    if *coins == 0 {
                        self.read_gift(asker, me, kind, u32::from(*qty), *thing, gm);
                    }
                }
                ok
            }
            Deed::Lend { thing, until_day } => {
                let others: Vec<Stand> = gm.stands.iter().filter(|s| s.who != me).copied().collect();
                let mine = gm.stands.iter().find(|s| s.who == me).copied();
                let (Some(mine), Some(l)) = (mine, gm.living.as_deref_mut()) else { return false };
                let ok = handle::act(gm.sim.world(), &mut l.things, &mine, &others, &handle::Deed::Give(*thing, asker)).is_ok();
                if ok {
                    let today = gm.sim.now().day() as u32;
                    let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Offer, 50, today, *until_day + 2));
                    self.loans.push(Loan { thing: *thing, lender: me, borrower: asker, due_day: *until_day, decision });
                    self.counters.loans += 1;
                }
                ok
            }
            Deed::Promise { what, due_day } => {
                let kind = match &what.thing {
                    Arg::Thing { concept, .. } => reply::kind_of(*concept),
                    _ => None,
                };
                let mark = gm.living.as_deref().map_or(0, |l| l.ledger.entries().len());
                let id = self.next_promise;
                self.next_promise += 1;
                let today = gm.sim.now().day() as u32;
                let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Request, 60, today, *due_day + 2));
                self.promised.push(Promised { id, me, speaker: asker, kind, due_day: *due_day, mark, decision });
                self.counters.promises += 1;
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
            let back = gm.living.as_deref().and_then(|v| v.things.get(l.thing)).is_some_and(|t| t.at == At::Held(l.lender));
            if back {
                self.counters.loans_returned += 1;
            } else {
                self.counters.loans_overdue += 1;
            }
            if self.mode == SpeechMode::Organic {
                self.motives.note_kept(l.lender, l.borrower, back);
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
            let kept = gm.living.as_deref().is_some_and(|l| {
                l.ledger.entries().iter().skip(p.mark).any(|e| match e {
                    crate::ledger::Entry::Moved { id, from: Owner::Person(f), to: Owner::Person(t), .. } => {
                        *f == p.speaker
                            && *t == p.me
                            && l.things.get(*id).is_some_and(|x| p.kind.is_none_or(|k| x.kind == k))
                    }
                    _ => false,
                })
            });
            if kept {
                self.counters.promises_kept += 1;
            } else {
                self.counters.promises_broken += 1;
            }
            if self.mode == SpeechMode::Organic {
                self.motives.note_kept(p.me, p.speaker, kept);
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
        }
        h.u64(self.pending.len() as u64);
        for p in &self.pending {
            h.u32(p.conv).u32(p.me.0).u32(p.speaker.0).u64(p.because).u64(p.due.0);
            if p.looking {
                h.u8(0x4C);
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
            h.u32(*who).u64(v.knows.len() as u64).u64(v.says.len() as u64);
            for c in &v.knows {
                h.u16(*c as u16);
            }
            for c in &v.says {
                h.u16(*c as u16);
            }
            for (c, n) in &v.heard {
                h.u16(*c as u16).u8(*n);
            }
        }
        for l in &self.loans {
            h.u32(l.thing.0).u32(l.lender.0).u32(l.borrower.0).u32(l.due_day);
            if let Some(d) = l.decision {
                h.u64(d);
            }
        }
        for p in &self.promised {
            h.u32(p.id).u32(p.me.0).u32(p.speaker.0).u32(p.due_day).u64(p.mark as u64);
            if let Some(d) = p.decision {
                h.u64(d);
            }
        }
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
const SHORT_LINES_NAMED: [&str; 5] = crate::answers::fallback::SHORT_NAMED;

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
    use world::things::Kind;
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
        let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living(), projects: f.life.projects(), stands, quote: None };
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
            let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects, stands: stands.to_vec(), quote: None };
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
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None };
            let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Can I borrow your axe until tomorrow?".into(), volume: Volume::Say, to: Some(who) };
            let d = chat.say(u, f.sim.now(), &g);
            let mine = d.iter().find(|d| d.listener == who).unwrap();
            assert_eq!(mine.reach, Reach::Responding);
            let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), minds: None };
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
    fn lending_coins_is_refused_with_a_reason() {
        let mut f = Fix::new();
        f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let (_, s) = f.ask_host("Lend me ten coins.");
        let s = only(s);
        assert_eq!(s.plan.utt.act, Act::Refuse);
        assert!(s.plan.utt.content.as_ref().is_some_and(|c| c.reason.is_some()));
        assert!(s.utter.text.contains("because"), "{}", s.utter.text);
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

    /// The host says the price of one measure of wheat.
    fn quoted(f: &mut Fix) -> u32 {
        let (_, s) = f.ask_host("Do you have flour?");
        let have = only(s);
        let c = have.plan.utt.content.as_ref().expect("a have");
        let stock = grain_of(f, f.host);
        assert_eq!((c.pred, c.qty, c.neg), (Concept::Have, Some(stock), false));
        let (_, s) = f.ask_host("How much is it?");
        cost_of(&only(s)).expect("a price")
    }

    #[test]
    fn t22_flour_how_much_end_to_end() {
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
        f.ask_host("Do you have flour?");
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
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None };
            let qid = chat.fresh_id();
            let ask = Utter { id: qid, speaker: b, from: stands[1], text: "Do you have bread?".into(), volume: Volume::Say, to: Some(a) };
            chat.say(ask, f.sim.now(), &g);
            assert!(chat.pending.iter().any(|p| p.me == a && p.speaker == b), "a owes b an answer");
            let hello = Utter { id: chat.fresh_id(), speaker: a, from: stands[0], text: "Hello".into(), volume: Volume::Say, to: Some(b) };
            chat.say(hello, f.sim.now(), &g);
            let kept = chat.pending.iter().any(|p| p.me == a && p.speaker == b && p.because == qid);
            let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), minds: None };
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
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None };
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
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None };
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
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None };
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
                .filter(|s| s.place == at.place && tiles(at.tile, s.tile) <= 5 && !reply::asleep(&Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None }, s.who))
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
        let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands, quote: None };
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
            let g = Ground { sim: &h.sim, soc: &h.soc, living: None, projects: h.life.projects(), stands: resident_stands(&h.sim), quote: None };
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
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None };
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
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: resident_stands(&f.sim), quote: None };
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

}
