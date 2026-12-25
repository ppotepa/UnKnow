//! Analysis: from a line of text to typed readings with their uncertainty.
//!
//! The line is cut into sentences; each is read by a small recursive-descent
//! parser over words that are already tagged with the lexicon. Words outside
//! the listener's `knows` count as unknown; syntax outside the supported
//! patterns gives `unsupported` and no reading.

use super::lexicon::{self as lex, Form};
use super::token::{tokenize, Tok, TK};
use super::*;

mod social;
pub(super) mod shape;
use self::shape::shape;
pub(super) use self::social::is_weekday;
use self::social::see_you;
pub(super) use self::social::wellbeing;
#[cfg(test)]
pub(super) use self::social::going;
#[cfg(test)]
pub(super) use self::social::meeting;
#[cfg(test)]
pub(super) use self::social::welcome;
#[cfg(test)]
pub(super) use self::social::reassurance;
#[cfg(test)]
pub(super) use self::social::pity;
#[cfg(test)]
pub(super) use self::social::gladness;
#[cfg(test)]
pub(super) use self::social::understanding;
#[cfg(test)]
pub(super) use self::social::sure_question;
use self::social::social;
use self::social::finalize;
use self::social::roles_missing;
mod noun_phrases;
mod clauses;
mod questions;
mod sentences;
#[cfg(test)]
mod sum_form_tests;

/// One word of a sentence.
#[derive(Clone, Debug)]
struct W {
    t: String,
    orig: String,
    s: usize,
    e: usize,
    num: Option<u32>,
    nn: Option<(Concept, bool)>,
    vb: Option<(Concept, Form)>,
    fw: bool,
    name: bool,
    unk: bool,
    /// A quality of the lexicon that would otherwise be an unknown word: understood, and placed
    /// where an unknown word was placed.
    qual: Option<Quality>,
    /// Known only by its class, from the general table (5L7), not by the lexicon: what it gives is
    /// a guess at the concept, so no reply commits to it.
    cls: bool,
}

impl W {
    /// An unknown word or a quality: what the parser takes for a word of no concept.
    fn loose(&self) -> bool {
        (self.unk && !self.fw) || self.qual.is_some()
    }
}

