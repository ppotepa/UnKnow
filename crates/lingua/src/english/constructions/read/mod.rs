//! Constructions recognised (packet 5L4, docs/lingua.md section 8.1): the composer's constructions
//! of 4L7 and 4L8 read back, and the ones people say that it does not write.
//!
//! The reader is the composer run backwards, one module for each kind:
//! * [`conditional`]: "if", "unless" and the inverted "Had I known" to an `If` of its kind (open,
//!   unlikely, counterfactual), by the tense of the if clause;
//! * [`joined`]: and, but, or, a list, so, because, so that, before, after, while to their operator;
//! * [`reported`]: "she says that ...", "I was told that ..." to `Says` with its source, and
//!   "she believes that ...", "she knows that ..." to `Believes` and `Knows`;
//! * [`question`]: an indirect question ("Do you know where the inn is?", "Could you tell me if
//!   ...") to the direct act `AskWh` or `AskIf`, by putting the clause back in the order of a question;
//! * [`request`]: an indirect request ("Would you mind lending me a few coins?", "I was wondering if
//!   you could ...") to the direct `Request`;
//! * [`cleft`]: "It was Bran who took the bread.", "What I need is a bed." to the plain clause (MCL
//!   has no focus: the line says the same thing, and what stood out is not kept);
//! * [`tag`]: "..., isn't it?" to `AskIf` of the clause;
//! * [`hedge`]: "I think", "maybe", "probably", "as far as I know" to a certainty, read from the
//!   formulas of 5L8;
//! * [`polite`]: "please", "would you mind", "if you don't mind" to the polite manner.
//!
//! A clause is cut by [`super::super::segment`], each part is read as a line of its own by the reader
//! (a clause inside a clause reads the same way), and the parts are put under the operator in
//! [`Content::link`]. Nothing is made up: a part that is not read, or read with an unsupported
//! construction, gives no reading of the whole. Words the parts do not know are the whole's unknown
//! words, found again in the line.

mod cleft;
mod conditional;
mod hedge;
mod joined;
mod polite;
mod question;
mod reported;
mod request;
mod tag;
mod tense;
#[cfg(test)]
mod tests;

use std::ops::Range;

use super::super::segment::{segment, Inversion, Link, Segment, Segmentation};
use super::super::token::tokenize;
use super::super::{read, Analysis, Certainty, Content, Reading, Utterance};
use super::super::{Act, Arg, LanguageContext};
use super::super::chunk::Form;
use super::super::plan::{ClauseType, VerbGroup};
use super::super::verbgroup::verb_words;
use crate::mcl::{Manner, Register};

/// Adverbs a frame has no place for: left out, the clause says the same to it.
const FILLERS: [&str; 10] = ["still", "really", "just", "quite", "actually", "simply", "also", "else", "only", "ever"];

/// Phrases a frame has no place for either.
const PHRASES: [&str; 4] = ["for a living", "on me", "right now", "at the moment"];

/// A line without its fillers and phrases ("right now" and "at the moment" are said as "now").
pub(super) fn plain(text: &str) -> String {
    let split = |w: &str| -> (String, String) {
        let end = w.trim_end_matches(|c: char| ",.!?;:".contains(c)).len();
        (w[..end].to_string(), w[end..].to_string())
    };
    let mut words: Vec<(String, String)> = text.split_whitespace().map(split).collect();
    for p in PHRASES {
        let want: Vec<&str> = p.split(' ').collect();
        let mut i = 0;
        while i + want.len() <= words.len() {
            if (0..want.len()).all(|k| words[i + k].0.to_lowercase() == want[k]) {
                let mark = words[i + want.len() - 1].1.clone();
                words.drain(i..i + want.len());
                if p == "right now" || p == "at the moment" {
                    words.insert(i, ("now".to_string(), mark));
                    i += 1;
                } else if !mark.is_empty() && i > 0 {
                    words[i - 1].1 = mark;
                }
            } else {
                i += 1;
            }
        }
    }
    // "there" after the first word is a place, as "here" is: the frame holds neither exactly
    for (i, (w, _)) in words.iter_mut().enumerate() {
        if i > 0 && w.to_lowercase() == "there" {
            *w = "here".to_string();
        }
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for (w, mark) in words {
        if FILLERS.contains(&w.to_lowercase().as_str()) {
            if !mark.is_empty() {
                if let Some(l) = out.last_mut() {
                    l.1 = mark;
                }
            }
            continue;
        }
        out.push((w, mark));
    }
    out.iter().map(|(w, m)| format!("{w}{m}")).collect::<Vec<_>>().join(" ")
}

/// A reading made by a construction, with what is said about how it was said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    pub reading: Reading,
    /// The kind of construction that gave it.
    pub kind: &'static str,
    /// The manner: polite when the line asks softly.
    pub manner: Manner,
    /// Spans, in the line, of words not understood.
    pub unknown: Vec<(usize, usize)>,
    /// Spans, in the line, of words known only by their class.
    pub class_only: Vec<(usize, usize)>,
}

