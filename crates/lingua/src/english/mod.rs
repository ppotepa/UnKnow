//! A native, offline English analyzer and realizer for a bounded domain.
//!
//! Meaning comes first. [`LanguageEngine::analyze`] turns a line of text into
//! typed [`Reading`]s with their uncertainty: spans of words the listener does
//! not know, roles that were not said, a pronoun that could be two things, and
//! syntax that is not supported (which never yields a made-up reading).
//! [`LanguageEngine::realize`] turns a [`SpeechPlan`] into text using only the
//! speaker's productive vocabulary, and reports what could not be said.
//!
//! Free text is never a command: analysis only describes what a line means.
//! Realization of a speech plan lives here and not in `phrase`.
//!
//! Notes on the representation (the interface leaves these open):
//! * `Arg::Third(4)` is "we"; 0 he, 1 she, 2 it, 3 they.
//! * The subject of a clause is its `agent`, also for `Be`; the subject of
//!   `Cost` is its `thing`. Possessive determiners set both the `det` and the
//!   `owner`. `Name` is a predicate: `owner` has the name, `thing` is the name.
//! * `Want`/`Need` with an infinitive hold the inner verb as a `thing` whose
//!   concept is that verb, and the inner object in `patient`.
//! * A question about a role that has no `Arg` (time, reason, amount, count)
//!   is told by the act (`Wh::When`, `Why`, `HowMuch`, `HowMany`).
//! * A reading carries its own `certainty`.
//! * A negated refusal is `Act::Refuse` with the refused action as content and
//!   `neg` false: "I won't lend it", "I will not lend it", "I can't lend it",
//!   "I'm not going to lend it", "I don't want to lend it" and "I refuse to lend
//!   it" all read as `Refuse` + `Lend` + `it`, and `Refuse` is realized as
//!   "I won't lend it." (with "because ..." when there is a reason). A refusal
//!   with no content ("No, I won't.", "I can't.") is `Refuse` with none. A
//!   A second negation ("I won't not help") is unsupported, never a reading.
//!   A negated `Offer` is therefore read back as a `Refuse`.
//! * A predicate adjective of `Be` is the clause's `quality` ("the bread is
//!   good" is `Be`, agent bread, quality `Good`). Reported speech ("the baker
//!   said the bread is ready", "they say ...", "someone told me ...") is the
//!   inner clause with certainty `Heard` and the speaker in `source`. A warning
//!   is `Act::Warn` over a `Be` clause whose agent is the danger.
//! * `LanguageContext::daypart` is the time of day for greetings and farewells:
//!   "Good morning.", "Good day.", "Good evening." and, at night, the farewell
//!   "Good night.". With `None` the wording is as before. Analysis reads all of
//!   these as `Greet` or `Farewell` whatever the daypart.

// The named word lists of the package (languages/en/function/lists-*.ron), as the macros `word_list!` and `pair_list!`.
include!(concat!(env!("OUT_DIR"), "/word_lists.rs"));
pub mod about_me;
pub mod adapt;
pub mod choose;
pub mod chunk;
pub mod clarify;
pub mod compat;
pub mod compose;
pub mod constructions;
pub mod dialogue;
pub mod composition;
mod analyze;
pub mod entry;
#[doc(hidden)] pub mod dump;
pub mod families;
pub mod formula;
pub mod frame;
pub mod frames;
pub mod graph;
mod general;
pub mod intents;
pub mod irregular;
pub mod lead;
pub mod learn;
pub mod manner;
mod lexicon;
mod attach;
#[cfg(test)] mod attach_tests;
mod questions;
mod told;
mod turns;
pub use lexicon::say_number;

mod quality_impls;
mod engine_impl;
pub use self::engine_impl::repair;
pub use self::engine_impl::rests_on_class;
pub use self::engine_impl::accepted_offer;
use self::engine_impl::askable;
use self::engine_impl::repair_word_is_non_noun;
pub use self::engine_impl::repair_question;

mod quality_def;
pub use self::quality_def::Quality;
pub mod morph;
pub mod noungroup;
pub mod order;
pub mod pack;
pub mod peel;
mod classes;
pub mod plan;
pub mod port;
pub mod quantity;
pub mod read;
pub mod moves;
mod recall;
#[cfg(test)] mod recall_tests;
pub mod reference;
mod response;
pub mod roles;
pub mod sequence;
mod topics;
#[cfg(test)]
mod roles_tests;
pub mod say;
pub mod segment;
pub mod speech;
pub mod verbgroup;
mod realize;
mod token;
mod vocative;
mod worldread;

