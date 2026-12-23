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

pub(in crate::english) mod cleft;
mod conditional;
mod hedge;
pub(in crate::english) use hedge::softens;
mod joined;
mod polite;
mod question;
mod reported;
mod request;
mod tag;
mod tense;
#[cfg(test)]
mod distribute_tests;
#[cfg(test)]
mod plain_tests;
#[cfg(test)]
mod tests;

use super::super::peel::Sort;
use super::super::segment::{segment, Inversion, Link, Segment, Segmentation};
use super::super::token::tokenize;
use super::super::{read, Analysis, Certainty, Content, Reading, Utterance};
use super::super::{Act, Arg, LanguageContext};
use super::super::chunk::Form;
use super::super::plan::{ClauseType, Number, Person, VerbGroup};
use super::super::verbgroup::verb_words;
use crate::mcl::{Manner, Register};

/// Words a frame has no place for, with their sort (`peel::Sort`): left out, the clause says the same to it. A filler is
/// left out silently; a focus or a time that goes is a loss the line reports ([`plain_read`]).
const FILLERS: [(&str, Sort); 10] = [
    ("still", Sort::Time),
    ("really", Sort::Filler),
    ("just", Sort::Focus),
    ("quite", Sort::Filler),
    ("actually", Sort::Filler),
    ("simply", Sort::Filler),
    ("also", Sort::Focus),
    ("else", Sort::Focus),
    ("only", Sort::Focus),
    ("ever", Sort::Time),
];

/// Phrases a frame has no place for either, with their sort. "right now" and "at the moment" are said as "now", which keeps
/// the time, so they are no loss.
const PHRASES: [(&str, Sort); 4] = [("for a living", Sort::Focus), ("on me", Sort::Focus), ("right now", Sort::Time), ("at the moment", Sort::Time)];

/// A word of a line the reader does not carry on: a focus, a time or a place, as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub word: String,
    pub sort: Sort,
}

/// A line without its fillers and phrases, and the losses of what came off or changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Plain {
    pub text: String,
    pub losses: Vec<Loss>,
}

/// A line without its fillers and phrases, as text (the callers that read only the text).
pub(super) fn plain(text: &str) -> String {
    plain_read(text).text
}

/// A line without its fillers and phrases, with the losses: a focus or a time word taken off, and a "there" after the first
/// word changed to "here" (a place the frame holds in one form only; the place stays, and the change is reported).
pub(super) fn plain_read(text: &str) -> Plain {
    let split = |w: &str| -> (String, String) {
        let end = w.trim_end_matches(|c: char| ",.!?;:".contains(c)).len();
        (w[..end].to_string(), w[end..].to_string())
    };
    let mut losses: Vec<Loss> = Vec::new();
    let mut words: Vec<(String, String)> = text.split_whitespace().map(split).collect();
    for (p, sort) in PHRASES {
        let want: Vec<&str> = p.split(' ').collect();
        let mut i = 0;
        while i + want.len() <= words.len() {
            if (0..want.len()).all(|k| words[i + k].0.to_lowercase() == want[k]) {
                let mark = words[i + want.len() - 1].1.clone();
                let typed = words[i..i + want.len()].iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" ");
                words.drain(i..i + want.len());
                if p == "right now" || p == "at the moment" {
                    words.insert(i, ("now".to_string(), mark));
                    i += 1;
                } else {
                    if sort.is_loss() {
                        losses.push(Loss { word: typed, sort });
                    }
                    if !mark.is_empty() && i > 0 {
                        words[i - 1].1 = mark;
                    }
                }
            } else {
                i += 1;
            }
        }
    }
    // "there" after the first word is a place, as "here" is: the frame holds neither exactly
    for (i, (w, _)) in words.iter_mut().enumerate() {
        if i > 0 && w.to_lowercase() == "there" {
            losses.push(Loss { word: w.clone(), sort: Sort::Place });
            *w = "here".to_string();
        }
    }
    let mut out: Vec<(String, String)> = Vec::new();
    for (w, mark) in words {
        if let Some(&(_, sort)) = FILLERS.iter().find(|(f, _)| *f == w.to_lowercase().as_str()) {
            if sort.is_loss() {
                losses.push(Loss { word: w.clone(), sort });
            }
            if !mark.is_empty() {
                if let Some(l) = out.last_mut() {
                    l.1 = mark;
                }
            }
            continue;
        }
        out.push((w, mark));
    }
    let text = out.iter().map(|(w, m)| format!("{w}{m}")).collect::<Vec<_>>().join(" ");
    Plain { text, losses }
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
    /// The focus, time and place words the reading lost by taking them off a part of the line ([`Loss`]); none when
    /// every part was read as typed.
    pub losses: Vec<Loss>,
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
    pub losses: Vec<Loss>,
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
        // the part as typed first; the stripped text only when that does not read, and then its losses are the reading's
        let mut tries: Vec<(String, Vec<Loss>)> = vec![(part.to_string(), Vec::new())];
        let stripped = plain_read(part);
        if stripped.text != part {
            tries.push((stripped.text, stripped.losses));
        }
        for (p, losses) in tries {
            let a: Analysis = read::base(&p, self.cx);
            if a.unsupported.is_some() {
                continue;
            }
            let Some(reading) = a.readings.first().cloned() else { continue };
            return Some(Sub { reading, unknown: self.find(&p, &a.unknown), class_only: self.find(&p, &a.class_only), losses });
        }
        None
    }

    /// A clause read as a line of its own: as it stands, or with its verb group made simple
    /// (the frame holds no perfect or progressive: "you had come" is "you came"), or with the
    /// adverbs that add nothing to a frame left out ("the shop is still open"), or with a bare
    /// "some" for the thing the other clause named ("if you need some"). A clause that shares its
    /// verb group with the one it is joined to ("Mira and Tom sell bread", decision 310) is read with
    /// the verb said for one subject first.
    pub fn clause(&self, s: &Segmentation, i: usize, mark: char) -> Option<Sub> {
        let idx = own_idx(s, i);
        let words: Vec<String> = idx.iter().map(|w| s.words[*w].clone()).collect();
        let seg = &s.segments[i];
        let mut agreements: Vec<Option<(Person, Number)>> = Vec::new();
        if shares_verb(s, i) {
            agreements.extend([Person::Third, Person::First, Person::Second].map(|p| Some((p, Number::Singular))));
        }
        agreements.push(None);
        let mut seen: Vec<String> = Vec::new();
        for agree in agreements {
            let said = match &agree {
                Some((p, n)) => match agreed(seg, &idx, &words, p.clone(), n.clone()) {
                    Some(w) => w,
                    None => continue,
                },
                None => words.clone(),
            };
            for t in tries_of(seg, &idx, &said, &agree, s) {
                let line = sentence(&t, mark);
                if seen.contains(&line) {
                    continue;
                }
                if let Some(sub) = self.sub(&line) {
                    return Some(sub);
                }
                seen.push(line);
            }
        }
        None
    }

    /// The spans of a part, found in the whole line (the first place the same word stands).
    fn find(&self, part: &str, spans: &[(usize, usize)]) -> Vec<(usize, usize)> {
        find_in(self.text, part, spans)
    }
}

