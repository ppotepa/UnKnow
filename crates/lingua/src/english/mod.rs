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

pub mod adapt;
pub mod choose;
pub mod chunk;
pub mod clarify;
pub mod compose;
pub mod constructions;
pub mod dialogue;
pub mod composition;
mod analyze;
pub mod entry;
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
pub mod morph;
pub mod noungroup;
pub mod order;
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
pub use peel::{peel_enabled, set_peel};
pub use realize::{composer_on, composer_stats, old_realizer_calls, set_composer, Variation, PHRASES};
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

/// A quality said of something with "is": the closed set of predicate adjectives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Good,
    Fine,
    Bad,
    Ready,
    Dangerous,
    Broken,
    /// "You are right", "that is true".
    Right,
    /// "Are you sure?"
    Sure,
    /// "I am well."
    Well,
    // The qualities of the legend that a thing or a person can have, said after "is" or before a noun.
    Hot,
    Cold,
    Warm,
    Cool,
    Shut,
    Full,
    Empty,
    Ill,
    Tired,
    Wet,
    Dry,
    Old,
    New,
    Young,
    Big,
    Small,
    Heavy,
    Light,
    Sharp,
    Blunt,
    Clean,
    Dirty,
    Fresh,
    Stale,
    Quiet,
    Loud,
    Busy,
    Free,
    Kind,
    Cruel,
    Honest,
    Angry,
    Sad,
    Happy,
    Afraid,
    Safe,
    Poor,
    Rich,
    Late,
    Early,
    Far,
    Near,
    Hungry,
    Long,
    Best,
    Better,
    Interesting,
    Hard,
    High,
    Red,
    Cautious,
    Grateful,
    Surprised,
    Rude,
    Lost,
    Hurt,
    Cloudy,
    Foggy,
    Rainy,
    Snowy,
    Nearest,
}

impl Quality {
    /// The qualities added with legend version 2, in the order of the legend.
    pub const MORE: [Quality; 61] = [
        Quality::Hot,
        Quality::Cold,
        Quality::Warm,
        Quality::Cool,
        Quality::Shut,
        Quality::Full,
        Quality::Empty,
        Quality::Ill,
        Quality::Tired,
        Quality::Wet,
        Quality::Dry,
        Quality::Old,
        Quality::New,
        Quality::Young,
        Quality::Big,
        Quality::Small,
        Quality::Heavy,
        Quality::Light,
        Quality::Sharp,
        Quality::Blunt,
        Quality::Clean,
        Quality::Dirty,
        Quality::Fresh,
        Quality::Stale,
        Quality::Quiet,
        Quality::Loud,
        Quality::Busy,
        Quality::Free,
        Quality::Kind,
        Quality::Cruel,
        Quality::Honest,
        Quality::Angry,
        Quality::Sad,
        Quality::Happy,
        Quality::Afraid,
        Quality::Safe,
        Quality::Poor,
        Quality::Rich,
        Quality::Late,
        Quality::Early,
        Quality::Far,
        Quality::Near,
        Quality::Hungry,
        Quality::Long,
        Quality::Best,
        Quality::Better,
        Quality::Interesting,
        Quality::Hard,
        Quality::High,
        Quality::Red,
        Quality::Cautious,
        Quality::Grateful,
        Quality::Surprised,
        Quality::Rude,
        Quality::Lost,
        Quality::Hurt,
        Quality::Cloudy,
        Quality::Foggy,
        Quality::Rainy,
        Quality::Snowy,
        Quality::Nearest,
    ];

    /// The row of the legend, for the qualities that have one: "right" and "sure" are not
    /// qualities of a thing in the legend, and "well" is "good" said of a person.
    pub const fn mcl(self) -> Option<crate::mcl::Concept> {
        use crate::mcl::Concept as M;
        Some(match self {
            Quality::Good | Quality::Well => M(216),
            Quality::Fine => M(217),
            Quality::Bad => M(218),
            Quality::Ready => M(219),
            Quality::Dangerous => M(220),
            Quality::Broken => M(221),
            Quality::Right | Quality::Sure => return None,
            Quality::Hot => M(243),
            Quality::Cold => M(244),
            Quality::Warm => M(245),
            Quality::Cool => M(246),
            Quality::Shut => M(247),
            Quality::Full => M(248),
            Quality::Empty => M(249),
            Quality::Ill => M(250),
            Quality::Tired => M(251),
            Quality::Wet => M(252),
            Quality::Dry => M(253),
            Quality::Old => M(254),
            Quality::New => M(255),
            Quality::Young => M(256),
            Quality::Big => M(257),
            Quality::Small => M(258),
            Quality::Heavy => M(259),
            Quality::Light => M(260),
            Quality::Sharp => M(261),
            Quality::Blunt => M(262),
            Quality::Clean => M(263),
            Quality::Dirty => M(264),
            Quality::Fresh => M(265),
            Quality::Stale => M(266),
            Quality::Quiet => M(267),
            Quality::Loud => M(268),
            Quality::Busy => M(269),
            Quality::Free => M(270),
            Quality::Kind => M(271),
            Quality::Cruel => M(272),
            Quality::Honest => M(273),
            Quality::Angry => M(274),
            Quality::Sad => M(275),
            Quality::Happy => M(276),
            Quality::Afraid => M(277),
            Quality::Safe => M(278),
            Quality::Poor => M(279),
            Quality::Rich => M(280),
            Quality::Late => M(281),
            Quality::Early => M(282),
            Quality::Far => M(224),
            Quality::Near => M(225),
            Quality::Hungry => M(290),
            Quality::Long => M(298),
            Quality::Best => M(299),
            Quality::Better => M(300),
            Quality::Interesting => M(301),
            Quality::Hard => M(302),
            Quality::High => M(303),
            Quality::Red => M(304),
            Quality::Cautious => M(305),
            Quality::Grateful => M(306),
            Quality::Surprised => M(307),
            Quality::Rude => M(308),
            Quality::Lost => M(309),
            Quality::Hurt => M(310),
            Quality::Cloudy => M(322),
            Quality::Foggy => M(323),
            Quality::Rainy => M(324),
            Quality::Snowy => M(325),
            Quality::Nearest => M(326),
        })
    }

