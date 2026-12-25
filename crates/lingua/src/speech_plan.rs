//! The data of a plan and of a reading: what a line means and what a speaker means to say.
//! Definitions only; the engine that fills and words them lives in [`crate::english`].

use crate::acts::Act;
use crate::concepts::Concept;
use crate::english::{peel, reference, sequence};
use crate::marks::{Certainty, Daypart, Quality, Register, Time};
use crate::say::Arg;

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
    /// A correction ("No, I meant three."): this takes the place of what was last asked for and does not add to it.
    pub replaces: bool,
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

impl Content {
    /// The clause as the other one of the two who talk says it: the speaker and the addressee change places in every role, in the
    /// reason, and in the message the frame keeps. A question put to one who answers is said back by them this way ("Do you
    /// know where I am?" is "I don't know where you are.").
    pub fn turned(&self) -> Content {
        let swap = |a: &Arg| match a {
            Arg::Speaker => Arg::Addressee,
            Arg::Addressee => Arg::Speaker,
            other => other.clone(),
        };
        let mut c = self.clone();
        c.agent = swap(&self.agent);
        c.patient = swap(&self.patient);
        c.thing = swap(&self.thing);
        c.owner = swap(&self.owner);
        c.place = swap(&self.place);
        c.source = swap(&self.source);
        c.inner_agent = swap(&self.inner_agent);
        for (_, a) in c.participants.iter_mut() {
            *a = swap(a);
        }
        c.reason = self.reason.as_ref().map(|r| Box::new(r.turned()));
        if let Some(m) = c.frame.as_mut().and_then(|f| f.message.as_mut()) {
            for n in m.nodes.iter_mut() {
                if let crate::mcl::Node::En(e) = n {
                    match e {
                        crate::mcl::Ent::Speaker => *e = crate::mcl::Ent::Addressee,
                        crate::mcl::Ent::Addressee => *e = crate::mcl::Ent::Speaker,
                        _ => {}
                    }
                }
            }
        }
        c
    }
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

// The pure constructors of the plan data (no word of any language).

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
            replaces: false,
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

/// What a conversion left out, one short name for each loss.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Lost(pub Vec<&'static str>);