fn make_word(t: &Tok, cx: &LanguageContext) -> W {
    // The 115 of `Concept::ALL` need the listener's vocabulary; the rest (`MORE`) the reader understands always.
    // `Family` and `Happen` stay closed: the reader of roles and `topics.rs` read them (kin as the theme of "have", news as a topic) and the old parser does not. `Talk` was opened for the corpus (5L7).
    let known = |c: Concept| (!matches!(c, Concept::Family | Concept::Happen) && !Concept::ALL.contains(&c)) || cx.knows.binary_search(&c).is_ok();
    let mut w = W {
        t: t.t.clone(),
        orig: t.orig.clone(),
        s: t.s,
        e: t.e,
        num: None,
        nn: None,
        vb: None,
        fw: false,
        name: false,
        unk: false,
        qual: None,
        cls: false,
    };
    if let TK::Num(n) = t.k {
        w.num = Some(n);
        w.fw = true;
        return w;
    }
    w.num = lex::number_word(&t.t);
    w.fw = lex::is_function(&t.t) || matches!(t.t.as_str(), "couple" | "few" | "another");
    let mut own = lex::lookup(&t.t);
    // A word the listener was taught as a kind of a known thing reads as a noun of that thing.
    if own.noun.is_none() && own.verb.is_none() && !cx.coined.is_empty() {
        let find = |word: &str| cx.coined.iter().find(|(w, _)| w.as_str() == word).map(|(_, c)| *c);
        let one = find(&t.t).map(|c| (c, false));
        let many = t.t.strip_suffix('s').and_then(find).map(|c| (c, true));
        own.noun = one.or(many);
    }
    let by_class = own.noun.is_none() && own.verb.is_none();
    // A capitalised word the table gives only as a noun is a name ("Bran", "Rook"), as it was before the table.
    // A predicate quality of the reader ("fine", "nice") is never read as a noun or verb of the table.
    // the capital that opens a line says nothing: the first word is a name of the talk, or a word of no language
    let in_reach = || [&cx.speaker_name, &cx.addressee_name].into_iter().flatten().flat_map(|n| n.split_whitespace()).any(|n| n.eq_ignore_ascii_case(&t.t));
    let capital = t.cap && t.t != "i" && (t.s > 0 || super::frame::is_name(&t.orig) || in_reach());
    let name_like = capital && super::general::after(own, &t.t).verb.is_none();
    let hit = if by_class && (name_like || quality_of(&t.t).is_some()) { own } else { super::general::after(own, &t.t) };
    w.nn = hit.noun.filter(|(c, _)| known(*c));
    w.vb = hit.verb.filter(|(c, _)| known(*c));
    let in_lexicon = hit.noun.is_some() || hit.verb.is_some();
    w.cls = by_class && !w.fw && (w.nn.is_some() || w.vb.is_some());
    // A noun that is a word of an entry of the world's files is no word known by its class: the entry says what it is, and the
    // reader of clauses reads it as that entry (`worldread::read_noun`); this parser has no place for an entry, so the word
    // stays unread here and the reading of the clause replaces the line's reading.
    if w.cls && w.vb.is_none() && super::worldread::entry_noun(&t.t) {
        w.cls = false;
        w.nn = None;
        w.unk = true;
        return w;
    }
    if !w.fw {
        if in_lexicon {
            w.unk = w.nn.is_none() && w.vb.is_none();
        } else if capital {
            w.name = true;
        } else {
            w.unk = true;
        }
    }
    if w.unk {
        if let Some(q) = quality_of(&t.t) {
            w.qual = Some(q);
            w.unk = false;
        }
    }
    w
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Modal {
    Can,
    Will,
    Would,
    Should,
}

#[derive(Clone, Default, Debug)]
struct Meta {
    modal: Option<Modal>,
    be: bool,
    going: bool,
    comp: bool,
    promise: bool,
    refuse: bool,
    nots: u8,
}

/// A noun phrase.
#[derive(Clone, Debug)]
struct Np {
    arg: Arg,
    owner: Option<Arg>,
    qty: Option<u32>,
    coins: Option<u32>,
    pron: bool,
    amb: bool,
}

impl Np {
    fn new(arg: Arg) -> Np {
        Np { arg, owner: None, qty: None, coins: None, pron: false, amb: false }
    }
}

/// The person an object pronoun stands for, when it can be the doer of a wanted action.
fn object_pronoun(w: &str) -> Option<Arg> {
    match w {
        "you" => Some(Arg::Addressee),
        "me" => Some(Arg::Speaker),
        "him" => Some(Arg::Third(0)),
        "her" => Some(Arg::Third(1)),
        "them" => Some(Arg::Third(3)),
        "us" => Some(Arg::Third(4)),
        _ => None,
    }
}

pub(super) fn is_person_arg(a: &Arg) -> bool {
    match a {
        Arg::Speaker | Arg::Addressee | Arg::Name(_) | Arg::Third(0 | 1 | 3 | 4) => true,
        Arg::Thing { concept, .. } => lex::is_person(*concept),
        _ => false,
    }
}

/// What a preposition with no arm of its own does with its argument (docs/lingua.md section 21, wave 2 rule).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Generic {
    /// The table names no role for the preposition and the child's kind: the argument is the place.
    Place,
    /// The table names a role, and the deed's view carries it as this MCL role.
    Role(crate::mcl::Role),
    /// The table names a role the deed's view cannot carry. It is not relabelled to another role, and the clause is not read.
    Unsupported,
}

/// The reading of a preposition with no arm of its own, by the table `table` (the English table in the reader).
pub(super) fn generic_reading(table: &super::families::Families, view: Option<super::families::ViewId>, prep: &str, kind: Option<super::families::Kind>) -> Generic {
    let (Some(view), Some(kind)) = (view, kind) else { return Generic::Place };
    let Some(attachment) = table.role_of(view, prep, kind) else { return Generic::Place };
    match table.carrier(view, attachment.role) {
        Some(role) => Generic::Role(role),
        None => Generic::Unsupported,
    }
}

