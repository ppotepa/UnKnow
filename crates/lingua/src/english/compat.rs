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
        partial: None,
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

/// The English analysis a consumer works with for one reading. The standing of the reading decides first, whatever is
/// attached:
/// * refused: no English reading hides behind an explicit refusal. What stays of an attached analysis is what is unclear
///   about the line (unknown words, words known by class, missing roles, unsupported syntax, an ambiguous reference),
///   for the repair question; its readings, sentences, alternatives and sequence, which could authorize an action or
///   seed what the listener knows, are gone. Nothing attached: an empty analysis. No other reader is asked;
/// * passed on: the adapter's own analysis when it kept one, else one made now, once;
/// * read: the adapter's own analysis when it kept one, else an empty one.
pub fn analysis_for(reading: &ListenerReading, text: &str, listener: &LanguageContext) -> Analysis {
    match (reading.standing(), analysis_in(reading)) {
        (Standing::Refused, kept) => kept.map(repair_hints_only).unwrap_or_default(),
        (_, Some(kept)) => kept.clone(),
        (Standing::PassedOn, None) => analysis_of(text, listener),
        (Standing::Read, None) => Analysis::default(),
    }
}

/// Whether the reading is an explicit refusal of the adapter: the one answer no later reader may revive.
pub fn refused(reading: &ListenerReading) -> bool {
    reading.standing() == Standing::Refused
}

/// What an analysis says is unclear, without a single candidate meaning.
fn repair_hints_only(analysis: &Analysis) -> Analysis {
    Analysis {
        unknown: analysis.unknown.clone(),
        class_only: analysis.class_only.clone(),
        missing: analysis.missing.clone(),
        unsupported: analysis.unsupported,
        ambiguous_ref: analysis.ambiguous_ref,
        ..Analysis::default()
    }
}
