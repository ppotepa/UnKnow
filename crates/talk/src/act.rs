//! The menu and the acts (3S3a: moved out of `lib.rs` without a change of body): the seven
//! rows, the acts with their names and levers, the tones, and the levers with the skill each draws on.
use kernel::Unit;
use world::{Skill, Temperament};

/// The seven rows of the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Contact,
    Information,
    ThirdParties,
    Exchange,
    Regard,
    Pressure,
    Belonging,
}

/// Everything one person can say or do to another in a talk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Greet,
    TakeLeave,
    Introduce,
    Ask,
    Tell,
    Confirm,
    Deny,
    DontKnow,
    Gossip,
    Warn,
    Vouch,
    Request,
    Offer,
    Accept,
    Refuse,
    Promise,
    Give,
    Thank,
    Praise,
    Tease,
    Insult,
    Apologise,
    Console,
    Insist,
    Threaten,
    Invite,
    AskToJoin,
    Dismiss,
}

impl Act {
    pub const ALL: [Act; 28] = [
        Act::Greet, Act::TakeLeave, Act::Introduce, Act::Ask, Act::Tell, Act::Confirm, Act::Deny,
        Act::DontKnow, Act::Gossip, Act::Warn, Act::Vouch, Act::Request, Act::Offer, Act::Accept,
        Act::Refuse, Act::Promise, Act::Give, Act::Thank, Act::Praise, Act::Tease, Act::Insult,
        Act::Apologise, Act::Console, Act::Insist, Act::Threaten, Act::Invite, Act::AskToJoin,
        Act::Dismiss,
    ];

    /// The menu row the act sits in.
    pub const fn group(self) -> Group {
        use Act::*;
        match self {
            Greet | TakeLeave | Introduce => Group::Contact,
            Ask | Tell | Confirm | Deny | DontKnow => Group::Information,
            Gossip | Warn | Vouch => Group::ThirdParties,
            Request | Offer | Accept | Refuse | Promise | Give | Thank => Group::Exchange,
            Praise | Tease | Insult | Apologise | Console => Group::Regard,
            Insist | Threaten => Group::Pressure,
            Invite | AskToJoin | Dismiss => Group::Belonging,
        }
    }

    /// Lower-case English for a menu.
    pub const fn name(self) -> &'static str {
        use Act::*;
        match self {
            Greet => "greet",
            TakeLeave => "take leave",
            Introduce => "introduce",
            Ask => "ask",
            Tell => "tell",
            Confirm => "confirm",
            Deny => "deny",
            DontKnow => "say you do not know",
            Gossip => "gossip",
            Warn => "warn",
            Vouch => "vouch",
            Request => "request",
            Offer => "offer",
            Accept => "accept",
            Refuse => "refuse",
            Promise => "promise",
            Give => "give",
            Thank => "thank",
            Praise => "praise",
            Tease => "tease",
            Insult => "insult",
            Apologise => "apologise",
            Console => "console",
            Insist => "insist",
            Threaten => "threaten",
            Invite => "invite",
            AskToJoin => "ask to join",
            Dismiss => "dismiss",
        }
    }

    /// The one lever the act pulls by its nature. The only act-to-lever table.
    pub(crate) const fn lever(self) -> Option<Lever> {
        use Act::*;
        match self {
            Greet | TakeLeave | Introduce | DontKnow | Accept | Refuse | Thank | Insult => None,
            Ask | Deny | Request => Some(Lever::Reason),
            Tell | Confirm => Some(Lever::Proof),
            Gossip => Some(Lever::SocialProof),
            Warn | Insist => Some(Lever::Urgency),
            Vouch | Dismiss => Some(Lever::Authority),
            Offer | Promise | Give => Some(Lever::Reciprocity),
            Praise => Some(Lever::Praise),
            Tease | Apologise | Console | Invite => Some(Lever::Liking),
            Threaten => Some(Lever::Pressure),
            AskToJoin => Some(Lever::LocalReference),
        }
    }
}

/// How the act is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Plain,
    Warm,
    Firm,
    Sly,
}

/// What a move leans on to move the listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lever {
    Reason,
    Proof,
    Authority,
    Liking,
    Praise,
    Reciprocity,
    Pretext,
    Bait,
    Urgency,
    Pressure,
    SocialProof,
    LocalReference,
}

impl Lever {
    /// The skill the lever draws on.
    pub const fn skill(self) -> Skill {
        use Lever::*;
        match self {
            Reason | Proof | Authority => Skill::Speak,
            Liking | Praise | Reciprocity => Skill::Charm,
            Pretext | Bait => Skill::Guile,
            Urgency | Pressure => Skill::Grit,
            SocialProof | LocalReference => Skill::Lore,
        }
    }

    /// How well the lever suits this listener, 0 to 100.
    pub(crate) fn fit(self, t: &Temperament) -> u32 {
        use Lever::*;
        let pct = |u: Unit| u.0 as u32 * 100 / 65535;
        match self {
            Liking | Praise | Reciprocity => (pct(t.sociability) + pct(t.warmth)) / 2,
            Reason | Proof | Authority => pct(t.discipline),
            Urgency | Pressure => pct(t.neuroticism),
            SocialProof | LocalReference => 100 - pct(t.openness),
            Pretext | Bait => 50,
        }
    }
}
