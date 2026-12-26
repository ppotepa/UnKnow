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
///
/// The rows know nothing of who listens, so what the older readers do for the listener is done here: a line with a concept the
/// listener does not have is left to them, which mark the word; "it" and "he" are filled from the talk; and a look is kept.
///
/// "Please" before or after a line changes nothing of what it asks: a line no row reads with it is read without it.
pub(super) fn shape(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    as_typed(text, cx).or_else(|| {
        let mut a = as_typed(&without_please(text)?, cx)?;
        stand_for(text, &mut a);
        Some(a)
    })
}

/// The line without a "please" at its start or its end, or none when it has none or is nothing else.
fn without_please(text: &str) -> Option<String> {
    ["please", "pls", "plz"].into_iter().find_map(|word| without_word(text, word))
}

fn without_word(text: &str, word: &str) -> Option<String> {
    let line = text.trim();
    let body = line.trim_end_matches(['.', '!', '?']);
    let mark = &line[body.len()..];
    let edge = |c: char| c == ',' || c == ' ';
    let is_word = |s: Option<&str>| s.is_some_and(|s| s.eq_ignore_ascii_case(word));
    let rest = if is_word(body.get(..word.len())) && body[word.len()..].starts_with(edge) {
        body[word.len()..].trim_start_matches(edge)
    } else {
        let at = body.len().checked_sub(word.len())?;
        if !is_word(body.get(at..)) || !body[..at].ends_with(edge) {
            return None;
        }
        body[..at].trim_end_matches(edge)
    };
    let first = rest.chars().next()?;
    Some(format!("{}{}{mark}", first.to_uppercase(), &rest[first.len_utf8()..]))
}

fn as_typed(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let open = super::pointed::open(text, cx);
    let mut a = super::graph::read_first(text, &open).or_else(|| super::graph::bind::dialogue_read::read_first(text, &open))?;
    let message = |r: &Reading| r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).is_none_or(|m| super::frame::message_known(m, cx));
    if !a.readings.iter().all(message) {
        return None;
    }
    finish(text, &mut a, cx);
    if let Some(answer) = answered_topic(text, &a, cx) {
        a.readings[0] = answer.clone();
        a.sentences[0] = answer.clone();
        a.seq.messages[0].reading = Some(answer);
    }
    Some(a)
}

/// A bare noun is a topic on its own. After a direct "what" question it may
/// instead supply the single missing participant of the other speaker's turn.
fn answered_topic(text: &str, a: &Analysis, cx: &LanguageContext) -> Option<Reading> {
    let last = cx.last.as_ref()?;
    if last.act != Act::AskWh(Wh::What) || text.trim_end().ends_with('?') { return None; }
    let asked = last.content.as_ref()?;
    if asked.link.is_some() || asked.reason.is_some() || asked.source != Arg::None
        || asked.owner == Arg::Asked || asked.place == Arg::Asked || asked.inner_agent == Arg::Asked { return None; }
    let [topic] = a.readings.as_slice() else { return None };
    let c = topic.utt.content.as_ref()?;
    if topic.utt.act != Act::Assert || c.pred != Concept::Talk || c.agent != Arg::Speaker
        || c.patient != Arg::None || c.neg || c.source != Arg::None || c.link.is_some()
        || !matches!(c.thing, Arg::Thing { .. }) { return None; }
    if a.ambiguous_ref || !a.unknown.is_empty() || !a.class_only.is_empty() || a.unsupported.is_some()
        || !a.alternatives.is_empty() || !a.seq.choices.is_empty() || a.sentences.len() != 1 || a.seq.messages.len() != 1 { return None; }
    let tokens = graph::classes::classify(text);
    let [_, noun, end] = tokens.as_slice() else { return None };
    if !graph::classes::has(noun, "N") || !graph::classes::has(end, "END") { return None; }
    let mut filled = asked.turned();
    if let Some(frame) = filled.frame.as_mut() { frame.message = None; }
    {
        let mut open = [&mut filled.agent, &mut filled.patient, &mut filled.thing].into_iter().filter(|v| **v == Arg::Asked);
        *open.next()? = c.thing.clone();
        if open.next().is_some() { return None; }
    }
    let mut answer = topic.clone();
    answer.utt.content = Some(filled);
    let (m, lost) = adapt::reading_to_mcl(&answer);
    if !lost.0.is_empty() || m.validate().is_err() || m.act != crate::mcl::Act::Assert
        || m.nodes.iter().any(|n| matches!(n, MNode::En(Ent::Asked))) { return None; }
    Some(answer)
}

/// The last face of a line.
fn cue(tokens: &[super::token::Tok]) -> Option<super::super::Cue> {
    tokens.iter().rev().find_map(|t| match t.k {
        super::token::TK::Cue(c) => Some(c),
        _ => None,
    })
}

/// "Why don't we go? :)": the line before the face that stands after its last mark, none when no face does.
pub(super) fn faceless(text: &str) -> Option<&str> {
    let end = text.rfind(['.', '!', '?'])? + 1;
    let rest = text[end..].trim();
    (!rest.is_empty() && !rest.contains(char::is_alphanumeric) && cue(&super::token::tokenize(rest)).is_some()).then(|| &text[..end])
}

