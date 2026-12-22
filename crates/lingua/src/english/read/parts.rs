//! A line of several sentences read as its sentences: each is read by itself, by the same readers and with the same known
//! words as a line of one sentence, and the line's analysis is made of theirs in the order said.
//!
//! Reading the line whole made the readers of one sentence (the improvement of the frame reader, the paraphrase classes, the
//! recall readers) stand over the first reading of the line, which is not always the first sentence: a greeting stands after
//! the substantive readings of the line, so the first sentence was taken for the reading that came first.

use super::*;

/// The most sentences of a line that are read by themselves; a longer line is read as it was before.
const MOST: usize = 6;

/// Whether a reading is of the courtesies that stand after the substantive readings of a line.
fn social(act: Act) -> bool {
    matches!(act, Act::Greet | Act::Farewell | Act::Thank | Act::Praise | Act::Apologize | Act::Accept | Act::Refuse | Act::Exclaim)
}

/// The analysis of a line of two or more sentences made of the analyses of its sentences, or none when the line is one
/// sentence, is too long to cut, or no sentence of it is read. What a sentence leaves unread (words not known, a span not
/// supported) stays in the places of the whole line.
pub(super) fn by_sentences(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    // What stands after the last mark with no word in it (a face, a mark) is no sentence.
    let spans: Vec<(usize, usize)> = super::super::sequence::sentences(text).into_iter().filter(|&(from, to)| text.get(from..to).is_some_and(|p| p.chars().any(char::is_alphanumeric))).collect();
    if spans.len() < 2 || spans.len() > MOST {
        return None;
    }
    // A lead-in the reader knows ("As I said, ...", "You asked me that yesterday.") is dropped by its own reader, not read as a part.
    if super::super::intents::lead_rest(text).is_some() {
        return None;
    }
    let mut out = Analysis::default();
    let mut found: Vec<Reading> = Vec::new();
    let mut first = true;
    // The reading each sentence has by itself, in the order of the sentences (none for one that is not read).
    let mut own: Vec<Option<Reading>> = Vec::new();
    // A later sentence knows the earlier ones: what they spoke of is what "it" and "he" can be.
    let mut told = cx.clone();
    for &(from, to) in &spans {
        let piece = text.get(from..to)?;
        let a = analyze(piece, &told);
        for r in &a.sentences {
            super::super::reference::note(&mut told.mentions, &r.utt);
        }
        let shift = |s: &(usize, usize)| (s.0 + from, s.1 + from);
        out.unknown.extend(a.unknown.iter().map(shift));
        out.class_only.extend(a.class_only.iter().map(shift));
        if out.unsupported.is_none() {
            out.unsupported = a.unsupported.as_ref().map(shift);
        }
        out.ambiguous_ref |= a.ambiguous_ref;
        out.marks.extend(a.marks.iter().cloned().map(|mut m| {
            m.span = shift(&m.span);
            m
        }));
        if first {
            out.alternatives = a.alternatives.clone();
            first = false;
        }
        own.push(a.sentences.first().or(a.readings.first()).cloned());
        let mut readings = a.readings;
        if let (Some(reading), true) = (readings.first(), out.missing.is_empty()) {
            if !social(reading.utt.act) {
                out.missing = a.missing;
            }
        }
        found.append(&mut readings);
        out.sentences.extend(a.sentences);
    }
    if found.is_empty() {
        return None;
    }
    out.readings = found.iter().filter(|r| !social(r.utt.act)).chain(found.iter().filter(|r| social(r.utt.act))).cloned().collect();
    out.seq = super::super::sequence::read(text, &out, cx);
    // The sequence reads each sentence again without the improvements of the reader of one sentence: the part of the line
    // that answers a sentence carries the reading the sentence has by itself.
    if out.seq.messages.len() == own.len() {
        for (message, reading) in out.seq.messages.iter_mut().zip(own) {
            if reading.is_some() {
                message.reading = reading;
            }
        }
    }
    Some(out)
}

/// What is wrong with a line of several sentences: the trouble of the first sentence that has one, read by itself, with its
/// place in the line. None for a line of one sentence ([`None`] of the outer option: the caller asks the chart of the whole line);
/// `Some(None)` for a line none of whose sentences is in trouble.
pub fn trouble_by_sentences(text: &str) -> Option<Option<crate::verdict::Trouble>> {
    use crate::verdict::Kind;
    let spans: Vec<(usize, usize)> = super::super::sequence::sentences(text).into_iter().filter(|&(from, to)| text.get(from..to).is_some_and(|p| p.chars().any(char::is_alphanumeric))).collect();
    if spans.len() < 2 || spans.len() > MOST {
        return None;
    }
    let cx = LanguageContext::everything();
    for &(from, to) in &spans {
        let piece = text.get(from..to)?;
        let heard = analyze(piece, &cx);
        if let Some(mut t) = super::graph::trouble(piece, &heard) {
            let shift = |s: &mut (usize, usize)| *s = (s.0 + from, s.1 + from);
            match &mut t.kind {
                Kind::Unknown { span, .. } | Kind::Unexpected { span, .. } => shift(span),
                Kind::Open { .. } => {}
            }
            return Some(Some(t));
        }
    }
    Some(None)
}

