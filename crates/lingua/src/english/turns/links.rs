//! The links between the clauses of a turn, its slots and moves.

use super::*;

/// Links between the moves of the clauses of one sentence, by the word that says so.
///
/// The word between two clauses introduces the second, or, when a word of dependence stands before
/// the first, introduces the first, which then hangs on the second.
pub(super) fn link_clauses(text: &str, span: (usize, usize), indices: &[usize], messages: &[sequence::Message], places: &[Option<usize>], part: &mut Part) {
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
pub(super) fn denial() -> Option<Message> {
    Message::parse("mcl1 Deny sp:speaker ad:addressee c:Sure s:None | n0 En unknown").ok()
}

/// Whether a description is left open on purpose: a thing or a person with nothing said of it, or a
/// plural with no number ("apples", "things").
pub(super) fn indefinite(concept: Concept, qualities: &[Concept]) -> bool {
    let plural = legend::concept("Plural");
    let only_plural = !qualities.is_empty() && qualities.iter().all(|q| Some(*q) == plural);
    only_plural || (qualities.is_empty() && matches!(legend::name_of(concept), "Thing" | "Person"))
}

/// The roles of the events of a message that the line leaves open, and why.
///
/// `source` is the move's bytes; an unknown word inside them is where an unknown role stands. A
/// needed role with nothing said is missing; the others that hold no entity are unknown.
pub(super) fn slots_of(message: &Message, source: &Range<usize>, unknown: &[Range<usize>], pronouns: &[Range<usize>]) -> Vec<Slot> {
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
                    // the message of a construction has a pronoun it cannot settle as unknown: the word says it points back
                    None if pronouns.get(used).is_some() => {
                        used += 1;
                        (Open::Anaphor, pronouns[used - 1].clone())
                    }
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
pub(super) fn scope_of(message: &Message) -> Scope {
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
pub(super) const QUESTION_HEADS: [&str; 22] = word_list!(TURNS_LINKS_QUESTION_HEADS);

/// Whether the words are a question: they end in a question mark, or open with an inverted verb or a question word.
pub(super) fn asks(words: &str) -> bool {
    let words = words.trim();
    words.ends_with('?')
        || words
            .split(|c: char| !c.is_alphabetic() && c != '\'')
            .find(|w| !w.is_empty())
            .is_some_and(|w| QUESTION_HEADS.contains(&w.to_ascii_lowercase().as_str()))
}

/// The words that stand for something said or seen before: "it", "he", "she" and their other cases.
pub(super) const PRONOUNS: [&str; 5] = word_list!(TURNS_LINKS_PRONOUNS);

/// The reading with each pronoun of one thing or person put as "the thing" or "the person" the
/// hearer knows, with no number and no name: it points at something and does not say what. Which one
/// is for the listener to settle, never for the reader, not even when only one thing was named.
pub(super) fn unsettle(reading: &Reading) -> Reading {
    let mut reading = reading.clone();
    if let Some(content) = reading.utt.content.as_mut() {
        unsettle_content(content);
    }
    reading
}

pub(super) fn unsettle_content(content: &mut super::super::Content) {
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
pub(super) fn move_of(reading: &Reading, source: Range<usize>, scope: Scope, unknown: &[Range<usize>], words: &str) -> Result<Move, Gap> {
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
pub(super) fn moves_of(reading: &Reading, source: Range<usize>, scope: Scope, unknown: &[Range<usize>], words: &str) -> Result<(Vec<Move>, Vec<Gap>), Gap> {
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
    // the implied time, aspect and certainty `speech::heard` writes out, so a turn and a single line read alike
    let meaning = super::super::graph::defaults::fill(meaning);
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
pub(super) fn move_in(meaning: Message, source: &Range<usize>, scope: Scope, unknown: &[Range<usize>], words: &str) -> Move {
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
    Move { source: source.clone(), scope, meaning, slots, marks: Default::default() }
}

pub(super) fn add_gap(gaps: &mut Vec<Gap>, gap: Gap) {
    if !gaps.contains(&gap) {
        gaps.push(gap);
    }
}

pub(super) fn shift(range: &Range<usize>, by: isize) -> Range<usize> {
    let at = |x: usize| (x as isize + by).max(0) as usize;
    at(range.start)..at(range.end)
}

/// A composed turn as a part, or the span of the question that could not be read. `text` is what the
/// composition read; the moves stand `by` bytes further on in the line.
///
/// A question that cannot be converted ends the part when the questions before it are read and none of the moves so
/// far can act: those moves are kept and the gap of the rest comes back with them, so that a second request that is
/// not read never takes the first away. If any move so far could act, nothing of the turn is kept (a deed is never
/// carried out from half a turn).
pub(super) fn composed_part(turn: &composition::Turn, text: &str, by: isize, settings: &LanguageContext) -> Result<(Part, Option<Gap>), Gap> {
    let mut part = Part::empty();
    let first_question = usize::from(turn.denies);
    if let Some(range) = turn.denial() {
        if let Some(meaning) = denial() {
            part.moves.push(Move { source: shift(&range, by), scope: Scope::Direct, meaning, slots: Vec::new(), marks: Default::default() });
        }
    }
    let scope = if turn.is_embedded() { Scope::Asked } else { Scope::Direct };
    let mut unread: Option<Gap> = None;
    // the questions of a child that is itself a composition stand in its place, in the order said
    for question in turn.leaves() {
        let local = question.span.0..question.span.1;
        let source = shift(&local, by);
        let reading: Option<Reading> = match question.reading() {
            Some(reading) => Some(reading.clone()),
            None => question.surface(text).and_then(|line| Engine.analyze(line, settings).readings.into_iter().next()),
        };
        let Some(reading) = reading else {
            if part.moves.len() > first_question && part.moves.iter().all(|mv| !mv.can_act()) {
                unread = Some(Gap::Conversion(source));
                break;
            }
            return Err(Gap::Conversion(source));
        };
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
    Ok((part, unread))
}

/// The parts of a complete composition of `text`, of the best rank, which stands `by` bytes into the
/// line. Empty when the composition does not cover it.
pub(super) fn composed_parts(text: &str, by: isize, settings: &LanguageContext, gaps: &mut Vec<Gap>, truncated: &mut bool) -> Vec<Part> {
    let parses = composition::parses(text);
    // more questions than the composition holds are named, never dropped in silence
    if parses.is_empty() {
        if let Some((from, to)) = composition::overflow(text) {
            add_gap(gaps, Gap::Unsupported(shift(&(from..to), by)));
            *truncated = true;
        }
    }
    let complete: Vec<&composition::Turn> = parses.iter().filter(|t| !t.is_incomplete()).collect();
    if parses.len() > complete.len() {
        *truncated = true;
    }
    // a composition inside a composition past the limit, or more questions than a turn has moves, is named, not dropped
    for (from, to) in parses.iter().filter_map(composition::Turn::beyond_limit) {
        add_gap(gaps, Gap::Unsupported(shift(&(from..to), by)));
    }
    let Some(best) = complete.iter().map(|t| t.rank()).min() else { return Vec::new() };
    let mut parts = Vec::new();
    for turn in complete.iter().filter(|t| t.rank() == best) {
        match composed_part(turn, text, by, settings) {
            Ok((part, unread)) => {
                parts.push(part);
                if let Some(gap) = unread {
                    add_gap(gaps, gap);
                }
            }
            Err(gap) => add_gap(gaps, gap),
        }
    }
    parts
}

/// The messages of the analysis: those of its sequence, or its first reading as one message of the
/// whole line.
pub(super) fn messages_of(analysis: &Analysis, text: &str) -> Vec<sequence::Message> {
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
pub(super) fn message_part(text: &str, indices: &[usize], messages: &[sequence::Message], gaps: &mut Vec<Gap>) -> (Part, Vec<Option<usize>>, Vec<(usize, Vec<Move>)>) {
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