    /// The quality of a legend row, if the reader has a word for it.
    pub fn from_mcl(c: crate::mcl::Concept) -> Option<Quality> {
        const CORE: [Quality; 6] =
            [Quality::Good, Quality::Fine, Quality::Bad, Quality::Ready, Quality::Dangerous, Quality::Broken];
        CORE.iter().chain(Quality::MORE.iter()).copied().find(|q| q.mcl() == Some(c))
    }
}

impl Content {
    /// A clause of this concept with nothing else said.
    pub fn new(pred: Concept) -> Content {
        Content {
            brief_age: false,
            open_participant: false,
            participants: Vec::new(),
            pred,
            agent: Arg::None,
            patient: Arg::None,
            thing: Arg::None,
            owner: Arg::None,
            place: Arg::None,
            time: Time::None,
            qty: None,
            coins: None,
            neg: false,
            reason: None,
            quality: None,
            source: Arg::None,
            link: None,
            ongoing: false,
            inner_agent: Arg::None,
            frame: None,
        }
    }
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
    /// The place where the line is said (a world id), for "here"; none when it is not known (docs/lingua.md).
    pub here: Option<u32>,
    /// The paraphrase rules a person has learnt, pattern and canonical line (docs/lingua.md#contracts-of-reading); at most eight.
    pub learned: Vec<(String, String)>,
    /// The words a person has been taught as a kind of a known thing: the lower-case word and its parent kind.
    pub coined: Vec<(String, Concept)>,
}

impl LanguageContext {
    /// The base reader's vocabulary, including the three distinct commodity names.
    /// Additional topics and verbs belong to the extended reader.
    pub fn everything() -> LanguageContext {
        let all = Concept::ALL.into_iter().chain([Concept::Grain, Concept::Flour]).collect::<Vec<_>>();
        LanguageContext {
            knows: all.clone(),
            says: all,
            referents: Vec::new(),
            last: None,
            mentions: Vec::new(),
            speaker_name: None,
            addressee_name: None,
            daypart: None,
            here: None,
            learned: Vec::new(),
            coined: Vec::new(),
        }
    }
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

impl Analysis {
    pub fn from_reading(reading: Reading) -> Self {
        Self {
            readings: vec![reading.clone()],
            unknown: Vec::new(),
            class_only: Vec::new(),
            missing: Vec::new(),
            unsupported: None,
            ambiguous_ref: false,
            sentences: vec![reading],
            alternatives: Vec::new(),
            seq: Default::default(),
            marks: Vec::new(),
        }
    }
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

impl Engine {
    /// Joins up to three worded plans in order into one turn ("Hello. The bread costs 2 coins.").
    /// Plans past the third are dropped. `used` and `lost` are those of all the plans.
    pub fn realize_many(&self, plans: &[SpeechPlan], cx: &LanguageContext, var: Variation) -> Realization {
        let mut out = Realization { text: String::new(), used: Vec::new(), lost: Vec::new() };
        for plan in plans.iter().take(3) {
            let r = realize::realize_with(plan, cx, var, 0);
            if r.text.is_empty() {
                out.lost.extend(r.lost);
                continue;
            }
            if !out.text.is_empty() {
                out.text.push(' ');
            }
            out.text.push_str(&r.text);
            out.used.extend(r.used);
            out.lost.extend(r.lost);
        }
        out.used.sort();
        out.used.dedup();
        out.lost.sort_by_key(|r| *r as u8);
        out.lost.dedup();
        out
    }

