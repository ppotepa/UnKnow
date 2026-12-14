//! Comparing frames: covering, merging and contradicting.
//!
//! A frame covers another when the other says the same with equal or less
//! detail: the more exact frame covers its blurrings. They must have the same
//! verb and the same mode (a guess never covers a fact). A person covers any
//! kind, as the kind of a person is not known here.

use crate::frame::{Frame, Mode};

impl Frame {
    /// True when every role of `self` is at least as exact as that of `o`,
    /// with no regard to verb or mode.
    fn covers_content(&self, o: &Frame) -> bool {
        self.agent.covers(o.agent)
            && self.patient.covers(o.patient)
            && self.thing.covers(o.thing)
            && self.place.covers(o.place)
            && self.time.covers(o.time)
    }

    /// True when `o` says the same as this frame with equal or less detail,
    /// in the same mode.
    pub fn covers(&self, o: &Frame) -> bool {
        self.verb == o.verb && self.mode == o.mode && self.covers_content(o)
    }

    /// Two compatible fragments make one fuller frame, each role taking the
    /// more exact of the two. None when the verb or mode differs, when a role
    /// conflicts, or when the frames contradict.
    pub fn merge(&self, o: &Frame) -> Option<Frame> {
        if self.verb != o.verb || self.mode != o.mode || self.contradicts(o) {
            return None;
        }
        Some(Frame {
            verb: self.verb,
            agent: self.agent.merge(o.agent)?,
            patient: self.patient.merge(o.patient)?,
            thing: self.thing.merge(o.thing)?,
            place: self.place.merge(o.place)?,
            time: self.time.merge(o.time)?,
            mode: self.mode,
        })
    }

    /// True when the two cannot both be so. Only frames that assert can
    /// contradict (a wish, a guess or a question contradicts nothing), and
    /// only two cases do:
    ///
    /// - one is a fact and the other denies it: the fact is at least as exact
    ///   as the denial in every role ("not: a beast attacked P12" against
    ///   "a beast attacked P12 near place 4");
    /// - two facts of a verb with one agent (kill) name the same exact victim
    ///   and two different exact agents.
    pub fn contradicts(&self, o: &Frame) -> bool {
        if self.verb != o.verb {
            return false;
        }
        match (self.mode, o.mode) {
            (Mode::Fact, Mode::Not) => self.covers_content(o),
            (Mode::Not, Mode::Fact) => o.covers_content(self),
            (Mode::Fact, Mode::Fact) => self.rival_agents(o),
            _ => false,
        }
    }

    fn rival_agents(&self, o: &Frame) -> bool {
        self.verb.one_agent()
            && self.patient.is_exact()
            && self.patient == o.patient
            && self.agent.is_exact()
            && o.agent.is_exact()
            && self.agent != o.agent
    }
}
