//! A move (what one person does to another in a talk) and the bounded group conversation that
//! records the moves of a circle (3S3a: moved out of `lib.rs` without a change of body).
use kernel::PersonId;
use know::claim::Claim;
use crate::{Act, Tone};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Move {
    pub actor: PersonId,
    pub target: PersonId,
    pub act: Act,
    pub tone: Tone,
    pub topic: Option<Claim>,
}

impl Move {
    /// The move with its topic cloned from a claim.
    pub fn new(actor: PersonId, target: PersonId, act: Act, tone: Tone, topic: Option<&Claim>) -> Move {
        Move { actor, target, act, tone, topic: topic.cloned() }
    }

    /// The topic (`None` for none).
    pub fn claim(&self) -> Option<&Claim> {
        self.topic.as_ref()
    }
}

/// Maximum number of people in a group conversation.
pub const CIRCLE_MEMBER_LIMIT: usize = 6;
/// Maximum number of recorded moves in one group conversation.
pub const CIRCLE_TURN_LIMIT: usize = 12;

/// Bounded group-conversation state. Membership stays in person-ID order so
/// callers can use it for deterministic iteration and tie breaking.
#[derive(Clone, Default, Debug)]
pub struct Circle {
    members: Vec<PersonId>,
    turns: Vec<Move>,
}

impl Circle {
    /// Starts a circle with two distinct members.
    pub fn new(a: PersonId, b: PersonId) -> Option<Self> {
        if a == b {
            return None;
        }
        let mut members = vec![a, b];
        members.sort_unstable();
        Some(Self { members, turns: Vec::new() })
    }

    /// The current members, ordered by stable person ID.
    pub fn members(&self) -> &[PersonId] {
        &self.members
    }

    /// Adds a distinct member while the six-person limit allows it.
    pub fn join(&mut self, person: PersonId) -> bool {
        match self.members.binary_search(&person) {
            Ok(_) => false,
            Err(_) if self.members.len() < CIRCLE_MEMBER_LIMIT => {
                let at = self.members.binary_search(&person).unwrap_err();
                self.members.insert(at, person);
                true
            }
            Err(_) => false,
        }
    }

    /// Removes a current member. Existing turns remain as conversation history.
    pub fn leave(&mut self, person: PersonId) -> bool {
        let Ok(at) = self.members.binary_search(&person) else {
            return false;
        };
        self.members.remove(at);
        true
    }

    /// Whether a move is valid for this circle and its remaining turn budget.
    /// Ask and Request cannot repeat for the same actor, target, act and topic.
    pub fn admits(&self, mv: &Move) -> bool {
        if self.turns.len() >= CIRCLE_TURN_LIMIT
            || mv.actor == mv.target
            || self.members.binary_search(&mv.actor).is_err()
            || self.members.binary_search(&mv.target).is_err()
        {
            return false;
        }
        !matches!(mv.act, Act::Ask | Act::Request)
            || !self.turns.iter().any(|old| {
                old.actor == mv.actor
                    && old.target == mv.target
                    && old.act == mv.act
                    && old.topic == mv.topic
            })
    }

    /// Records a move if admitted; returns whether it was recorded.
    pub fn note(&mut self, mv: Move) -> bool {
        if !self.admits(&mv) {
            return false;
        }
        self.turns.push(mv);
        true
    }

    /// The ordered group-conversation transcript.
    pub fn turns(&self) -> &[Move] {
        &self.turns
    }

    /// Hashes membership and turns in their stable order.
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u32(self.members.len() as u32);
        for person in &self.members {
            h.u32(person.0);
        }
        h.u32(self.turns.len() as u32);
        for mv in &self.turns {
            h.u32(mv.actor.0)
                .u32(mv.target.0)
                .u8(mv.act as u8)
                .u8(mv.tone as u8)
                .u8(mv.topic.is_some() as u8);
            if let Some(topic) = &mv.topic {
                // The circle's bytes are the frame's, as every recorded hash has them; the claim's own
                // bytes would move the state hashes (4L1h writes them, with a re-record).
                topic.view().hash_into(h);
            }
        }
    }
}