/// The ways a clause may stand as a line: as it stands, with its verb group made simple (the
/// frame holds no duration, and "should have come" says what did not happen: neither is made
/// simple), and with a bare "some" or "any" at its end put as "it". With `agree` the verb group
/// is said for that person and number, as the clause's own subject has them.
fn tries_of(seg: &Segment, idx: &[usize], words: &[String], agree: &Option<(Person, Number)>, s: &Segmentation) -> Vec<Vec<String>> {
    let mut tries: Vec<Vec<String>> = vec![words.to_vec()];
    if let Some(r) = seg.readings.iter().find(|r| r.form == Form::Statement) {
        let lengthy = words.iter().enumerate().any(|(i, w)| {
            let w = w.to_lowercase();
            w == "since" || (w == "for" && words.get(i + 1).is_some_and(|n| !matches!(n.to_lowercase().as_str(), "a" | "an" | "the" | "me" | "you" | "him" | "her" | "us" | "them") || words.get(i + 2).is_some_and(|m| matches!(m.to_lowercase().as_str(), "while" | "long" | "time"))))
        });
        let adverbs = (seg.verb.start..seg.verb.end).any(|w| matches!(s.words[w].to_lowercase().as_str(), "never" | "always" | "ever" | "hardly" | "barely" | "almost" | "already" | "nearly" | "not"));
        if (r.group.perfect || r.group.progressive) && matches!(r.group.modal, None | Some(super::super::plan::Modal::Would)) && !lengthy && !adverbs {
            let (person, number) = agree.clone().unwrap_or((r.person.clone(), r.number.clone()));
            for (perfect, progressive) in [(false, r.group.progressive), (false, false)] {
                let g = VerbGroup { perfect, progressive, ..r.group.clone() };
                if let Ok(v) = verb_words(&g, person.clone(), number.clone(), &ClauseType::Statement) {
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
            if let Some(l) = w.last_mut() {
                *l = "it".to_string();
            }
            tries.push(w);
        }
    }
    tries
}

/// Whether the clause shares its verb group with a clause it is joined to: it is the second of a
/// compound subject, or the first, which the second borrows from (decision 310).
pub(super) fn shares_verb(s: &Segmentation, i: usize) -> bool {
    let seg = &s.segments[i];
    seg.parent.is_some_and(|p| seg.borrowed_from_parent(&s.segments[p]).is_some())
        || s.segments.iter().any(|d| d.parent == Some(i) && d.borrowed_from_parent(seg).is_some())
}

/// The words of a clause with its verb group said for one subject of the person and number, or none
/// when the group takes another number of words ("never sell" in the verb range) or has no
/// statement reading.
fn agreed(seg: &Segment, idx: &[usize], words: &[String], person: Person, number: Number) -> Option<Vec<String>> {
    let r = seg.readings.iter().find(|r| r.form == Form::Statement)?;
    let said = verb_words(&r.group, person, number, &ClauseType::Statement).ok()?;
    let a = idx.iter().position(|w| *w == seg.verb.start)?;
    let b = idx.iter().position(|w| *w + 1 == seg.verb.end)?;
    if said.words.len() != b + 1 - a {
        return None;
    }
    let mut out: Vec<String> = words[..a].to_vec();
    out.extend(said.words);
    out.extend(words[b + 1..].iter().cloned());
    Some(out)
}

/// The positions in the line of the words of a clause that are its own: its dependents' words and
/// its link word left out.
pub(super) fn own_idx(s: &Segmentation, i: usize) -> Vec<usize> {
    let seg = &s.segments[i];
    let skip = link_len(seg);
    let first = seg.link_at;
    // The "and Tom" of "Mira and Tom sell bread" is not the first clause's own, and the second clause that
    // shares its verb group does not take those words out of it (decision 310).
    let lent: Vec<usize> = s.segments.iter().filter(|d| d.parent == Some(i)).filter_map(|d| d.borrowed_from_parent(seg)).flatten().collect();
    (seg.span.start..seg.span.end)
        .filter(|w| !s.segments.iter().enumerate().any(|(j, d)| j != i && d.parent == Some(i) && d.borrowed_from_parent(seg).is_none() && d.span.contains(w)))
        .filter(|w| !lent.contains(w))
        .filter(|w| match first {
            Some(f) => !(*w >= f && *w < f + skip),
            None => true,
        })
        .collect()
}

/// The spans of a part, found in the whole line (the first place the same word stands).
fn find_in(text: &str, part: &str, spans: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let whole = text.to_lowercase();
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

/// Whether one of the readings of the clause's verb has the lemma.
pub(super) fn has_lemma(seg: &Segment, names: &[&str]) -> bool {
    seg.readings.iter().any(|r| names.contains(&r.group.lemma))
}

/// A built reading from parts: the lowest confidence of the parts, their unknown words.
pub(super) fn built(kind: &'static str, utt: Utterance, certainty: Certainty, parts: &[&Sub]) -> Built {
    let confidence = parts.iter().map(|p| p.reading.confidence).min().unwrap_or(80);
    let mut unknown: Vec<(usize, usize)> = parts.iter().flat_map(|p| p.unknown.iter().copied()).collect();
    let mut class_only: Vec<(usize, usize)> = parts.iter().flat_map(|p| p.class_only.iter().copied()).collect();
    let losses: Vec<Loss> = parts.iter().flat_map(|p| p.losses.iter().cloned()).collect();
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
        losses,
    }
}

/// The argument a few words are: a pronoun, a name or a noun with "the" or "a".
pub(in crate::english) fn arg_of_words(words: &[String], cx: &LanguageContext) -> Option<Arg> {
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

/// The typed gap of a line that says a compound subject as a pair ("Mira and Tom sell bread together"):
/// the collective word's place in the line's words. Decision 310 reads "X and Y V" as two clauses,
/// one subject each, which a collective predicate cannot be said of.
pub fn collective_gap(text: &str, cx: &LanguageContext) -> Option<crate::plan::Gap> {
    Ctx::new(text, cx).segs.iter().find_map(joined::collective_gap)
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
                Some(Built {
                    reading: r.clone(),
                    kind: "hedge",
                    manner: manner(Register::Plain),
                    unknown: find_in(&rest, &rest, &a.unknown),
                    class_only: find_in(&rest, &rest, &a.class_only),
                    losses: Vec::new(),
                })
            }
            _ => kinds(&rest, cx).or_else(|| kinds(text, cx)),
        }
    } else {
        kinds(text, cx)
    }?;
    // The unknown spans were found in the rest of the line; the rest is a part of the line.
    if changed {
        let whole = text.to_lowercase();
        let lower = rest.to_lowercase();
        let re = |v: &Vec<(usize, usize)>| -> Vec<(usize, usize)> {
            v.iter()
                .filter_map(|(s, e)| lower.get(*s..*e).and_then(|w| whole.find(w).map(|p| (p, p + w.len()))))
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

/// A clause's act, when the reading is a plain statement or a request: not a question.
pub(super) fn is_statement(r: &Reading) -> bool {
    !matches!(r.utt.act, Act::AskWh(_) | Act::AskIf)
}
