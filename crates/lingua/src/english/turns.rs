//! A line as a turn of moves (docs/lingua.md section 22), built from the readers that exist: the
//! local questions of `composition` and the sequence of messages the analysis of `Engine` holds.
//!
//! A line is cut into sentences, in order. Each sentence is read by the composition when it is a
//! complete composition, and otherwise by the messages of the analysis that stand in it; either way
//! its moves keep the bytes they came from. A sentence nobody reads leaves a [`Gap`] over its range
//! and takes nothing away from the others. A complete composition of the whole line wins as it does
//! in the town: its turns of the best rank are the readings.
//!
//! Nothing is tuned: a turn has the confidence of its least sure move, and two turns of the same
//! confidence stay two turns.

use std::cmp::Reverse;
use std::ops::Range;

use super::graph;
use super::{adapt, attach, composition, lexicon, questions, sequence, Analysis, Arg, Concept as EConcept, Det, Engine, LanguageContext, LanguageEngine, Reading};
use crate::mcl::{legend, Act, Concept, Ent, Message, Node, NodeId, Op, Source};
use crate::plan::turn::{Bond, Link, BEFORE, Move, Open, Scope, Slot, Turn, TurnReadings, MAX_MOVES, MAX_TURNS};
use crate::plan::Gap;

/// One way to take one sentence, or a whole line: its moves, the links between them by their places
/// in `moves`, and the confidence of the least sure of them.
#[derive(Clone, Debug)]
struct Part {
    moves: Vec<Move>,
    links: Vec<Link>,
    confidence: u8,
}

impl Part {
    fn empty() -> Part {
        Part { moves: Vec::new(), links: Vec::new(), confidence: 100 }
    }

    /// This part, then the other, in the order said.
    fn then(&self, other: &Part) -> Part {
        let base = self.moves.len() as u8;
        let mut links = self.links.clone();
        // a link from what was said before runs from the last move said, once there is one
        let before = if base == 0 { BEFORE } else { base - 1 };
        links.extend(other.links.iter().map(|l| Link { from: if l.from == BEFORE { before } else { l.from + base }, to: l.to + base, ..*l }));
        let mut moves = self.moves.clone();
        moves.extend(other.moves.iter().cloned());
        Part { moves, links, confidence: self.confidence.min(other.confidence) }
    }

    fn turn(self) -> Turn {
        Turn { moves: self.moves, links: self.links, confidence: self.confidence }
    }
}

/// The words that join one clause to another, and what each says. The word introduces the clause
/// after it, and a link runs from the clause it hangs on to the clause it introduces: "A because B"
/// and "because B, A" are both a link from A to B. Of a link `before` and `after` the clause it runs
/// from is the one that comes before or after the other.
const CONNECTIVES: [(&str, Bond); 12] = [
    ("and", Bond::And),
    ("or", Bond::Or),
    ("but", Bond::But),
    ("because", Bond::Because),
    ("so", Bond::SoThat),
    ("if", Bond::If),
    ("unless", Bond::Unless),
    ("before", Bond::Before),
    ("after", Bond::After),
    ("while", Bond::While),
    ("although", Bond::Although),
    ("though", Bond::Although),
];

/// The bond a word of this text says, the first one there is.
fn bond_in(text: &str) -> Option<Bond> {
    text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).find_map(|w| {
        let w = w.to_ascii_lowercase();
        CONNECTIVES.iter().find(|(word, _)| *word == w).map(|(_, bond)| *bond)
    })
}

/// A bond that makes its clauses a supposition: neither is said as so.
fn supposes(bond: Bond) -> bool {
    matches!(bond, Bond::If | Bond::Unless)
}

/// A bond whose word opens a clause that may stand first: "If you sell it, I will buy it."
fn depends(bond: Bond) -> bool {
    matches!(bond, Bond::Because | Bond::If | Bond::Unless | Bond::Before | Bond::After | Bond::While | Bond::Although)
}

/// The stricter of two scopes: the later in the order of `Scope`, which is the farther from being said for itself.
fn stricter(a: Scope, b: Scope) -> Scope {
    a.max(b)
}

/// Links between the moves of the clauses of one sentence, by the word that says so.
///
/// The word between two clauses introduces the second, or, when a word of dependence stands before
/// the first, introduces the first, which then hangs on the second.
fn link_clauses(text: &str, span: (usize, usize), indices: &[usize], messages: &[sequence::Message], places: &[Option<usize>], part: &mut Part) {
    let push = |part: &mut Part, from: usize, to: usize, bond: Bond| {
        if supposes(bond) {
            for at in [from, to] {
                part.moves[at].scope = stricter(part.moves[at].scope, Scope::Supposed);
            }
        }
        part.links.push(Link { from: from as u8, to: to as u8, bond, explicit: true });
    };
    if indices.len() >= 2 {
        let first = &messages[indices[0]];
        let lead = text.get(span.0..first.span.0).unwrap_or("");
        if let (Some(bond), Some(a), Some(b)) = (bond_in(lead).filter(|b| depends(*b)), places[0], places[1]) {
            push(part, b, a, bond);
        }
    }
    for k in 1..indices.len() {
        let (before, after) = (&messages[indices[k - 1]], &messages[indices[k]]);
        let between = text.get(before.span.1..after.span.0).unwrap_or("");
        if let (Some(bond), Some(a), Some(b)) = (bond_in(between), places[k - 1], places[k]) {
            push(part, a, b, bond);
        }
    }
}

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
fn slots_of(message: &Message, source: &Range<usize>, unknown: &[Range<usize>], pronouns: &[Range<usize>]) -> Vec<Slot> {
    let mut out = Vec::new();
    let mut used = 0usize;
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
                // a pronoun the line leaves for the listener to settle (see `unsettle`)
                Ent::Desc { concept, count: None, qualities, of: None, given: true }
                    if qualities.is_empty() && matches!(legend::name_of(*concept), "Thing" | "Person") =>
                {
                    used += 1;
                    (Open::Anaphor, pronouns.get(used - 1).cloned().unwrap_or(source.end..source.end))
                }
                _ => continue,
            };
            out.push(Slot { event, role: *role, open, source: at });
        }
    }
    out
}

