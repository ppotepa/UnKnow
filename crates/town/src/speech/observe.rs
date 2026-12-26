//! The reader of turns beside the one that decides (packet P09, docs/lingua.md section 22).
//!
//! The dialogue lab compares the listener's graph reading with the analysis used for the reply.
//! The observer records the comparison without invoking the language port again.

use lingua::bridge::Tongue;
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

/// What is known of a limit the reader of turns hit. The reader keeps one mark for every kind of cut
/// (`TurnReadings::truncated`), so the cause (words, turns, depth) is not known here and is not guessed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Limit {
    /// The search ran to its end.
    None,
    /// The search stopped at a limit of some kind; the reader does not say which.
    Unspecified,
}

/// What the reader of turns made of one line for one listener. Read `moves` as the observer's, never as the
/// moves the listener acted on: `used` holds those, and `chosen` tells whether the two can be told apart.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Observed {
    pub verdict: Verdict,
    /// The moves of the first turn the reader listed, as messages in text form, in the order they were said. Empty
    /// when it listed none. With `tied > 1` the first of equals, not a decision.
    pub moves: Vec<String>,
    /// How many turns stand at the best confidence: 0 when none was read, 1 for a clear best, more for a tie.
    pub tied: usize,
    /// Whether the reader settled on one turn (a single best, nothing unread, the search complete): only then are
    /// `moves` the turn that stands.
    pub chosen: bool,
    /// Whether, and how, the search was cut short.
    pub limit: Limit,
    /// The messages of the reading used for the reply, in text form and in order; `None` when it has no whole
    /// message (nothing used, or some of its words are lost in the telling).
    pub used: Option<Vec<String>>,
}

/// Best alternatives from the listener read, with actual move spans.
pub(super) fn alternatives(read: &TurnReadings) -> Vec<String> {
    let Some(best) = read.turns.first() else { return Vec::new() };
    read.turns.iter().take_while(|turn| turn.confidence == best.confidence).take(16).enumerate()
        .map(|(index, turn)| {
            let moves: Vec<_> = turn.moves.iter().map(|m| {
                format!("{}..{} {}", m.source.start, m.source.end, m.meaning.spell())
            }).collect();
            format!("{index} confidence={} {}", turn.confidence, moves.join(" || "))
        }).collect()
}

pub(super) fn observe(tongue: &dyn Tongue, read: &TurnReadings, used: &Analysis) -> Observed {
    let moves = read.turns.first().map(|t| t.moves.iter().map(|m| m.meaning.spell()).collect()).unwrap_or_default();
    let sentences = if used.sentences.is_empty() {
        &used.readings[..used.readings.len().min(1)]
    } else {
        &used.sentences[..]
    };
    let messages: Option<Vec<_>> = sentences.iter().map(|r| {
        let (message, lost) = tongue.heard(r);
        lost.0.is_empty().then_some(message)
    }).collect();
    describe(read, moves, messages.as_deref())
}

/// The facts of one comparison, from what the reader listed and the messages the reply used.
fn describe(read: &TurnReadings, moves: Vec<String>, used: Option<&[Message]>) -> Observed {
    let tied = read.turns.first().map_or(0, |best| read.turns.iter().take_while(|t| t.confidence == best.confidence).count());
    Observed {
        verdict: verdict(read, used),
        moves,
        tied,
        chosen: read.only().is_some(),
        limit: if read.truncated { Limit::Unspecified } else { Limit::None },
        used: used.map(|m| m.iter().map(Message::spell).collect()),
    }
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
            Move::plain(i..i+1, Scope::Direct, meaning, Vec::new())).collect();
        let mut read = TurnReadings { turns: vec![Turn { moves, links: Vec::new(), confidence: 90 }], ..Default::default() };
        assert_eq!(verdict(&read, Some(&[first, last.clone()])), Verdict::Same);
        assert_eq!(verdict(&read, Some(&[last.clone(), last.clone()])), Verdict::Differs);
        assert_eq!(verdict(&read, Some(&[last])), Verdict::Differs);
        assert_eq!(verdict(&read, None), Verdict::Unobserved);
        read.truncated = true;
        assert_eq!(verdict(&read, None), Verdict::Several);
    }

    fn turn_of(m: &Message, confidence: u8) -> Turn {
        Turn { moves: vec![Move::plain(0..1, Scope::Direct, m.clone(), Vec::new())], links: Vec::new(), confidence }
    }

    /// The facts the /why view needs without asking the language again: the observer's moves apart from the used
    /// ones, a tie, a cut-short search and no reading at all.
    #[test]
    fn the_observation_keeps_its_moves_apart_from_the_used_ones_and_says_when_it_cannot_choose() {
        let a = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing").unwrap();
        let mut b = a.clone();
        b.act = lingua::mcl::Act::Assert;
        let spelled = |m: &Message| vec![m.spell()];
        // One clear turn: chosen, its moves are the observer's, and the used ones are stated beside them.
        let one = TurnReadings { turns: vec![turn_of(&a, 90)], ..Default::default() };
        let seen = describe(&one, spelled(&a), Some(&[b.clone()]));
        assert_eq!((seen.tied, seen.chosen, seen.limit, seen.verdict), (1, true, Limit::None, Verdict::Differs));
        assert_eq!((seen.moves, seen.used), (spelled(&a), Some(spelled(&b))));
        // A tie: both turns stand, nothing is chosen, and the first listed is only the first.
        let tie = TurnReadings { turns: vec![turn_of(&a, 80), turn_of(&b, 80), turn_of(&b, 40)], ..Default::default() };
        let seen = describe(&tie, spelled(&a), None);
        assert_eq!((seen.tied, seen.chosen, seen.verdict, seen.used), (2, false, Verdict::Several, None));
        // A search cut short: the cause is not known and is not made up.
        let cut = TurnReadings { turns: vec![turn_of(&a, 90)], truncated: true, ..Default::default() };
        let seen = describe(&cut, spelled(&a), Some(&[a.clone()]));
        assert_eq!((seen.limit, seen.chosen, seen.verdict), (Limit::Unspecified, false, Verdict::Several));
        // No turn read at all: no moves, no tie, no choice.
        let none = describe(&TurnReadings::default(), Vec::new(), Some(&[a.clone()]));
        assert_eq!((none.tied, none.chosen, none.verdict, none.moves.len()), (0, false, Verdict::Gap, 0));
    }
}