/// The kinds of construction, in the order the reader tries them.
pub const KINDS: [&str; 10] = ["tag", "conditional", "cleft", "reported", "question", "request", "joined", "tense", "hedge", "polite"];

/// The plain manner of speech, in the register asked.
pub fn manner(register: Register) -> Manner {
    Manner { register, brevity: 0, broken: false, cut_off: false }
}

/// A part of a line read as a line of its own.
pub(super) struct Sub {
    pub reading: Reading,
    pub unknown: Vec<(usize, usize)>,
    pub class_only: Vec<(usize, usize)>,
}

impl Sub {
    pub fn content(&self) -> Option<&Content> {
        self.reading.utt.content.as_ref()
    }
}

/// A line cut into clauses.
pub(super) struct Ctx<'a> {
    pub text: &'a str,
    pub cx: &'a LanguageContext,
    /// The words of the line, with punctuation left out of the clauses' words.
    pub tokens: Vec<String>,
    pub segs: Vec<Segmentation>,
}

impl<'a> Ctx<'a> {
    pub fn new(text: &'a str, cx: &'a LanguageContext) -> Ctx<'a> {
        let toks = tokenize(text);
        let tokens: Vec<String> = toks.iter().map(|t| if t.cap { t.orig.clone() } else { t.t.clone() }).collect();
        let refs: Vec<&str> = tokens.iter().map(String::as_str).collect();
        let segs = segment(&refs);
        Ctx { text, cx, tokens, segs }
    }

    /// A part read as a line: the reading, with its unknown words found again in the line. A part
    /// the reader does not read is tried again without the words and phrases a frame has no
    /// place for ([`plain`]).
    pub fn sub(&self, part: &str) -> Option<Sub> {
        let mut tries = vec![part.to_string()];
        let stripped = plain(part);
        if stripped != part {
            tries.push(stripped);
        }
        for p in tries {
            let a: Analysis = read::analyze(&p, self.cx);
            if a.unsupported.is_some() {
                continue;
            }
            let Some(reading) = a.readings.first().cloned() else { continue };
            return Some(Sub { reading, unknown: self.find(&p, &a.unknown), class_only: self.find(&p, &a.class_only) });
        }
        None
    }

    /// A clause read as a line of its own: as it stands, or with its verb group made simple
    /// (the frame holds no perfect or progressive: "you had come" is "you came"), or with the
    /// adverbs that add nothing to a frame left out ("the shop is still open"), or with a bare
    /// "some" for the thing the other clause named ("if you need some").
    pub fn clause(&self, s: &Segmentation, i: usize, mark: char) -> Option<Sub> {
        let idx = own_idx(s, i);
        let words: Vec<String> = idx.iter().map(|w| s.words[*w].clone()).collect();
        let seg = &s.segments[i];
        let mut tries: Vec<Vec<String>> = vec![words.clone()];
        let plain = |w: &[String]| -> Vec<String> { w.to_vec() };
        let _ = plain;
        tries.push(words.clone());
        if let Some(r) = seg.readings.iter().find(|r| r.form == Form::Statement) {
            // The frame holds no duration, and "should have come" says what did not happen: neither is made simple.
            let lengthy = words.iter().enumerate().any(|(i, w)| {
                let w = w.to_lowercase();
                w == "since" || (w == "for" && words.get(i + 1).is_some_and(|n| !matches!(n.to_lowercase().as_str(), "a" | "an" | "the" | "me" | "you" | "him" | "her" | "us" | "them") || words.get(i + 2).is_some_and(|m| matches!(m.to_lowercase().as_str(), "while" | "long" | "time"))))
            });
            let adverbs = (seg.verb.start..seg.verb.end).any(|w| matches!(s.words[w].to_lowercase().as_str(), "never" | "always" | "ever" | "hardly" | "barely" | "almost" | "already" | "nearly" | "not"));
            if (r.group.perfect || r.group.progressive) && matches!(r.group.modal, None | Some(super::super::plan::Modal::Would)) && !lengthy && !adverbs {
                for (perfect, progressive) in [(false, r.group.progressive), (false, false)] {
                    let g = VerbGroup { perfect, progressive, ..r.group.clone() };
                    if let Ok(v) = verb_words(&g, r.person.clone(), r.number.clone(), &ClauseType::Statement) {
                        let at = idx.iter().position(|w| *w == seg.verb.start);
                        let end = idx.iter().position(|w| *w + 1 == seg.verb.end);
                        if let (Some(a), Some(b)) = (at, end) {
                            let mut w: Vec<String> = words[..a].to_vec();
                            w.extend(v.words);
                            w.extend(words[b + 1..].iter().cloned());
                            tries.push(w);
                        }
                    }
                }
            }
        }
        for t in tries.clone() {
            if t.last().map(|w| w.to_lowercase()).is_some_and(|w| matches!(w.as_str(), "some" | "any")) {
                let mut w = t.clone();
                *w.last_mut()? = "it".to_string();
                tries.push(w);
            }
        }
        for t in tries {
            if let Some(sub) = self.sub(&sentence(&t, mark)) {
                return Some(sub);
            }
        }
        None
    }

    /// The spans of a part, found in the whole line (the first place the same word stands).
    fn find(&self, part: &str, spans: &[(usize, usize)]) -> Vec<(usize, usize)> {
        let whole = self.text.to_lowercase();
        let mut out = Vec::new();
        for (s, e) in spans {
            let Some(w) = part.get(*s..*e) else { continue };
            let w = w.to_lowercase();
            if let Some(p) = whole.find(&w) {
                out.push((p, p + w.len()));
            }
        }
        out
    }
}

