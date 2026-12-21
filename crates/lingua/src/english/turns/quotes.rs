//! The quoted parts of a turn and its wrappers.

use super::*;

/// Words in quotation marks: their byte ranges in the text (the marks left out), and the text with
/// everything inside the marks (and the marks) blanked, so that what stands outside can be read.
pub(super) fn scan_quotes(text: &str) -> (Vec<Range<usize>>, String) {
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
pub(super) fn quoted_part(text: &str, span: (usize, usize), settings: &LanguageContext, gaps: &mut Vec<Gap>) -> Option<Part> {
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

pub(super) fn wrapper_of(text: &str, span: (usize, usize)) -> Option<Wrapper> {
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
pub(super) fn wrapper_parts(text: &str, span: (usize, usize), settings: &LanguageContext, gaps: &mut Vec<Gap>, truncated: &mut bool) -> Vec<Part> {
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

/// The lead of a sentence, the bytes it ends at (where the rest starts), and the bytes of its words. A lead
/// stands before something to read: "No." alone is no lead.
pub(super) fn lead_of(text: &str, span: (usize, usize)) -> Option<(Lead, usize, Range<usize>)> {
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

pub(in super::super) fn asks_truth(text: &str) -> bool {
    matches!(lead_of(text, (0, text.len())), Some((Lead::Whether, _, _)))
}

pub(super) fn shift_gap(gap: &Gap, by: isize) -> Gap {
    match gap {
        Gap::Unknown(r) => Gap::Unknown(shift(r, by)),
        Gap::ClassOnly(r) => Gap::ClassOnly(shift(r, by)),
        Gap::Unsupported(r) => Gap::Unsupported(shift(r, by)),
        Gap::Conversion(r) => Gap::Conversion(shift(r, by)),
        Gap::SearchLimit(r, stop) => Gap::SearchLimit(shift(r, by), *stop),
        Gap::AmbiguousReading(r) => Gap::AmbiguousReading(shift(r, by)),
        other => other.clone(),
    }
}

/// A sentence led by a word of link or by "No,": the rest is read as a line of its own, as without the
/// lead, and the lead is the link of its first move (from what was said before) or a denial move before it.
pub(super) fn led_parts(text: &str, span: (usize, usize), settings: &LanguageContext, gaps: &mut Vec<Gap>, truncated: &mut bool, leads: u8) -> Option<Vec<Part>> {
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
                moves.insert(0, Move { source: words.clone(), scope: Scope::Direct, meaning, slots: Vec::new(), marks: Default::default() });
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