/// The kind of a noun-phrase argument, read as `attach.rs` reads the kinds of a preposition's child.
pub(super) fn generic_kind(a: &Arg) -> Option<super::families::Kind> {
    use super::families::Kind;
    use crate::mcl::legend::Class;
    if is_person_arg(a) {
        return Some(Kind::Person);
    }
    let Arg::Thing { concept, .. } = a else { return None };
    if *concept == Concept::Coin {
        return Some(Kind::Money);
    }
    match crate::mcl::legend::entry(concept.mcl()).class {
        Class::Animal => Some(Kind::Animal),
        Class::Place => Some(Kind::Place),
        Class::Thing | Class::Material => Some(Kind::Goods),
        _ => None,
    }
}

const BE: [&str; 8] = word_list!(ANALYZE_BE);
const IGNORE: [&str; 11] = word_list!(ANALYZE_IGNORE);
const PREPS: [&str; 20] = word_list!(ANALYZE_PREPS);
const STOP: [&str; 9] = word_list!(ANALYZE_STOP);
const PRONOUNS: [&str; 17] = word_list!(ANALYZE_PRONOUNS);
const DETS: [&str; 13] = word_list!(ANALYZE_DETS);

pub(super) fn quality_of(t: &str) -> Option<Quality> {
    Some(match t {
        "good" => Quality::Good,
        "fine" => Quality::Fine,
        "bad" => Quality::Bad,
        "ready" => Quality::Ready,
        "dangerous" | "unsafe" => Quality::Dangerous,
        "broken" => Quality::Broken,
        "great" | "decent" | "excellent" | "lovely" | "delicious" | "tasty" | "wonderful" | "nice" | "superb" => Quality::Good,
        "terrible" | "awful" | "horrible" => Quality::Bad,
        "right" | "correct" | "true" => Quality::Right,
        "sure" | "certain" => Quality::Sure,
        "well" => Quality::Well,
        _ => return lex::quality_word(t),
    })
}

pub(super) fn quality_word(q: Quality) -> &'static str {
    match q {
        Quality::Good => "good",
        Quality::Fine => "fine",
        Quality::Bad => "bad",
        Quality::Ready => "ready",
        Quality::Dangerous => "dangerous",
        Quality::Broken => "broken",
        Quality::Right => "right",
        Quality::Sure => "sure",
        Quality::Well => "well",
        // The first spelling of the table is the one that is said.
        other => lex::QUALITY_WORDS.iter().find(|(_, q)| *q == other).map_or("", |(w, _)| w),
    }
}

fn modal_of(t: &str) -> Option<Modal> {
    match t {
        "can" | "could" | "may" | "might" => Some(Modal::Can),
        "will" | "shall" => Some(Modal::Will),
        "would" => Some(Modal::Would),
        "should" | "must" => Some(Modal::Should),
        _ => None,
    }
}

struct P<'a> {
    cx: &'a LanguageContext,
    w: Vec<W>,
    i: usize,
    ambiguous: bool,
    unsup: Option<(usize, usize)>,
    nothing: bool,
    low: u32,
    alt: Option<Utterance>,
    /// The first quality said before a noun in the sentence ("a stale bread"), for the clause to carry.
    attr: Option<Quality>,
}

type Sent = (Utterance, Certainty);

fn say(act: Act, c: Content) -> Option<Utterance> {
    Some(Utterance { act, content: Some(c), cue: None })
}

impl<'a> P<'a> {
    fn t(&self, k: usize) -> &str {
        self.w.get(self.i + k).map_or("", |w| w.t.as_str())
    }

    fn end(&self) -> bool {
        self.i >= self.w.len()
    }

