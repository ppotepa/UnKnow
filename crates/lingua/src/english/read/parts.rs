//! A line of several sentences read as its sentences: each is read by itself, by the same readers and with the same known
//! words as a line of one sentence, and the line's analysis is made of theirs in the order said.
//!
//! Reading the line whole made the readers of one sentence (the improvement of the frame reader, the paraphrase classes, the
//! recall readers) stand over the first reading of the line, which is not always the first sentence: a greeting stands after
//! the substantive readings of the line, so the first sentence was taken for the reading that came first.

use super::*;
use crate::english::peel::{Mark, Sort};

/// The most sentences of a line that are read by themselves; a longer line is read as it was before.
const MOST: usize = 6;

/// The first words of a head that is bound to the clause after its comma.
const BINDING: [&str; 12] = ["if", "when", "while", "since", "because", "although", "though", "before", "after", "as", "unless", "until"];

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
        let mut a = analyze(piece, &told);
        super::bound::there(piece, &out.sentences, &mut a);
        super::super::reference::note_sentence(&mut told, piece, &a.sentences);
        let shift = |s: &(usize, usize)| (s.0 + from, s.1 + from);
        // A sentence none of whose words make a reading is let go whole when another sentence is read: its words are not asked
        // about, and the line says that part was not understood.
        let unread = a.sentences.is_empty() && a.readings.is_empty();
        if !unread {
            out.unknown.extend(a.unknown.iter().map(shift));
            out.class_only.extend(a.class_only.iter().map(shift));
        }
        if out.unsupported.is_none() {
            out.unsupported = if unread { Some(shift(&(0, piece.trim_end().len()))) } else { a.unsupported.as_ref().map(shift) };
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

/// Keep both independent statements when they account for the whole joined
/// message and the place of the second can be filled from the first.
fn place_pair(tail: &str, whole: &Analysis, lead: &Analysis, rest: &Analysis) -> Option<Analysis> {
    fn statement(a: &Analysis) -> Option<&crate::mcl::Message> {
        let [reading] = a.sentences.as_slice() else { return None };
        if reading.utt.act != Act::Assert || a.ambiguous_ref || !a.unknown.is_empty()
            || !a.class_only.is_empty() || a.unsupported.is_some() || a.seq.tie().is_some() { return None; }
        let m = reading.utt.content.as_ref()?.frame.as_ref()?.message.as_deref()?;
        (m.source == crate::mcl::Source::None).then_some(m)
    }
    if tail.trim_end().ends_with('?') { return None; }
    let (joined, left, right) = (statement(whole)?, statement(lead)?, statement(rest)?);
    let at = |m: &crate::mcl::Message| matches!(m.nodes.first(), Some(MNode::Ev { concept, .. }) if legend::name_of(*concept) == "Be");
    if !at(left) || !at(right) || !matches!(joined.nodes.first(), Some(MNode::Op { op: crate::mcl::Op::And, .. })) { return None; }
    let mut resolved = rest.clone();
    super::bound::there(tail, &lead.sentences, &mut resolved);
    if statement(&resolved)? == right || &super::frame::conjoin(vec![left.clone(), right.clone()])? != joined { return None; }
    // Turn planning reads the sequence, not the compatibility list of sentences.
    let ([message], [reading]) = (resolved.seq.messages.as_mut_slice(), resolved.sentences.as_slice()) else { return None };
    message.reading = Some(reading.clone());
    Some(resolved)
}

/// A line whose pieces around a comma are each a clause that reads alone, when the line does not read whole: "I need a room, how
/// much is it?" is a statement and a question. The first piece is answered; a second piece that reads nothing is let go. A comma
/// inside one clause (a list, a name called, "If you can, help me.") leaves a piece that does not read alone, and the line stays whole.
fn clause_pair(text: &str, comma: usize, from: usize, whole: Analysis, lead: Analysis, rest: Analysis) -> Analysis {
    let clause = matches!(lead.sentences.as_slice(), [r] if r.confidence >= 50 && r.utt.content.is_some() && !social(r.utt.act))
        && lead.unknown.is_empty() && lead.unsupported.is_none() && lead.missing.is_empty() && !lead.ambiguous_ref;
    // a rest that reads nothing at all, with every word known ("..., what I told you."), is let go after a head that is a clause
    let let_go = clause && rest.sentences.is_empty() && rest.readings.is_empty() && rest.unknown.is_empty();
    let reads = let_go || rest.sentences.iter().all(|r| r.confidence >= 50) && rest.unsupported.is_none();
    // a second clause after "but" that the whole line's reading left out is a part of its own
    let dropped = clause && from > comma + 1 && rest.sentences.len() == 1 && rest.sentences[0].utt.content.is_some()
        && matches!((whole.sentences.as_slice(), lead.sentences.as_slice()), ([w], [l]) if w.utt.content == l.utt.content);
    // "That looks good, how much is it?": a rest that asks or does something of its own is a part of its own whatever the head
    // gave. A head that is a clause is the first part; one that reads weakly or not is the part not understood.
    let acts = matches!(rest.sentences.as_slice(), [r] if r.confidence >= 50 && !social(r.utt.act) && r.utt.act != Act::Assert)
        && rest.unknown.is_empty() && rest.unsupported.is_none();
    // "..., wasn't it?": a tag of auxiliaries and pronouns asks about the head, and says nothing without it
    let tag = grammar_only(&text[comma + 1..]);
    // "If you can, help me.": a head that opens a condition or a time is bound to what follows
    let bound = text[..comma].split_whitespace().next().is_some_and(|w| BINDING.contains(&w.to_lowercase().as_str()));
    // a head of one word ("Well", "Say") says nothing by itself; only a statement or a refusal stands before a question as a part
    let said = text[..comma].split_whitespace().count() > 1
        && matches!(lead.sentences.as_slice(), [r] if r.confidence >= 50 && r.utt.content.is_some() && matches!(r.utt.act, Act::Assert | Act::Refuse))
        && lead.unknown.is_empty() && lead.unsupported.is_none() && lead.missing.is_empty() && !lead.ambiguous_ref;
    // the whole line's reading left the head out, or gave nothing
    let lost = whole.unsupported.is_some() || whole.sentences.is_empty()
        || matches!((whole.sentences.as_slice(), rest.sentences.as_slice()), ([w], [r]) if w.utt.content == r.utt.content);
    if reads && clause && !bound && from > comma + 1 {
        if let Some(resolved) = place_pair(&text[from..], &whole, &lead, &rest) {
            return assemble(text, from, whole, lead, resolved);
        }
    }
    if acts && !tag && !bound && said && lost {
        return assemble(text, from, whole, lead, rest);
    }
    let unheard = clause && !bound && whole.sentences.is_empty() && whole.readings.is_empty() && !rest.sentences.is_empty();
    if reads && clause && (whole.unsupported.is_some() || dropped || unheard) {
        return assemble(text, from, whole, lead, rest);
    }
    if !acts || tag || !lead.sentences.is_empty() || whole.unsupported.is_none() {
        return whole;
    }
    let head = &text[..comma];
    let unread = (head.len() - head.trim_start().len(), head.trim_end().len());
    let lead = Analysis { seq: lead.seq, ..Analysis::default() };
    let mut out = assemble(text, from, whole, lead, rest);
    out.unsupported = Some(unread);
    out
}

/// Whether the words are only auxiliaries, pronouns and "not".
fn grammar_only(text: &str) -> bool {
    crate::english::graph::classes::classify(text).iter().all(|w| w.cls.iter().any(|c| matches!(c.class, "COP" | "DO" | "HAVE" | "MOD" | "NOT" | "PRON" | "END")))
}

/// Whether the words are "please" and no other.
fn only_please(text: &str) -> bool {
    let words = crate::english::graph::classes::classify(text);
    let mut said = words.iter().filter(|w| !w.cls.iter().any(|c| c.class == "END")).peekable();
    said.peek().is_some() && said.all(|w| w.cls.iter().any(|c| c.class == "PLEASE"))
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

/// A line of one sentence cut at its first comma when what stands before the comma reads alone as a whole line of an act with
/// no content (a greeting, thanks, an apology, a farewell, an acknowledgement): the lead-in is a part of its own and the rest is
/// read by itself, whatever reading the line had whole ("Thank you, that is all.", "Sorry, where is the forge?"). A head that is
/// no such act ("If you can, help me.") leaves the line whole.
pub(super) fn lead_in(text: &str, whole: Analysis, cx: &LanguageContext) -> Analysis {
    if let Some(said) = addressed(text, cx) {
        return again_kept(text, said, cx);
    }
    let mut out = lead_cut(text, whole, cx);
    // a line whose messages are already read one by one keeps them, the unread one with its place
    if out.readings.is_empty() && out.sentences.is_empty() && out.seq.messages.iter().all(|m| m.reading.is_none()) {
        out = by_parts(text, &out, cx).unwrap_or(out);
    }
    again_kept(text, out, cx)
}

/// "What is your name again?" read whole by any reader keeps that it was asked again, for the one who answers.
fn again_kept(text: &str, mut a: Analysis, cx: &LanguageContext) -> Analysis {
    use super::super::peel;
    if peel::peel_enabled() && !a.readings.is_empty() && !a.marks.iter().any(|m| m.kind == Kind::Again) {
        if let Some(p) = peel::peel(text, &super::names_in_reach(cx)) {
            a.marks.extend(p.marks.into_iter().filter(|m| m.kind == Kind::Again));
            a.marks.sort_by_key(|m| m.span);
        }
    }
    a
}

/// "How do you know, Hera?", "What do you do, friend?": the listener's name, or a word of address of the words of talk,
/// after the last comma of a line says to whom it is said, and is no part of what it says. The line is read without it, where it reads so.
fn addressed(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let comma = text.rfind(',')?;
    let name = text[comma + 1..].trim().trim_end_matches(['.', '?', '!']);
    let listener = cx.addressee_name.as_deref().unwrap_or("");
    let named = listener.eq_ignore_ascii_case(name) || listener.split_whitespace().any(|n| n.eq_ignore_ascii_case(name));
    let called = !name.is_empty() && (named || super::super::peel::addresses(&name.to_lowercase(), "", true));
    let head = text[..comma].trim_end();
    if !called || !head.chars().any(char::is_alphanumeric) {
        return None;
    }
    let mark = text.trim_end().chars().last().filter(|c| matches!(c, '.' | '?' | '!'));
    let mut line = head.to_string();
    line.extend(mark);
    let mut a = analyze(&line, cx);
    if a.readings.is_empty() || a.unsupported.is_some() {
        return None;
    }
    let at = comma + 1 + text[comma + 1..].find(name)?;
    a.marks.push(Mark { kind: Kind::Address, text: text[at..at + name.len()].to_string(), span: (at, at + name.len()), grade: None, sort: Sort::Filler });
    Some(a)
}

/// "Bran, where does he live?": a name of the talk set before a comma stands where its pronoun is said.
fn fronted_name(text: &str, cx: &LanguageContext) -> Option<String> {
    let (head, rest) = text.split_once(',')?;
    let head = head.trim();
    let talking = super::names_in_reach(cx).into_iter().any(|n| n.eq_ignore_ascii_case(head));
    if talking || head.contains(char::is_whitespace) || !is_a_name(head, cx) {
        return None;
    }
    let mut done = false;
    let words: Vec<String> = rest
        .split_whitespace()
        .map(|w| {
            let bare = w.trim_end_matches(|c: char| !c.is_alphanumeric());
            if !done && (bare.eq_ignore_ascii_case("he") || bare.eq_ignore_ascii_case("she")) {
                done = true;
                format!("{head}{}", &w[bare.len()..])
            } else {
                w.to_string()
            }
        })
        .collect();
    done.then(|| words.join(" "))
}

fn lead_cut(text: &str, whole: Analysis, cx: &LanguageContext) -> Analysis {
    if whole.sentences.len() > 1 {
        return whole;
    }
    let Some(comma) = first_comma(text) else { return whole };
    let (head, tail) = (&text[..comma], &text[comma + 1..]);
    if head.trim().is_empty() || !tail.chars().any(char::is_alphanumeric) {
        return whole;
    }
    let lead = analyze(head, cx);
    // a formula said as an exclamation ("Never mind", "Oh well") is a part of its own though it holds a clause
    let alone = matches!(lead.sentences.as_slice(), [r] if social(r.utt.act) && (r.utt.content.is_none() || r.utt.act == Act::Exclaim) && r.confidence >= 50)
        && lead.unknown.is_empty() && lead.unsupported.is_none();
    // "..., but nobody was there.": the second clause is read without the word that joins it
    let from = if tail.trim_start().starts_with("but ") { text.len() - tail.trim_start().len() + 4 } else { comma + 1 };
    let rest = analyze(&text[from..], cx);
    if !alone {
        return clause_pair(text, comma, from, whole, lead, rest);
    }
    // "Please, tell me your name.": the courtesy is of what is asked, and agrees to nothing
    if only_please(head) && !rest.sentences.is_empty() {
        let read = whole.unsupported.is_none() && !whole.sentences.is_empty();
        return if read { whole } else { assemble(text, from, whole, Analysis { seq: lead.seq, ..Analysis::default() }, rest) };
    }
    let agrees = matches!(lead.sentences[0].utt.act, Act::Accept | Act::Refuse);
    // "Yes, exactly.", "Sure, why not.": a tail that only strengthens the answer adds nothing to it
    let strengthens = |r: &Reading| r.utt.content.is_none() && (r.utt.act == Act::Accept || r.utt.act == lead.sentences[0].utt.act);
    if agrees && !rest.sentences.is_empty() && rest.sentences.iter().all(strengthens) {
        return lead;
    }
    // "Yes, I do.", "Right, I will.": who and the auxiliary alone are the answer itself
    if agrees && grammar_only(tail) {
        return if whole.unsupported.is_none() && !whole.sentences.is_empty() { whole } else { lead };
    }
    let thanks = |r: &Reading| matches!(r.utt.act, Act::Thank | Act::Greet) && r.utt.content.is_none();
    // A rest that read nothing is no courtesy: an empty list of sentences is not "all courtesies".
    let courtesy_rest = !rest.sentences.is_empty() && rest.sentences.iter().all(thanks);
    // A rest that does something (asks, requests, offers, promises) is a part of its own after any lead; a plain statement after a lead
    // the reader read whole stays whole ("Thanks, I should be going now." is one farewell), and so does an apology before a question
    // ("Sorry, where is the inn?"): the lead adds nothing the line does not say.
    let rest_acts = rest.sentences.first().is_some_and(|r| r.utt.act != Act::Assert);
    let unread_rest = rest.sentences.is_empty() && !rest.unknown.is_empty();
    let widen = lead.sentences[0].utt.act != Act::Apologize && !whole.readings.first().is_some_and(|r| r.utt.act == Act::Farewell);
    // An agreement or a refusal is one part of the line and the clause after it another.
    let cut = courtesy_rest || if agrees { !rest.sentences.is_empty() } else { whole.unsupported.is_some() || !whole.missing.is_empty() || (widen && (rest_acts || unread_rest)) };
    if !cut {
        return whole;
    }
    assemble(text, from, whole, lead, rest)
}

/// The analysis of a line cut at `from` (just after a comma) into its lead and its rest, each read by itself.
pub(super) fn assemble(text: &str, from: usize, whole: Analysis, lead: Analysis, mut rest: Analysis) -> Analysis {
    let tail = &text[from..];
    super::bound::there(tail, &lead.sentences, &mut rest);
    let shift = |s: &(usize, usize)| (s.0 + from, s.1 + from);
    let mut out = Analysis::default();
    out.sentences = lead.sentences.clone();
    out.sentences.extend(rest.sentences.iter().cloned());
    let mut found = lead.readings.clone();
    found.extend(rest.readings.iter().cloned());
    out.readings = found.iter().filter(|r| !social(r.utt.act)).chain(found.iter().filter(|r| social(r.utt.act))).cloned().collect();
    // The words of a rest that read nothing are let go with it, not asked about.
    let rest_read = !rest.readings.is_empty();
    out.unknown = rest.unknown.iter().filter(|_| rest_read).map(shift).collect();
    out.class_only = rest.class_only.iter().filter(|_| rest_read).map(shift).collect();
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
pub(super) fn append(seq: &mut super::super::sequence::Sequence, more: &super::super::sequence::Sequence, from: usize) {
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

/// The words that join a part to the one before it: the part is read without them.
const JOINERS: [&str; 7] = ["so", "because", "when", "if", "but", "and", "or"];

/// The joining words a line is cut before.
const CUT_BEFORE: [&str; 4] = ["so", "because", "when", "if"];

/// What a part weighs among the parts of a line: a question before a request, a request before a statement, a statement
/// before a greeting.
fn weight(act: Act) -> u8 {
    match act {
        _ if social(act) => 0,
        Act::AskWh(_) | Act::AskIf | Act::Clarify => 3,
        Act::Request | Act::Offer | Act::Propose | Act::Promise => 2,
        _ => 1,
    }
}

/// The names that may open a line as whom it is said to, or a person it is about: the two who talk and those told of.
fn is_a_name(word: &str, cx: &LanguageContext) -> bool {
    let told = cx.referents.iter().filter_map(|r| r.name.as_deref()).chain(cx.mentions.iter().filter_map(|m| m.name.as_deref()));
    let low = word.to_lowercase();
    super::names_in_reach(cx).into_iter().chain(told.flat_map(str::split_whitespace)).any(|n| n.to_lowercase() == low)
}

/// The bytes where the parts of a line start: after a comma, before a joining word, and with `clauses` where a clause of the
/// likeliest cutting ([`segment`](super::super::segment::segment)) starts.
fn cuts(text: &str, clauses: bool) -> Vec<usize> {
    let toks: Vec<_> = super::super::token::tokenize(text).into_iter().filter(|t| !matches!(t.k, super::super::token::TK::Cue(_))).collect();
    let mut out = vec![0];
    for (i, t) in toks.iter().enumerate().skip(1) {
        if toks[i - 1].t == "," || toks[i - 1].t == ";" || CUT_BEFORE.contains(&t.t.as_str()) {
            out.push(t.s);
        }
    }
    if clauses {
        let words: Vec<&str> = toks.iter().map(|t| t.t.as_str()).collect();
        if let Some(cut) = super::super::segment::segment(&words).first() {
            out.extend(cut.segments.iter().filter_map(|s| toks.get(s.span.start)).map(|t| t.s));
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// A line that reads nothing whole, read by its parts. A name at its head is taken off; then the line is cut at its commas
/// and joining words, and where that reads nothing, at its clauses too. None when no part reads.
pub(super) fn by_parts(text: &str, whole: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    // "I - I'm hungry.": a line that opens by saying its first word again is a restart, and no line of parts
    let mut opening = text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty());
    if opening.next().zip(opening.next()).is_some_and(|(a, b)| a.eq_ignore_ascii_case(b)) {
        return None;
    }
    if let Some(line) = fronted_name(text, cx) {
        let mut a = analyze(&line, cx);
        if !a.readings.is_empty() {
            super::lines::stand_for(text, &mut a);
            return Some(a);
        }
    }
    let words: Vec<(usize, &str)> = text.split_whitespace().map(|w| (w.as_ptr() as usize - text.as_ptr() as usize, w.trim_matches(|c: char| !c.is_alphanumeric()))).collect();
    let named = words.iter().take_while(|(_, w)| is_a_name(w, cx)).count();
    if named > 0 && named < words.len() {
        let from = words[named].0;
        let rest = analyze(&text[from..], cx);
        if !rest.readings.is_empty() {
            let mut out = assemble(text, from, whole.clone(), Analysis::default(), rest);
            let end = text[..from].trim_end_matches(|c: char| !c.is_alphanumeric()).len();
            out.marks.push(Mark { kind: Kind::Address, text: text[..end].to_string(), span: (0, end), grade: None, sort: Sort::Filler });
            out.marks.sort_by_key(|m| m.span);
            return Some(out);
        }
    }
    joined_parts(text, &cuts(text, false), cx).or_else(|| joined_parts(text, &cuts(text, true), cx))
}

/// The parts of a line between the places of `starts`, each read by itself; an unread part is a gap with its place and
/// spoils none of the others. A part after "or" is the other choice of the question before it.
fn joined_parts(text: &str, starts: &[usize], cx: &LanguageContext) -> Option<Analysis> {
    if starts.len() < 2 {
        return None;
    }
    let asks = text.trim_end().ends_with('?');
    let mut out = Analysis::default();
    let mut found: Vec<Reading> = Vec::new();
    let mut gaps: Vec<(usize, usize)> = Vec::new();
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).copied().unwrap_or(text.len());
        let mut from = start;
        let mut other = false;
        loop {
            let rest = &text[from..end];
            let trimmed = rest.trim_start();
            let word = trimmed.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
            if !JOINERS.iter().any(|j| word.eq_ignore_ascii_case(j)) {
                from += rest.len() - trimmed.len();
                break;
            }
            other |= word.eq_ignore_ascii_case("or");
            from += rest.len() - trimmed.len() + word.len();
        }
        let piece = text[from..end].trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';'));
        if !piece.chars().any(char::is_alphanumeric) {
            continue;
        }
        let span = (from, from + piece.len());
        // "Do you sell bread, or ale?": the head of a choice is a question, though the mark stands after the other choice
        let before_or = text[end..].trim_start().split(' ').next().is_some_and(|w| w.eq_ignore_ascii_case("or"));
        let line = if asks && before_or { format!("{piece}?") } else { piece.to_string() };
        let mut a = analyze(&line, cx);
        if other {
            if let Some(first) = found.last_mut().filter(|r| r.utt.content.as_ref().is_some_and(|c| c.link.is_none())) {
                if let Some(second) = a.readings.first().and_then(|r| r.utt.content.clone()).or_else(|| other_choice(first, piece, cx)) {
                    if let Some(c) = first.utt.content.as_mut() {
                        c.link = Some(Box::new(Link { op: crate::mcl::Op::Or, others: vec![second], holder: Arg::None }));
                    }
                    let linked = first.clone();
                    if let Some(s) = out.sentences.last_mut() {
                        *s = linked.clone();
                    }
                    if let Some(m) = out.seq.messages.last_mut() {
                        m.reading = Some(linked);
                    }
                    continue;
                }
            }
        }
        if a.readings.is_empty() {
            gaps.push(span);
            continue;
        }
        let shift = |s: &(usize, usize)| (s.0 + from, s.1 + from);
        out.unknown.extend(a.unknown.iter().map(shift));
        out.class_only.extend(a.class_only.iter().map(shift));
        out.ambiguous_ref |= a.ambiguous_ref;
        out.marks.extend(a.marks.drain(..).map(|mut m| {
            m.span = shift(&m.span);
            m
        }));
        if found.first().is_none_or(|r| weight(a.readings[0].utt.act) > weight(r.utt.act)) {
            out.missing = a.missing;
        }
        if a.sentences.is_empty() {
            out.sentences.push(a.readings[0].clone());
        } else {
            out.sentences.append(&mut a.sentences);
        }
        found.append(&mut a.readings);
        append(&mut out.seq, &a.seq, from);
    }
    if found.is_empty() {
        return None;
    }
    found.sort_by_key(|r| std::cmp::Reverse(weight(r.utt.act)));
    out.readings = found;
    let mut gaps = gaps.into_iter();
    out.unsupported = gaps.next();
    out.unknown.extend(gaps.filter(|&(a, b)| text.get(a..b).is_some_and(word_sized)));
    out.unknown.sort_unstable();
    Some(out)
}

/// Whether an unread part is small enough to be asked about as a word: one word, or two of which neither is a verb. A
/// longer part is a clause that was not followed, and a question never says it back.
fn word_sized(part: &str) -> bool {
    let words: Vec<&str> = part.split(|c: char| !(c.is_alphanumeric() || c == '\'')).filter(|w| !w.is_empty()).collect();
    let verb = |w: &&str| super::super::morph::analyse(&w.to_lowercase()).iter().any(|a| a.cat == super::super::morph::Cat::Verb);
    words.len() <= 1 || words.len() == 2 && !words.iter().any(verb)
}

/// "... or ale?": a thing said as the other choice stands in the place of the thing of the question before it.
fn other_choice(first: &Reading, piece: &str, cx: &LanguageContext) -> Option<Content> {
    let words: Vec<String> = piece.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_string).collect();
    let arg = super::arg_of_text(&words, cx)?;
    let mut c = first.utt.content.clone()?;
    let slot = [&mut c.thing, &mut c.patient, &mut c.place].into_iter().find(|a| matches!(a, Arg::Thing { .. } | Arg::Name(_)))?;
    *slot = arg;
    Some(c)
}

#[cfg(test)]
#[path = "messy_tests.rs"]
mod messy_tests;
