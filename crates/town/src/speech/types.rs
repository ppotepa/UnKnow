//! The public types of the chat (lines, deliveries, receipts, orders) and the ground a listener may look at.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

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
    /// What the reply rests on, for the journal.
    pub basis: crate::basis::Basis,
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
    /// A read-only view of the same needs used to choose actions, if this town keeps them.
    pub needs: Option<&'a crate::drive::Needs>,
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
    /// A read-only view of the same needs used to choose actions, if this town keeps them.
    pub needs: Option<&'a crate::drive::Needs>,
    pub projects: &'a Projects,
    pub requests: &'a [crate::request::Request],
    pub stands: Vec<Stand>,
    pub minds: Option<&'a mut crate::minds::Minds>,
}

impl GroundMut<'_> {
    /// Who is together with whom, of everybody about.
    pub fn sight(&self) -> Sight<'_> {
        Sight::in_town(self.sim, &self.stands)
    }

    pub fn ground(&self) -> Ground<'_> {
        Ground {
            sim: self.sim,
            soc: self.soc,
            needs: self.needs,
            living: self.living.as_deref(),
            projects: self.projects,
            stands: self.stands.clone(),
            quote: None,
            requests: self.requests,
        }
    }
}

impl Ground<'_> {
    /// Who is together with whom, of everybody about.
    pub fn sight(&self) -> Sight<'_> {
        Sight::in_town(self.sim, &self.stands)
    }

    pub(crate) fn with_quote(&self, quote: Option<Quote>) -> Ground<'_> {
        Ground {
            sim: self.sim,
            soc: self.soc,
            needs: self.needs,
            living: self.living,
            projects: self.projects,
            stands: self.stands.clone(),
            quote,
            requests: self.requests,
        }
    }

    pub(super) fn name(&self, who: PersonId) -> Option<String> {
        self.sim.world().people.get(who.index()).map(|p| p.name.clone())
    }

    pub(super) fn resident(&self, who: PersonId) -> bool {
        who.index() < self.sim.bodies().len()
    }
}

/// The stands of the townsfolk, from their bodies.
pub fn resident_stands(sim: &Sim) -> Vec<Stand> {
    sim.bodies()
        .iter()
        .enumerate()
        .map(|(i, b)| Stand { who: PersonId(i as u32), place: b.inside(), level: b.floor.level(), x: b.x, y: b.y })
        .collect()
}
