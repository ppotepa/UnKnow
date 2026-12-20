//! A line as a sequence of messages, a choice among readings, and parts not understood (packet 5L6,
//! docs/lingua.md#composing-a-sentence).
//!
//! * **A sequence.** A line of several sentences, or of clauses that one reading cannot hold, gives
//!   its messages in the order said, each with the byte span it came from in the line
//!   ([`Message::span`]). A part that is not read keeps its span, so the repair can name it
//!   ([`Sequence::did_not_understand`]) while the others are read.
//! * **A choice.** A part that reads two ways gives [`Choice`]: the readings, best first, each with the
//!   [`Feature`] that tells it from the others, and the question that would settle it. The first
//!   reading is also the reading of the line, so nothing waits for the answer. A choice is a tie
//!   when the two best readings are within [`TIE`] of each other; only a tie is asked about
//!   ([`super::repair`]).
//!
//! Four kinds are told: a phrase that hangs on the noun or on the verb ("I saw the man with a
//! telescope"), a word that is a noun or a verb ("I saw her duck"), a pronoun with two things it may
//! stand for, and a question that is a request ("Could you pass the salt?").
//! Nothing is made up: a word the lexicon lacks stays an unknown span in the alternatives.

use super::*;

/// Two readings this near in score are a tie, which is asked about.
pub const TIE: u8 = 8;

/// One message of a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Message {
    /// Where it came from: byte start and end in the line.
    pub span: (usize, usize),
    /// What it was read as; none when nothing was read.
    pub reading: Option<Reading>,
    /// Words in it that were not understood (byte spans in the line).
    pub unknown: Vec<(usize, usize)>,
    /// A construction in it that is not supported.
    pub unsupported: bool,
}

impl Message {
    /// Read, with no word or construction left over.
    pub fn clear(&self) -> bool {
        self.reading.is_some() && self.unknown.is_empty() && !self.unsupported
    }
}

/// Where a phrase hangs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Site {
    /// On the noun before it: "the man with a telescope".
    Noun,
    /// On the verb: "saw it with a telescope".
    Verb,
}

/// What tells one reading from the others.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Feature {
    /// The phrase (byte span) hangs on the noun or on the verb.
    Attach { phrase: (usize, usize), to: Site },
    /// The word (byte span) is a noun or, with `verb`, a verb.
    Sense { word: (usize, usize), verb: bool },
    /// The word (byte span) stands for this one of the things spoken of.
    Referent { word: (usize, usize), is: Arg },
    /// The sentence is this act: "Could you pass the salt?" is a request or a question.
    Force(Act),
}

/// One reading of an unclear part, with what tells it from the others.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Alternative {
    pub reading: Reading,
    pub feature: Feature,
    /// 0 to 100: how likely, the order of the list.
    pub score: u8,
}

/// An unclear part: its readings, best first.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Choice {
    /// The index of the message it belongs to.
    pub message: usize,
    pub alternatives: Vec<Alternative>,
    /// What to ask to settle it.
    pub question: String,
    /// Whether the readings are so near that a listener asks (a tie of a kind that is asked).
    pub ask: bool,
}

/// A line read as messages in order, with its choices.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Sequence {
    pub messages: Vec<Message>,
    pub choices: Vec<Choice>,
}

impl Sequence {
    /// The choice that is a tie and asked about, if any.
    pub fn tie(&self) -> Option<&Choice> {
        self.choices.iter().find(|c| c.ask)
    }

    /// The spans of the messages not understood.
    pub fn unread(&self) -> Vec<(usize, usize)> {
        self.messages.iter().filter(|m| !m.clear()).map(|m| m.span).collect()
    }

    /// "I did not understand "X"." naming the first part not understood, when some other part was
    /// read; none when everything was read or nothing was.
    pub fn did_not_understand(&self, line: &str) -> Option<String> {
        if !self.messages.iter().any(|m| m.clear()) {
            return None;
        }
        let m = self.messages.iter().find(|m| !m.clear())?;
        let (s, e) = m.unknown.first().copied().filter(|_| m.reading.is_some()).unwrap_or(m.span);
        Some(format!("I did not understand \"{}\".", line.get(s..e)?.trim()))
    }
}

// ---------------------------------------------------------------------------------------------
// Cutting the line.

