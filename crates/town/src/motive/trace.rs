//! The reason behind each decision of a resident (B05B), kept beside the decision and never read by it.
//!
//! A resident's turn ranks its candidates and takes the first that may be said. The turn also hands
//! what it saw to this record: the candidate that won and why, the best alternative it did not take
//! and why not, the terms of both scores and the cooldown that was running. The record is bounded
//! (the last `TRACE_KEEP` decisions of each resident), is in no hash, and nothing in the motive rules
//! reads it back: a decision is the same with the record or without it.

use super::*;
use std::collections::VecDeque;

/// Decisions kept for each resident.
pub const TRACE_KEEP: usize = 32;

/// What a decision came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fate {
    /// The line was said.
    Said,
    /// The line was handed to the scheduler to go out when its time comes.
    Scheduled,
    /// Something was worth saying but the resident was busy: it was held back, not lost.
    Deferred,
    /// Nothing worth saying: silence, or keeping at work.
    Silence,
    /// Something was worth saying but admission or the scheduler refused it.
    Unsaid,
}

/// Why a candidate that ranked well was not the one taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passed {
    /// Another candidate scored higher, or silence did.
    Outscored,
    /// The resident was busy.
    Busy,
    /// Admission or the scheduler refused the line.
    Refused,
}

/// One candidate as the decision saw it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pick {
    pub id: u16,
    pub kind: CandKind,
    pub motive: Motive,
    pub target: SpeechTarget,
    /// What the cooldown between two lines counts it as (`tag`).
    pub tag: u8,
    pub urgency: u8,
    pub relevance: u8,
    pub cost: u8,
    /// The parts of its rule score.
    pub terms: Terms,
    /// The score the decision ranked it by: the rule score, plus the heads' points when they decide.
    pub acting: Fx,
    /// Seconds of cooldown of its sort, and how many of them were still to run.
    pub cooldown: u64,
    pub cooldown_left: u64,
    /// How often it was said lately, and whether saying it now would only repeat it.
    pub repeats: u8,
    pub blocked: bool,
}

/// One decision of one resident at one look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Decision {
    pub who: PersonId,
    pub at: GameTime,
    /// Seconds since the resident last spoke.
    pub silent_for: u64,
    pub fate: Fate,
    /// The candidate that decided the turn: the line said or scheduled, or the silence taken.
    pub winner: Pick,
    /// The best alternative that was not taken, and why not.
    pub rejected: Option<(Pick, Passed)>,
}

/// The last decisions of each resident that had something it could say. In no hash.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    by: BTreeMap<u32, VecDeque<Decision>>,
    total: u32,
}

impl Trace {
    /// Keeps a decision, the oldest of the resident's going when the list is full.
    pub(super) fn note(&mut self, d: Decision) {
        let list = self.by.entry(d.who.0).or_default();
        list.push_back(d);
        while list.len() > TRACE_KEEP {
            list.pop_front();
        }
        self.total = self.total.saturating_add(1);
    }

    /// The decisions of `who`, oldest first.
    pub fn of(&self, who: PersonId) -> impl Iterator<Item = &Decision> {
        self.by.get(&who.0).into_iter().flatten()
    }

    /// How many decisions were recorded, kept or not.
    pub fn total(&self) -> u32 {
        self.total
    }
}

impl Motives {
    /// What the residents' decisions were and why (B05B): for the metrics and the tests, never for the decision.
    pub fn trace(&self) -> &Trace {
        &self.trace
    }
}

/// What one turn saw, to build its decision from.
pub(super) struct Turn<'a> {
    pub who: PersonId,
    pub now: GameTime,
    pub silent_for: u64,
    pub cands: &'a [Candidate],
    pub states: &'a [ScoreState],
    pub acting: &'a [Fx],
    pub order: &'a [usize],
}

impl Turn<'_> {
    pub(super) fn pick(&self, i: usize) -> Pick {
        let (c, s) = (&self.cands[i], &self.states[i]);
        let cooldown = cooldown_of(c);
        Pick {
            id: c.id,
            kind: c.kind,
            motive: c.motive,
            target: c.target,
            tag: tag(c),
            urgency: c.urgency,
            relevance: c.relevance,
            cost: c.expected_cost,
            terms: terms(c, s),
            acting: self.acting[i],
            cooldown,
            cooldown_left: s.since_motive.map_or(0, |since| cooldown.saturating_sub(since)),
            repeats: s.repeats,
            blocked: s.blocked,
        }
    }

    /// The decision that ended in silence at candidate `won`. `passed` is the first line worth saying
    /// that was skipped on the way and why: a busy resident defers it, a refusal leaves it unsaid.
    pub(super) fn silent(&self, won: usize, passed: Option<(usize, Passed)>) -> Decision {
        let fate = match passed {
            Some((_, Passed::Busy)) => Fate::Deferred,
            Some((_, Passed::Refused)) => Fate::Unsaid,
            _ => Fate::Silence,
        };
        self.finish(fate, won, passed)
    }

    /// A line that went out.
    pub(super) fn said(&self, won: usize, passed: Option<(usize, Passed)>) -> Decision {
        self.finish(Fate::Said, won, passed)
    }

    /// A line handed to the scheduler.
    pub(super) fn scheduled(&self, won: usize, passed: Option<(usize, Passed)>) -> Decision {
        self.finish(Fate::Scheduled, won, passed)
    }

    /// The decision, with the best alternative that was not taken: the first line passed over, else
    /// the next in the ranking.
    fn finish(&self, fate: Fate, won: usize, passed: Option<(usize, Passed)>) -> Decision {
        let rejected = passed.or_else(|| self.order.iter().copied().find(|&j| j != won).map(|j| (j, Passed::Outscored)));
        Decision {
            who: self.who,
            at: self.now,
            silent_for: self.silent_for,
            fate,
            winner: self.pick(won),
            rejected: rejected.map(|(j, why)| (self.pick(j), why)),
        }
    }
}