/// Under what a message says what it says: what `Scope::of` finds in its operators, and besides what
/// it tells by its source (heard from someone) and a wish of the speaker's own, which is no deed.
fn scope_of(message: &Message) -> Scope {
    let mut scope = Scope::of(message);
    if matches!(message.source, Source::Told(_)) {
        scope = stricter(scope, Scope::Reported);
    }
    if message.nodes.iter().any(|n| matches!(n, Node::Op { op: Op::Wishes, .. })) {
        scope = stricter(scope, Scope::Supposed);
    }
    scope
}

/// The words that open a question by inversion or by a question word.
const QUESTION_HEADS: [&str; 22] = [
    "shall", "should", "can", "could", "will", "would", "may", "might", "do", "does", "did", "is", "are", "was", "were",
    "what", "where", "when", "who", "how", "why", "which",
];

/// Whether the words are a question: they end in a question mark, or open with an inverted verb or a question word.
fn asks(words: &str) -> bool {
    let words = words.trim();
    words.ends_with('?')
        || words
            .split(|c: char| !c.is_alphabetic() && c != '\'')
            .find(|w| !w.is_empty())
            .is_some_and(|w| QUESTION_HEADS.contains(&w.to_ascii_lowercase().as_str()))
}

/// The words that stand for something said or seen before: "it", "he", "she" and their other cases.
const PRONOUNS: [&str; 5] = ["it", "he", "she", "him", "her"];

/// The reading with each pronoun of one thing or person put as "the thing" or "the person" the
/// hearer knows, with no number and no name: it points at something and does not say what. Which one
/// is for the listener to settle, never for the reader, not even when only one thing was named.
fn unsettle(reading: &Reading) -> Reading {
    let mut reading = reading.clone();
    if let Some(content) = reading.utt.content.as_mut() {
        unsettle_content(content);
    }
    reading
}

fn unsettle_content(content: &mut super::Content) {
    for arg in [&mut content.agent, &mut content.patient, &mut content.thing, &mut content.owner, &mut content.place] {
        let concept = match arg {
            Arg::Third(2) => EConcept::Thing,
            Arg::Third(0 | 1) => EConcept::Person,
            _ => continue,
        };
        *arg = Arg::Thing { concept, det: Det::The, referent: None };
    }
    if let Some(link) = &mut content.link {
        for other in &mut link.others {
            unsettle_content(other);
        }
    }
}

/// A move of a reading, or the gap it leaves when its meaning cannot be said as a valid message.
/// Its scope is the stricter of the one given and the one its own message says. `words` is the text
/// of the move, which starts where `source` starts: a pronoun in it is an open role with its range.
fn move_of(reading: &Reading, source: Range<usize>, scope: Scope, unknown: &[Range<usize>], words: &str) -> Result<Move, Gap> {
    let (mut moves, gaps) = moves_of(reading, source.clone(), scope, unknown, words)?;
    if let Some(gap) = gaps.into_iter().next() {
        return Err(gap);
    }
    if moves.len() > 1 {
        return Err(Gap::AmbiguousReading(source));
    }
    Ok(moves.remove(0))
}

/// The moves a reading may be, the first the one to take, and the gaps its prepositions leave (see
/// `attach`). Never empty when it is not an error.
fn moves_of(reading: &Reading, source: Range<usize>, scope: Scope, unknown: &[Range<usize>], words: &str) -> Result<(Vec<Move>, Vec<Gap>), Gap> {
    let mut reading = unsettle(reading);
    let open = reading.utt.content.as_mut().is_some_and(|c| std::mem::take(&mut c.open_participant));
    let (meaning, loss) = adapt::reading_to_mcl(&reading);
    // A turn may retain an unresolved pronoun as an open slot. The ordinary adapter rejects that
    // same reading because it cannot commit an entity; the free adapter spells it as Unknown.
    let (meaning, loss) = if !loss.0.is_empty() && loss.0.iter().all(|lost| *lost == "pronoun") {
        adapt::reading_to_mcl_free(&reading)
    } else {
        (meaning, loss)
    };
    if !loss.0.is_empty() || meaning.validate().is_err() {
        return Err(Gap::Conversion(source));
    }
    let attached = attach::attach(&meaning, words, source.start);
    if open && !attached.gaps.iter().any(|g| matches!(g, Gap::AmbiguousReading(_))) {
        return Err(Gap::Unsupported(source));
    }
    let mut moves = Vec::with_capacity(attached.variants.len());
    for meaning in attached.variants {
        moves.push(move_in(meaning, &source, scope, unknown, words));
    }
    Ok((moves, attached.gaps))
}

/// The move of a message read from `words`.
fn move_in(meaning: Message, source: &Range<usize>, scope: Scope, unknown: &[Range<usize>], words: &str) -> Move {
    let mut scope = stricter(scope, scope_of(&meaning));
    // "Shall I sell you flour?" reads as an offer and is asked: only a statement of an offer is said as one
    if matches!(meaning.act, Act::Offer | Act::Propose | Act::Promise) && asks(words) {
        scope = stricter(scope, Scope::Asked);
    }
    let pronouns: Vec<Range<usize>> = sequence::words_of(words, source.start)
        .into_iter()
        .filter(|w| PRONOUNS.contains(&w.0.as_str()))
        .map(|w| w.1..w.2)
        .collect();
    let slots = slots_of(&meaning, source, unknown, &pronouns);
    Move { source: source.clone(), scope, meaning, slots }
}

fn add_gap(gaps: &mut Vec<Gap>, gap: Gap) {
    if !gaps.contains(&gap) {
        gaps.push(gap);
    }
}

fn shift(range: &Range<usize>, by: isize) -> Range<usize> {
    let at = |x: usize| (x as isize + by).max(0) as usize;
    at(range.start)..at(range.end)
}

