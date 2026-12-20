//! The reader of turns beside the one that decides (packet P09, docs/lingua.md section 22).
//!
//! The dialogue lab compares the listener's graph reading with the analysis used for the reply.
//! The observer records the comparison without invoking the language port again.

use lingua::mcl::Message;
use lingua::plan::TurnReadings;

use lingua::plan::turn::Scope;
use super::Analysis;

/// How the reading of turns stands to the reading that was used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// All comparable moves agree in order.
    Same,
    /// A projection lacks the evidence needed to establish agreement.
    Unobserved,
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
            Self::Unobserved => "unobserved",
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

pub(super) fn observe(read: &TurnReadings, used: &Analysis) -> Observed {
    let moves = read.turns.first().map(|t| t.moves.iter().map(|m| m.meaning.spell()).collect()).unwrap_or_default();
    let sentences = if used.sentences.is_empty() {
        &used.readings[..used.readings.len().min(1)]
    } else {
        &used.sentences[..]
    };
    let messages: Option<Vec<_>> = sentences.iter().map(|r| {
        let (message, lost) = lingua::english::speech::heard(r);
        lost.0.is_empty().then_some(message)
    }).collect();
    Observed { verdict: verdict(read, messages.as_deref()), moves }
}

fn verdict(read: &TurnReadings, used: Option<&[Message]>) -> Verdict {
    if read.truncated { return Verdict::Several; }
    if read.declined { return Verdict::Declined; }
    if !read.gaps.is_empty() || read.turns.is_empty() { return Verdict::Gap; }
    let Some(turn) = read.only() else { return Verdict::Several };
    let Some(used) = used.filter(|s| !s.is_empty()) else { return Verdict::Unobserved };
    if turn.moves.len() != used.len() || turn.moves.iter().zip(used).any(|(m, u)| m.meaning.canonical() != u.canonical()) {
        return Verdict::Differs;
    }
    // A flat sequence of messages cannot confirm a binding, scope or link.
    if !turn.links.is_empty() || turn.moves.iter().any(|m| !m.slots.is_empty() || m.scope != Scope::Direct) {
        return Verdict::Unobserved;
    }
    Verdict::Same
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::plan::turn::{Move, Turn};

    #[test]
    fn unchanged_last_move_cannot_hide_a_changed_first_move() {
        let first = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing").unwrap();
        let mut last = first.clone();
        last.act = lingua::mcl::Act::Assert;
        let moves = [first.clone(), last.clone()].into_iter().enumerate().map(|(i, meaning)|
            Move { source: i..i+1, meaning, slots: Vec::new(), scope: Scope::Direct }).collect();
        let mut read = TurnReadings { turns: vec![Turn { moves, links: Vec::new(), confidence: 90 }], ..Default::default() };
        assert_eq!(verdict(&read, Some(&[first, last.clone()])), Verdict::Same);
        assert_eq!(verdict(&read, Some(&[last.clone(), last.clone()])), Verdict::Differs);
        assert_eq!(verdict(&read, Some(&[last])), Verdict::Differs);
        assert_eq!(verdict(&read, None), Verdict::Unobserved);
        read.truncated = true;
        assert_eq!(verdict(&read, None), Verdict::Several);
    }
}