    /// Realizes with a cultural variation; `Variation::default()` gives exactly `realize`.
    pub fn realize_varied(&self, plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> Realization {
        realize::realize_with(plan, cx, var, 0)
    }

    /// As `realize_varied`, in one of `PHRASES` surface forms of the same meaning (packet M5);
    /// form 0, and any multiple of `PHRASES`, is exactly `realize_varied`.
    pub fn realize_phrased(&self, plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Realization {
        realize::realize_with(plan, cx, var, phrase)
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

fn names_arg(c: &Content, f: impl Fn(&Arg) -> bool) -> bool {
    [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].into_iter().any(f)
}

/// What must be repaired before the best reading can be used; none when it is
/// clear. Nothing is invented: an unknown word or an unresolved pronoun is
/// reported, never replaced by a guess. A bare "yes" or "OK, deal" with two or
/// more `offers` open is `WhichOffer`, never an acceptance of one.
pub fn repair(a: &Analysis, offers: &[OpenOffer]) -> Option<Repair> {
    let best = a.readings.first()?;
    let c = best.utt.content.as_ref();
    if best.utt.act == Act::Accept && c.is_none() && offers.len() > 1 {
        return Some(Repair::WhichOffer(offers.iter().map(|o| o.id).collect()));
    }
    if let Some(ch) = a.seq.tie() {
        return Some(Repair::Ambiguous(ch.question.clone()));
    }
    if let (Some(span), Some(c)) = (a.unknown.first(), c) {
        if names_arg(c, |x| *x == Arg::Unknown) {
            return Some(Repair::UnknownWord(*span));
        }
    }
    if let Some(c) = c {
        if names_arg(c, |x| matches!(x, Arg::Third(2))) && !read::expletive_it(best.utt.act, c) {
            return Some(Repair::UnresolvedReferent);
        }
    }
    // A word known only by its class, in a reading that is not settled by a formula, is asked about.
    if let Some(span) = a.class_only.first() {
        if rests_on_class(best.utt.act) {
            return Some(Repair::ClassWord(*span));
        }
    }
    a.ambiguous_ref.then_some(Repair::AmbiguousReferent)
}

/// Whether a reading of this act, with a word known only by its class in the line, must be asked
/// about before it is answered: every act but the formulas of greeting, farewell, thanks, apology and exclamation
/// ("Cheers!"), which a class word cannot change.
pub fn rests_on_class(act: Act) -> bool {
    !matches!(act, Act::Greet | Act::Farewell | Act::Thank | Act::Apologize | Act::Exclaim)
}

/// The offer a bare acceptance takes: only when exactly one is open.
pub fn accepted_offer(a: &Analysis, offers: &[OpenOffer]) -> Option<u32> {
    let best = a.readings.first()?;
    match offers {
        [one] if best.utt.act == Act::Accept && best.utt.content.is_none() => Some(one.id),
        _ => None,
    }
}

/// A word that can be asked about as "What is a ...?": one whole word, a noun-like
/// shape. Adjectives, adverbs, verb forms and short words are not repeated, and
/// the word is never altered unless a long plural can be made singular.
fn askable(w: &str) -> bool {
    const ADVERBS: [&str; 10] = ["thanks", "always", "sometimes", "perhaps", "besides", "otherwise", "nowadays", "anyways", "towards", "afterwards"];
    !ADVERBS.contains(&w)
        && w.chars().count() >= 6
        && w.chars().all(|c| c.is_alphabetic())
        && !["ly", "ful", "ous", "ive", "ing", "ed", "ish", "able", "less"].iter().any(|x| w.ends_with(x))
}

fn repair_word_is_non_noun(word: &str, class_only: bool) -> bool {
    let lexical = lexicon::lookup(word);
    if lexical.noun.is_some() {
        return false;
    }
    let mut entries = entry::entries_for(word).peekable();
    if entries.peek().is_some() {
        return !entries.any(|entry| entry.cat == morph::Cat::Noun);
    }
    class_only && general::after(lexical, word).noun.is_none()
}

/// The question that asks for a repair, in words the line itself supplied:
/// "What is a zorbleberry?" for an unknown word that is one whole noun-like word,
/// "What do you mean?" for any other unknown span (a pair of words, a short word,
/// an adjective: nothing is merged or invented), "Which one do you mean?" for a
/// reference. `line` is the text the repair was found in.
pub fn repair_question(r: &Repair, line: &str) -> String {
    match r {
        Repair::UnknownWord((s, e)) | Repair::ClassWord((s, e)) => {
            let w = line.get(*s..*e).unwrap_or("").trim().to_lowercase();
            // A verb known by class: "What do you mean, disagree?", never "What is a disagree?".
            let class_only = matches!(r, Repair::ClassWord(_));
            if (class_only && !w.is_empty() || askable(&w)) && repair_word_is_non_noun(&w, class_only) {
                return format!("What do you mean, {w}?");
            }
            noun_repair_question(&w).unwrap_or_else(|| "What do you mean?".to_string())
        }
        Repair::Ambiguous(q) => q.clone(),
        _ => "Which one do you mean?".to_string(),
    }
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
#[cfg(test)] mod roundtrip_tests;
#[cfg(test)] mod manner_tests;
#[cfg(test)] mod vocab_tests;
#[cfg(test)] mod composer_tests;
#[cfg(test)] mod choose_tests;

#[cfg(test)]
mod reference_tests;
#[cfg(test)] mod number_tests;
#[cfg(test)] mod limit_tests;