/// A composed turn as a part, or the span of the question that could not be read. `text` is what the
/// composition read; the moves stand `by` bytes further on in the line.
fn composed_part(turn: &composition::Turn, text: &str, by: isize, settings: &LanguageContext) -> Result<Part, Gap> {
    let mut part = Part::empty();
    let first_question = usize::from(turn.denies);
    if let Some(range) = turn.denial() {
        if let Some(meaning) = denial() {
            part.moves.push(Move { source: shift(&range, by), scope: Scope::Direct, meaning, slots: Vec::new() });
        }
    }
    let scope = if turn.is_embedded() { Scope::Asked } else { Scope::Direct };
    for question in &turn.questions {
        let local = question.span.0..question.span.1;
        let source = shift(&local, by);
        let reading: Option<Reading> = match question.reading() {
            Some(reading) => Some(reading.clone()),
            None => question.surface(text).and_then(|line| Engine.analyze(line, settings).readings.into_iter().next()),
        };
        let Some(reading) = reading else { return Err(Gap::Conversion(source)) };
        part.confidence = part.confidence.min(reading.confidence);
        let words = text.get(local.clone()).unwrap_or("");
        part.moves.push(move_of(&reading, source, scope, &[], words)?);
    }
    if part.moves.len() > MAX_MOVES {
        return Err(Gap::Conversion(shift(&(0..text.len()), by)));
    }
    if turn.denies && part.moves.len() > first_question {
        // the restated question says again what the "no" turned down
        for to in first_question..part.moves.len() {
            part.links.push(Link { from: 0, to: to as u8, bond: Bond::Restates, explicit: true });
        }
    }
    for pair in (first_question..part.moves.len()).collect::<Vec<_>>().windows(2) {
        let (a, b) = (&part.moves[pair[0]], &part.moves[pair[1]]);
        let between = text.get(shift(&a.source, -by).end..shift(&b.source, -by).start).unwrap_or("").to_ascii_lowercase();
        let said = between.split(|c: char| !c.is_ascii_alphabetic()).any(|word| word == "and");
        part.links.push(Link { from: pair[0] as u8, to: pair[1] as u8, bond: Bond::And, explicit: said });
    }
    Ok(part)
}

/// The parts of a complete composition of `text`, of the best rank, which stands `by` bytes into the
/// line. Empty when the composition does not cover it.
fn composed_parts(text: &str, by: isize, settings: &LanguageContext, gaps: &mut Vec<Gap>, truncated: &mut bool) -> Vec<Part> {
    let parses = composition::parses(text);
    let complete: Vec<&composition::Turn> = parses.iter().filter(|t| !t.is_incomplete()).collect();
    if parses.len() > complete.len() {
        *truncated = true;
    }
    let Some(best) = complete.iter().map(|t| t.rank()).min() else { return Vec::new() };
    let mut parts = Vec::new();
    for turn in complete.iter().filter(|t| t.rank() == best) {
        match composed_part(turn, text, by, settings) {
            Ok(part) => parts.push(part),
            Err(gap) => add_gap(gaps, gap),
        }
    }
    parts
}

/// The messages of the analysis: those of its sequence, or its first reading as one message of the
/// whole line.
fn messages_of(analysis: &Analysis, text: &str) -> Vec<sequence::Message> {
    if !analysis.seq.messages.is_empty() {
        return analysis.seq.messages.clone();
    }
    vec![sequence::Message {
        span: (0, text.len()),
        reading: analysis.readings.first().cloned(),
        unknown: analysis.unknown.clone(),
        unsupported: analysis.unsupported.is_some(),
    }]
}

/// The moves of the messages of one sentence, in order, with what could not be read as gaps.
fn message_part(text: &str, indices: &[usize], messages: &[sequence::Message], gaps: &mut Vec<Gap>) -> (Part, Vec<Option<usize>>, Vec<(usize, Vec<Move>)>) {
    let mut part = Part::empty();
    // for a move that its prepositions leave two ways, the other ways
    let mut ties: Vec<(usize, Vec<Move>)> = Vec::new();
    // for each message of the sentence, the place of its move
    let mut places: Vec<Option<usize>> = Vec::new();
    for &i in indices {
        let m = &messages[i];
        let source = m.span.0..m.span.1;
        let unknown: Vec<Range<usize>> = m.unknown.iter().map(|&(a, b)| a..b).collect();
        for u in &unknown {
            add_gap(gaps, Gap::Unknown(u.clone()));
        }
        match &m.reading {
            Some(reading) => {
                if let Some((left, right)) = contrast_children(reading, text.get(source.clone()).unwrap_or("")) {
                    let local = text.get(source.clone()).unwrap_or("");
                    let at = sequence::words_of(local, 0)
                        .into_iter()
                        .find(|word| word.0 == "but")
                        .map(|word| word.1)
                        .expect("contrast checked");
                    let spans = [source.start..source.start + at, source.start + at + 3..source.end];
                    let mut children = Vec::with_capacity(2);
                    for (child, span) in [left, right].into_iter().zip(spans) {
                        if part.moves.len() + children.len() + 1 > MAX_MOVES as usize {
                            add_gap(gaps, Gap::Unsupported(source.clone()));
                            children.clear();
                            break;
                        }
                        let Some(child_text) = text.get(span.clone()) else {
                            add_gap(gaps, Gap::Conversion(span));
                            children.clear();
                            break;
                        };
                        let mut r = reading.clone();
                        r.utt.content = Some(child);
                        match moves_of(&r, span.clone(), Scope::Direct, &unknown, child_text) {
                            Ok((mut found, attached)) if found.len() == 1 => {
                                children.push(found.pop().expect("one move checked"));
                                for gap in attached { add_gap(gaps, gap); }
                            }
                            Ok((found, _)) => {
                                add_gap(gaps, if found.is_empty() { Gap::Conversion(span) } else { Gap::AmbiguousReading(span) });
                                children.clear();
                                break;
                            }
                            Err(gap) => {
                                add_gap(gaps, gap);
                                children.clear();
                                break;
                            }
                        }
                    }
                    if children.len() == 2 {
                        part.confidence = part.confidence.min(reading.confidence);
                        let base = part.moves.len() as u8;
                        part.moves.extend(children);
                        part.links.push(Link { from: base, to: base + 1, bond: Bond::But, explicit: true });
                        places.push(Some(base as usize));
                        continue;
                    }
                    places.push(None);
                    continue;
                }
                match moves_of(reading, source.clone(), Scope::Direct, &unknown, text.get(source.clone()).unwrap_or("")) {
                Ok((mut moves, attached)) => {
                    part.confidence = part.confidence.min(reading.confidence);
                    for gap in attached {
                        add_gap(gaps, gap);
                    }
                    places.push(Some(part.moves.len()));
                    let rest = moves.split_off(1);
                    if !rest.is_empty() {
                        ties.push((part.moves.len(), rest));
                    }
                    part.moves.extend(moves);
                }
                Err(gap) => {
                    add_gap(gaps, gap);
                    places.push(None);
                }
                }
            }
            None => places.push(None),
        }
        if m.unsupported || (m.reading.is_none() && unknown.is_empty()) {
            add_gap(gaps, Gap::Unsupported(source));
        }
    }
    (part, places, ties)
}

