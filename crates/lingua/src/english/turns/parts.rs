//! The parts of a sentence of a turn, read one at a time.

use super::*;

/// A message of two events that stand side by side: the one conjunction `op` over both, with the header of the
/// first. None when the headers differ or the result is not valid. The one checked join of `mcl::graft` (shared
/// header, names interned, the speaker and the addressee left as the parts have them).
pub(super) fn conjoin(a: &Message, b: &Message, op: Op) -> Option<Message> {
    use crate::mcl::graft::{graft, Graft, Header};
    graft(&Graft { op, holder: None, holder_names: Vec::new(), parts: &[a, b], header: Header::Shared, intern: true, one_speaker: false }).ok()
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
    // a clause under a condition, the clause a condition hangs on and a relative clause are not said for themselves,
    // whether or not the clause beside them became a move
    scope_by_clause(text, span, indices, messages, &places, &mut base);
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
    let (read, analysis, _) = read_turn_noted(text, settings);
    (read, analysis)
}

/// The most leads a sentence is read through: "No, but ...".
pub(super) const MAX_LEADS: u8 = 2;

pub(super) fn read_turn_at(text: &str, settings: &LanguageContext, leads: u8) -> (TurnReadings, Analysis) {
    let (read, analysis, _) = read_turn_noted_at(text, settings, leads);
    (read, analysis)
}

/// [`read_turn`], and what the searches of the chart noted while the line was read: the cause of a search that was cut
/// short (a budget or an old cap, never the word limit) and the ties that were found, each with the construction, the
/// integer cost and the span of its readings (B03D).
pub(in super::super) fn read_turn_noted(text: &str, settings: &LanguageContext) -> (TurnReadings, Analysis, Vec<graph::Note>) {
    read_turn_noted_at(text, settings, 0)
}

fn read_turn_noted_at(text: &str, settings: &LanguageContext, leads: u8) -> (TurnReadings, Analysis, Vec<graph::Note>) {
    let watch = graph::Watching::open();
    let (read, analysis) = read_turn_unnoted(text, settings, leads);
    let notes = watch.notes();
    (with_focus(noted(read, &notes, text), text, settings), analysis, notes)
}

/// What each move's words put first, kept beside its meaning (`Marks::focus`), or the explicit loss of it: a cleft is
/// read as its plain clause and the words it put forward are placed on a node of the clause's event. A line is searched
/// for a cleft once for each distinct span, not once for each move.
fn with_focus(mut read: TurnReadings, text: &str, settings: &LanguageContext) -> TurnReadings {
    use super::super::constructions::read::cleft::{detect, place, Cleft};
    let mut seen: Vec<(Range<usize>, Option<Cleft>)> = Vec::new();
    for turn in &mut read.turns {
        for mv in &mut turn.moves {
            let at = match seen.iter().position(|(span, _)| *span == mv.source) {
                Some(at) => at,
                None => {
                    seen.push((mv.source.clone(), text.get(mv.source.clone()).and_then(|words| detect(words, settings))));
                    seen.len() - 1
                }
            };
            if let Some(cleft) = &seen[at].1 {
                let marks = place(cleft, settings, &mv.meaning);
                mv.marks.focus = marks.focus;
                mv.marks.focus_lost = marks.focus_lost;
            }
        }
    }
    read
}

/// The turns of a line as the notes of its chart searches change them. A search cut short leaves no unique winner: the
/// line gets a `SearchLimit` gap over its words and is `truncated`, which is no input overflow (that is `Unsupported`, by
/// `over_limit`). A tie that touches the action, the target, the quantity or an owner is a gap to ask about, and each of
/// its readings that is not a turn already is a turn of its own, so that no equal alternative is erased before the listener.
fn noted(mut read: TurnReadings, notes: &[graph::Note], text: &str) -> TurnReadings {
    let whole = (text.len() - text.trim_start().len())..text.trim_end().len();
    for note in notes {
        match note {
            graph::Note::Incomplete { cause, .. } => {
                add_gap(&mut read.gaps, Gap::SearchLimit(whole.clone(), (*cause).into()));
                read.truncated = true;
                read.declined = false;
            }
            graph::Note::Tie(tie) if tie.asks() => {
                read.declined = false;
                if tie.line != text {
                    add_gap(&mut read.gaps, Gap::AmbiguousReading(whole.clone()));
                    continue;
                }
                let from = tie.alts.iter().map(|alt| alt.span.0).min().unwrap_or(whole.start);
                let to = tie.alts.iter().map(|alt| alt.span.1).max().unwrap_or(whole.end);
                add_gap(&mut read.gaps, Gap::AmbiguousReading(from..to));
                for alt in &tie.alts {
                    let source = alt.span.0..alt.span.1;
                    let Ok(mv) = move_of(&alt.reading, source.clone(), Scope::Direct, &[], text.get(source).unwrap_or("")) else { continue };
                    if read.turns.iter().any(|turn| turn.moves.len() == 1 && turn.moves[0].meaning == mv.meaning) {
                        continue;
                    }
                    if read.turns.len() >= MAX_TURNS {
                        read.truncated = true;
                        break;
                    }
                    read.turns.push(Turn { moves: vec![mv], links: Vec::new(), confidence: alt.reading.confidence.min(100) });
                }
                read.turns.sort_by_key(|turn| Reverse(turn.confidence));
            }
            graph::Note::Tie(_) => {}
        }
    }
    read
}

