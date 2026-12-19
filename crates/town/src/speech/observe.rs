//! The reader of turns beside the one that decides (packet P09, docs/lingua.md section 22).
//!
//! In the dialogue lab each line of the visitor is read a second time, as a turn of moves, and the trace says
//! whether both readers took it the same way. Nothing here is used for an answer: it reads the words that
//! reached the listener, draws no chance and writes only into the trace.

use lingua::mcl::{Context, Message};
use lingua::plan::{LanguagePort, TurnReadings};

use super::interpret;
use super::Analysis;

/// How the reading of turns stands to the reading that was used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// One turn, and its last move means what was used.
    Same,
    /// One turn, with another meaning.
    Differs,
    /// Several turns stand side by side, or the search was cut short.
    Several,
    /// A part of the line was left unread.
    Gap,
    /// The reader of turns does not cover lines of this kind.
    Declined,
}

impl Verdict {
    pub fn name(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Differs => "differs",
            Self::Several => "several",
            Self::Gap => "gap",
            Self::Declined => "declined",
        }
    }
}

/// What the reader of turns made of one line for one listener.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Observed {
    pub verdict: Verdict,
    /// The moves of the best turn, as messages in text form, in the order they were said.
    pub moves: Vec<String>,
}

pub(super) fn observe(language: &dyn LanguagePort, text: &str, used: &Analysis) -> Observed {
    let read = language.read_turn(text, &Context::default());
    let moves = read.turns.first().map(|t| t.moves.iter().map(|m| m.meaning.spell()).collect()).unwrap_or_default();
    Observed { verdict: verdict(&read, interpret::message(used).as_ref()), moves }
}

fn verdict(read: &TurnReadings, used: Option<&Message>) -> Verdict {
    if read.declined {
        return Verdict::Declined;
    }
    if !read.gaps.is_empty() || read.turns.is_empty() {
        return Verdict::Gap;
    }
    let Some(turn) = read.only() else { return Verdict::Several };
    // The reading in use is of the last question; what stood before it is in the trace as `earlier`.
    let last = turn.moves.last().map(|m| m.meaning.canonical());
    if last.is_some() && last == used.map(Message::canonical) { Verdict::Same } else { Verdict::Differs }
}
