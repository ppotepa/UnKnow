//! Contracts of organic speech (docs/organic-speech-implementation.md, packet C0).
//!
//! Organic speech is off by default (`--speech old`): with `Old` the town behaves and hashes
//! exactly as before. With `Organic`, every line goes through one emission path, and each
//! listener receives only what it perceived. The types below are the shared vocabulary of the
//! packets that build it; their full contracts are in docs/organic-speech-contracts.md.

use kernel::{GameTime, PersonId, PlaceId, Unit};
use world::Pos;

use crate::motive::Motive;
use crate::speech::Volume;

/// Which speech system runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpeechMode {
    /// The speech of before: legacy talk paths, template voices. Hashes unchanged.
    #[default]
    Old,
    /// One emission path, perceived delivery, motivated speech.
    Organic,
}

impl SpeechMode {
    /// Reads `old` or `organic`.
    pub fn parse(word: &str) -> Option<SpeechMode> {
        match word {
            "old" => Some(SpeechMode::Old),
            "organic" => Some(SpeechMode::Organic),
            _ => None,
        }
    }

    /// The word for the mode.
    pub fn word(self) -> &'static str {
        match self {
            SpeechMode::Old => "old",
            SpeechMode::Organic => "organic",
        }
    }
}

/// One emitted utterance; every view of it (bubble, transcript, journal) carries the same id.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct SpeechId(pub u64);

/// Who a line is for, as the speaker means it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpeechTarget {
    /// Nobody in particular.
    Open,
    Person(PersonId),
    /// A conversation as a whole.
    Group(u32),
    /// Said to oneself.
    SelfTalk,
}

/// Where a line was said: the tile, and the room when indoors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpeechPlace {
    pub tile: Pos,
    pub room: Option<PlaceId>,
}

/// The longest surface an emission keeps, in characters.
pub const SURFACE_MAX: usize = 240;

/// One utterance emitted at its start; one per `SpeechId`, whoever listens.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SpeechEmission {
    pub id: SpeechId,
    pub speaker: PersonId,
    pub target: SpeechTarget,
    pub at: GameTime,
    pub place: SpeechPlace,
    /// The words as said (bounded).
    pub surface: String,
    pub volume: Volume,
    /// Seconds the line takes to say; it only affects turn-taking.
    pub duration: u32,
    /// Why the line was said; a listener never receives it. `None` for a visitor's line.
    pub motive: Option<Motive>,
}

/// Who the listener took the speaker to be.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PerceivedSpeaker {
    Known(PersonId),
    /// Seen, not known: a description.
    Seen(String),
    Unseen,
}

/// Whom the listener took the line to be for.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum PerceivedAddress {
    ToMe,
    ToOther(PerceivedSpeaker),
    Open,
    Unknown,
}

/// What one listener perceived of one emission; the only thing a listener receives.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HeardSpeech {
    pub speech: SpeechId,
    pub listener: PersonId,
    pub at: GameTime,
    pub perceived_speaker: PerceivedSpeaker,
    pub perceived_address: PerceivedAddress,
    /// The words heard; each lost word is "...", never another word.
    pub perceived_surface: String,
    pub clarity: Unit,
    /// How it was said (observable only).
    pub tone: Volume,
}

#[cfg(test)]
mod tests {
    use super::SpeechMode;

    #[test]
    fn the_mode_reads_and_writes_its_word() {
        for m in [SpeechMode::Old, SpeechMode::Organic] {
            assert_eq!(SpeechMode::parse(m.word()), Some(m));
        }
        assert_eq!(SpeechMode::parse("new"), None);
        assert_eq!(SpeechMode::default(), SpeechMode::Old);
    }
}
