//! The reading of a canonical line, a piece and many lines.

use super::*;

/// The reading of `line` standing for `text`, when it is clean; the places in it are those of `text`
/// (the whole line), because every reader of them cuts the line the player typed.
pub(in super::super) fn analyze_canonical(text: &str, line: &str, cx: &LanguageContext) -> Option<Analysis> {
    if line == text {
        return None;
    }
    // the line that stands for the typed one is read in the order of any line: the shapes read first come before the older readers
    let mut a = match super::reference::resolve(line, cx).or_else(|| shape(line, cx)) {
        Some(a) => a,
        None => analyze_plain(line, cx),
    };
    if a.readings.is_empty() || !a.unknown.is_empty() || a.unsupported.is_some() || !a.class_only.is_empty() || !a.seq.unread().is_empty() {
        return None;
    }
    stand_for(text, &mut a);
    Some(a)
}

/// The line read by a row of the package that is read first (`first yes`): a shape of the chart, else a turn of the dialogue.
pub(super) fn shape(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let mut a = super::graph::read_first(text, cx).or_else(|| super::graph::bind::dialogue_read::read_first(text, cx))?;
    a.seq = super::sequence::read(text, &a, cx);
    Some(a)
}

/// The gaps of stock, and the line each stands for: the opening words, then one item word. "There is no bread."
/// and "We are out of bread." say that a town has no bread, as "We have no bread." says it (docs/lingua.md).
pub(super) const STOCK_GAPS: [(&str, &str); 15] = [
    ("there is no", "We have no"),
    ("there's no", "We have no"),
    ("there are no", "We have no"),
    ("there isn't any", "We have no"),
    ("there aren't any", "We have no"),
    ("we are out of", "We have no"),
    ("we're out of", "We have no"),
    ("we have run out of", "We have no"),
    ("i am out of", "I have no"),
    ("i'm out of", "I have no"),
    ("the town is out of", "The town has no"),
    ("the town's out of", "The town has no"),
    ("we ran out of", "We didn't have"),
    ("i ran out of", "I didn't have"),
    ("the town ran out of", "The town didn't have"),
];

/// The places a stock gap may end with, which the line read keeps out ("There is no bread in the town." is read as
/// "We have no bread.").
pub(super) const STOCK_PLACES: [&str; 6] = word_list!(LINES_STOCK_PLACES);

/// The line that says a stock gap in full, or none: one item word after the opening, and at most one place after it.
/// A line of another shape is none, so no other line is changed by it.
pub(in super::super) fn stock_line(text: &str) -> Option<String> {
    let body = text.trim_end().strip_suffix('.')?;
    let words: Vec<&str> = body.split(' ').collect();
    let lc: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    for (gap, have) in STOCK_GAPS {
        let n = gap.split(' ').count();
        if lc.len() <= n || lc[..n].join(" ") != gap {
            continue;
        }
        let item = words[n];
        let place = lc[n + 1..].join(" ");
        if item.is_empty() || !item.chars().all(char::is_alphabetic) || !(place.is_empty() || STOCK_PLACES.contains(&place.as_str())) {
            return None;
        }
        return Some(format!("{have} {item}."));
    }
    None
}

/// Makes a whole reading of another line stand for `text`: its places are the whole line.
pub(super) fn stand_for(text: &str, a: &mut Analysis) {
    let whole = (0, text.len());
    for m in &mut a.seq.messages {
        m.span = whole;
    }
    a.seq.choices.retain(|c| c.alternatives.iter().all(|x| matches!(x.feature, super::sequence::Feature::Force(_))));
    a.unknown.clear();
    a.unsupported = None;
}

/// A part of a line read by itself: [`analyze_lines`] and the records, with no sequence.
pub fn analyze_piece(text: &str, cx: &LanguageContext) -> Analysis {
    if let Some(a) = super::recall::analysis_in(text, cx.here) {
        return a;
    }
    let mut a = if cx.mentions.is_empty() {
        analyze_lines(text, cx)
    } else {
        let mut cx_parse = cx.clone();
        cx_parse.referents.clear();
        let lower = text.to_lowercase();
        let about = lower.trim_start().starts_with("what about ") || lower.trim_start().starts_with("how about ");
        let has_it = super::token::tokenize(text).iter().any(|t| matches!(t.t.as_str(), "it" | "that" | "this"));
        let linked_last = cx.last.as_ref().and_then(|u| u.content.as_ref()).is_some_and(|c| c.link.is_some());
        if linked_last || (has_it && !about) {
            cx_parse.last = None;
        }
        analyze_lines(text, &cx_parse)
    };
    super::reference::fill(&mut a, cx);
    a
}

/// A line of one sentence that reads two ways takes its best alternative as its reading, so that
/// nothing waits for the answer to the question: the older parser's reading of "with a telescope"
/// as one more thing is not kept over the two that tell the phrase's place. A choice of a pronoun or
/// of force keeps the reading it has.
pub(super) fn adopt(a: &mut Analysis) {
    use super::sequence::Feature;
    if a.seq.messages.len() != 1 {
        return;
    }
    let Some(best) = a.seq.choices.first().filter(|c| matches!(c.alternatives[0].feature, Feature::Attach { .. } | Feature::Sense { .. })).map(|c| c.alternatives[0].reading.clone()) else { return };
    // The same message as the older parser read keeps the older confidence: only the place of the
    // phrase was open, not what was said.
    let mut best = best;
    if let Some(old) = a.readings.first() {
        if old.utt.act == best.utt.act && old.certainty == best.certainty && old.confidence > best.confidence && a.seq.choices[0].alternatives.iter().any(|x| x.reading.utt == old.utt) {
            best.confidence = old.confidence;
        }
    }
    a.readings = vec![best.clone()];
    a.sentences = vec![best];
    a.unsupported = None;
    a.missing = Vec::new();
}