pub use crate::acts::{Act, Wh};
pub use crate::concepts::Concept;
pub use port::{listener_facts, taught};
pub use graph::{set_turn_account, turn_account};
pub use turns::set_scope_pass;
pub use peel::{peel_enabled, set_peel};
pub use realize::{composer_on, composer_stats, old_realizer_calls, set_composer, set_from_grammar, Variation, PHRASES};
pub use vocative::{vocatives, Vocative};
pub use worldread::{phrase, set_wording, set_worldgraph, take_question, worldgraph_enabled, Phrase, Wording};

/// The word for a quality, as said.
pub fn quality_word(q: Quality) -> &'static str {
    analyze::quality_word(q)
}

/// One participant or thing in a clause.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Arg {
    None,
    Unknown,
    Speaker,
    Addressee,
    /// 0 he, 1 she, 2 it, 3 they, 4 we.
    Third(u8),
    Name(String),
    Thing { concept: Concept, det: Det, referent: Option<u32> },
    /// The role a wh-question asks for.
    Asked,
}

/// A determiner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Det {
    Bare,
    A,
    The,
    This,
    That,
    My,
    Your,
    His,
    Her,
    Their,
    Some,
    /// "something", "someone": a thing or a person left open on purpose, said by the realizer only.
    /// The reader keeps `Some` for these words and the adapter tells them from a plural said.
    Open,
}

/// When.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Time {
    None,
    Now,
    Today,
    Tonight,
    Tomorrow,
    Yesterday,
    Day(u32),
    /// A day of the week: "on Monday" (the concept is one of `Monday`..`Sunday`).
    Weekday(Concept),
    Later,
    /// Before now, no day given: "earlier", "last week", "last year".
    Earlier,
    Until(Box<Time>),
}

/// What is meant by a clause: a concept with its roles.
#[derive(Clone)]
pub struct Content {
    /// Request the short wording of a first-person age assertion.
    pub(crate) brief_age: bool,
    /// A participant phrase needs the turn reader to retain the alternative semantic roles.
    pub(crate) open_participant: bool,
    pub(crate) participants: Vec<(crate::mcl::Role, Arg)>,
    pub pred: Concept,
    pub agent: Arg,
    pub patient: Arg,
    pub thing: Arg,
    pub owner: Arg,
    pub place: Arg,
    pub time: Time,
    pub qty: Option<u32>,
    pub coins: Option<u32>,
    pub neg: bool,
    pub reason: Option<Box<Content>>,
    /// A predicate adjective of a `Be` clause: "the bread is good".
    pub quality: Option<Quality>,
    /// Who said it, when the clause is reported speech: "the baker said ...".
    pub source: Arg,
    /// The progressive (MCL's `a:ong`): "What are you doing?", "I am going to work.".
    pub ongoing: bool,
    /// Who does the wanted action when it is not the holder: "I want you to buy" has the addressee here.
    /// `Arg::None` when the holder does it, and for every clause that is not a `Want`.
    pub inner_agent: Arg,
    /// A construction over this clause and others that the frame has no field for (packet 5L4):
    /// a condition, a joining, a time clause, a held belief. None for a plain clause.
    pub link: Option<Box<Link>>,
    /// What the verb group says that the frame has no field for, and the act the whole line is
    /// worded as (packet 5L10); none when the older parser's reading stands.
    pub frame: Option<Frame>,
}

/// Two clauses are equal by their roles: the frame is a note beside them.
impl PartialEq for Content {
    fn eq(&self, o: &Content) -> bool {
        self.pred == o.pred
            && self.agent == o.agent
            && self.patient == o.patient
            && self.thing == o.thing
            && self.owner == o.owner
            && self.place == o.place
            && self.time == o.time
            && self.qty == o.qty
            && self.coins == o.coins
            && self.neg == o.neg
            && self.reason == o.reason
            && self.quality == o.quality
            && self.source == o.source
            && self.ongoing == o.ongoing
            && self.inner_agent == o.inner_agent
            && self.open_participant == o.open_participant
            && self.participants == o.participants
            && self.link == o.link
    }
}
impl Eq for Content {}

