//! The closed set of concepts, and which roles each one takes.

/// A role a participant, place, time or thing can play in a frame.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Role {
    Agent,
    Patient,
    Thing,
    Place,
    Time,
}

impl Role {
    /// Every role, in spelling order.
    pub const ALL: [Role; 5] = [Role::Agent, Role::Patient, Role::Thing, Role::Place, Role::Time];

    /// The lower-case name used in spelling.
    pub fn name(self) -> &'static str {
        match self {
            Role::Agent => "agent",
            Role::Patient => "patient",
            Role::Thing => "thing",
            Role::Place => "place",
            Role::Time => "time",
        }
    }

    /// The role of a spelled name.
    pub fn from_name(s: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.name() == s)
    }

    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

const A: u8 = 1;
const P: u8 = 2;
const T: u8 = 4;
const L: u8 = 8;
const M: u8 = 16;

/// The closed set of concepts.
///
/// Each verb has a signature: the roles it takes, and the roles it needs.
/// What each role means for each verb:
///
/// | verb | takes | needs | meaning |
/// |---|---|---|---|
/// | Attack | agent patient place time | agent patient | the agent attacked the patient |
/// | Flee | agent patient place time | agent | the agent fled, from the patient if given |
/// | Kill | agent patient place time | patient | the agent killed the patient; the agent may be unknown |
/// | Hunt | agent patient place time | agent patient | the agent hunts the patient (a beast) |
/// | Steal | agent patient thing place time | agent thing | the agent took the thing from the patient |
/// | Give | agent patient thing place time | agent patient thing | the agent gave the thing to the patient |
/// | Rescue | agent patient place time | agent patient | the agent saved the patient |
/// | Insult | agent patient place time | agent patient | the agent insulted the patient |
/// | Lie | agent patient place time | agent | the agent lied, to the patient if given |
/// | BreakPromise | agent patient place time | agent | the agent broke a promise, to the patient if given |
/// | Trespass | agent place time | agent place | the agent went where they may not |
/// | Quarrel | agent patient place time | agent patient | the agent quarrelled with the patient |
/// | Fright | agent patient place time | patient | the agent (or something) frightened the patient |
/// | Ruin | agent thing place time | agent thing place | a beast ruined a thing (fields, stores, an item) at a place |
/// | Feel | agent patient thing place time | agent thing | the agent feels the thing (a feeling), about the patient if given |
/// | Owe | agent patient thing time | agent patient thing | the agent owes the patient the thing |
/// | Need | agent thing place time | agent thing | the agent needs the thing (an item, coins, help, work) |
/// | Offer | agent patient thing place time | agent thing | the agent offers the thing (work, help, an item), to the patient if given |
/// | Seek | agent patient thing place time | agent thing | the agent seeks the thing, from the patient if given |
/// | Dwell | agent place time | agent place | the agent is found at the place |
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Verb {
    Attack,
    Flee,
    Kill,
    Hunt,
    Steal,
    Give,
    Rescue,
    Insult,
    Lie,
    BreakPromise,
    Trespass,
    Quarrel,
    Fright,
    Ruin,
    Feel,
    Owe,
    Need,
    Offer,
    Seek,
    Dwell,
}

impl Verb {
    /// Every verb.
    pub const ALL: [Verb; 20] = [
        Verb::Attack,
        Verb::Flee,
        Verb::Kill,
        Verb::Hunt,
        Verb::Steal,
        Verb::Give,
        Verb::Rescue,
        Verb::Insult,
        Verb::Lie,
        Verb::BreakPromise,
        Verb::Trespass,
        Verb::Quarrel,
        Verb::Fright,
        Verb::Ruin,
        Verb::Feel,
        Verb::Owe,
        Verb::Need,
        Verb::Offer,
        Verb::Seek,
        Verb::Dwell,
    ];

    /// The lower-case name used in spelling.
    pub fn name(self) -> &'static str {
        match self {
            Verb::Attack => "attack",
            Verb::Flee => "flee",
            Verb::Kill => "kill",
            Verb::Hunt => "hunt",
            Verb::Steal => "steal",
            Verb::Give => "give",
            Verb::Rescue => "rescue",
            Verb::Insult => "insult",
            Verb::Lie => "lie",
            Verb::BreakPromise => "breakpromise",
            Verb::Trespass => "trespass",
            Verb::Quarrel => "quarrel",
            Verb::Fright => "fright",
            Verb::Ruin => "ruin",
            Verb::Feel => "feel",
            Verb::Owe => "owe",
            Verb::Need => "need",
            Verb::Offer => "offer",
            Verb::Seek => "seek",
            Verb::Dwell => "dwell",
        }
    }

    /// The verb of a spelled name.
    pub fn from_name(s: &str) -> Option<Verb> {
        Verb::ALL.into_iter().find(|v| v.name() == s)
    }

    /// The roles taken and the roles needed, as bit masks.
    fn masks(self) -> (u8, u8) {
        let apl = A | P | L | M;
        let aptl = A | P | T | L | M;
        match self {
            Verb::Attack | Verb::Hunt | Verb::Rescue | Verb::Insult | Verb::Quarrel => (apl, A | P),
            Verb::Flee | Verb::Lie | Verb::BreakPromise => (apl, A),
            Verb::Kill | Verb::Fright => (apl, P),
            Verb::Steal | Verb::Offer | Verb::Seek | Verb::Feel => (aptl, A | T),
            Verb::Give => (aptl, A | P | T),
            Verb::Trespass | Verb::Dwell => (A | L | M, A | L),
            Verb::Ruin => (A | T | L | M, A | T | L),
            Verb::Owe => (A | P | T | M, A | P | T),
            Verb::Need => (A | T | L | M, A | T),
        }
    }

    /// True when a frame of this verb may say something in this role.
    pub fn takes(self, role: Role) -> bool {
        self.masks().0 & role.bit() != 0
    }

    /// True when a frame of this verb is not whole without this role (unless
    /// the frame asks for it).
    pub fn needs(self, role: Role) -> bool {
        self.masks().1 & role.bit() != 0
    }

    /// True when only one agent can be so: of one exact victim, two different
    /// exact killers cannot both have done it.
    pub fn one_agent(self) -> bool {
        self == Verb::Kill
    }
}
