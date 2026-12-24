//! What a line says, without a word of any language: an act, an event concept, certainty, register,
//! roles as noun groups and quantities. A language module turns it into a message and a plan.

use crate::acts::Act;
use crate::concepts::Concept as EConcept;
use crate::marks::{Certainty, Det, Quality, Register, Time};
use crate::mcl::{Aspect, Modality, Op, Role, Tense};

/// Whole plans made of the same parts, for lines a site cannot state in one expression.
pub use crate::english::say::{coins_unwanted, doubtable, not_known_message, welcome, which_item, which_of};

/// Someone or something named in a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Np {
    Speaker,
    Addressee,
    /// What is asked: in a line that asks nothing it says nothing (the message has an unknown there).
    Asked,
    /// Someone or something left unsaid.
    Unknown,
    /// "they": the people, two or more, whom the hearer knows.
    They,
    Name(String),
    /// A known location whose public label cannot be an MCL proper name.
    Site(String, u32),
    /// A kind with no determiner ("wheat", "3 wheat").
    Bare(EConcept),
    /// A kind asked for ("some wheat"); the message is the same as `Bare`.
    Some(EConcept),
    A(EConcept),
    The(EConcept),
    This(EConcept),
    /// Any determiner, and the number of the thing when the town knows it (a person's id): "my bread", "your farm".
    Det(EConcept, Det, Option<u32>),
    /// "it" for a specific thing already in focus: keeps its concept and referent id in the plan and `Ent::Thing(id)` in MCL.
    It(EConcept, u32),
    /// A person by pronoun: 3 is "they"; any other is not in MCL and the line keeps the adapter's way.
    Third(u8),
    /// An idiom's empty slot ("I see.", "I am glad."): the plan keeps `Third(2)`, the message has no form
    /// for it (a thing said as "it" would be worded "I see it."), so the line is worded from the plan.
    Dummy,
}

/// What joins a line to others ("if", "and", "before", "he thinks that").
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LinkSay {
    pub(crate) op: Op,
    pub(crate) others: Vec<Say>,
    pub(crate) holder: Option<Np>,
}

/// One line to say.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Say {
    pub(crate) act: Act,
    pub(crate) event: Option<EConcept>,
    pub(crate) certainty: Certainty,
    pub(crate) register: Register,
    pub(crate) agent: Option<Np>,
    pub(crate) inner_agent: Option<Np>,
    pub(crate) patient: Option<Np>,
    pub(crate) thing: Option<Np>,
    pub(crate) place: Option<Np>,
    /// The roles a clause carries beside its flat slots (a goal, a source, a beneficiary), in the order read.
    pub(crate) participants: Vec<(Role, Np)>,
    /// The clause names a role it could not place (`Content::open_participant`): the message cannot say it whole.
    pub(crate) open_participant: bool,
    pub(crate) owner: Option<Np>,
    pub(crate) reason: Option<Box<Say>>,
    pub(crate) source: Option<Np>,
    pub(crate) link: Option<Box<LinkSay>>,
    pub(crate) frame: Option<(Option<Tense>, Option<Aspect>, Modality)>,
    pub(crate) qty: Option<u32>,
    pub(crate) coins: Option<u32>,
    pub(crate) ongoing: bool,
    pub(crate) neg: bool,
    pub(crate) command: bool,
    pub(crate) time: Time,
    pub(crate) quality: Option<Quality>,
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
    Thing { concept: EConcept, det: Det, referent: Option<u32> },
    /// The role a wh-question asks for.
    Asked,
}

impl Np {
    /// A place by its label: a name when the label can be one, else a site that keeps its id.
    pub fn site(label: String, id: u32) -> Self {
        if crate::mcl::good_name(&label) { Self::Name(label) } else { Self::Site(label, id) }
    }
}
