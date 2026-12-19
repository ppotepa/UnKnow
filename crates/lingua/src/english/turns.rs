//! A line as a turn of moves (docs/lingua.md section 22), built from the two readers that exist:
//! the local questions of `composition` and the analysis of `Engine`.
//!
//! The composition reader names each question of a line with its bytes, says whether it was asked
//! about ("I am asking if ...") and whether a "no" stood in front of it. The analysis reads the line
//! whole. A complete composition wins as it does in the town: its turns of the best rank are the
//! readings, and the analysis of the whole line is not asked to compete with them. Otherwise each
//! reading of the analysis is a turn of one direct move.
//!
//! Nothing here is tuned: a turn has the confidence of its least sure move, and two turns of the
//! same confidence stay two turns.

use std::cmp::Reverse;
use std::ops::Range;

use super::{adapt, composition, Engine, LanguageContext, LanguageEngine, Reading};
use crate::mcl::{legend, Concept, Ent, Message, Node, NodeId};
use crate::plan::turn::{Bond, Link, Move, Open, Scope, Slot, Turn, TurnReadings, MAX_MOVES, MAX_TURNS};
use crate::plan::{Gap, Readings};

/// The words that mean nothing but "the earlier reading was wrong": a move of its own, which the
/// restated question is linked to.
fn denial() -> Option<Message> {
    Message::parse("mcl1 Deny sp:speaker ad:addressee c:Sure s:None | n0 En unknown").ok()
}

/// Whether a description is left open on purpose: a thing or a person with nothing said of it, or a
/// plural with no number ("apples", "things").
fn indefinite(concept: Concept, qualities: &[Concept]) -> bool {
    let plural = legend::concept("Plural");
    let only_plural = !qualities.is_empty() && qualities.iter().all(|q| Some(*q) == plural);
    only_plural || (qualities.is_empty() && matches!(legend::name_of(concept), "Thing" | "Person"))
}

/// The roles of the events of a message that the line leaves open, and why.
///
/// `source` is the move's bytes; an unknown word inside them is where an unknown role stands. A
/// needed role with nothing said is missing; the others that hold no entity are unknown.
fn slots_of(message: &Message, source: &Range<usize>, unknown: &[Range<usize>]) -> Vec<Slot> {
    let mut out = Vec::new();
    for (i, node) in message.nodes.iter().enumerate() {
        let Node::Ev { concept, roles, .. } = node else { continue };
        let event = NodeId(i as u8);
        let signature = legend::signature(*concept);
        for (role, child) in roles {
            let Some(Node::En(ent)) = message.nodes.get(child.0 as usize) else { continue };
            let needed = signature.needs.iter().any(|alternatives| alternatives.contains(role));
            let word = unknown.iter().find(|u| u.start >= source.start && u.end <= source.end).cloned();
            let (open, at) = match ent {
                Ent::Asked => (Open::Asked, source.end..source.end),
                Ent::Unknown => match word {
                    Some(word) => (Open::Unknown, word),
                    None if needed => (Open::Missing, source.end..source.end),
                    None => (Open::Unknown, source.end..source.end),
                },
                Ent::Desc { concept, count: None, qualities, of: None, given: false } if indefinite(*concept, qualities) => {
                    (Open::Indefinite, source.end..source.end)
                }
                _ => continue,
            };
            out.push(Slot { event, role: *role, open, source: at });
        }
    }
    out
}

/// A move of a reading, or the gap it leaves when its meaning cannot be said as a valid message.
fn move_of(reading: &Reading, source: Range<usize>, scope: Scope) -> Result<Move, Gap> {
    let (meaning, loss) = adapt::reading_to_mcl(reading);
    if !loss.0.is_empty() || meaning.validate().is_err() {
        return Err(Gap::Conversion(source));
    }
    let slots = slots_of(&meaning, &source, &[]);
    Ok(Move { source, scope, meaning, slots })
}