/// The first comma of a sentence that is not inside words in quotation marks.
fn first_comma(text: &str) -> Option<usize> {
    let mut quoted = false;
    for (i, c) in text.char_indices() {
        match c {
            '"' | '\u{201c}' | '\u{201d}' => quoted = !quoted,
            ',' if !quoted => return Some(i),
            _ => {}
        }
    }
    None
}

/// A line of one sentence whose own reading is a courtesy or fails ("Thank you, that is all.", "OK, thanks.") cut at its first
/// comma, when what stands before the comma reads alone as a whole line of an act with no content (a greeting, thanks, an
/// apology, an agreement): the lead-in is a part of its own and the rest is read by itself. A line the reader gives a reading
/// that is no courtesy ("Hello, do you sell bread?", "If you can, help me.") stays as it was read.
pub(super) fn lead_in(text: &str, whole: Analysis, cx: &LanguageContext) -> Analysis {
    let courtesy_first = whole.readings.first().is_some_and(|r| social(r.utt.act) && r.utt.content.is_none());
    if whole.sentences.len() > 1 || !(whole.unsupported.is_some() || courtesy_first) {
        return whole;
    }
    let Some(comma) = first_comma(text) else { return whole };
    let (head, tail) = (&text[..comma], &text[comma + 1..]);
    if head.trim().is_empty() || !tail.chars().any(char::is_alphanumeric) {
        return whole;
    }
    let lead = analyze(head, cx);
    let alone = matches!(lead.sentences.as_slice(), [r] if social(r.utt.act) && r.utt.content.is_none() && r.confidence >= 50)
        && lead.unknown.is_empty() && lead.unsupported.is_none();
    if !alone {
        return whole;
    }
    let from = comma + 1;
    let rest = analyze(tail, cx);
    // A courtesy that the reader read whole stands unless what follows the comma is a courtesy too ("OK, thanks."): "Yes, I will buy it."
    // is one acceptance, whole.
    let thanks = |r: &Reading| matches!(r.utt.act, Act::Thank | Act::Greet) && r.utt.content.is_none();
    if whole.unsupported.is_none() && !rest.sentences.iter().all(thanks) {
        return whole;
    }
    // An agreement or a refusal before words not read ("Yes, that is what I meant.") answers what was asked: it stays one line.
    if !matches!(lead.sentences[0].utt.act, Act::Greet | Act::Thank | Act::Apologize | Act::Farewell | Act::Praise) && !rest.sentences.iter().all(thanks) {
        return whole;
    }
    let shift = |s: &(usize, usize)| (s.0 + from, s.1 + from);
    let mut out = Analysis::default();
    out.sentences = lead.sentences.clone();
    out.sentences.extend(rest.sentences.iter().cloned());
    let mut found = lead.readings.clone();
    found.extend(rest.readings.iter().cloned());
    out.readings = found.iter().filter(|r| !social(r.utt.act)).chain(found.iter().filter(|r| social(r.utt.act))).cloned().collect();
    out.unknown = rest.unknown.iter().map(shift).collect();
    out.class_only = rest.class_only.iter().map(shift).collect();
    out.unsupported = rest.unsupported.as_ref().map(shift).or_else(|| {
        // The rest read nothing: the part of the line that is not understood is that rest.
        rest.readings.is_empty().then_some((from + (tail.len() - tail.trim_start().len()), text.trim_end().len()))
    });
    out.ambiguous_ref = rest.ambiguous_ref;
    out.missing = if rest.readings.is_empty() { Vec::new() } else { rest.missing.clone() };
    out.alternatives = rest.alternatives.clone();
    out.marks = whole.marks.clone();
    out.seq = lead.seq.clone();
    append(&mut out.seq, &rest.seq, from);
    out
}

/// The messages and choices of `more`, read from a piece of the line that starts at byte `from`, added after those of `seq`.
fn append(seq: &mut super::super::sequence::Sequence, more: &super::super::sequence::Sequence, from: usize) {
    use super::super::sequence::Feature;
    let shift = |s: &(usize, usize)| (s.0 + from, s.1 + from);
    let before = seq.messages.len();
    for m in &more.messages {
        let mut m = m.clone();
        m.span = shift(&m.span);
        m.unknown = m.unknown.iter().map(shift).collect();
        seq.messages.push(m);
    }
    for c in &more.choices {
        let mut c = c.clone();
        c.message += before;
        for a in &mut c.alternatives {
            match &mut a.feature {
                Feature::Attach { phrase, .. } => *phrase = shift(phrase),
                Feature::Sense { word, .. } | Feature::Referent { word, .. } => *word = shift(word),
                Feature::Force(_) => {}
            }
        }
        seq.choices.push(c);
    }
}
