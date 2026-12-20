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

/// What the adapter did with a line, as far as another reader may be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The adapter gave at least one turn.
    Read,
    /// The adapter covers the line and gave no turn: a gap, or a search cut short, is its answer. No other reader
    /// is asked in its place.
    Refused,
    /// The adapter does not cover this kind of line at all (no turn, no gap): another reader may be asked.
    PassedOn,
}

/// What an adapter keeps beside its reading for its own consumers (the English adapter keeps its `Analysis`).
/// It is no part of what a reading is: two readings are equal whatever they carry, and nothing neutral looks inside.
#[derive(Clone, Default)]
pub struct Attachment(Option<std::rc::Rc<dyn std::any::Any>>);

impl Attachment {
    pub fn of<T: std::any::Any>(value: T) -> Self {
        Self(Some(std::rc::Rc::new(value)))
    }

    /// The attached value, when there is one of type `T`.
    pub fn get<T: std::any::Any>(&self) -> Option<&T> {
        self.0.as_deref()?.downcast_ref()
    }
}

impl std::fmt::Debug for Attachment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Attachment(..)" } else { "Attachment(none)" })
    }
}

impl PartialEq for Attachment {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Attachment {}

/// A line read for one listener: the graph of the adapter and the hints about what is unclear.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerReading {
    pub turns: TurnReadings,
    pub hints: ListenerHints,
    /// The adapter's own working, for its consumers; empty for an adapter that keeps none.
    pub attached: Attachment,
}

impl ListenerReading {
    /// Whether the adapter read the line, refused it, or passed it on.
    pub fn standing(&self) -> Standing {
        if !self.turns.turns.is_empty() {
            Standing::Read
        } else if !self.turns.gaps.is_empty() || self.turns.truncated {
            Standing::Refused
        } else {
            Standing::PassedOn
        }
    }
}