/// A contrast whose English reading stored the two clauses under its single `And` link.
/// Split it back into ordered turn moves only when the surface explicitly says "but".
fn contrast_children(reading: &Reading, words: &str) -> Option<(super::Content, super::Content)> {
    let c = reading.utt.content.as_ref()?;
    let link = c.link.as_ref()?;
    if link.op != Op::And || link.others.len() != 1 || !sequence::words_of(words, 0).iter().any(|word| word.0 == "but") {
        return None;
    }
    let mut first = c.clone();
    first.link = None;
    Some((first, link.others[0].clone()))
}

/// The words that report what somebody said or asked.
const SAYS: [&str; 6] = ["said", "says", "told", "tells", "asked", "asks"];
const OBJECTS: [&str; 6] = ["me", "us", "you", "him", "her", "them"];

/// Words in quotation marks: their byte ranges in the text (the marks left out), and the text with
/// everything inside the marks (and the marks) blanked, so that what stands outside can be read.
fn scan_quotes(text: &str) -> (Vec<Range<usize>>, String) {
    let mut ranges = Vec::new();
    let mut outside = String::with_capacity(text.len());
    let mut open: Option<usize> = None;
    for (i, c) in text.char_indices() {
        let mark = c == '"' || c == '\u{201c}' || c == '\u{201d}';
        match open {
            None if mark && c != '\u{201d}' => open = Some(i + c.len_utf8()),
            Some(start) if mark && c != '\u{201c}' => {
                ranges.push(start..i);
                open = None;
            }
            None => {
                outside.push(c);
                continue;
            }
            Some(_) => {}
        }
        outside.extend(std::iter::repeat(' ').take(c.len_utf8()));
    }
    if let Some(start) = open {
        ranges.push(start..text.len());
    }
    (ranges, outside)
}

/// A sentence with words in quotation marks: each quotation is a move of its own, said under
/// `Scope::Quoted` whatever it says. What stands outside the marks must be a word of saying; other
/// words are left as a gap, never dropped.
fn quoted_part(text: &str, span: (usize, usize), settings: &LanguageContext, gaps: &mut Vec<Gap>) -> Option<Part> {
    let (ranges, outside) = scan_quotes(&text[span.0..span.1]);
    if ranges.is_empty() {
        return None;
    }
    let mut part = Part::empty();
    for range in &ranges {
        let source = span.0 + range.start..span.0 + range.end;
        let inner = &text[source.clone()];
        if inner.trim().is_empty() {
            continue;
        }
        let analysis = Engine.analyze(inner, settings);
        let unknown: Vec<Range<usize>> = analysis.unknown.iter().map(|&(a, b)| source.start + a..source.start + b).collect();
        match analysis.readings.first() {
            Some(reading) => match move_of(reading, source.clone(), Scope::Quoted, &unknown, inner) {
                Ok(mv) => {
                    part.confidence = part.confidence.min(reading.confidence);
                    part.moves.push(mv);
                }
                Err(gap) => {
                    add_gap(gaps, gap);
                    add_gap(gaps, Gap::Unsupported(source));
                }
            },
            None => add_gap(gaps, Gap::Unsupported(source)),
        }
    }
    let words = sequence::words_of(&outside, span.0);
    if let (Some(first), Some(last)) = (words.first(), words.last()) {
        if !words.iter().any(|w| SAYS.contains(&w.0.as_str())) {
            add_gap(gaps, Gap::Unsupported(first.1..last.2));
        }
    }
    Some(part)
}

/// "he said that ...", "she asked if ...": where what is said starts, and whether it is a question.
struct Wrapper {
    asked: bool,
    /// By the speaker's own "I asked if ...": asked about, not reported.
    own: bool,
    from: usize,
}

fn wrapper_of(text: &str, span: (usize, usize)) -> Option<Wrapper> {
    let ws = sequence::words_of(&text[span.0..span.1], span.0);
    let v = (1..ws.len().min(5)).find(|&k| SAYS.contains(&ws[k].0.as_str()))?;
    let asked = matches!(ws[v].0.as_str(), "asked" | "asks");
    let mut k = v + 1;
    if ws.get(k).is_some_and(|w| OBJECTS.contains(&w.0.as_str())) {
        k += 1;
    }
    if asked {
        // only a question that is asked about: "she asked if you ...", not "she asked for bread"
        let polar = ws.get(k).is_some_and(|w| matches!(w.0.as_str(), "if" | "whether"));
        return (polar && ws.get(k + 1).is_some()).then(|| Wrapper { asked: true, own: ws[0].0 == "i", from: ws[k].1 });
    }
    if ws.get(k).is_some_and(|w| w.0 == "that") {
        k += 1;
    }
    ws.get(k).map(|w| Wrapper { asked: false, own: false, from: w.1 })
}

/// The parts of a sentence of the form "he said that ..." or "she asked if ...", that no reader
/// held whole: what is said is read by itself and held to the scope of the words around it.
fn wrapper_parts(text: &str, span: (usize, usize), settings: &LanguageContext, gaps: &mut Vec<Gap>, truncated: &mut bool) -> Vec<Part> {
    let Some(wrapper) = wrapper_of(text, span) else { return Vec::new() };
    if wrapper.asked {
        // a question asked about reads as one the speaker asks about, then is held to the scope of who asked
        let prefix = "I wonder ";
        let synthetic = format!("{prefix}{}", &text[wrapper.from..span.1]);
        let by = wrapper.from as isize - prefix.len() as isize;
        let mut parts = composed_parts(&synthetic, by, settings, gaps, truncated);
        let held = if wrapper.own { Scope::Asked } else { Scope::Reported };
        for part in &mut parts {
            for mv in &mut part.moves {
                mv.scope = stricter(mv.scope, held);
            }
        }
        return parts;
    }
    let inner = &text[wrapper.from..span.1];
    let analysis = Engine.analyze(inner, settings);
    let Some(reading) = analysis.readings.first() else { return Vec::new() };
    let unknown: Vec<Range<usize>> = analysis.unknown.iter().map(|&(a, b)| wrapper.from + a..wrapper.from + b).collect();
    match move_of(reading, wrapper.from..span.1, Scope::Reported, &unknown, inner) {
        Ok(mv) => vec![Part { moves: vec![mv], links: Vec::new(), confidence: reading.confidence }],
        Err(gap) => {
            add_gap(gaps, gap);
            add_gap(gaps, Gap::Unsupported(wrapper.from..span.1));
            Vec::new()
        }
    }
}