/// A word of a text: lower case, with its byte span.
pub(super) fn words_of(text: &str, at: usize) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        let w = c.is_alphanumeric() || c == '\'' || c == '\u{2019}';
        match (start, w) {
            (None, true) => start = Some(i),
            (Some(s), false) => {
                out.push((text[s..i].to_lowercase().replace('\u{2019}', "'"), at + s, at + i));
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The sentences of a line: spans ending at ".", "?" or "!" (a run of them is one end) followed by
/// a space or the end. A mark inside words in quotation marks ends nothing; a quotation that ends
/// with a mark and is followed by a space or the end ends the sentence.
pub(super) fn sentences(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = 0;
    let b = text.as_bytes();
    let mut i = 0;
    let mut quoted = false;
    while i < b.len() {
        let rest = text.get(i..).unwrap_or("");
        let (opens, closes, width) = if b[i] == b'"' {
            (!quoted, quoted, 1)
        } else if rest.starts_with('\u{201c}') {
            (true, false, 3)
        } else if rest.starts_with('\u{201d}') {
            (false, true, 3)
        } else {
            (false, false, 0)
        };
        if opens || closes {
            quoted = opens;
            i += width;
            if closes && i > width && matches!(b[i - width - 1], b'.' | b'?' | b'!') && (i == b.len() || b[i] == b' ') {
                out.push((start, i));
                start = i;
            }
            continue;
        }
        if quoted {
            i += 1;
            continue;
        }
        if matches!(b[i], b'.' | b'?' | b'!') {
            let mut j = i + 1;
            while j < b.len() && matches!(b[j], b'.' | b'?' | b'!') {
                j += 1;
            }
            // "3.5" and "e.g." are no end: a mark must be followed by a space or the end
            if j == b.len() || b[j] == b' ' {
                out.push((start, j));
                start = j;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    if start < text.len() {
        out.push((start, text.len()));
    }
    out.into_iter()
        .filter_map(|(s, e)| {
            let t = &text[s..e];
            let lead = t.len() - t.trim_start().len();
            let end = s + t.trim_end().len();
            (end > s + lead).then_some((s + lead, end))
        })
        .collect()
}

const SUBJECTS: [&str; 9] = ["i", "you", "he", "she", "we", "they", "it", "then", "there"];
/// Words that open a clause that depends on another: "I will buy it if you sell it".
const SUBORDINATORS: [&str; 8] = ["because", "if", "unless", "before", "after", "while", "although", "though"];

/// The clauses of a sentence, cut at ";", at commas and at "and", "but", "so" and "then" before a
/// subject; each trimmed of its joining word and punctuation, the end mark kept.
fn clauses(text: &str, span: (usize, usize)) -> Vec<(usize, usize)> {
    let sent = &text[span.0..span.1];
    let ws = words_of(sent, span.0);
    let mut cuts: Vec<usize> = Vec::new();
    for (i, c) in sent.char_indices() {
        if c == ',' || c == ';' {
            cuts.push(span.0 + i);
        }
    }
    for k in 0..ws.len().saturating_sub(1) {
        let (word, next) = (ws[k].0.as_str(), ws[k + 1].0.as_str());
        if matches!(word, "and" | "but" | "so" | "then" | "or") && SUBJECTS.contains(&next) && k > 0 {
            cuts.push(ws[k].1); // the start of the joining word
        } else if SUBORDINATORS.contains(&word) && k > 0 && (SUBJECTS.contains(&next) || DETS.contains(&next)) {
            cuts.push(ws[k].1);
        }
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut out = Vec::new();
    let mut from = span.0;
    for c in cuts.into_iter().chain(std::iter::once(span.1)) {
        out.push((from, c));
        from = match text[c..].chars().next() {
            Some(ch) if c < span.1 && (ch == ',' || ch == ';') => c + 1,
            _ => c,
        };
    }
    out.into_iter()
        .filter_map(|(s, e)| {
            let mut t = &text[s..e];
            let mut s = s;
            // a joining word, or a comma, at the head
            loop {
                let trimmed = t.trim_start_matches(|c: char| c.is_whitespace() || c == ',' || c == ';');
                s += t.len() - trimmed.len();
                t = trimmed;
                let word = t.split(|c: char| !c.is_alphabetic()).next().unwrap_or("").to_lowercase();
                if (matches!(word.as_str(), "and" | "but" | "so" | "then" | "or") || SUBORDINATORS.contains(&word.as_str()))
                    && t[word.len()..].starts_with(' ')
                {
                    s += word.len();
                    t = &t[word.len()..];
                } else {
                    break;
                }
            }
            let t2 = t.trim_end();
            let e = s + t2.len();
            (e > s && t2.chars().any(|c| c.is_alphanumeric())).then_some((s, e))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Reading the parts.

fn read_part(text: &str, span: (usize, usize), cx: &LanguageContext) -> (Message, Analysis) {
    let piece = &text[span.0..span.1];
    let a = super::read::analyze_piece(piece, cx);
    let m = Message {
        span,
        reading: a.readings.first().cloned(),
        unknown: a.unknown.iter().map(|&(s, e)| (s + span.0, e + span.0)).collect(),
        unsupported: a.unsupported.is_some(),
    };
    (m, a)
}

/// The sequence of a line, given the analysis of the whole line (which it leaves alone).
pub fn read(text: &str, whole: &Analysis, cx: &LanguageContext) -> Sequence {
    let mut seq = Sequence::default();
    let sents = sentences(text);
    // One sentence is read once: the whole line's analysis is its reading.
    let mut parts: Vec<(Message, Option<Analysis>)> = Vec::new();
    for &s in &sents {
        if sents.len() == 1 {
            let m = Message {
                span: s,
                reading: whole.readings.first().cloned(),
                unknown: whole.unknown.clone(),
                unsupported: whole.unsupported.is_some(),
            };
            parts.push((m, None));
        } else {
            let (m, a) = read_part(text, s, cx);
            parts.push((m, Some(a)));
        }
    }
    // A sentence that is not clear alone is cut into clauses, when that reads some of them.
    for (m, a) in parts {
        let a = a.as_ref().unwrap_or(whole);
        if !m.clear() {
            let cl = clauses(text, m.span);
            if cl.len() > 1 {
                let cut: Vec<(Message, Analysis)> = cl.iter().map(|&c| read_part(text, c, cx)).collect();
                if cut.iter().any(|(m, _)| m.clear()) {
                    for (m, a) in cut {
                        push(&mut seq, m, &a, text, cx);
                    }
                    continue;
                }
            }
        }
        push(&mut seq, m, a, text, cx);
    }
    seq
}

fn push(seq: &mut Sequence, m: Message, a: &Analysis, text: &str, cx: &LanguageContext) {
    let i = seq.messages.len();
    let slice = text.get(m.span.0..m.span.1).unwrap_or("");
    let choice = attachment(slice, m.span.0, cx)
        .or_else(|| sense(slice, m.span.0, cx))
        .or_else(|| referent(slice, m.span.0, a, cx))
        .or_else(|| force(a));
    if let Some(mut c) = choice {
        c.message = i;
        seq.choices.push(c);
    }
    seq.messages.push(m);
}

// ---------------------------------------------------------------------------------------------
// The choices.

const PREPS_WITH: [&str; 1] = ["with"];
const PREPS_PLACE: [&str; 6] = ["in", "on", "at", "near", "by", "behind"];
const DETS: [&str; 8] = ["a", "an", "the", "his", "her", "my", "your", "their"];
/// What can be seen, heard, met, found or cut with a phrase on the noun or on the verb.
const ATTACHERS: [Concept; 8] = [Concept::See, Concept::Hear, Concept::Meet, Concept::Find, Concept::Cut, Concept::Look, Concept::Take, Concept::Steal];
/// Tools: "with" before one is how it is done.
const TOOLS: [Concept; 10] = [
    Concept::Axe, Concept::Saw, Concept::Hammer, Concept::Knife, Concept::Key, Concept::Rope, Concept::Spade, Concept::Spear, Concept::Bow, Concept::Tool,
];
/// What a person has or wears: "with" before one says what the person has.
const WORN: [Concept; 6] = [Concept::Coat, Concept::Jerkin, Concept::Bag, Concept::Basket, Concept::Book, Concept::Notebook];

fn reading_of(base: &Reading, c: Content, score: u8) -> Reading {
    Reading { utt: Utterance { act: base.utt.act, content: Some(c), cue: base.utt.cue }, confidence: base.confidence.min(score), certainty: base.certainty }
}

fn linked(mut c: Content, op: crate::mcl::Op, other: Content) -> Content {
    c.link = Some(Box::new(Link { op, others: vec![other], holder: Arg::None }));
    c
}

/// "I saw the man with a telescope": a phrase at the end that may hang on the noun before it or on
/// the verb.
fn attachment(slice: &str, at: usize, cx: &LanguageContext) -> Option<Choice> {
    let ws = words_of(slice, at);
    let n = ws.len();
    if n < 6 {
        return None;
    }
    // ... det noun PREP det noun, with nothing after
    let p = n - 3;
    let prep = ws[p].0.as_str();
    let with = PREPS_WITH.contains(&prep);
    if !(with || PREPS_PLACE.contains(&prep)) || !DETS.contains(&ws[p + 1].0.as_str()) || !DETS.contains(&ws[p - 2].0.as_str()) {
        return None;
    }
    // the line before the phrase, read by itself
    let head = format!("{}.", slice[..ws[p].1 - at].trim_end());
    let a = super::read::analyze_piece(&head, cx);
    let base = a.readings.first()?;
    if !a.unknown.is_empty() || a.unsupported.is_some() || base.utt.act != Act::Assert {
        return None;
    }
    let c = base.utt.content.as_ref()?;
    if !ATTACHERS.contains(&c.pred) || c.link.is_some() {
        return None;
    }
    let np1 = if matches!(c.patient, Arg::Thing { .. }) { c.patient.clone() } else if matches!(c.thing, Arg::Thing { .. }) { c.thing.clone() } else { return None };
    let Arg::Thing { concept: n1, .. } = np1 else { return None };
    let words2: Vec<String> = vec![ws[p + 1].0.clone(), ws[p + 2].0.clone()];
    let np2 = super::read::arg_of_text(&words2, cx);
    let np2 = np2.unwrap_or(Arg::Unknown);
    let n2 = match &np2 {
        Arg::Thing { concept, .. } => Some(*concept),
        _ => None,
    };
    let phrase = (ws[p].1, ws[n - 1].2);
    let (noun_c, verb_c, (sn, sv));
    if with {
        // on the noun: the man has it; on the verb: it was used
        let mut has = Content::new(Concept::Have);
        has.agent = np1.clone();
        has.patient = np2.clone();
        noun_c = linked(c.clone(), crate::mcl::Op::And, has);
        let mut used = Content::new(Concept::Use);
        used.agent = c.agent.clone();
        used.thing = np2.clone();
        verb_c = linked(c.clone(), crate::mcl::Op::While, used);
        let tool = n2.is_some_and(|k| TOOLS.contains(&k));
        let worn = n2.is_some_and(|k| WORN.contains(&k)) || matches!(n1, Concept::Person | Concept::Man | Concept::Woman | Concept::Child) && n2.is_some_and(|k| WORN.contains(&k));
        (sn, sv) = match (tool && matches!(c.pred, Concept::Cut | Concept::Find | Concept::Take | Concept::Steal), worn) {
            (true, _) => (50, 80),
            (_, true) => (78, 48),
            _ => (70, 66),
        };
    } else {
        // on the noun: the man was there; on the verb: it happened there
        let mut was = Content::new(Concept::Be);
        was.agent = np1.clone();
        was.place = np2.clone();
        noun_c = linked(c.clone(), crate::mcl::Op::And, was);
        let mut here = c.clone();
        here.place = np2.clone();
        verb_c = here;
        (sn, sv) = (52, 72);
    }
    let mut alts = vec![
        Alternative { reading: reading_of(base, noun_c, sn), feature: Feature::Attach { phrase, to: Site::Noun }, score: sn },
        Alternative { reading: reading_of(base, verb_c, sv), feature: Feature::Attach { phrase, to: Site::Verb }, score: sv },
    ];
    alts.sort_by(|x, y| y.score.cmp(&x.score));
    let noun_phrase = slice[ws[p - 2].1 - at..ws[p - 1].2 - at].to_string();
    let pp = slice[ws[p].1 - at..ws[n - 1].2 - at].to_string();
    let question = if with {
        format!("Do you mean {noun_phrase} has {}, or that you used it?", slice[ws[p + 1].1 - at..ws[n - 1].2 - at].to_string())
    } else {
        format!("Do you mean {noun_phrase} was {pp}, or that it happened {pp}?")
    };
    let ask = alts[0].score >= 50 && alts[0].score - alts[1].score <= TIE;
    Some(Choice { message: 0, alternatives: alts, question, ask })
}

/// Words that are a noun and a verb: "I saw her duck".
const HOMOGRAPHS: [&str; 6] = ["duck", "watch", "drink", "fish", "wave", "walk"];

/// "I saw her duck": a noun of hers, or her ducking.
fn sense(slice: &str, at: usize, cx: &LanguageContext) -> Option<Choice> {
    let ws = words_of(slice, at);
    let n = ws.len();
    if n < 4 || ws[n - 2].0 != "her" || !HOMOGRAPHS.contains(&ws[n - 1].0.as_str()) {
        return None;
    }
    let see = match ws[n - 3].0.as_str() {
        "saw" | "see" | "sees" | "seen" => Concept::See,
        "heard" | "hear" | "hears" => Concept::Hear,
        _ => return None,
    };
    let subject: Vec<String> = ws[..n - 3].iter().map(|w| w.0.clone()).collect();
    let neg = subject.last().is_some_and(|w| w == "not" || w == "never");
    let subject: Vec<String> = subject.into_iter().filter(|w| !matches!(w.as_str(), "did" | "do" | "does" | "not" | "never" | "will" | "would" | "can" | "could" | "have" | "had" | "has")).collect();
    let agent = super::read::arg_of_text(&subject, cx)?;
    let word = (ws[n - 1].1, ws[n - 1].2);
    let known = super::read::arg_of_text(&["the".to_string(), ws[n - 1].0.clone()], cx);
    let mut noun = Content::new(see);
    noun.agent = agent.clone();
    noun.neg = neg;
    noun.thing = match known {
        Some(Arg::Thing { concept, .. }) => Arg::Thing { concept, det: Det::Her, referent: None },
        _ => Arg::Unknown,
    };
    noun.owner = Arg::Third(1);
    let mut act = Content::new(Concept::Do);
    act.agent = Arg::Third(1);
    act.thing = Arg::Unknown;
    let mut verb = Content::new(see);
    verb.agent = agent;
    verb.neg = neg;
    verb.patient = Arg::Third(1);
    let verb = linked(verb, crate::mcl::Op::And, act);
    let base = Reading { utt: Utterance { act: Act::Assert, content: None, cue: None }, confidence: 70, certainty: Certainty::Sure };
    let alts = vec![
        Alternative { reading: reading_of(&base, noun, 70), feature: Feature::Sense { word, verb: false }, score: 70 },
        Alternative { reading: reading_of(&base, verb, 66), feature: Feature::Sense { word, verb: true }, score: 66 },
    ];
    let w = &ws[n - 1].0;
    Some(Choice { message: 0, alternatives: alts, question: format!("Do you mean the {w} she has, or that you {} her {w}?", ws[n - 3].0), ask: true })
}

/// A pronoun the line left with two things it may stand for.
fn referent(slice: &str, at: usize, a: &Analysis, cx: &LanguageContext) -> Option<Choice> {
    if !a.ambiguous_ref {
        return None;
    }
    let things = super::reference::candidates(cx);
    if things.len() < 2 {
        return None;
    }
    let base = a.readings.first()?;
    let c = base.utt.content.as_ref()?;
    let chosen = [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].into_iter().find(|x| matches!(x, Arg::Thing { referent: _, .. }) && things.contains(x))?.clone();
    let word = words_of(slice, at).into_iter().find(|w| matches!(w.0.as_str(), "it" | "one" | "that" | "this")).map_or((at, at + slice.len()), |w| (w.1, w.2));
    let mut alts = Vec::new();
    // the one chosen first, then the others by how lately they were spoken of
    let mut order = vec![chosen.clone()];
    order.extend(things.into_iter().filter(|t| *t != chosen));
    for (k, t) in order.iter().enumerate() {
        let mut k_c = c.clone();
        for x in [&mut k_c.agent, &mut k_c.patient, &mut k_c.thing, &mut k_c.owner, &mut k_c.place] {
            if *x == chosen {
                *x = t.clone();
            }
        }
        let score = 72u8.saturating_sub((2 * k).min(72) as u8);
        alts.push(Alternative { reading: reading_of(base, k_c, score), feature: Feature::Referent { word, is: t.clone() }, score });
    }
    // the town's own repair asks "Which one do you mean?" for a referent: not asked twice
    Some(Choice { message: 0, alternatives: alts, question: "Which one do you mean?".to_string(), ask: false })
}

/// "Could you pass the salt?": the readings the parser gave as alternatives, told by their act.
fn force(a: &Analysis) -> Option<Choice> {
    if a.alternatives.is_empty() {
        return None;
    }
    let main = a.sentences.first()?;
    let mut alts = vec![Alternative { reading: main.clone(), feature: Feature::Force(main.utt.act), score: main.confidence }];
    for r in &a.alternatives {
        alts.push(Alternative { reading: r.clone(), feature: Feature::Force(r.utt.act), score: r.confidence });
    }
    // a question that is a request is answered by doing it: it is not asked about
    Some(Choice { message: 0, alternatives: alts, question: "Is that a request, or a question?".to_string(), ask: false })
}

#[cfg(test)]
#[path = "sequence_tests.rs"]
mod tests;
