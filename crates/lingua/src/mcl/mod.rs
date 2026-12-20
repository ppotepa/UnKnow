//! MCL, version 2 of the legend (text tag `mcl1`): the notation of meaning (docs/lingua.md#text-and-byte-forms and 15).
//!
//! A [`Message`] is an act with who speaks to whom, how sure and from what
//! source, and a table of at most 32 nodes whose first is the root. Nothing
//! here knows the game; the concepts of the legend are indices into
//! [`legend::CONCEPTS`].
//!
//! * the text form: [`Message::parse`] and [`Message::spell`];
//! * the byte form: [`Message::to_bytes`] and [`Message::from_bytes`];
//! * the canonical form and equality: [`Message::canonical`];
//! * validity: [`Message::validate`].

pub mod legend;
mod table;

mod bytes;
mod canon;
mod text;
mod valid;
pub(crate) use valid::good_name;

mod compare;
mod ladder;
pub mod answer;
pub mod context;
pub mod dict;
pub mod edit;

mod codes;
pub mod gist;
pub mod rungs;
pub mod profile;



pub use answer::{Answer, DeedKind, Manner, Operation, RelPart, Register, Silence, Subject};
pub use context::{Context, Held, OpenKind, Record};
pub use ladder::Part;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_b;
#[cfg(test)]
mod tests_gist;
#[cfg(test)]
mod dict_graph_tests;

use kernel::Hash64;

/// The version of the legend, carried in the byte form: 2 since packet 3L5 added 51 concepts
/// (qualities, needs, things and two events) at the end of the legend. The rows of version 1
/// keep their places, so a version 1 message still means what it meant, but its byte form is
/// refused: a version is a promise about the whole legend.
pub const VERSION: u16 = 2;
/// The version of the byte form of a message that holds a kind, a canon entry or the source `Legend`; a message that holds
/// none of them keeps the bytes of version 2, so that no fingerprint moves. Both versions are read.
pub const VERSION_KIND: u16 = 3;
/// The version of the byte form of a message that names an entry of the world's graph (`Ent::Entry`); a message with
/// none keeps the bytes of version 2 or 3. All three are read.
pub const VERSION_ENTRY: u16 = 4;
/// The tag that opens the text form. It stays `mcl1`: the worked examples and every spelled line
/// of the first legend begin with it, and the append-only legend reads them unchanged. The
/// legend's version rides in the byte form, not here.
pub const TEXT_TAG: &str = "mcl1";
/// The most nodes a valid message has.
pub const MAX_NODES: usize = 32;
/// The longest path from the root, counted in nodes, of a valid message.
pub const MAX_DEPTH: usize = 6;
/// The most names a message carries.
pub const MAX_NAMES: usize = 4;

/// What the speaker does with the message.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Act {
    Greet, Farewell, Thank, Apologise, Introduce, Praise, Comfort, Tease, Insult, Exclaim,
    Assert, Report, Confirm, Deny, Correct, Warn, Announce, Doubt, AskWh, AskIf, Clarify,
    Request, Order, Permit, Forbid, Advise, Invite, Dismiss, Threaten, Insist,
    Offer, Promise, Propose, Accept, Refuse, Cancel, NotUnderstood,
}