/// The positions in the line of the words of a clause that are its own: its dependents' words and
/// its link word left out.
pub(super) fn own_idx(s: &Segmentation, i: usize) -> Vec<usize> {
    let seg = &s.segments[i];
    let skip = link_len(seg);
    let first = seg.link_at;
    (seg.span.start..seg.span.end)
        .filter(|w| !s.segments.iter().enumerate().any(|(j, d)| j != i && d.parent == Some(i) && d.span.contains(w)))
        .filter(|w| match first {
            Some(f) => !(*w >= f && *w < f + skip),
            None => true,
        })
        .collect()
}

/// The words of a clause that are its own.
pub(super) fn own_words(s: &Segmentation, i: usize) -> Vec<String> {
    own_idx(s, i).into_iter().map(|w| s.words[w].clone()).collect()
}

/// How many words of a clause's span are the word that links it.
fn link_len(seg: &Segment) -> usize {
    if seg.inversion == Some(Inversion::Conditional) {
        return 0;
    }
    match seg.link {
        Link::Subordinate(w) => w.split_whitespace().count().max(1),
        Link::Coordinate(_) | Link::Complement(super::super::segment::Comp::That) => 1,
        Link::Complement(super::super::segment::Comp::Whether(_)) => 1,
        Link::Relative(w) => usize::from(!w.is_empty()),
        _ => 0,
    }
}

/// A line of these words, ended with the mark.
pub(super) fn sentence(words: &[String], mark: char) -> String {
    format!("{}{mark}", words.join(" "))
}

/// The index of the main clause of a cutting.
pub(super) fn root(s: &Segmentation) -> Option<usize> {
    s.segments.iter().position(|g| g.parent.is_none() && g.link == Link::Root)
}

/// The clauses that hang directly on a clause.
pub(super) fn children(s: &Segmentation, i: usize) -> Vec<usize> {
    (0..s.segments.len()).filter(|j| s.segments[*j].parent == Some(i)).collect()
}

/// The lemma of a clause's verb.
pub(super) fn lemma(seg: &Segment) -> Option<&'static str> {
    seg.readings.first().map(|r| r.group.lemma)
}

/// Whether one of the readings of the clause's verb has the lemma.
pub(super) fn has_lemma(seg: &Segment, names: &[&str]) -> bool {
    seg.readings.iter().any(|r| names.contains(&r.group.lemma))
}