/// What a sentence is led by.
#[derive(Clone, Copy)]
enum Lead {
    /// A word that links the sentence to what was said before: "But", "That's why", "As I was saying,".
    Link(Bond),
    /// "No," before a whole statement: a denial of what was said before, then the statement.
    Denial,
    /// "Is it true that ...": the statement after it, asked whether it holds. The claim keeps its own roles.
    Whether,
}

/// The lead of a sentence, the bytes it ends at (where the rest starts), and the bytes of its words. A lead
/// stands before something to read: "No." alone is no lead.
fn lead_of(text: &str, span: (usize, usize)) -> Option<(Lead, usize, Range<usize>)> {
    let ws = sequence::words_of(text.get(span.0..span.1)?, span.0);
    let at = |k: usize| ws.get(k).map(|w| w.0.as_str());
    let (lead, used) = match (at(0)?, at(1), at(2), at(3)) {
        ("but", Some(_), _, _) => (Lead::Link(Bond::But), 1),
        ("that's" | "thats", Some("why"), Some(_), _) => (Lead::Link(Bond::SoThat), 2),
        ("that", Some("is"), Some("why"), Some(_)) => (Lead::Link(Bond::SoThat), 3),
        ("as", Some("i"), Some("was"), Some("saying")) if ws.len() > 4 => (Lead::Link(Bond::Resumes), 4),
        ("is", Some("it"), Some("true"), Some("that")) if ws.len() > 4 => (Lead::Whether, 4),
        ("no", Some(_), _, _) if text.get(ws[0].2..ws[1].1).is_some_and(|between| between.contains(',')) => (Lead::Denial, 1),
        _ => return None,
    };
    Some((lead, ws[used].1, ws[0].1..ws[used - 1].2))
}

pub(super) fn asks_truth(text: &str) -> bool {
    matches!(lead_of(text, (0, text.len())), Some((Lead::Whether, _, _)))
}

fn shift_gap(gap: &Gap, by: isize) -> Gap {
    match gap {
        Gap::Unknown(r) => Gap::Unknown(shift(r, by)),
        Gap::ClassOnly(r) => Gap::ClassOnly(shift(r, by)),
        Gap::Unsupported(r) => Gap::Unsupported(shift(r, by)),
        Gap::Conversion(r) => Gap::Conversion(shift(r, by)),
        Gap::SearchLimit(r) => Gap::SearchLimit(shift(r, by)),
        Gap::AmbiguousReading(r) => Gap::AmbiguousReading(shift(r, by)),
        other => other.clone(),
    }
}

/// A sentence led by a word of link or by "No,": the rest is read as a line of its own, as without the
/// lead, and the lead is the link of its first move (from what was said before) or a denial move before it.
fn led_parts(text: &str, span: (usize, usize), settings: &LanguageContext, gaps: &mut Vec<Gap>, truncated: &mut bool, leads: u8) -> Option<Vec<Part>> {
    // two leads at most ("No, but ..."): a third is left in the rest, which is read as it stands, so a line of
    // a thousand "but" is read like a plain one
    if leads >= MAX_LEADS {
        return None;
    }
    let (lead, from, words) = lead_of(text, span)?;
    let rest = text.get(from..span.1)?;
    let (read, _) = read_turn_at(rest, settings, leads + 1);
    if read.turns.is_empty() {
        return None;
    }
    let by = from as isize;
    for gap in &read.gaps {
        add_gap(gaps, shift_gap(gap, by));
    }
    *truncated |= read.truncated;
    let mut parts = Vec::new();
    for turn in read.turns {
        let mut moves = turn.moves;
        for mv in &mut moves {
            mv.source = shift(&mv.source, by);
            for slot in &mut mv.slots {
                slot.source = shift(&slot.source, by);
            }
        }
        let mut links = turn.links;
        match lead {
            Lead::Link(bond) => links.insert(0, Link { from: BEFORE, to: 0, bond, explicit: true }),
            Lead::Whether => {
                let mut asked = false;
                for mv in &mut moves {
                    if mv.meaning.act == Act::Assert {
                        mv.meaning.act = Act::AskIf;
                        mv.meaning.certainty = crate::mcl::Certainty::DontKnow;
                        asked = true;
                    } else if mv.meaning.act == Act::AskIf {
                        asked = true;
                    }
                }
                if !asked {
                    continue;
                }
            }
            Lead::Denial => {
                let Some(meaning) = denial() else { return None };
                for l in &mut links {
                    l.from = if l.from == BEFORE { BEFORE } else { l.from + 1 };
                    l.to += 1;
                }
                moves.insert(0, Move { source: words.clone(), scope: Scope::Direct, meaning, slots: Vec::new() });
                links.insert(0, Link { from: 0, to: 1, bond: Bond::Restates, explicit: true });
            }
        }
        if moves.len() > MAX_MOVES {
            *truncated = true;
            continue;
        }
        parts.push(Part { moves, links, confidence: turn.confidence });
    }
    (!parts.is_empty()).then_some(parts)
}

/// Prepositions that open a phrase of a coordination: "to the mill and then to the inn".
const PHRASE_PREPS: [&str; 9] = ["to", "in", "at", "on", "for", "from", "with", "into", "about"];

