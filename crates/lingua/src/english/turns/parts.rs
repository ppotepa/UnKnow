//! The parts of a sentence of a turn, read one at a time.

use super::*;

/// A message of two events that stand side by side: the one conjunction `op` over both, with the header of the
/// first. None when the headers differ or the result is not valid.
pub(super) fn conjoin(a: &Message, b: &Message, op: Op) -> Option<Message> {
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
pub(super) fn read_one(text: &str, settings: &LanguageContext) -> Option<Move> {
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
pub(super) fn shared_parts(text: &str, span: (usize, usize), settings: &LanguageContext) -> Option<Vec<Part>> {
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
pub(super) fn sentence_parts(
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
pub(super) fn stopped_at_limit(text: &str, sentences: &[(usize, usize)]) -> bool {
    use super::super::token::{tokenize, TK};
    let mut count = 0;
    sentences.iter().any(|&(from, to)| {
        let tokens = tokenize(&text[from..to]);
        count += tokens.iter().filter(|t| matches!(t.k, TK::Word | TK::Num(_))).count();
        if count > graph::MAX_WORDS {
            return true;
        }
        let words: Vec<&str> = tokens.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
        super::super::segment::segment_checked(&words).1
    })
}

/// The graph and its source analysis for one listener.
pub(in super::super) fn read_turn(text: &str, settings: &LanguageContext) -> (TurnReadings, Analysis) {
    read_turn_at(text, settings, 0)
}

/// The most leads a sentence is read through: "No, but ...".
pub(super) const MAX_LEADS: u8 = 2;

pub(super) fn read_turn_at(text: &str, settings: &LanguageContext, leads: u8) -> (TurnReadings, Analysis) {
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
        if let Some(question) = super::super::speech::family_question(text) {
            let meaning = super::super::speech::heard(&question.readings[0]).0;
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
    let flat = super::super::port::readings_of(text, &analysis);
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