    fn eat(&mut self, s: &str) -> bool {
        if self.t(0) == s {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn eat_seq(&mut self, seq: &[&str]) -> bool {
        if seq.iter().enumerate().all(|(k, s)| self.t(k) == *s) {
            self.i += seq.len();
            true
        } else {
            false
        }
    }

    fn unsupported_here(&mut self) {
        if self.unsup.is_none() {
            if let (Some(a), Some(b)) = (self.w.get(self.i.min(self.w.len().saturating_sub(1))), self.w.last()) {
                self.unsup = Some((a.s, b.e));
            }
        }
    }

    fn is_be(&self, k: usize) -> bool {
        BE.contains(&self.t(k))
    }

    // ---- noun phrases ----

    fn nominal(&self, k: usize) -> bool {
        self.w.get(self.i + k).is_some_and(|w| w.nn.is_some() || w.loose() || w.num.is_some() || w.name)
    }

    fn np_start(&self, k: usize) -> bool {
        let t = self.t(k);
        PRONOUNS.contains(&t) || DETS.contains(&t) || matches!(t, "some" | "any" | "another") || self.nominal(k)
    }

    // ---- times ----

    // ---- clauses ----

    // ---- sentences ----

}

/// What the reader of parts shares with this one.
mod parts {
    use super::*;

    /// Whether an utterance states the speaker's own name ("My name is Anna", "I am Anna", "Call me Anna").
    pub(in super::super) fn says_own_name(u: &Utterance) -> bool {
        u.act == Act::Assert
            && u.content.as_ref().is_some_and(|c| c.pred == Concept::Name && !c.neg && c.owner == Arg::Speaker && matches!(c.thing, Arg::Name(_)))
    }
}
pub(super) use parts::says_own_name;

/// Whether the graph of the world has an entry for the spelling and is read (with the switch off no reader gives it a role).
fn world_word(word: &str) -> bool {
    super::worldread::worldgraph_enabled() && worldgraph::graph().words.find(word).iter().any(|h| h.whole)
}

pub(super) fn analyze(text: &str, cx: &LanguageContext) -> Analysis {
    let toks = tokenize(text);
    let mut cue = None;
    let mut parts: Vec<(Vec<W>, char)> = Vec::new();
    let mut cur: Vec<W> = Vec::new();
    for t in &toks {
        match t.k {
            TK::Cue(c) => cue = Some(c),
            TK::Punct(p @ ('.' | '!' | '?')) => {
                if !cur.is_empty() {
                    parts.push((std::mem::take(&mut cur), p));
                }
            }
            TK::Punct(',' | ';' | ':' | '-') => {
                let mut w = make_word(t, cx);
                w.t = ",".into();
                w.fw = true;
                w.unk = false;
                cur.push(w);
            }
            TK::Punct(_) => {}
            _ => cur.push(make_word(t, cx)),
        }
    }
    if !cur.is_empty() {
        parts.push((cur, '\0'));
    }
    let mut unknown: Vec<(usize, usize)> = Vec::new();
    let mut class_only: Vec<(usize, usize)> = Vec::new();
    let mut unsupported = None;
    let mut ambiguous_ref = false;
    // (is social, reading)
    let mut found: Vec<(bool, Reading)> = Vec::new();
    let mut sentences: Vec<Reading> = Vec::new();
    let mut alternatives: Vec<Reading> = Vec::new();
    let mut first_sentence = true;
    for (words, end) in parts {
        let mut words = words;
        // A noun the general table gives, directly before a noun of the lexicon, is the front of a
        // compound the lexicon knows by its head ("notice board"): it is not split into two things.
        // A verb of the table in the passive ("was robbed") is not offered to the reader, which has no clause for it
        // and read the word as unknown before.
        for i in 1..words.len() {
            if words[i].cls && words[i].nn.is_none() && words[i].vb.is_some_and(|(_, f)| f == Form::Past) && BE.contains(&words[i - 1].t.as_str()) {
                words[i].vb = None;
                words[i].cls = false;
                words[i].unk = true;
            }
        }
        // A verb of the lexicon in the passive or as a state ("I'm lost") has no clause either: the word stays unknown, as before `MORE` was open to this parser.
        for i in 1..words.len() {
            if !words[i].cls && words[i].nn.is_none() && words[i].vb.is_some_and(|(c, f)| f == Form::Past && !Concept::ALL.contains(&c)) && BE.contains(&words[i - 1].t.as_str()) {
                words[i].vb = None;
                words[i].unk = true;
                // ... unless the word is also a quality of the reader ("The bread is lost.").
                if let Some(q) = quality_of(&words[i].t) {
                    words[i].qual = Some(q);
                    words[i].unk = false;
                }
            }
        }
        for i in 0..words.len().saturating_sub(1) {
            let next_own = !words[i + 1].fw && !words[i + 1].cls && words[i + 1].nn.is_some();
            if words[i].cls && words[i].vb.is_none() && words[i].nn.is_some() && next_own {
                words[i].nn = None;
                words[i].cls = false;
                words[i].unk = true;
            }
        }
        for w in words.iter().filter(|w| w.cls) {
            class_only.push((w.s, w.e));
        }
        let mut spans: Vec<(usize, usize)> = Vec::new();
        // the words the listener is asked about: a pronoun for one not named is not one of them
        let mut asked: Vec<(usize, usize)> = Vec::new();
        let (mut prev_unk, mut prev_asked) = (false, false);
        for w in &words {
            if w.unk {
                match (prev_unk, spans.last_mut()) {
                    (true, Some(last)) => last.1 = w.e,
                    _ => spans.push((w.s, w.e)),
                }
            }
            prev_unk = w.unk;
            // a word of an entry of the world's files is a thing of the world, read as `Ent::Entry` (docs/lingua.md 22.18): it is not asked about
            let ask = w.unk && !super::graph::classed(&w.t) && !super::peel::holds_word(&w.t) && !world_word(&w.t);
            if ask {
                match (prev_asked, asked.last_mut()) {
                    (true, Some(last)) => last.1 = w.e,
                    _ => asked.push((w.s, w.e)),
                }
            }
            prev_asked = ask;
        }
        let mut p = P { cx, w: words, i: 0, ambiguous: false, unsup: None, nothing: false, low: 0, alt: None, attr: None };
        let res = p.sentence(end);
        // A statement of the speaker's own name is read whole by the forms that say it: their words are no words not known.
        if res.as_ref().is_some_and(|(u, _)| parts::says_own_name(u)) {
            spans.clear();
            asked.clear();
        }
        let n_unknown = spans.len() as u32;
        unknown.extend(asked);
        ambiguous_ref |= p.ambiguous;
        if unsupported.is_none() {
            unsupported = p.unsup;
        }
        if let Some((mut u, certainty)) = res {
            u.cue = cue;
            if let (Some(c), Some(q)) = (u.content.as_mut(), p.attr) {
                c.quality.get_or_insert(q);
            }
            let miss = roles_missing(&u, cx).len() as u32;
            let penalty = 18 * n_unknown + p.low + if p.ambiguous { 25 } else { 0 } + 6 * miss;
            let confidence = 92u32.saturating_sub(penalty).max(5) as u8;
            let social = matches!(
                u.act,
                Act::Greet | Act::Farewell | Act::Thank | Act::Praise | Act::Apologize | Act::Accept | Act::Refuse | Act::Exclaim
            );
            let main = Reading { utt: u, confidence, certainty };
            sentences.push(main.clone());
            found.push((social, main));
            if let Some(alt) = p.alt.take() {
                let r = Reading {
                    utt: Utterance { cue, ..alt },
                    confidence: confidence.saturating_sub(25).max(3),
                    certainty,
                };
                if first_sentence {
                    alternatives.push(r.clone());
                }
                found.push((social, r));
            }
        }
        first_sentence = false;
    }
    // substantive readings first; the order within each group is kept
    let mut ordered: Vec<Reading> = found.iter().filter(|(s, _)| !*s).map(|(_, r)| r.clone()).collect();
    ordered.extend(found.iter().filter(|(s, _)| *s).map(|(_, r)| r.clone()));
    let missing = ordered.first().map(|r| roles_missing(&r.utt, cx)).unwrap_or_default();
    Analysis { readings: ordered, unknown, class_only, missing, unsupported, ambiguous_ref, sentences, alternatives, seq: Default::default(), marks: Vec::new() }
}