fn read_turn_unnoted(text: &str, settings: &LanguageContext, leads: u8) -> (TurnReadings, Analysis) {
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
    let (gaps_before, truncated_before) = (gaps.len(), truncated);
    let whole = composed_parts(text, 0, settings, &mut gaps, &mut truncated);
    // A line of several sentences whose coordination of whole sentences is not complete ("Do you have bread? How much is it?": the
    // second question asks about a thing only the first names) is no search that failed: each sentence is read as it is alone, below.
    if whole.is_empty() && sentences.len() > 1 && gaps.len() == gaps_before {
        truncated = truncated_before;
    }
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
    // A line that a dialogue construction or a complete composition reads whole, as a form whose meaning no recipe states ("Is the inn open at
    // night?", "How can I earn money?"), is one MCL cannot state: it passes on with its English reading. The words the
    // chart does not know, and the roles it finds open, are the construction's own; they are no refusal.
    if turns.is_empty() && !truncated && gaps.iter().all(|g| !matches!(g, Gap::SearchLimit(..))) && !text.trim().is_empty()
        && (super::super::dialogue::construction(text).is_some() || composition::parses(text).iter().any(|t| !t.is_incomplete()))
    {
        gaps = vec![Gap::Conversion(source)];
    }
    let declined = turns.is_empty() && gaps.is_empty() && !truncated && flat.candidates.is_empty();
    (TurnReadings { turns, gaps, declined, truncated }, analysis)
}

#[cfg(test)]
mod noted_tests {
    use super::*;
    use crate::english::graph::{Alt, Exhausted, Note, SearchWork, Tie, Touch};
    use crate::plan::{SearchStop, Standing};

    const TEXT: &str = "Do you have bread?";

    /// A reading of a line of the same shape as [`TEXT`], covering all of it, as one alternative of a tie.
    fn alt_of(line: &str) -> Alt {
        let reading = Engine.analyze(line, &LanguageContext::everything()).readings.into_iter().next().expect("a reading");
        let message = crate::english::speech::heard(&reading).0;
        Alt { construction: "test".into(), cost: 2, span: (0, TEXT.len()), reading, message }
    }

    fn tie(touches: Vec<Touch>, line: &str) -> Note {
        Note::Tie(Tie { line: line.into(), alts: vec![alt_of(TEXT), alt_of("Do you have flour?")], touches })
    }

    fn read_of(line: &str) -> TurnReadings {
        read_turn(line, &LanguageContext::everything()).0
    }

    #[test]
    fn a_tie_that_touches_the_target_is_asked_about_and_each_reading_is_a_turn_of_its_own() {
        // a turn whose message speaks of flour
        let of_flour = |read: &TurnReadings| {
            read.turns.iter().flat_map(|t| &t.moves).any(|m| {
                m.meaning.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Flour"))
            })
        };
        let read = read_of(TEXT);
        assert!(!read.turns.is_empty() && !of_flour(&read), "the other reading is not there yet: {read:?}");
        let out = noted(read.clone(), &[tie(vec![Touch::Target], TEXT)], TEXT);
        assert!(out.gaps.contains(&Gap::AmbiguousReading(0..TEXT.len())), "{out:?}");
        assert!(of_flour(&out), "the other reading is a turn of its own: {out:?}");
        assert!(out.turns.len() > read.turns.len() && out.turns.iter().all(|t| t.validate_in(TEXT).is_ok()));
        assert!(out.only().is_none() && out.protects_deeds(), "a tie that touches the target leaves no unique winner");
        assert_eq!(graph::standing(&out), Standing::Read);
    }

    #[test]
    fn a_tie_that_touches_nothing_that_matters_changes_nothing() {
        let read = read_of(TEXT);
        assert_eq!(noted(read.clone(), &[tie(Vec::new(), TEXT)], TEXT), read);
        assert_eq!(noted(read.clone(), &[], TEXT), read);
    }

    #[test]
    fn a_tie_of_another_text_is_asked_about_over_the_whole_line_and_adds_no_turn() {
        let read = read_of(TEXT);
        let out = noted(read.clone(), &[tie(vec![Touch::Quantity], "Do you have flour?")], TEXT);
        assert_eq!(out.turns, read.turns, "its spans are not the spans of this line");
        assert!(out.gaps.contains(&Gap::AmbiguousReading(0..TEXT.len())), "{out:?}");
        assert!(out.only().is_none());
    }

    #[test]
    fn a_search_cut_short_is_a_search_limit_over_the_line_and_never_an_input_overflow() {
        let cut = Note::Incomplete { line: TEXT.into(), cause: Exhausted::EdgeVisits, work: SearchWork::default() };
        for read in [read_of(TEXT), TurnReadings::declined()] {
            let out = noted(read.clone(), std::slice::from_ref(&cut), TEXT);
            assert!(out.gaps.contains(&Gap::SearchLimit(0..TEXT.len(), SearchStop::EdgeVisits)), "{out:?}");
            assert!(out.truncated && !out.declined, "{out:?}");
            assert!(out.only().is_none() && out.protects_deeds());
            assert_ne!(graph::standing(&out), Standing::PassedOn, "a search cut short is an answer");
            assert_eq!(out.gaps.iter().filter(|g| matches!(g, Gap::Unsupported(_))).count(), read.gaps.iter().filter(|g| matches!(g, Gap::Unsupported(_))).count());
        }
    }
}
