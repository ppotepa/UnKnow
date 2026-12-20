//! The English analysis as an explicit compatibility adapter (packet L06, stage 2).
//!
//! The neutral port no longer builds an English [`Analysis`] by itself: whoever still needs one asks
//! here, by name. [`hints_of`] projects an analysis onto the neutral hints of the port.

use super::port::role;
use super::{Analysis, Engine, LanguageContext, LanguageEngine};
use crate::plan::ListenerHints;

/// The older English analysis of a line for one listener.
pub fn analysis_of(text: &str, listener: &LanguageContext) -> Analysis {
    Engine.analyze(text, listener)
}

/// What is unclear in an analysis, in neutral terms.
pub fn hints_of(analysis: &Analysis) -> ListenerHints {
    ListenerHints {
        unknown: analysis.unknown.iter().map(|&(start, end)| start..end).collect(),
        class_only: analysis.class_only.iter().map(|&(start, end)| start..end).collect(),
        missing: analysis.missing.iter().copied().map(role).collect(),
    }
}