/// The line's analysis, with a compound subject said as a pair ("Mira and Tom sell bread together", decision 310)
/// marked unsupported over the collective word: it is refused, not read as two clauses.
pub(super) fn analyze_lines(text: &str, cx: &LanguageContext) -> Analysis {
    let mut a = read_lines(text, cx);
    if let Some(crate::plan::Gap::Unsupported(span)) = super::constructions::read::collective_gap(text, cx) {
        a.unsupported = Some((span.start, span.end));
    }
    a
}

fn read_lines(text: &str, cx: &LanguageContext) -> Analysis {
    let a = base(text, cx);
    if !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none() {
        return a;
    }
    // A construction reads its parts as lines, and a part may hold a construction; the depth is bounded.
    thread_local! {
        static DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }
    if DEPTH.with(|d| d.get()) >= 2 {
        return a;
    }
    DEPTH.with(|d| d.set(d.get() + 1));
    let built = super::constructions::read::read(text, cx);
    DEPTH.with(|d| d.set(d.get() - 1));
    // A line of several clauses about the speaker ("My name is Anna, I am a baker."): one reading per clause, in order
    // (lingua.md 22.20); the first is the line's reading, all are its sentences.
    if built.is_none() && a.readings.is_empty() {
        if let Some(parts) = super::constructions::joined::about_self(text, cx).filter(|p| !p.is_empty()) {
            return Analysis { readings: vec![parts[0].clone()], sentences: parts, ..a };
        }
    }
    let Some(b) = built else { return a };
    // A construction's reading stands in the place of one the line did not give, or gave with a
    // construction it does not read, or with words not understood that the construction's parts understand.
    if a.readings.is_empty() || a.unsupported.is_some() || (b.unknown.len() < a.unknown.len()) {
        let losses = b.losses.clone();
        let mut made = Analysis {
            class_only: b.class_only.clone(),
            readings: vec![b.reading.clone()],
            unknown: b.unknown.clone(),
            missing: Vec::new(),
            unsupported: None,
            ambiguous_ref: false,
            sentences: vec![b.reading],
            alternatives: Vec::new(),
            seq: Default::default(),
            marks: Vec::new(),
        };
        carry_losses(&mut made, text, &losses);
        return made;
    }
    a
}

/// The most confidence a reading keeps when a focus, a time or a place was taken off the line to read it: below the 50 of a
/// reading that a deed may rest on.
pub(super) const LOSS_CONFIDENCE: u8 = 49;

thread_local! {
    static HOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The switch of this thread: with it on, words a reader took off the line (a focus, a time, a place) are marks of the
/// analysis and hold its readings back below [`LOSS_CONFIDENCE`]. Off by default: the readings are as they were.
pub fn set_hold_back(on: bool) {
    HOLD.with(|h| h.set(on));
}

/// Whether the losses of a reading hold it back (they do not, by default).
pub fn hold_back_on() -> bool {
    HOLD.with(|h| h.get())
}

/// Holds the readings of an analysis back, as a reading that lost words of the line is held (with the switch on).
pub(super) fn hold_back(a: &mut Analysis) {
    if !hold_back_on() {
        return;
    }
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()).chain(a.alternatives.iter_mut()) {
        r.confidence = r.confidence.min(LOSS_CONFIDENCE);
    }
    for r in a.seq.messages.iter_mut().filter_map(|m| m.reading.as_mut()) {
        r.confidence = r.confidence.min(LOSS_CONFIDENCE);
    }
}

/// The losses of a construction's parts ([`super::super::constructions::read::Loss`]) on the analysis: each is a mark of
/// the words as typed (the sort says what was lost), and the readings are held back ([`hold_back`]).
fn carry_losses(a: &mut Analysis, text: &str, losses: &[super::constructions::read::Loss]) {
    if losses.is_empty() || !hold_back_on() {
        return;
    }
    // ASCII lowering keeps every byte where it was, so the place found in the copy is the place in the line
    let low = text.to_ascii_lowercase();
    for l in losses {
        // a word that is not found in the line (it was written out by a reader) is the whole line
        let span = low.find(&l.word.to_ascii_lowercase()).map_or((0, text.len()), |at| (at, at + l.word.len()));
        a.marks.push(super::peel::Mark {
            kind: super::peel::Kind::Middle,
            text: l.word.clone(),
            span,
            grade: None,
            sort: l.sort,
        });
    }
    hold_back(a);
}

/// Whether the "it" of a clause is the empty "it" of time, weather and the hour ("What time is it?",
/// "Is it winter?", "Will it rain?", "Is it late?"), which refers to nothing and so is no referent to
/// ask about. The hour is a quality of the clause, not a thing, so it is read from `quality`.
pub fn expletive_it(act: Act, c: &Content) -> bool {
    if c.pred != Concept::Be || c.agent != Arg::Third(2) {
        return false;
    }
    match act {
        Act::AskWh(Wh::When) => true,
        Act::AskIf => {
            matches!(
                c.thing,
                Arg::Thing { concept: Concept::Winter | Concept::Spring | Concept::Summer | Concept::Autumn
                    | Concept::Rain | Concept::Weather | Concept::Morning | Concept::Evening | Concept::Night, .. }
            ) || c.quality == Some(Quality::Late)
        }
        _ => false,
    }
}