impl Act {
    /// Every act, in declaration order.
    pub const ALL: [Act; 37] = [
        Act::Greet, Act::Farewell, Act::Thank, Act::Apologise, Act::Introduce, Act::Praise,
        Act::Comfort, Act::Tease, Act::Insult, Act::Exclaim, Act::Assert, Act::Report,
        Act::Confirm, Act::Deny, Act::Correct, Act::Warn, Act::Announce, Act::Doubt,
        Act::AskWh, Act::AskIf, Act::Clarify, Act::Request, Act::Order, Act::Permit,
        Act::Forbid, Act::Advise, Act::Invite, Act::Dismiss, Act::Threaten, Act::Insist,
        Act::Offer, Act::Promise, Act::Propose, Act::Accept, Act::Refuse, Act::Cancel,
        Act::NotUnderstood,
    ];
    const NAMES: [&'static str; 37] = [
        "Greet", "Farewell", "Thank", "Apologise", "Introduce", "Praise", "Comfort", "Tease",
        "Insult", "Exclaim", "Assert", "Report", "Confirm", "Deny", "Correct", "Warn",
        "Announce", "Doubt", "AskWh", "AskIf", "Clarify", "Request", "Order", "Permit",
        "Forbid", "Advise", "Invite", "Dismiss", "Threaten", "Insist", "Offer", "Promise",
        "Propose", "Accept", "Refuse", "Cancel", "NotUnderstood",
    ];
    /// The act's name in the text form.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
    /// The act of a name.
    pub fn from_name(s: &str) -> Option<Act> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

/// How sure the speaker puts the message.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Certainty { Sure, Think, Heard, Guess, DontKnow }

impl Certainty {
    /// Every certainty, in declaration order.
    pub const ALL: [Certainty; 5] =
        [Certainty::Sure, Certainty::Think, Certainty::Heard, Certainty::Guess, Certainty::DontKnow];
    const NAMES: [&'static str; 5] = ["Sure", "Think", "Heard", "Guess", "DontKnow"];
    /// The name in the text form.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
    /// The certainty of a name.
    pub fn from_name(s: &str) -> Option<Certainty> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

/// The place the speaker has it from. `Told` holds no description and no `asked`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Source {
    Saw, Did, Told(Ent), Inferred, Rumour, None,
    /// A tale of the canon: older than anyone's memory and said by no one in particular (docs/lingua.md#contracts-of-reading).
    Legend,
}

/// The roles of an event, in the canonical order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Role {
    Agent, Patient, Theme, Recipient, Source, Goal, Place, Time, Instrument, Cause, Purpose,
    Amount, Quality, Topic,
    /// The time an event lasts to ("until tomorrow"); a time node, as `Time` (decision of 2026-12-17, 6L8).
    Until, Beneficiary, Side,
}

impl Role {
    /// Every role, in the canonical order.
    pub const ALL: [Role; 17] = [
        Role::Agent, Role::Patient, Role::Theme, Role::Recipient, Role::Source, Role::Goal,
        Role::Place, Role::Time, Role::Instrument, Role::Cause, Role::Purpose, Role::Amount,
        Role::Quality, Role::Topic, Role::Until, Role::Beneficiary, Role::Side,
    ];
    const NAMES: [&'static str; 17] = [
        "agent", "patient", "theme", "recipient", "source", "goal", "place", "time",
        "instrument", "cause", "purpose", "amount", "quality", "topic", "until", "beneficiary", "side",
    ];
    /// The lower-case name in the text form.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }
    /// The role of a name.
    pub fn from_name(s: &str) -> Option<Role> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

/// The time, relative to the moment of speaking.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Tense { Past, Now, Future }

/// How the event runs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Aspect { State, Ongoing, Done, Habit, DoneOngoing }

/// How the event is held.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Modality { None, May, Can, Must, Should, Intend }

/// The kinds of `If`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum IfKind { Open, Unlikely, Counter }

/// An operator: it takes propositions (and, for the last eight, a holder first).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Op {
    Not, And, Or, If(IfKind), Because, SoThat, Before, After, While,
    Says, Believes, Knows, Wants, AsksWhether, AsksFor(Role),
    // Appended for the B2 constructions (6L1 group b): a main clause with a relative clause on a shared node;
    // a fact and the fact against it; a cause and its result; an action and the event it guards against; an
    // event and its unreal comparison; a holder and what is wished; a holder and what is caused.
    Rel, Although, Result, InCase, AsIf, Wishes, Causes,
}

impl Op {
    /// True when the first argument is the holder, an entity.
    pub fn has_holder(self) -> bool {
        matches!(self, Op::Says | Op::Believes | Op::Knows | Op::Wants | Op::AsksWhether | Op::AsksFor(_) | Op::Wishes | Op::Causes)
    }
    /// The fewest and most arguments.
    pub fn arity(self) -> (usize, usize) {
        match self {
            Op::Not => (1, 1),
            Op::And | Op::Or => (2, 4),
            _ => (2, 2),
        }
    }
}

/// The index of a node in [`Message::nodes`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct NodeId(pub u8);

/// An index into [`legend::CONCEPTS`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Concept(pub u16);

/// Someone or something spoken of.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Ent {
    /// A record of the context.
    Record(u8),
    /// A world id.
    Person(u32),
    /// A world id.
    Place(u32),
    /// A world id.
    Thing(u32),
    Speaker,
    Addressee,
    Unknown,
    /// The role a question asks for.
    Asked,
    /// The k-th of the message's names.
    Name(u8),
    /// A description: a concept with an amount, qualities, a holder, and whether the hearer knows it.
    Desc { concept: Concept, count: Option<u16>, qualities: Vec<Concept>, of: Option<NodeId>, given: bool },
    /// A kind spoken of as a kind: "dragons", "boars".
    Kind(Concept),
    /// An entry of the world's canon that the simulation does not hold.
    Canon(u32),
    /// An entry of the graph of the world's concepts, by its saved number (`worldgraph::Graph::key_of`). An entry that
    /// has a name in the legend is always sent as `Kind`: one meaning, one form.
    Entry(u32),
}

/// The attributes of an event.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Attrs {
    /// The tense, with a day relative to today when known.
    pub tense: Option<(Tense, Option<i16>)>,
    pub aspect: Option<Aspect>,
    pub negative: bool,
    pub modality: Modality,
}

impl Attrs {
    /// No attribute at all.
    pub const NONE: Attrs = Attrs { tense: None, aspect: None, negative: false, modality: Modality::None };
}