/// The frame is a note beside the clause, not part of what it says: it is left out of the text of a
/// clause in logs and in tests.
impl std::fmt::Debug for Content {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Content")
            .field("pred", &self.pred)
            .field("agent", &self.agent)
            .field("patient", &self.patient)
            .field("thing", &self.thing)
            .field("owner", &self.owner)
            .field("place", &self.place)
            .field("time", &self.time)
            .field("qty", &self.qty)
            .field("coins", &self.coins)
            .field("neg", &self.neg)
            .field("reason", &self.reason)
            .field("quality", &self.quality)
            .field("source", &self.source)
            .field("ongoing", &self.ongoing)
            .field("inner_agent", &self.inner_agent)
            .field("link", &self.link)
            .field("frame", &None::<()>)
            .finish()
    }
}

/// The tense, aspect and modality of a clause as its verb group says them, and the act it was said
/// under when the wording tells it (packet 5L10).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Frame {
    pub tense: Option<crate::mcl::Tense>,
    pub aspect: Option<crate::mcl::Aspect>,
    pub modality: crate::mcl::Modality,
    pub act: Option<crate::mcl::Act>,
    /// The whole message, when the clause was read by its words alone (the older parser has no
    /// concept or no frame for the verb): it stands in the place of what the older reading would make.
    pub message: Option<Box<crate::mcl::Message>>,
}


/// What joins a clause to others: the operator of MCL, the other clauses, and a holder for the
/// operators that have one ("she believes that ...").
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Link {
    pub op: crate::mcl::Op,
    /// The other propositions. For `If` the one condition; the clause itself is the consequence.
    /// For the joining operators the clause is the first and these follow it.
    pub others: Vec<Content>,
    /// The holder of `Believes` and `Knows`; none for the others.
    pub holder: Arg,
}

/// A look, not a feeling: emoji and emoticons are ambiguous cues.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Smile,
    Laugh,
    Frown,
    Wink,
    Heart,
    Wave,
    Tears,
    Shrug,
    Other(char),
}

/// One thing said: an act, what it is about, and a cue.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Utterance {
    pub act: Act,
    pub content: Option<Content>,
    pub cue: Option<Cue>,
}

/// How firmly the speaker holds what is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Certainty {
    Sure,
    Think,
    Heard,
    Guess,
    DontKnow,
}

/// How it is worded, never what it means.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Register {
    Plain,
    Warm,
    Curt,
    Polite,
}

/// What a speaker means to say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SpeechPlan {
    pub utt: Utterance,
    pub certainty: Certainty,
    pub register: Register,
    pub emoji: bool,
}

/// Something that was spoken of, for resolving "it" and "he".
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Referent {
    pub id: u32,
    pub concept: Concept,
    pub person: bool,
    pub name: Option<String>,
}

/// The part of the day, for greetings and farewells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Daypart {
    Morning,
    Day,
    Evening,
    Night,
}

/// What a person can understand and say, and what was just spoken of.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LanguageContext {
    /// Sorted; receptive vocabulary.
    pub knows: Vec<Concept>,
    /// Sorted; productive vocabulary.
    pub says: Vec<Concept>,
    /// Most recent last.
    pub referents: Vec<Referent>,
    pub last: Option<Utterance>,
    /// What was mentioned in the conversation, newest first (packet 5L5, [`reference`]).
    pub mentions: Vec<reference::Mention>,
    pub speaker_name: Option<String>,
    pub addressee_name: Option<String>,
    /// The time of day, when it should colour greetings and farewells.
    pub daypart: Option<Daypart>,
    /// The place where the line is said (a world id), for "here"; none when it is not known (docs/lingua.md 19).
    pub here: Option<u32>,
    /// The paraphrase rules a person has learnt, pattern and canonical line (docs/lingua.md 22.16); at most eight.
    pub learned: Vec<(String, String)>,
    /// The words a person has been taught as a kind of a known thing: the lower-case word and its parent kind.
    pub coined: Vec<(String, Concept)>,
}

/// One way a line can be read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reading {
    pub utt: Utterance,
    /// 0 to 100.
    pub confidence: u8,
    pub certainty: Certainty,
}

/// A role that can be missing or lost.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Agent,
    Patient,
    Thing,
    Owner,
    Place,
    Time,
    Qty,
}

