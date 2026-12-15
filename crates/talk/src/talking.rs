//! One conversation between two people: what was asked and pushed, and whether it can go on
//! (3S3a: moved out of `lib.rs` without a change of body).
use know::claim::Claim;
use world::Frame;
use crate::{Act, Move, Outcome};

/// How one conversation stands: what was asked, pushed, and whether it can go on.
#[derive(Clone, Default, Debug)]
pub struct Talk {
    exchanges: u8,
    unchanged: u8,
    left: bool,
    recent: [Option<Outcome>; 2],
    asked: Vec<(Act, Option<Claim>)>,
    topics: Vec<Option<Claim>>,
}

impl Talk {
    pub fn new() -> Talk { Talk::default() }

    /// Every part of the conversation that can affect a later move.
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u8(self.exchanges).u8(self.unchanged).u8(self.left as u8);
        for recent in self.recent { h.u8(recent.map_or(u8::MAX, |v| v as u8)); }
        h.u32(self.asked.len() as u32);
        for (act, topic) in &self.asked {
            h.u8(*act as u8).u8(topic.is_some() as u8);
            if let Some(c) = topic { c.hash_into(h); }
        }
        h.u32(self.topics.len() as u32);
        for topic in &self.topics {
            h.u8(topic.is_some() as u8);
            if let Some(c) = topic { c.hash_into(h); }
        }
    }

    /// False for a move the rules forbid: the same Ask or Request with the same topic a second time, or any move once the talk is over.
    pub fn admits(&self, mv: &Move) -> bool {
        let repeat = matches!(mv.act, Act::Ask | Act::Request) && self.asked.iter().any(|(a, t)| *a == mv.act && t.as_ref().map(Claim::view) == mv.topic.as_ref());
        !self.over() && !repeat
    }

    /// Records one exchange. `changed`: the engine could name something that changed.
    pub fn note(&mut self, mv: &Move, outcome: Outcome, changed: bool) {
        self.exchanges = self.exchanges.saturating_add(1);
        self.unchanged = if changed { 0 } else { self.unchanged + 1 };
        self.left |= matches!(mv.act, Act::TakeLeave | Act::Dismiss);
        self.recent = [self.recent[1], Some(outcome)];
        let topic = mv.topic.as_ref().map(Claim::from_frame);
        if matches!(mv.act, Act::Ask | Act::Request) {
            self.asked.push((mv.act, topic.clone()));
        }
        self.topics.push(topic);
    }

    pub fn exchanges(&self) -> u8 { self.exchanges }

    /// How often this topic was pushed so far, for `Standing::pushed`.
    pub fn pushed(&self, topic: Option<Frame>) -> u8 {
        self.topics.iter().filter(|t| t.as_ref().map(Claim::view) == topic.as_ref()).count() as u8
    }

    /// `pushed`, on a claim.
    pub fn pushed_claim(&self, topic: Option<&Claim>) -> u8 {
        self.topics.iter().filter(|t| t.as_ref().map(Claim::view) == topic.map(Claim::view)).count() as u8
    }

    /// True when the last two exchanges ended Holds or Hardens: the wall the player must be shown.
    pub fn wall(&self) -> bool {
        self.recent.iter().all(|o| matches!(o, Some(Outcome::Holds | Outcome::Hardens)))
    }

    /// True after TakeLeave or Dismiss, after two exchanges in a row that changed nothing, or after six exchanges.
    pub fn over(&self) -> bool {
        self.left || self.unchanged >= 2 || self.exchanges >= 6
    }
}