/// One node of the table.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Node {
    /// An event: a concept, roles to nodes, attributes.
    Ev { concept: Concept, roles: Vec<(Role, NodeId)>, attrs: Attrs },
    /// An operator and its arguments.
    Op { op: Op, args: Vec<NodeId> },
    /// An entity.
    En(Ent),
    /// A number: a count, or coins.
    Nu { n: u32, coins: bool },
    /// A part not understood: the span of the text, start and length in bytes.
    Nx { start: u16, len: u16 },
}

/// One thing said or meant. `nodes[0]` is the root. Equality, order and hash
/// are those of the canonical form.
#[derive(Clone, Debug)]
pub struct Message {
    pub act: Act,
    pub speaker: Ent,
    pub addressee: Ent,
    pub certainty: Certainty,
    pub source: Source,
    pub nodes: Vec<Node>,
    pub names: Vec<String>,
}

/// Why a text or a byte string is refused.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Error {
    /// The text is not in the grammar: the byte where it went wrong and what was wanted.
    Syntax { at: usize, what: &'static str },
    /// A concept's name is not in the legend.
    UnknownConcept(String),
    /// The byte string is not a message of this version.
    Bytes(&'static str),
    /// It reads, but it does not mean anything allowed.
    Invalid(Invalid),
}

/// Why a message is not valid.
///
/// A concept that is out of the legend, an event whose concept is not of the
/// class event, and a description in the header are reported as `DescClass`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Invalid {
    /// A node no path from the root reaches.
    Unreached(NodeId),
    /// A reference to a node that does not exist, or no root.
    Missing(NodeId),
    /// A node that reaches itself.
    Cycle(NodeId),
    /// More than [`MAX_NODES`] nodes.
    TooMany,
    /// A path longer than [`MAX_DEPTH`].
    TooDeep,
    /// An event lacks a role its signature needs (written as in the legend, `a|b`).
    NeedsRole(NodeId, &'static str),
    /// A role the signature does not allow, or the same role twice.
    RoleNotAllowed(NodeId, Role),
    /// A `topic` that is not a proposition.
    TopicNotProposition(NodeId),
    /// An event or operator held by a role other than `topic`.
    PropositionInRole(NodeId, Role),
    /// The holder of an operator, or of a description, is not an entity.
    HolderNotEntity(NodeId),
    /// An operator argument that is not a proposition.
    ArgumentNotProposition(NodeId),
    /// Too few or too many arguments.
    Arity(NodeId),
    /// A question that does not ask for exactly one thing.
    AskedCount(usize),
    /// `asked` in any act but AskWh.
    AskedOutsideAskWh,
    /// A description of a concept that cannot be described.
    DescClass(NodeId),
    /// A clock-hour description without an hour from 0 to 24, or with a holder or quality.
    ClockHour(NodeId),
    /// A quality that is not of class quality, feeling or material, or more than three.
    QualityClass(NodeId),
    /// `name:k` with no k-th name.
    NameMissing(u8),
    /// A name that is not one to three capitalised words of up to 32 bytes, or more than [`MAX_NAMES`] names.
    BadName,
}

impl Message {
    /// Reads the text form. Total: never panics.
    pub fn parse(text: &str) -> Result<Message, Error> {
        text::parse(text)
    }

    /// The canonical text, exactly the format of languages/mcl-examples.txt.
    pub fn spell(&self) -> String {
        text::spell(&self.canonical())
    }

    /// The message renumbered by the walk of docs/lingua.md#text-and-byte-forms; unreached nodes are dropped.
    /// A message that is cyclic, too large, too deep or has a reference to no node is returned as it is.
    pub fn canonical(&self) -> Message {
        canon::canonical(self)
    }

    /// Checks the rules of validity (docs/lingua.md#text-and-byte-forms and 15).
    pub fn validate(&self) -> Result<(), Invalid> {
        valid::validate(self)
    }

    /// The canonical byte form, for a valid message.
    pub fn to_bytes(&self) -> Vec<u8> {
        bytes::to_bytes(&self.canonical())
    }

    /// Reads the byte form. Total; refuses another version, trailing bytes and invalid messages.
    pub fn from_bytes(b: &[u8]) -> Result<Message, Error> {
        bytes::from_bytes(b)
    }

    /// A 64-bit hash of the canonical bytes.
    pub fn fingerprint(&self) -> u64 {
        Hash64::new().bytes(&self.to_bytes()).finish()
    }
}

impl PartialEq for Message {
    fn eq(&self, other: &Self) -> bool {
        self.spell() == other.spell()
    }
}

impl Eq for Message {}

impl PartialOrd for Message {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Message {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.spell().cmp(&other.spell())
    }
}

impl core::hash::Hash for Message {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.spell().hash(state);
    }
}