/// A message of two events that stand side by side: the one conjunction `op` over both, with the header of the
/// first. None when the headers differ or the result is not valid.
fn conjoin(a: &Message, b: &Message, op: Op) -> Option<Message> {
    if a.act != b.act || a.speaker != b.speaker || a.addressee != b.addressee || a.certainty != b.certainty || a.source != b.source {
        return None;
    }
    if a.nodes.len() + b.nodes.len() + 1 >= 255 {
        return None;
    }
    let first = 1u8;
    let second = 1 + a.nodes.len() as u8;
    let mut names = a.names.clone();
    let mut by_name: Vec<u8> = Vec::new();
    for name in &b.names {
        let k = match names.iter().position(|n| n == name) {
            Some(k) => k,
            None => {
                names.push(name.clone());
                names.len() - 1
            }
        };
        by_name.push(u8::try_from(k).ok()?);
    }
    let moved = |node: &Node, by: u8, renamed: Option<&Vec<u8>>| -> Option<Node> {
        let id = |n: &NodeId| NodeId(n.0 + by);
        Some(match node {
            Node::Ev { concept, roles, attrs } => Node::Ev { concept: *concept, roles: roles.iter().map(|(r, n)| (*r, id(n))).collect(), attrs: *attrs },
            Node::Op { op, args } => Node::Op { op: *op, args: args.iter().map(id).collect() },
            Node::En(Ent::Name(k)) => match renamed {
                Some(map) => Node::En(Ent::Name(*map.get(usize::from(*k))?)),
                None => node.clone(),
            },
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => {
                Node::En(Ent::Desc { concept: *concept, count: *count, qualities: qualities.clone(), of: of.as_ref().map(id), given: *given })
            }
            other => other.clone(),
        })
    };
    let mut nodes = vec![Node::Op { op, args: vec![NodeId(first), NodeId(second)] }];
    for node in &a.nodes {
        nodes.push(moved(node, first, None)?);
    }
    for node in &b.nodes {
        nodes.push(moved(node, second, Some(&by_name))?);
    }
    let joined = Message {
        act: a.act,
        speaker: a.speaker.clone(),
        addressee: a.addressee.clone(),
        certainty: a.certainty,
        source: a.source.clone(),
        nodes,
        names,
    }
    .canonical();
    joined.validate().ok()?;
    Some(joined)
}

/// The one move of a line that reads as one, whole and with nothing left over.
fn read_one(text: &str, settings: &LanguageContext) -> Option<Move> {
    let (read, _) = read_turn(text, settings);
    let turn = read.only()?.clone();
    if turn.moves.len() == 1 {
        turn.moves.into_iter().next()
    } else {
        None
    }
}

/// "I sell bread and flour.", "I went to the mill and then to the inn.": what comes after "and" is a phrase of its
/// own, not a clause, and it stands where a phrase of the same kind stands before "and". The sentence is the two
/// events that share the rest, read each as a line of its own and said as one message joined by `And` (or `Before`
/// for "and then"). None when the sentence is no such coordination or either event cannot be read whole.
fn shared_parts(text: &str, span: (usize, usize), settings: &LanguageContext) -> Option<Vec<Part>> {
    let slice = text.get(span.0..span.1)?;
    let ws = sequence::words_of(slice, span.0);
    let k = (2..ws.len().saturating_sub(1)).find(|&k| ws[k].0 == "and")?;
    let then = ws.get(k + 1).is_some_and(|w| w.0 == "then");
    let t0 = k + 1 + usize::from(then);
    let tail = ws.get(t0..)?;
    let first = tail.first()?;
    // a tail with a subject or a verb of its own is a clause: the clause cutter takes it
    let lexical = |w: &str| lexicon::lookup(w);
    if tail.iter().any(|w| matches!(w.0.as_str(), "i" | "you" | "he" | "she" | "we" | "they" | "it") || (lexical(&w.0).verb.is_some() && lexical(&w.0).noun.is_none())) {
        return None;
    }
    let start = if PHRASE_PREPS.contains(&first.0.as_str()) {
        (1..k).rev().find(|&j| ws[j].0 == first.0)?
    } else {
        k.checked_sub(tail.len()).filter(|s| *s >= 1)?
    };
    let mark = slice.trim_end().chars().last().filter(|c| matches!(c, '.' | '!' | '?'));
    let mark = mark.map(String::from).unwrap_or_default();
    let one = format!("{}{}", text.get(span.0..ws[k].1)?.trim_end(), mark);
    let two = format!("{}{}{}", text.get(span.0..ws[start].1)?, text.get(first.1..tail.last()?.2)?, mark);
    let (a, b) = (read_one(&one, settings)?, read_one(&two, settings)?);
    let op = if then { Op::Before } else { Op::And };
    let meaning = conjoin(&a.meaning, &b.meaning, op)?;
    let source = span.0..span.1;
    let words = text.get(source.clone())?;
    Some(vec![Part { moves: vec![move_in(meaning, &source, Scope::Direct, &[], words)], links: Vec::new(), confidence: a.slots.is_empty().then_some(60).unwrap_or(50) }])
}

/// The ways to take one sentence, best first.
fn sentence_parts(
    text: &str,
    span: (usize, usize),
    indices: &[usize],
    messages: &[sequence::Message],
    analysis: &Analysis,
    settings: &LanguageContext,
    whole_line: bool,
    gaps: &mut Vec<Gap>,
    truncated: &mut bool,
    leads: u8,
) -> Vec<Part> {
    if let Some(parts) = led_parts(text, span, settings, gaps, truncated, leads) {
        return parts;
    }
    if let Some(part) = quoted_part(text, span, settings, gaps) {
        return vec![part];
    }
    if indices.iter().any(|&i| !messages[i].clear()) {
        if let Some(parts) = shared_parts(text, span, settings) {
            return parts;
        }
    }
    if indices.iter().any(|&i| !messages[i].clear()) {
        let parts = wrapper_parts(text, span, settings, gaps, truncated);
        if !parts.is_empty() {
            return parts;
        }
    }
    if !whole_line {
        let slice = &text[span.0..span.1];
        let parts = composed_parts(slice, span.0 as isize, settings, gaps, truncated);
        if !parts.is_empty() {
            return parts;
        }
    }
    // a question of the families that no older reader read
    if indices.iter().all(|&i| messages[i].reading.is_none()) {
        let slice = &text[span.0..span.1];
        let found = questions::read(slice);
        if !found.is_empty() {
            let source = span.0..span.1;
            for said in &found {
                for &(from, to) in &said.unsaid {
                    add_gap(gaps, Gap::Unsupported(span.0 + from..span.0 + to));
                }
            }
            return found
                .into_iter()
                .map(|said| Part { moves: vec![move_in(said.message, &source, Scope::Direct, &[], slice)], links: Vec::new(), confidence: 60 })
                .collect();
        }
    }
    let (mut base, places, ties) = message_part(text, indices, messages, gaps);
    link_clauses(text, span, indices, messages, &places, &mut base);
    let mut parts = vec![base.clone()];
    // a clause whose prepositions may hang two ways gives the other ways as turns of their own
    for (at, others) in ties {
        for mut mv in others {
            let mut other = base.clone();
            mv.scope = stricter(mv.scope, base.moves[at].scope);
            other.moves[at] = mv;
            parts.push(other);
        }
    }
    // a part that reads two ways gives the other readings as turns of their own
    for choice in &analysis.seq.choices {
        let Some(at) = indices.iter().position(|&i| i == choice.message) else { continue };
        let Some(place) = places[at] else { continue };
        let m = &messages[choice.message];
        let source = m.span.0..m.span.1;
        if choice.ask {
            add_gap(gaps, Gap::AmbiguousReading(source.clone()));
        }
        for alternative in &choice.alternatives {
            let Ok(mv) = move_of(&alternative.reading, source.clone(), base.moves[place].scope, &[], text.get(source.clone()).unwrap_or("")) else { continue };
            if mv.meaning == base.moves[place].meaning {
                continue;
            }
            let mut other = base.clone();
            other.moves[place] = mv;
            other.confidence = other.confidence.min(alternative.score);
            if !parts.iter().any(|p| p.moves.iter().zip(&other.moves).all(|(a, b)| a.meaning == b.meaning)) {
                parts.push(other);
            }
        }
    }
    parts.sort_by_key(|p| Reverse(p.confidence));
    parts
}