/// The turn a composed turn of the line stands for, or the span of the question that could not be read.
fn composed_turn(turn: &composition::Turn, text: &str, settings: &LanguageContext) -> Result<Turn, Gap> {
    let mut moves: Vec<Move> = Vec::new();
    let mut links: Vec<Link> = Vec::new();
    let mut confidence = 100u8;
    let first_question = usize::from(turn.denies);
    if let Some(range) = turn.denial() {
        if let Some(meaning) = denial() {
            moves.push(Move { source: range, scope: Scope::Direct, meaning, slots: Vec::new() });
        }
    }
    let scope = if turn.is_embedded() { Scope::Asked } else { Scope::Direct };
    for question in &turn.questions {
        let source = question.span.0..question.span.1;
        let reading: Option<Reading> = match question.reading() {
            Some(reading) => Some(reading.clone()),
            None => question.surface(text).and_then(|line| Engine.analyze(line, settings).readings.into_iter().next()),
        };
        let Some(reading) = reading else { return Err(Gap::Conversion(source)) };
        confidence = confidence.min(reading.confidence);
        moves.push(move_of(&reading, source, scope)?);
    }
    if moves.len() > MAX_MOVES {
        return Err(Gap::Conversion(0..text.len()));
    }
    if turn.denies && moves.len() > first_question {
        // the restated question says again what the "no" turned down
        for to in first_question..moves.len() {
            links.push(Link { from: 0, to: to as u8, bond: Bond::Restates, explicit: true });
        }
    }
    for pair in (first_question..moves.len()).collect::<Vec<_>>().windows(2) {
        let (a, b) = (&moves[pair[0]], &moves[pair[1]]);
        let between = text.get(a.source.end..b.source.start).unwrap_or("").to_ascii_lowercase();
        let said = between.split(|c: char| !c.is_ascii_alphabetic()).any(|word| word == "and");
        links.push(Link { from: pair[0] as u8, to: pair[1] as u8, bond: Bond::And, explicit: said });
    }
    Ok(Turn { moves, links, confidence })
}

/// The turns of a line, from the composition when it is complete and from the analysis otherwise.
///
/// `flat` is what the analysis of the whole line gave, as the port reads it. The line is declined
/// only when neither reader covers it.
pub(super) fn read_turn(text: &str, settings: &LanguageContext, flat: Readings) -> TurnReadings {
    let mut gaps: Vec<Gap> = Vec::new();
    let mut truncated = false;
    let parses = composition::parses(text);
    let complete: Vec<&composition::Turn> = parses.iter().filter(|t| !t.is_incomplete()).collect();
    if parses.len() > complete.len() {
        truncated = true;
    }
    if let Some(best) = complete.iter().map(|t| t.rank()).min() {
        let mut turns: Vec<Turn> = Vec::new();
        for turn in complete.iter().filter(|t| t.rank() == best) {
            match composed_turn(turn, text, settings) {
                Ok(turn) => turns.push(turn),
                Err(gap) => {
                    if !gaps.contains(&gap) {
                        gaps.push(gap);
                    }
                }
            }
        }
        if !turns.is_empty() {
            turns.sort_by_key(|t| Reverse(t.confidence));
            if turns.len() > MAX_TURNS {
                turns.truncate(MAX_TURNS);
                truncated = true;
            }
            return TurnReadings { turns, gaps, declined: false, truncated };
        }
    }
    let unknown: Vec<Range<usize>> = flat.gaps.iter().filter_map(|g| match g {
        Gap::Unknown(range) => Some(range.clone()),
        _ => None,
    }).collect();
    let covered = !flat.candidates.is_empty() || !flat.gaps.is_empty();
    let mut turns: Vec<Turn> = flat.candidates.iter().map(|c| Turn {
        moves: vec![Move {
            source: c.source.clone(),
            scope: Scope::Direct,
            slots: slots_of(&c.meaning, &c.source, &unknown),
            meaning: c.meaning.clone(),
        }],
        links: Vec::new(),
        confidence: c.confidence,
    }).collect();
    turns.sort_by_key(|t| Reverse(t.confidence));
    if turns.len() > MAX_TURNS {
        turns.truncate(MAX_TURNS);
        truncated = true;
    }
    gaps.extend(flat.gaps);
    let declined = !covered && gaps.is_empty() && !truncated;
    TurnReadings { turns, gaps, declined, truncated }
}