/// A built reading from parts: the lowest confidence of the parts, their unknown words.
pub(super) fn built(kind: &'static str, utt: Utterance, certainty: Certainty, parts: &[&Sub]) -> Built {
    let confidence = parts.iter().map(|p| p.reading.confidence).min().unwrap_or(80);
    let mut unknown: Vec<(usize, usize)> = parts.iter().flat_map(|p| p.unknown.iter().copied()).collect();
    let mut class_only: Vec<(usize, usize)> = parts.iter().flat_map(|p| p.class_only.iter().copied()).collect();
    unknown.sort_unstable();
    unknown.dedup();
    class_only.sort_unstable();
    class_only.dedup();
    Built {
        reading: Reading { utt, confidence, certainty },
        kind,
        manner: manner(Register::Plain),
        unknown,
        class_only,
    }
}

/// The argument a few words are: a pronoun, a name or a noun with "the" or "a".
pub(super) fn arg_of_words(words: &[String], cx: &LanguageContext) -> Option<Arg> {
    read::arg_of_text(words, cx)
}

/// The reading of a line by its constructions alone, trying each kind in turn, in the cutting
/// that serves the first kind to give one.
pub fn kinds(text: &str, cx: &LanguageContext) -> Option<Built> {
    let ctx = Ctx::new(text, cx);
    if ctx.segs.is_empty() {
        return None;
    }
    // A request is read from the words of the line, whatever the cutting.
    if let Some(b) = request::read(&ctx, &ctx.segs[0]) {
        return Some(b);
    }
    for s in &ctx.segs {
        // A cutting must cover the whole line: words before the first clause ("Under no circumstances
        // would I ...") or after the last are what the clause was about.
        let from = s.segments.iter().map(|g| g.span.start).min().unwrap_or(0);
        let to = s.segments.iter().map(|g| g.span.end).max().unwrap_or(0);
        if from != 0 || to != s.words.len() {
            continue;
        }
        let tries: [fn(&Ctx, &Segmentation) -> Option<Built>; 7] = [
            tag::read,
            conditional::read,
            cleft::read,
            reported::read,
            question::read,
            joined::read,
            tense::read,
        ];
        for t in tries {
            if let Some(b) = t(&ctx, s) {
                return Some(b);
            }
        }
    }
    None
}

/// The reading of a line: hedges and softeners peeled off, then the line as it stands (by the
/// reader's other parts), then its constructions. None when no construction reads it.
pub fn read(text: &str, cx: &LanguageContext) -> Option<Built> {
    let peeled = hedge::peel(text);
    let (rest, certainty, polite) = (peeled.rest, peeled.certainty, peeled.polite);
    let changed = rest != text;
    let mut b = if changed {
        let a = read::base(&rest, cx);
        match a.readings.first() {
            Some(r) if a.unsupported.is_none() => {
                let ctx = Ctx::new(&rest, cx);
                Some(Built {
                    reading: r.clone(),
                    kind: "hedge",
                    manner: manner(Register::Plain),
                    unknown: ctx.find(&rest, &a.unknown),
                    class_only: ctx.find(&rest, &a.class_only),
                })
            }
            _ => kinds(&rest, cx).or_else(|| kinds(text, cx)),
        }
    } else {
        kinds(text, cx)
    }?;
    // The unknown spans were found in the rest of the line; the rest is a part of the line.
    if changed {
        let ctx = Ctx::new(text, cx);
        let lower = rest.to_lowercase();
        let re = |v: &Vec<(usize, usize)>| -> Vec<(usize, usize)> {
            v.iter()
                .filter_map(|(s, e)| lower.get(*s..*e).and_then(|w| ctx.text.to_lowercase().find(w).map(|p| (p, p + w.len()))))
                .collect()
        };
        b.unknown = re(&b.unknown);
        b.class_only = re(&b.class_only);
        b.kind = if b.kind == "hedge" && certainty.is_none() && polite { "polite" } else { b.kind };
    }
    if let Some(c) = certainty {
        b.reading.certainty = c;
    }
    if polite {
        b.manner = manner(Register::Polite);
    }
    Some(b)
}

/// The words of a clause between two positions, as owned strings.
pub(super) fn slice(words: &[String], r: Range<usize>) -> Vec<String> {
    words[r].to_vec()
}

/// A clause's act, when the reading is a plain statement or a request: not a question.
pub(super) fn is_statement(r: &Reading) -> bool {
    !matches!(r.utt.act, Act::AskWh(_) | Act::AskIf)
}