/// Check both search limits using the same sentence tokens. Chart END marks and
/// cues do not count as content words. The turn budget covers all sentences.
fn stopped_at_limit(text: &str, sentences: &[(usize, usize)]) -> bool {
    use super::token::{tokenize, TK};
    let mut count = 0;
    sentences.iter().any(|&(from, to)| {
        let tokens = tokenize(&text[from..to]);
        count += tokens.iter().filter(|t| matches!(t.k, TK::Word | TK::Num(_))).count();
        if count > graph::MAX_WORDS {
            return true;
        }
        let words: Vec<&str> = tokens.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
        super::segment::segment_checked(&words).1
    })
}

/// The graph and its source analysis for one listener.
pub(super) fn read_turn(text: &str, settings: &LanguageContext) -> (TurnReadings, Analysis) {
    read_turn_at(text, settings, 0)
}

/// The most leads a sentence is read through: "No, but ...".
const MAX_LEADS: u8 = 2;

fn read_turn_at(text: &str, settings: &LanguageContext, leads: u8) -> (TurnReadings, Analysis) {
    let analysis = Engine.analyze(text, settings);
    // One limit for every path (docs/lingua.md 22.19): a turn of more content words than the chart reads is refused
    // whole, as the analysis refuses it. No part of it is read by itself, however valid its start. The words past the
    // limit are the unsupported span; this is a word budget, not a search that ran out, so it is no `SearchLimit`.
    if let Some((from, to)) = graph::over_limit(text) {
        return (TurnReadings { turns: Vec::new(), gaps: vec![Gap::Unsupported(from..to)], declined: false, truncated: true }, analysis);
    }
    let mut gaps: Vec<Gap> = Vec::new();
    let sentences = sequence::sentences(text);
    let mut truncated = stopped_at_limit(text, &sentences);
    // Keep an explicit conditional intact even when the sentence reader found a bare clause.
    // The shortcut is taken only when that one reading spans the whole line (one sentence covering all of it);
    // a longer line falls through to the normal analysis, which the listener keeps.
    let source = (text.len() - text.trim_start().len())..text.trim_end().len();
    let spans_line = matches!(sentences.as_slice(), [(from, to)] if *from <= source.start && *to >= source.end);
    if !truncated && spans_line && text.split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case("if")) {
        if let Some(question) = super::speech::family_question(text) {
            let meaning = super::speech::heard(&question.readings[0]).0;
            if matches!(meaning.nodes.first(), Some(Node::Op { op: Op::If(_), .. })) {
                let mv = move_in(meaning, &source, Scope::Supposed, &[], text.trim());
                let turn = Turn { moves: vec![mv], links: Vec::new(), confidence: 80 };
                return (TurnReadings { turns: vec![turn], gaps, truncated, declined: false }, question);
            }
        }
    }
    // a complete composition of the whole line is the reading, as in the town
    let whole = composed_parts(text, 0, settings, &mut gaps, &mut truncated);
    if !whole.is_empty() {
        let mut turns: Vec<Turn> = whole.into_iter().map(Part::turn).collect();
        turns.sort_by_key(|t| Reverse(t.confidence));
        if turns.len() > MAX_TURNS {
            turns.truncate(MAX_TURNS);
            truncated = true;
        }
        return (TurnReadings { turns, gaps, declined: false, truncated }, analysis);
    }
    let flat = super::port::readings_of(text, &analysis);
    gaps.extend(flat.gaps.iter().cloned().filter(|g| !matches!(g, Gap::Unsupported(_) | Gap::Conversion(_))));
    let messages = messages_of(&analysis, text);
    let mut current: Vec<Part> = vec![Part::empty()];
    let mut owned_from = 0usize;
    for &span in &sentences {
        let indices: Vec<usize> = (0..messages.len())
            .filter(|&i| messages[i].span.0 >= owned_from && messages[i].span.0 < span.1)
            .collect();
        owned_from = span.1;
        let parts = sentence_parts(text, span, &indices, &messages, &analysis, settings, sentences.len() == 1, &mut gaps, &mut truncated, leads);
        let mut next: Vec<Part> = Vec::new();
        let mut too_many_moves = false;
        'combine: for before in &current {
            for after in &parts {
                if before.moves.len() + after.moves.len() > MAX_MOVES {
                    too_many_moves = true;
                    continue;
                }
                if next.len() >= MAX_TURNS {
                    truncated = true;
                    break 'combine;
                }
                next.push(before.then(after));
            }
        }
        if too_many_moves {
            truncated = true;
            add_gap(&mut gaps, Gap::Unsupported(span.0..sentences.last().map_or(span.1, |s| s.1)));
            if next.is_empty() {
                break;
            }
        }
        current = next;
    }
    let mut turns: Vec<Turn> = current.into_iter().filter(|p| !p.moves.is_empty()).map(Part::turn).collect();
    turns.sort_by_key(|t| Reverse(t.confidence));
    if turns.len() > MAX_TURNS {
        turns.truncate(MAX_TURNS);
        truncated = true;
    }
    let declined = turns.is_empty() && gaps.is_empty() && !truncated && flat.candidates.is_empty();
    (TurnReadings { turns, gaps, declined, truncated }, analysis)
}

