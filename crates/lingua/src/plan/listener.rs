//! What a listener's reading of a line gives besides the turn graph (packet L06, stage 2).
//!
//! [`ListenerReading`] is the neutral replacement for the pair `(TurnReadings, english::Analysis)` that
//! `LanguagePort::read_listener` still hands over. The hints name only what is unclear about the line, in
//! neutral terms (spans of the text and MCL roles); no language's own syntax crosses the port.

use super::TurnReadings;
use crate::mcl::Role;
use std::ops::Range;

/// What is unclear about a line for one listener: the notions the town needs to ask about it, with no
/// reading attached.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerHints {
    /// Spans of words the listener does not understand.
    pub unknown: Vec<Range<usize>>,
    /// Spans of words known only by their class, so that no reply commits to what rests on them.
    pub class_only: Vec<Range<usize>>,
    /// Roles the best reading needs and does not have.
    pub missing: Vec<Role>,
}

impl ListenerHints {
    pub fn is_empty(&self) -> bool {
        self.unknown.is_empty() && self.class_only.is_empty() && self.missing.is_empty()
    }
}

/// A line read for one listener: the graph of the adapter and the hints about what is unclear.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerReading {
    pub turns: TurnReadings,
    pub hints: ListenerHints,
}