/// Gives the reading of a line without its face to the whole line, with the face as its cue.
pub(super) fn with_face(text: &str, a: &mut Analysis) {
    stand_for(text, a);
    let cue = cue(&super::token::tokenize(text));
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
        r.utt.cue = cue;
    }
}

/// What a reading of the constructions has besides its message, when it stands for the whole line: the cue, the time only
/// where the line says it, the confidence of a line read whole, and the things its pronouns point at.
pub(super) fn finish(text: &str, a: &mut Analysis, cx: &LanguageContext) {
    let tokens = super::token::tokenize(text);
    let cue = cue(&tokens);
    let now = tokens.iter().any(|t| t.t == "now");
    let later = tokens.iter().any(|t| t.t == "later");
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
        r.utt.cue = cue;
        // the present tense of a row is no word "now"
        if let Some(c) = r.utt.content.as_mut() {
            c.time = match std::mem::replace(&mut c.time, Time::None) {
                Time::Now if !now => Time::None,
                // "Come now.", "I will help you later.": the word the message says by its tense alone
                Time::None if now => Time::Now,
                Time::None if later && r.utt.act != Act::Farewell => Time::Later,
                t => t,
            };
        }
        r.confidence = r.confidence.max(SHAPE_CONFIDENCE);
        // a question is said for sure by the one who asks it: that they do not know the answer is in its message
        if matches!(r.utt.act, Act::AskIf | Act::AskWh(_)) && r.certainty == Certainty::DontKnow {
            r.certainty = Certainty::Sure;
        }
    }
    well(&tokens, a);
    moved(a, cx);
    let open = super::bound::before(a);
    super::pointed::settle(text, a, cx);
    super::reference::fill(a, cx);
    super::bound::carry(&open, a);
    super::bound::here(text, a, cx.here);
    a.seq = super::sequence::read(text, a, cx);
}

/// "What about tomorrow?" after a question asks the same question of another time.
fn moved(a: &mut Analysis, cx: &LanguageContext) {
    let Some(last) = cx.last.as_ref().filter(|u| matches!(u.act, Act::AskIf | Act::AskWh(_))) else { return };
    let Some(asked) = last.content.as_ref() else { return };
    // "At the farm." after "Where do you live?" says the place that was asked for
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()).filter(|r| r.utt.act == Act::Assert && asked.place == Arg::Asked) {
        let sited = |c: &&Content| c.pred == Concept::Be && c.agent == Arg::Unknown && c.quality.is_none() && c.thing == Arg::None && c.place != Arg::None && !c.neg;
        if let Some(place) = r.utt.content.as_ref().filter(sited).map(|c| c.place.clone()) {
            r.utt.content = Some(Content { place, frame: None, ..asked.clone() });
        }
    }
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()).filter(|r| r.utt.act == Act::AskIf) {
        let bare = |c: &&Content| c.pred == Concept::Be && c.agent == Arg::Unknown && c.quality.is_none() && c.thing == Arg::None && c.place == Arg::None && c.time != Time::None && !c.neg;
        if let Some(time) = r.utt.content.as_ref().filter(bare).map(|c| c.time.clone()) {
            r.utt.act = last.act;
            r.utt.content = Some(Content { time, frame: None, ..asked.clone() });
        }
    }
}

/// "How are you?", "Are you all right?" and the "And you?" that turns it back ask whether one is well: the quality asked of the
/// one addressed is "fine". "What are you like?" asks for the character with the same message, so its word decides.
fn well(tokens: &[super::token::Tok], a: &mut Analysis) {
    if tokens.iter().any(|t| t.t == "what") && !tokens.windows(2).any(|w| w[1].t == "you" && w[0].t == "about") {
        return;
    }
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()).filter(|r| r.utt.act == Act::AskWh(Wh::What)) {
        if let Some(c) = r.utt.content.as_mut().filter(|c| c.pred == Concept::Be && c.agent == Arg::Addressee && c.quality.is_none() && matches!(c.thing, Arg::None | Arg::Asked) && c.place == Arg::None) {
            (c.quality, c.thing) = (Some(Quality::Fine), Arg::None);
        }
    }
}

/// The confidence of a line a row covers whole: that of a clean line of the older readers.
pub(super) const SHAPE_CONFIDENCE: u8 = 92;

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
    let open = super::bound::before(&a);
    super::reference::fill(&mut a, cx);
    super::bound::carry(&open, &mut a);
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

thread_local! {
    static DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// How many constructions are reading their parts as lines, one inside another.
pub(super) fn depth() -> u8 {
    DEPTH.with(std::cell::Cell::get)
}

fn read_lines(text: &str, cx: &LanguageContext) -> Analysis {
    let a = base(text, cx);
    if !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none() {
        return a;
    }
    // A construction reads its parts as lines, and a part may hold a construction; the depth is bounded.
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