#[test]
fn the_turn_budget_counts_contractions_and_numbers_but_not_end_marks() {
    let cut = |line: &str| stopped_at_limit(line, &sequence::sentences(line));
    let line = format!("{} 1? Hello!", "bread ".repeat(graph::MAX_WORDS - 2));
    assert!(!cut(&line));
    assert!(cut(&line.replace("Hello", "I'm")));
}

#[test]
fn the_if_shortcut_keeps_the_listeners_analysis_for_a_line_it_does_not_span() {
    let settings = LanguageContext::everything();
    // Two sentences: the conditional question reading cannot stand for the whole line.
    let line = "If you have flour, I will take five bags. How old are you?";
    assert_eq!(sequence::sentences(line).len(), 2);
    let (turns, analysis) = read_turn(line, &settings);
    let plain = Engine.analyze(line, &settings);
    assert_eq!(analysis.readings.len(), plain.readings.len());
    assert_eq!(analysis.readings.first().map(|r| r.utt.act.clone()), plain.readings.first().map(|r| r.utt.act.clone()));
    assert!(!turns.turns.is_empty() || !turns.gaps.is_empty() || turns.truncated || turns.declined, "the line is read in the normal way, sentence by sentence");
}

#[test]
fn the_if_shortcut_still_serves_a_conditional_that_is_the_whole_line() {
    let settings = LanguageContext::everything();
    let line = "If you have bread, I will take two.";
    assert_eq!(sequence::sentences(line).len(), 1);
    // Whatever reading wins, the line is read: the shortcut is not a way to lose it.
    let (turns, _) = read_turn(line, &settings);
    assert!(!turns.turns.is_empty() || !turns.gaps.is_empty());
}

#[test]
fn theft_negation_and_reporting_keep_order_scope_and_steal_identity() {
    let cx = LanguageContext::everything();
    let (contrast, _) = read_turn("He took it, but he didn't steal it.", &cx);
    assert!(!contrast.turns.is_empty(), "{contrast:?}");
    let turn = &contrast.turns[0];
    assert_eq!(turn.moves.len(), 2, "{turn:?}");
    assert_eq!(turn.moves[0].scope, Scope::Direct);
    assert_eq!(turn.moves[1].scope, Scope::Direct);
    assert_eq!(turn.links.first().map(|link| link.bond), Some(Bond::But));
    assert!(turn.moves.iter().all(|mv| mv.slots.iter().any(|slot| slot.open == Open::Anaphor)));
    assert!(turn.moves[1].slots.iter().any(|slot| slot.open == Open::Missing));
    assert!(!turn.moves.iter().any(Move::can_act));
    assert_eq!(event_name(&turn.moves[0].meaning), Some("Take"));
    assert_eq!(event_name(&turn.moves[1].meaning), Some("Steal"));
    assert!(matches!(turn.moves[1].meaning.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative));

    let (outside, _) = read_turn("I didn't say he stole it.", &cx);
    assert!(!outside.turns.is_empty(), "{outside:?}");
    let outside = &outside.turns[0].moves[0];
    assert_eq!(outside.scope, Scope::Reported);
    assert!(outside.slots.iter().any(|slot| slot.open == Open::Anaphor));
    assert!(!outside.meaning.nodes.iter().any(|node| matches!(node, Node::En(Ent::Person(_)))));
    let Node::Op { op: Op::Not, args } = &outside.meaning.nodes[0] else { panic!("{:?}", outside.meaning) };
    let Node::Op { op: Op::Says, args: said } = &outside.meaning.nodes[usize::from(args[0].0)] else { panic!("{:?}", outside.meaning) };
    assert_eq!(event_name_at(&outside.meaning, said[1]), Some("Steal"));

    let (inside, _) = read_turn("I said he didn't steal it.", &cx);
    assert!(!inside.turns.is_empty(), "{inside:?}");
    let inside = &inside.turns[0].moves[0];
    assert_eq!(inside.scope, Scope::Reported);
    assert_eq!(event_name_at(&inside.meaning, NodeId(2)), Some("Steal"));
    assert!(matches!(inside.meaning.nodes.get(2), Some(Node::Ev { attrs, .. }) if attrs.negative));

    let (quoted, _) = read_turn("\"He took it, but he didn't steal it.\"", &cx);
    assert_eq!(quoted.turns[0].moves.len(), 1, "{quoted:?}");
    assert_eq!(quoted.turns[0].moves[0].scope, Scope::Quoted);
}

#[test]
fn contrast_clause_slots_keep_absolute_offsets_after_an_earlier_sentence() {
    let line = "Hello. He took it, but he didn't steal it.";
    let (readings, _) = read_turn(line, &LanguageContext::everything());
    let turn = readings.turns.first().expect("a turn");
    assert_eq!(turn.moves.len(), 3, "{turn:?}");
    assert_eq!(turn.moves[1].scope, Scope::Direct);
    assert_eq!(turn.moves[2].scope, Scope::Direct);
    assert!(turn.links.iter().any(|link| link.from == 1 && link.to == 2 && link.bond == Bond::But));
    let expected = [line.find("He took").unwrap()..line.find("He took").unwrap() + 2,
        line.find("it,").unwrap()..line.find("it,").unwrap() + 2,
        line.find("he didn't").unwrap()..line.find("he didn't").unwrap() + 2,
        line.rfind("it").unwrap()..line.rfind("it").unwrap() + 2];
    let mut actual: Vec<Range<usize>> = turn.moves[1..]
        .iter()
        .flat_map(|mv| mv.slots.iter().filter(|slot| slot.open == Open::Anaphor).map(|slot| slot.source.clone()))
        .collect();
    actual.sort_by_key(|span| span.start);
    assert_eq!(actual, expected);
    assert!(actual.iter().all(|span| line.get(span.clone()).is_some()));
}

fn event_name(message: &Message) -> Option<&'static str> { event_name_at(message, NodeId(0)) }

fn event_name_at(message: &Message, at: NodeId) -> Option<&'static str> {
    match message.nodes.get(usize::from(at.0)) {
        Some(Node::Ev { concept, .. }) => Some(legend::name_of(*concept)),
        _ => None,
    }
}