/// What a line may mean, and what is unclear about it.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Analysis {
    /// Best first.
    pub readings: Vec<Reading>,
    /// Byte spans of words not understood.
    pub unknown: Vec<(usize, usize)>,
    /// Byte spans of words known only by their class (the general table of 5L7, not the lexicon):
    /// read, but only as a guess, so no reply commits to what rests on them.
    pub class_only: Vec<(usize, usize)>,
    /// Roles the best reading needs and does not have.
    pub missing: Vec<Role>,
    /// Byte span of syntax that is not supported.
    pub unsupported: Option<(usize, usize)>,
    /// A pronoun fitted two referents.
    pub ambiguous_ref: bool,
    /// One reading for each sentence of the line that was read, in the order said
    /// ("Hello! How much is bread?" gives a greeting and a question). A sentence that
    /// gave no reading has no entry. `readings` keeps its meaning: best first, with
    /// the readings of social sentences after the substantive ones.
    pub sentences: Vec<Reading>,
    /// Other readings of the first sentence ("Could you pass the salt?" is a request or a
    /// question about ability): a choice, where `sentences` is a sequence. Also in `readings`.
    pub alternatives: Vec<Reading>,
    /// The line as messages in order with their spans, the choices among readings, and the parts
    /// not understood (packet 5L6, [`sequence`]). Filled by [`read::analyze`].
    pub seq: sequence::Sequence,
    /// The words of talk taken off the line before it was read ([`peel`]): none when it was read as typed.
    pub marks: Vec<peel::Mark>,
}

/// What was said, with what it used and what it could not say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Realization {
    pub text: String,
    pub used: Vec<Concept>,
    pub lost: Vec<Role>,
}

/// Reads and writes English.
pub trait LanguageEngine {
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis;
    fn realize(&self, plan: &SpeechPlan, cx: &LanguageContext) -> Realization;
}

/// The native engine.
#[derive(Clone, Copy, Default, Debug)]
pub struct Engine;

impl LanguageEngine for Engine {
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis {
        read::analyze(text, cx)
    }

    fn realize(&self, plan: &SpeechPlan, cx: &LanguageContext) -> Realization {
        realize::realize(plan, cx)
    }
}

/// An offer that is open in a conversation, for resolving a bare "yes".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OpenOffer {
    pub id: u32,
    pub item: Concept,
    pub qty: u32,
    pub coins: u32,
}

/// What must be asked again before a line can be acted on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Repair {
    /// A word the listener does not know (byte span in the line).
    UnknownWord((usize, usize)),
    /// A word known only by its class (the general table): asked about before the line is acted on.
    ClassWord((usize, usize)),
    /// "it" or "that" with nothing spoken of.
    UnresolvedReferent,
    /// "it" fitted more than one thing.
    AmbiguousReferent,
    /// A bare acceptance while several offers are open: which one.
    WhichOffer(Vec<u32>),
    /// A part that reads two ways about equally (packet 5L6): the question that settles it.
    Ambiguous(String),
}

fn noun_repair_question(word: &str) -> Option<String> {
    if !askable(word) {
        return None;
    }
    let noun = match (word.strip_suffix("ies"), word.strip_suffix('s')) {
        (Some(stem), _) => format!("{stem}y"),
        (None, Some(stem)) if !word.ends_with("ss") => stem.to_string(),
        _ => word.to_string(),
    };
    let article = if noun.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    Some(format!("What is {article} {noun}?"))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod trade_tests;

#[cfg(test)]
#[path = "tests/gameplay_sentences.rs"]
mod gameplay_sentences;

#[cfg(test)]
mod coverage;

#[cfg(test)]
mod b2c1;

#[cfg(test)]
mod pairs;

#[cfg(test)]
mod checklist;
#[cfg(test)]
mod b2c1_reserved;

#[cfg(test)]
mod plan_tests;
#[cfg(test)]
mod tests_lex;
#[cfg(test)] mod noungroup_tests;
#[cfg(test)] mod intents_tests;
#[cfg(test)] mod peel_tests;
#[cfg(test)] mod verbgroup_tests;
#[cfg(test)] mod order_tests;
#[cfg(test)] mod compose_tests;
#[cfg(test)] mod manner_tests;
#[cfg(test)] mod vocab_tests;
#[cfg(test)] mod composer_tests;
#[cfg(test)] mod choose_tests;

#[cfg(test)]
mod reference_tests;
#[cfg(test)] mod number_tests;
#[cfg(test)] mod limit_tests;
#[cfg(test)] mod compat_tests;
