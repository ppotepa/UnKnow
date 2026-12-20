//! The English analysis as an explicit compatibility adapter (packet L06, stage 2).
//!
//! The neutral port no longer builds an English [`Analysis`] by itself: whoever still needs one asks
//! here, by name. [`hints_of`] projects an analysis onto the neutral hints of the port.

use super::port::role;
use super::{Analysis, Engine, LanguageContext, LanguageEngine};
use crate::plan::{Attachment, ListenerHints, ListenerReading, Standing};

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

/// Keeps an analysis beside a reading, for the consumer that still wants it (the English adapter does).
pub fn attach(analysis: Analysis) -> Attachment {
    Attachment::of(analysis)
}

/// The analysis the English adapter kept in a reading, if the reading came from it.
pub fn analysis_in(reading: &ListenerReading) -> Option<&Analysis> {
    reading.attached.get()
}

/// The English analysis a consumer works with for one reading: the adapter's own when it kept one, an analysis made
/// now when the adapter passed the line on (another reader may be asked, and is asked once), and none at all (an
/// empty analysis) when the adapter refused the line: no English reading hides behind an explicit refusal.
pub fn analysis_for(reading: &ListenerReading, text: &str, listener: &LanguageContext) -> Analysis {
    match (analysis_in(reading), reading.standing()) {
        (Some(kept), _) => kept.clone(),
        (None, Standing::PassedOn) => analysis_of(text, listener),
        (None, _) => Analysis::default(),
    }
}
