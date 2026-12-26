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
use lingua::say::{Np, Say};
use lingua::verdict::{Kind as Gap, Trouble};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, LanguageContext, Referent, SpeechPlan, Utterance};
use lingua::bridge::{PortSettings, Switches, Tongue};
use overmind::Society;
use sim::Sim;
use world::things::{At, ThingId};

use crate::delivery::{self, Topology};
use crate::handle::{self, Stand};
use crate::sight::{gap, Sight};
use crate::organic::{self, HeardSpeech, SpeechEmission, SpeechId, SpeechMode, SpeechTarget};
use crate::living::Living;
use crate::project::Projects;
use crate::minds::{LineKind, Minds, SpeakFeatures};
use crate::motive::{Motive, Motives};
use crate::repertoire::{self, Gain, Repertoire};
pub use lingua::voice::Vocative;

/// The vocatives of a line, in the town's default language.
pub fn vocatives(text: &str) -> Vec<Vocative> {
    default_tongue().vocatives(text)
}
use crate::variants::{Domain, Variant, Variants};
use crate::answer;
use crate::reply::{self, Deed};

mod aftermath;
use aftermath::Told;
mod attention;
mod expect;
mod relatives;
mod interpret;
mod planning;
mod quote;
mod realize;
use realize::Realized;
mod repair;
mod age_check;
mod settle;
mod short;
mod spoken;
pub mod observe;
mod story;
pub mod typed_trade;
mod wording;
// The snapshot has no live consumer. Keep its original contract fixtures available for comparison.
#[cfg(test)]
mod view;
pub use crate::answers::{families::Outcome as FamilyOutcome, modes::Modes as FamilyModes};
mod obligations;
#[cfg(test)]
mod hearing_tests;
#[cfg(test)]
mod long_line_tests;

mod types;
mod reach;
mod vocab;
mod conv;
mod records;
mod access;
mod route;
mod learning;
mod engage;
pub(crate) use engage::saw_it;
mod waiting;
mod turn_talk;
mod remember;
mod hashing;
mod helpers;

pub use self::types::*;
pub use self::reach::*;
use self::vocab::*;
use self::conv::*;
pub use self::records::*;
use self::helpers::*;

#[derive(Clone)]
pub struct Chat {
    language: Box<dyn lingua::bridge::Tongue>,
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
    idioms: BTreeMap<u32, lingua::voice::Idiom>,
    /// Greetings waiting to be returned.
    open_greets: Vec<OpenGreet>,
    /// The item word each person last said or understood, for sales to reinforce.
    last_item: BTreeMap<u32, Variant>,
    /// The people whose names the player has learnt, sorted (None: every name may be said). Residents
    /// name a person in their speech only when this lets them; in no hash.
    known_names: Option<Vec<u32>>,
    /// The line being heard, as read in each context: caches of one line, not state.
    line_reads: Vec<(lingua::speech_plan::LanguageContext, lingua::plan::ListenerReading, Option<(String, lingua::diagnostics::Rejections)>)>,
    line_analyses: Vec<(String, lingua::speech_plan::LanguageContext, lingua::speech_plan::Analysis)>,
    /// What residents hold of the player's claims about themself.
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
    /// What a listener holds surer since its teller said they saw it (`take_surer`); taken in the same call, in no hash.
    surer: Vec<(PersonId, crate::hear::Heard)>,
    /// The orders and tasks of the town as the game last showed them; a copy, in no hash.
    chain: Option<Box<crate::chain::Chain>>,
    /// The work the town offers, as the game last listed it (`opportunity::listed`); a copy, derived, in no hash and never saved.
    offers: Vec<crate::opportunity::Opportunity>,
    /// Who understood a speaker take back what it told last (listener, speaker); drained as
    /// `heard` is, and in no hash.
    withdrawn: Vec<(PersonId, PersonId)>,
    /// What each listener made of the line just routed (`kept_of`); in no hash.
    kept: Vec<(PersonId, Kept)>,
    /// The listeners for whom the line just routed filled an open part of the claim told last; in no hash.
    filled: Vec<PersonId>,
    /// What bystanders kept of lines not told to them (packet OA, `overhear`); in no hash.
    pub(crate) overheard: crate::overhear::Log,
    /// The lies residents told (packet OG, switch `deceit`); in no hash.
    pub(crate) lies: crate::deceit::Log,
    /// Terms of a request said in talk, (taker, the one asked, deed), for `Life` to write; drained each tick, in no hash.
    taken_up: Vec<(OrderId, PersonId, PersonId, Deed)>,
    /// Bonds a reply moved, (from, to, familiarity, liking, trust), for the society to write; drained each tick, in no hash.
    bonds: Vec<(PersonId, PersonId, i16, i16, i16)>,
    /// Affronts and kindnesses the listeners took from a line, drained by `Life::say_inner`; in no hash.
    slights: Vec<crate::slight::Felt>,
    /// The last claim of a visitor each listener kept, `(listener, speaker)`.
    last_claim: BTreeMap<(u32, u32), crate::hear::Heard>,
    /// Claims a listener promised not to pass on, by the listener and the claim's bytes.
    secrets: BTreeMap<(u32, Vec<u8>), know::claim::Claim>,
    /// The claims residents have passed on (in the hash).
    pub(crate) tellings: crate::motive::Tellings,
    /// Cuts of meat a resident took from a visitor in talk, (giver, taker); the game moves the meat; in no hash.
    meat: Vec<MeatOrder>,
}

impl Default for Chat {
    fn default() -> Self {
        Chat::new()
    }
}

/// The language of the answers that are built where no `Chat` is at hand: English with no settings of its own, which
/// holds no state (the switches are the thread's).
pub(crate) fn default_tongue() -> &'static dyn lingua::bridge::Tongue {
    lingua::tongues::english()
}

impl Chat {
    /// The language this chat reads and words in.
    pub fn tongue(&self) -> &dyn lingua::bridge::Tongue {
        &*self.language
    }

    pub fn new() -> Chat {
        Self::with_language(lingua::tongues::english_owned())
    }

    pub(crate) fn with_language(language: Box<dyn lingua::bridge::Tongue>) -> Chat {
        // a new chat has no switch on; the reader keeps the switch per thread, so one set by an earlier chat is put down
        language.apply(&lingua::bridge::Switches { worldgraph: Some(false), peel: Some(false), constructions: Some(true), ..Default::default() });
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
            line_reads: Vec::new(),
            line_analyses: Vec::new(),
            facts: Default::default(),
            episodes: Default::default(),
            turns: Default::default(),
            memory: Default::default(),
            impressions: Default::default(),
            heard: Vec::new(),
            surer: Vec::new(),
            chain: None,
            offers: Vec::new(),
            withdrawn: Vec::new(),
            kept: Vec::new(),
            filled: Vec::new(),
            overheard: Default::default(),
            lies: Default::default(),
            taken_up: Vec::new(),
            bonds: Vec::new(),
            slights: Vec::new(),
            last_claim: BTreeMap::new(),
            secrets: BTreeMap::new(),
            tellings: Default::default(),
            meat: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
