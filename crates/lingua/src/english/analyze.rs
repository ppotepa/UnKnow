//! Analysis: from a line of text to typed readings with their uncertainty.
//!
//! The line is cut into sentences; each is read by a small recursive-descent
//! parser over words that are already tagged with the lexicon. Words outside
//! the listener's `knows` count as unknown; syntax outside the supported
//! patterns gives `unsupported` and no reading.

use super::lexicon::{self as lex, Form};
use super::token::{tokenize, Tok, TK};
use super::*;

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
    let name_like = t.cap && t.t != "i" && super::general::after(own, &t.t).verb.is_none();
    let hit = if by_class && (name_like || quality_of(&t.t).is_some()) { own } else { super::general::after(own, &t.t) };
    w.nn = hit.noun.filter(|(c, _)| known(*c));
    w.vb = hit.verb.filter(|(c, _)| known(*c));
    let in_lexicon = hit.noun.is_some() || hit.verb.is_some();
    w.cls = by_class && !w.fw && (w.nn.is_some() || w.vb.is_some());
    if !w.fw {
        if in_lexicon {
            w.unk = w.nn.is_none() && w.vb.is_none();
        } else if t.cap && t.t != "i" {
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

fn is_person_arg(a: &Arg) -> bool {
    match a {
        Arg::Speaker | Arg::Addressee | Arg::Name(_) | Arg::Third(0 | 1 | 3 | 4) => true,
        Arg::Thing { concept, .. } => lex::is_person(*concept),
        _ => false,
    }
}

/// What a preposition with no arm of its own does with its argument (docs/lingua.md#prepositions-and-attachments, wave 2 rule).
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

const BE: [&str; 8] = ["am", "is", "are", "was", "were", "be", "been", "being"];
const IGNORE: [&str; 11] = ["please", "very", "really", "just", "also", "too", "here", "again", "still", "even", "indeed"];
const PREPS: [&str; 19] = [
    "against",
    "alongside",
    "to", "for", "from", "with", "about", "at", "in", "on", "near", "through", "under", "over", "into", "behind",
    "beside", "across", "by",
];
const STOP: [&str; 9] = ["and", "or", "but", "if", "then", "which", "while", "although", "unless"];
const PRONOUNS: [&str; 17] = [
    "i", "me", "you", "he", "him", "she", "her", "it", "they", "them", "we", "us", "someone", "somebody", "anyone",
    "something", "anything",
];
const DETS: [&str; 13] =
    ["the", "a", "an", "this", "that", "these", "those", "my", "your", "his", "their", "our", "its"];

fn quality_of(t: &str) -> Option<Quality> {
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

    fn name_arg(&self, name: String) -> Arg {
        let same = |o: &Option<String>| o.as_ref().is_some_and(|n| n.to_lowercase() == name.to_lowercase());
        if same(&self.cx.speaker_name) {
            Arg::Speaker
        } else if same(&self.cx.addressee_name) {
            Arg::Addressee
        } else {
            Arg::Name(name)
        }
    }

    fn resolve_it(&self, amb: &mut bool) -> Arg {
        let cands: Vec<&Referent> = self.cx.referents.iter().filter(|r| !r.person).collect();
        let from_last = self.cx.last.as_ref().and_then(|u| u.content.as_ref()).and_then(|c| match &c.thing {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        });
        let pick = |r: &Referent| Arg::Thing { concept: r.concept, det: Det::The, referent: Some(r.id) };
        match cands.len() {
            0 => match from_last {
                Some(concept) => Arg::Thing { concept, det: Det::The, referent: None },
                None => Arg::Third(2),
            },
            1 => pick(cands[0]),
            _ => {
                if let Some(lc) = from_last {
                    let same: Vec<&&Referent> = cands.iter().filter(|r| r.concept == lc).collect();
                    if same.len() == 1 {
                        return pick(same[0]);
                    }
                }
                *amb = true;
                pick(cands[cands.len() - 1])
            }
        }
    }

    fn resolve_person(&self, n: u8, amb: &mut bool) -> Arg {
        let sp = self.cx.speaker_name.as_deref().map(str::to_lowercase);
        let ad = self.cx.addressee_name.as_deref().map(str::to_lowercase);
        let cands: Vec<&Referent> = self
            .cx
            .referents
            .iter()
            .filter(|r| r.person)
            .filter(|r| {
                let nm = r.name.as_deref().map(str::to_lowercase);
                nm.is_none() || (nm != sp && nm != ad)
            })
            .collect();
        let pick = |r: &Referent| match &r.name {
            Some(nm) => Arg::Name(nm.clone()),
            None => Arg::Thing { concept: r.concept, det: Det::The, referent: Some(r.id) },
        };
        match cands.len() {
            0 => Arg::Third(n),
            1 => pick(cands[0]),
            _ => {
                *amb = true;
                pick(cands[cands.len() - 1])
            }
        }
    }

    /// A number at the cursor, with "twenty five" joined.
    fn number(&mut self) -> Option<u32> {
        let n = self.w.get(self.i)?.num?;
        self.i += 1;
        if n >= 20 && n % 10 == 0 && n < 100 {
            if let Some(m) = self.w.get(self.i).and_then(|w| w.num).filter(|m| (1..10).contains(m)) {
                self.i += 1;
                return Some(n + m);
            }
        }
        Some(n)
    }

    fn np(&mut self) -> Option<Np> {
        let start = self.i;
        let w = self.w.get(self.i)?.clone();
        let mut amb = false;
        let pron = |arg: Arg, amb: bool| Np { pron: true, amb, ..Np::new(arg) };
        match w.t.as_str() {
            "i" | "me" => {
                self.i += 1;
                return Some(pron(Arg::Speaker, false));
            }
            "you" => {
                self.i += 1;
                return Some(pron(Arg::Addressee, false));
            }
            "he" | "him" => {
                self.i += 1;
                let a = self.resolve_person(0, &mut amb);
                return Some(pron(a, amb));
            }
            "she" => {
                self.i += 1;
                let a = self.resolve_person(1, &mut amb);
                return Some(pron(a, amb));
            }
            "her" if !self.nominal(1) => {
                self.i += 1;
                let a = self.resolve_person(1, &mut amb);
                return Some(pron(a, amb));
            }
            "it" => {
                self.i += 1;
                let a = self.resolve_it(&mut amb);
                return Some(pron(a, amb));
            }
            "they" | "them" => {
                self.i += 1;
                return Some(pron(Arg::Third(3), false));
            }
            "we" | "us" => {
                self.i += 1;
                return Some(pron(Arg::Third(4), false));
            }
            "someone" | "somebody" | "anyone" => {
                self.i += 1;
                return Some(Np::new(Arg::Thing { concept: Concept::Person, det: Det::Some, referent: None }));
            }
            "something" | "anything" => {
                self.i += 1;
                return Some(Np::new(Arg::Thing { concept: Concept::Thing, det: Det::Some, referent: None }));
            }
            _ => {}
        }
        let mut det = Det::Bare;
        let mut owner = None;
        match w.t.as_str() {
            "the" => det = Det::The,
            "a" | "an" => det = Det::A,
            "some" | "any" => det = Det::Some,
            // "another loaf": one more.
            "another" if self.nominal(1) => {
                self.i += 1;
                let mut np = self.np()?;
                np.qty.get_or_insert(1);
                return Some(np);
            }
            "this" | "that" | "these" | "those" => {
                if !self.nominal(1) {
                    self.i += 1;
                    let a = self.resolve_it(&mut amb);
                    return Some(pron(a, amb));
                }
                det = if matches!(w.t.as_str(), "this" | "these") { Det::This } else { Det::That };
            }
            "my" | "your" | "his" | "her" | "their" | "our" | "its" => {
                if !self.nominal(1) {
                    return None;
                }
                let (d, o) = match w.t.as_str() {
                    "my" => (Det::My, Arg::Speaker),
                    "your" => (Det::Your, Arg::Addressee),
                    "his" => (Det::His, Arg::Third(0)),
                    "her" => (Det::Her, Arg::Third(1)),
                    "their" => (Det::Their, Arg::Third(3)),
                    "our" => (Det::The, Arg::Third(4)),
                    _ => (Det::The, Arg::Third(2)),
                };
                det = d;
                owner = Some(o);
            }
            _ => {}
        }
        if det != Det::Bare {
            self.i += 1;
        }
        let mut qty = None;
        if self.w.get(self.i).is_some_and(|w| w.num.is_some()) {
            qty = self.number();
        } else if det == Det::A && self.t(0) == "couple" && self.t(1) == "of" && self.nominal(2) {
            // "a couple of loaves"
            self.i += 2;
            qty = Some(2);
        } else if det == Det::A && self.t(0) == "few" && self.nominal(1) {
            // "a few loaves"
            self.i += 1;
            qty = Some(3);
        }
        // "two pieces of wood"
        if qty.is_some() && matches!(self.t(0), "piece" | "pieces" | "measure" | "measures") && self.t(1) == "of" {
            self.i += 2;
        }
        // Unknown words before the head are adjectives; so are the qualities of the lexicon
        // ("a stale bread"), the first of which the clause keeps.
        // "afraid" and "safe" are function words (the discourse "I am afraid I can't"); "safe"
        // is a quality before a noun too, "afraid" is not.
        while let Some(w) = self.w.get(self.i) {
            let fw_quality = w.fw.then(|| lex::quality_word(&w.t)).flatten().filter(|q| *q != Quality::Afraid);
            if !(w.loose() || fw_quality.is_some()) || !self.nominal(1) {
                break;
            }
            if let Some(q) = w.qual.or(fw_quality) {
                self.attr.get_or_insert(q);
            }
            self.i += 1;
        }
        let head = self.w.get(self.i).cloned();
        let mut np = Np::new(Arg::None);
        np.owner = owner;
        match head {
            Some(h) if h.nn.is_some() => {
                self.i += 1;
                let c = h.nn.map_or(Concept::Thing, |x| x.0);
                if c == Concept::Coin && (qty.is_some() || det == Det::A) {
                    np.coins = Some(qty.unwrap_or(1));
                    qty = None;
                } else {
                    np.arg = Arg::Thing { concept: c, det: if det == Det::Some && h.nn.is_some_and(|x| x.1) && !lex::entry(c).mass { Det::Bare } else { det }, referent: None };
                }
                // "a bowl of water"
                if self.t(0) == "of"
                    && matches!(c, Concept::Bowl | Concept::Cup | Concept::Bread | Concept::Basket | Concept::Bag)
                    && self.w.get(self.i + 1).is_some_and(|w| w.nn.is_some())
                {
                    self.i += 1;
                    if let Some(inner) = self.np() {
                        np.arg = inner.arg;
                    }
                }
            }
            Some(h) if h.loose() => {
                self.i += 1;
                if let Some(q) = h.qual {
                    self.attr.get_or_insert(q);
                }
                while self.w.get(self.i).is_some_and(W::loose) {
                    self.i += 1;
                }
                np.arg = Arg::Unknown;
            }
            Some(h) if h.name && det == Det::Bare && qty.is_none() => {
                let mut name = h.orig.clone();
                self.i += 1;
                while self.w.get(self.i).is_some_and(|w| w.name) {
                    name.push(' ');
                    name.push_str(&self.w[self.i].orig);
                    self.i += 1;
                }
                np.arg = self.name_arg(name);
            }
            _ => {
                if qty.is_none() {
                    self.i = start;
                    return None;
                }
            }
        }
        np.qty = qty;
        // possessive: "Ada's axe", "the baker's axe"
        if self.t(0) == "'s" && self.nominal(1) && !matches!(np.arg, Arg::None) {
            self.i += 1;
            let mut inner = self.np()?;
            inner.owner = Some(np.arg);
            if let Arg::Thing { det, .. } = &mut inner.arg {
                *det = Det::The;
            }
            return Some(inner);
        }
        // "the axe of Ada"
        if self.t(0) == "of" && matches!(np.arg, Arg::Thing { .. }) {
            let k = self.w.get(self.i + 1);
            if k.is_some_and(|w| w.name || matches!(w.t.as_str(), "me" | "you" | "him" | "her" | "them" | "us")) {
                self.i += 1;
                if let Some(o) = self.np() {
                    np.owner = Some(o.arg);
                }
            }
        }
        Some(np)
    }

    // ---- times ----

    fn time_core(&mut self) -> Option<Time> {
        let w = self.w.get(self.i)?.clone();
        let lead = |c: Concept| w.nn.is_some_and(|(k, _)| k == c);
        let t = if lead(Concept::Today) {
            Time::Today
        } else if lead(Concept::Tomorrow) {
            Time::Tomorrow
        } else if lead(Concept::Yesterday) {
            Time::Yesterday
        } else if w.t == "now" {
            Time::Now
        } else if let Some(t) = lex::time_unit(&w.t) {
            // "these days", "lately": a period up to now
            t
        } else if w.t == "later" || w.t == "soon" {
            Time::Later
        } else if w.t == "earlier" {
            Time::Earlier
        } else if w.t == "last" && self.w.get(self.i + 1).and_then(|n| n.nn).is_some_and(|(k, _)| matches!(k, Concept::Morning | Concept::Evening | Concept::Night)) {
            // "last night" is the night of yesterday; the part of the day is dropped after the day, as for "yesterday morning"
            Time::Yesterday
        } else if w.t == "last" && self.w.get(self.i + 1).and_then(|n| n.nn).is_some_and(|(k, _)| matches!(k, Concept::Week | Concept::Year)) {
            self.i += 1;
            Time::Earlier
        } else if w.t == "tonight" {
            Time::Today
        } else if w.t == "this" {
            let n = self.w.get(self.i + 1)?;
            if n.nn.is_some_and(|(k, _)| matches!(k, Concept::Morning | Concept::Evening | Concept::Night)) {
                self.i += 1;
                Time::Today
            } else {
                return None;
            }
        } else if lead(Concept::Day) {
            let word = self.w.get(self.i + 1)?;
            let number = word.num.map(u64::from).or_else(|| word.t.parse::<u64>().ok())?;
            let n = u32::try_from(number.checked_sub(1)?).ok()?;
            self.i += 1;
            Time::Day(n)
        } else {
            return None;
        };
        self.i += 1;
        if matches!(t, Time::Today | Time::Tomorrow | Time::Yesterday)
            && self
                .w
                .get(self.i)
                .and_then(|w| w.nn)
                .is_some_and(|(k, _)| matches!(k, Concept::Morning | Concept::Evening | Concept::Night))
        {
            self.i += 1;
        }
        Some(t)
    }

    fn time(&mut self) -> Option<Time> {
        let save = self.i;
        let t0 = self.t(0).to_string();
        let r = match t0.as_str() {
            "until" | "till" | "by" => {
                self.i += 1;
                self.time_core().map(|t| Time::Until(Box::new(t)))
            }
            "on" if self.w.get(self.i + 1).and_then(|w| w.nn).is_some_and(|(c, _)| is_weekday(c)) => {
                let c = self.w[self.i + 1].nn.map(|(c, _)| c)?;
                self.i += 2;
                Some(Time::Weekday(c))
            }
            "on" if self.w.get(self.i + 1).is_some_and(|w| w.nn.is_some_and(|(c, _)| c == Concept::Day)) => {
                self.i += 1;
                self.time_core()
            }
            _ => self.time_core(),
        };
        if r.is_none() {
            self.i = save;
        }
        r
    }

    // ---- clauses ----

    fn note(&mut self, np: &Np) {
        if np.amb {
            self.ambiguous = true;
        }
    }

    fn set_subject(&mut self, c: &mut Content, np: Np) {
        self.note(&np);
        if np.qty.is_some() && c.qty.is_none() {
            c.qty = np.qty;
        }
        if let (Some(o), Arg::None) = (&np.owner, &c.owner) {
            c.owner = o.clone();
        }
        if let Some(n) = np.coins {
            c.coins = Some(n);
        }
        c.agent = np.arg;
    }

    fn assign(&mut self, c: &mut Content, m: &Meta, np: Np) -> bool {
        self.note(&np);
        if let Some(n) = np.coins {
            c.coins = Some(n);
        }
        if np.qty.is_some() && c.qty.is_none() {
            c.qty = np.qty;
        }
        if let (Some(o), Arg::None) = (&np.owner, &c.owner) {
            c.owner = o.clone();
        }
        let mut arg = np.arg;
        if np.pron && matches!(c.pred, Concept::Tell | Concept::Say | Concept::Know | Concept::Ask) && !is_person_arg(&arg) {
            arg = Arg::Third(2);
        }
        if arg == Arg::None {
            return true;
        }
        if m.comp {
            if c.patient == Arg::None {
                c.patient = arg;
            }
            return true;
        }
        if c.pred != Concept::Be && is_person_arg(&arg) {
            if c.patient == Arg::None {
                c.patient = arg;
                return true;
            }
            if c.thing == Arg::None {
                c.thing = arg;
                return true;
            }
        } else if c.thing == Arg::None {
            c.thing = arg;
            return true;
        } else if c.pred == Concept::Be && c.place == Arg::None {
            c.place = arg;
            return true;
        }
        self.unsupported_here();
        false
    }

    fn prep_phrase(&mut self, c: &mut Content) -> bool {
        let prep = self.t(0).to_string();
        self.i += 1;
        if prep == "to" && self.w.get(self.i).is_some_and(|w| w.vb.is_some() && w.nn.is_none()) {
            self.i -= 1;
            self.unsupported_here();
            return false;
        }
        if let Some(t) = self.time() {
            if c.time == Time::None {
                c.time = t;
            }
            return true;
        }
        let Some(np) = self.np() else {
            self.i -= 1;
            self.unsupported_here();
            return false;
        };
        self.note(&np);
        if let Some(n) = np.coins {
            c.coins = Some(n);
            return true;
        }
        if is_person_arg(&np.arg) && super::families::families().view_of_concept(c.pred.mcl())
            .and_then(|view| super::attach::open_ways(view, &prep, super::families::Kind::Person)).is_some()
        {
            // The turn reader will bind this phrase separately in each licensed graph.
            c.open_participant = true;
            return true;
        }
        if matches!(prep.as_str(), "for" | "alongside") && is_person_arg(&np.arg) {
            let families = super::families::families();
            if let Some(view) = families.view_of_concept(c.pred.mcl()) {
                let role = families.role_of(view, &prep, super::families::Kind::Person)
                    .and_then(|a| families.carrier(view, a.role));
                if let Some(role @ (crate::mcl::Role::Beneficiary | crate::mcl::Role::Side)) = role {
                    c.participants.push((role, np.arg));
                    return true;
                }
            }
        }
        if np.qty.is_some() && c.qty.is_none() {
            c.qty = np.qty;
        }
        if let (Some(o), Arg::None) = (&np.owner, &c.owner) {
            c.owner = o.clone();
        }
        let arg = np.arg;
        let movement = matches!(c.pred, Concept::Go | Concept::Come | Concept::Stay);
        match prep.as_str() {
            "against" => {
                use super::families::{families, Kind};
                let kind = if is_person_arg(&arg) {
                    Some(Kind::Person)
                } else if let Arg::Thing { concept, .. } = &arg {
                    (crate::mcl::legend::entry(concept.mcl()).class
                        == crate::mcl::legend::Class::Animal)
                        .then_some(Kind::Animal)
                } else {
                    None
                };
                let table = families();
                let carrier = table
                    .view_of_concept(c.pred.mcl())
                    .and_then(|v| table.carrier(v, table.role_of(v, &prep, kind?)?.role));
                if carrier != Some(crate::mcl::Role::Patient) || c.patient != Arg::None {
                    self.unsupported_here();
                    return false;
                }
                c.patient = arg;
            }
            "for" => {
                if is_person_arg(&arg) && c.patient == Arg::None {
                    c.patient = arg;
                } else if c.thing == Arg::None {
                    c.thing = arg;
                }
            }
            "to" => {
                if movement || !is_person_arg(&arg) {
                    c.place = arg;
                } else if c.patient == Arg::None {
                    c.patient = arg;
                }
            }
            "from" => {
                if is_person_arg(&arg) && !movement {
                    c.patient = arg;
                } else {
                    c.place = arg;
                }
            }
            "with" | "about" => {
                if c.thing == Arg::None {
                    c.thing = arg;
                } else if c.patient == Arg::None {
                    c.patient = arg;
                }
            }
            // A preposition with no arm of its own: the table of families names the role it fills in the deed
            // (docs/lingua.md#prepositions-and-attachments, wave 2 rule). Only when the table names no role is the argument a place.
            _ => match generic_reading(super::families::families(), super::families::families().view_of_concept(c.pred.mcl()), &prep, generic_kind(&arg)) {
                Generic::Place | Generic::Role(crate::mcl::Role::Place) => c.place = arg,
                Generic::Role(role) => c.participants.push((role, arg)),
                Generic::Unsupported => {
                    self.unsupported_here();
                    return false;
                }
            },
        }
        true
    }

    /// The arguments after the verb, up to the end. False on unsupported syntax.
    fn args(&mut self, c: &mut Content, m: &Meta) -> bool {
        while !self.end() {
            let t = self.t(0).to_string();
            if t == "," || IGNORE.contains(&t.as_str()) {
                self.i += 1;
                continue;
            }
            // "Is there any bread left?": what remains of a stock is the stock; the word closes the clause
            // after a noun (after "have" or "be" it is the verb "left").
            if t == "left" && self.i > 0 && self.i + 1 >= self.w.len() && (self.w[self.i - 1].nn.is_some() || self.w[self.i - 1].unk) {
                self.i += 1;
                continue;
            }
            if let Some(tm) = self.time() {
                if c.time == Time::None {
                    c.time = tm;
                }
                continue;
            }
            if t == "because" {
                self.i += 1;
                return match self.clause_decl() {
                    Some(inner) => {
                        c.reason = Some(Box::new(inner));
                        true
                    }
                    None => {
                        self.unsupported_here();
                        false
                    }
                };
            }
            if STOP.contains(&t.as_str()) {
                self.unsupported_here();
                return false;
            }
            if PREPS.contains(&t.as_str()) {
                if !self.prep_phrase(c) {
                    return false;
                }
                continue;
            }
            if self.np_start(0) {
                match self.np() {
                    Some(np) => {
                        if !self.assign(c, m, np) {
                            return false;
                        }
                        continue;
                    }
                    None => {
                        self.unsupported_here();
                        return false;
                    }
                }
            }
            if self.w[self.i].unk || self.w[self.i].qual.is_some() {
                self.i += 1;
                continue;
            }
            self.unsupported_here();
            return false;
        }
        true
    }

    /// The part after the auxiliaries: negation, the main verb, a complement.
    /// False when there is no verb.
    fn after_aux(&mut self, c: &mut Content, m: &mut Meta) -> bool {
        while matches!(self.t(0), "not" | "never") {
            c.neg = true;
            m.nots += 1;
            self.i += 1;
        }
        if m.be {
            let going = self.t(0) == "going"
                && self.t(1) == "to"
                && self.w.get(self.i + 2).is_some_and(|w| w.vb.is_some() && !w.fw);
            if going {
                self.i += 2;
                m.going = true;
            } else if !self.w.get(self.i).is_some_and(|w| w.vb.is_some_and(|(_, f)| f == Form::Ing) && w.nn.is_none()) {
                c.pred = Concept::Be;
                return true;
            }
        }
        let Some(w) = self.w.get(self.i).cloned() else { return false };
        if let Some((v, form)) = w.vb {
            c.pred = v;
            if v == Concept::Fight && form == Form::Past {
                c.frame = Some(Frame {
                    tense: Some(crate::mcl::Tense::Past),
                    aspect: None,
                    modality: crate::mcl::Modality::None,
                    act: None,
                    message: None,
                });
            }
            self.i += 1;
        } else if w.loose() && m.modal.is_some() {
            c.pred = Concept::Do;
            self.i += 1;
            self.low += 15;
        } else {
            return false;
        }
        // complements with "to"
        let neg_to = c.pred == Concept::Promise && self.t(0) == "not" && self.t(1) == "to";
        let skip = if neg_to { 2 } else { 1 };
        if matches!(c.pred, Concept::Want | Concept::Need | Concept::Promise | Concept::Have)
            && (self.t(0) == "to" || neg_to)
            && self.w.get(self.i + skip).is_some_and(|w| w.vb.is_some())
        {
            if neg_to {
                c.neg = true;
            }
            self.i += skip;
            let inner = self.w[self.i].vb.map_or(Concept::Do, |v| v.0);
            self.i += 1;
            match c.pred {
                Concept::Promise => {
                    m.promise = true;
                    c.pred = inner;
                }
                Concept::Have => {
                    c.pred = Concept::Need;
                    c.thing = Arg::Thing { concept: inner, det: Det::Bare, referent: None };
                    m.comp = true;
                }
                _ => {
                    c.thing = Arg::Thing { concept: inner, det: Det::Bare, referent: None };
                    m.comp = true;
                }
            }
        } else if c.pred == Concept::Want
            && self.t(1) == "to"
            && self.w.get(self.i + 2).is_some_and(|w| w.vb.is_some())
            && object_pronoun(self.t(0)).is_some()
        {
            // "I want you to buy bread": the wish of the subject for the deed of another (valency: want Np ToInf)
            c.inner_agent = object_pronoun(self.t(0)).unwrap_or(Arg::None);
            self.i += 2;
            let inner = self.w[self.i].vb.map_or(Concept::Do, |v| v.0);
            self.i += 1;
            c.thing = Arg::Thing { concept: inner, det: Det::Bare, referent: None };
            m.comp = true;
        }
        true
    }

    /// Auxiliaries then the rest; used after a declarative subject.
    fn verb_phrase(&mut self, c: &mut Content, m: &mut Meta) -> bool {
        loop {
            let t = self.t(0).to_string();
            if t == "refuse" && self.t(1) == "to" && self.w.get(self.i + 2).is_some_and(|w| w.vb.is_some() && !w.fw) {
                m.refuse = true;
                self.i += 2;
                break;
            } else if let Some(md) = modal_of(&t) {
                m.modal = Some(md);
            } else if matches!(t.as_str(), "do" | "does" | "did") {
                let next_verb = self.w.get(self.i + 1).is_some_and(|w| w.vb.is_some() && !w.fw);
                if !(self.t(1) == "not" || next_verb && !DETS.contains(&self.t(1))) {
                    break;
                }
            } else if BE.contains(&t.as_str()) {
                m.be = true;
                self.i += 1;
                break;
            } else {
                break;
            }
            self.i += 1;
        }
        self.after_aux(c, m)
    }

    /// A declarative clause with its own subject: used for reasons.
    fn clause_decl(&mut self) -> Option<Content> {
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        let subj = self.np()?;
        self.set_subject(&mut c, subj);
        if !self.verb_phrase(&mut c, &mut m) {
            return None;
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        finalize(&mut c);
        Some(c)
    }

    // ---- sentences ----

    fn answer_fragment(&mut self, frag: &Content) -> Option<Utterance> {
        let last = self.cx.last.clone()?;
        let mut c = last.content.clone()?;
        match last.act {
            Act::Clarify
                if c.pred == Concept::Be
                    && c.thing == Arg::Asked
                    && matches!(frag.thing, Arg::Thing { .. })
                    && frag.agent == Arg::None
                    && frag.patient == Arg::None
                    && frag.place == Arg::None
                    && frag.owner == Arg::None
                    && frag.qty.is_none()
                    && frag.coins.is_none()
                    && frag.time == Time::None =>
            {
                c.thing = frag.thing.clone();
            }
            Act::AskWh(Wh::HowMuch) if frag.coins.is_some() => {
                c.coins = frag.coins;
                if frag.qty.is_some() {
                    c.qty = frag.qty;
                }
            }
            Act::AskWh(Wh::HowMany) if frag.qty.is_some() => c.qty = frag.qty,
            Act::AskWh(Wh::When) if frag.time != Time::None => c.time = frag.time.clone(),
            Act::AskWh(Wh::Where) if frag.place != Arg::None || frag.thing != Arg::None => {
                c.place = if frag.place != Arg::None { frag.place.clone() } else { frag.thing.clone() };
            }
            Act::AskWh(Wh::Who | Wh::What) if frag.thing != Arg::None => {
                for slot in [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.place] {
                    if *slot == Arg::Asked {
                        *slot = frag.thing.clone();
                    }
                }
                if frag.qty.is_some() {
                    c.qty = frag.qty;
                }
            }
            Act::AskWh(Wh::Whose) if frag.thing != Arg::None => {
                if c.owner == Arg::Asked {
                    c.owner = frag.thing.clone();
                }
            }
            Act::AskIf if frag.time != Time::None => c.time = frag.time.clone(),
            Act::AskIf if frag.coins.is_some() => c.coins = frag.coins,
            _ => return None,
        }
        self.low += 15;
        say(Act::Assert, c)
    }

    /// "how about four", "what about 4 coins": a counter-offer in coins for
    /// the thing last spoken of. Anything else after the number is not a price.
    fn counter_number(&mut self) -> Option<Utterance> {
        let save = self.i;
        let n = self.number()?;
        let coin = self.w.get(self.i).is_some_and(|w| w.nn.is_some_and(|(c, _)| c == Concept::Coin));
        if coin {
            self.i += 1;
        }
        if self.t(0) == "for" && matches!(self.t(1), "it" | "that" | "this" | "them") {
            self.i += 2;
        }
        if !self.end() {
            self.i = save;
            return None;
        }
        let mut amb = false;
        let mut c = Content::new(Concept::Pay);
        c.agent = Arg::Speaker;
        c.patient = Arg::Addressee;
        c.thing = self.resolve_it(&mut amb);
        c.coins = Some(n);
        self.ambiguous |= amb;
        say(Act::Propose, c)
    }

    /// "I have no wheat" is "I do not have wheat".
    fn have_no(&mut self) {
        if matches!(self.t(0), "i" | "we" | "you" | "they" | "he" | "she") && self.t(1) == "have" && self.t(2) == "no" {
            let mut have = self.w[self.i + 1].clone();
            let mut d = have.clone();
            d.t = "do".into();
            d.vb = None;
            let mut n = have.clone();
            n.t = "not".into();
            n.vb = None;
            n.nn = None;
            d.nn = None;
            have.s = have.s.min(have.e);
            self.w.splice(self.i + 1..self.i + 3, [d, n, have]);
        }
    }

    fn too_dear_ahead(&mut self) -> bool {
        let save = self.i;
        let ok = self.too_dear().is_some();
        self.i = save;
        ok
    }

    /// "too much", "that is too expensive": the price named is refused.
    fn too_dear(&mut self) -> Option<Utterance> {
        let k = if matches!(self.t(0), "that" | "it" | "this") && self.is_be(1) { 2 } else { 0 };
        if self.t(k) != "too" || !matches!(self.t(k + 1), "much" | "expensive" | "dear" | "high" | "pricey" | "steep") {
            return None;
        }
        if self.i + k + 2 != self.w.len() {
            return None;
        }
        self.i = self.w.len();
        let mut amb = false;
        let mut c = Content::new(Concept::Buy);
        c.agent = Arg::Speaker;
        c.thing = self.resolve_it(&mut amb);
        self.ambiguous |= amb;
        say(Act::Refuse, c)
    }

    fn follow_up_about(&mut self) -> Option<Utterance> {
        // "what about X" / "how about X"
        let last = self.cx.last.clone();
        let mut c = last.as_ref().and_then(|u| u.content.clone()).unwrap_or_else(|| Content::new(Concept::Be));
        let m = Meta::default();
        // "how about building a road"
        if let Some(w) = self.w.get(self.i) {
            if w.vb.is_some_and(|(_, f)| f == Form::Ing) && w.nn.is_none() {
                let mut p = Content::new(w.vb.map_or(Concept::Do, |v| v.0));
                p.agent = Arg::Third(4);
                self.i += 1;
                if !self.args(&mut p, &m) {
                    return None;
                }
                finalize(&mut p);
                return say(Act::Propose, p);
            }
        }
        if let Some(u) = self.counter_number() {
            return Some(u);
        }
        let mut frag = Content::new(Concept::Be);
        if !self.args(&mut frag, &m) {
            return None;
        }
        if matches!(frag.thing, Arg::Thing { concept: Concept::Road, .. })
            && !last.as_ref().and_then(|u| u.content.as_ref()).is_some_and(|k| k.thing == frag.thing)
        {
            let mut q = Content::new(Concept::Build);
            q.patient = Arg::Asked;
            q.thing = frag.thing.clone();
            return say(Act::AskWh(Wh::What), q);
        }
        if frag.time != Time::None {
            c.time = frag.time.clone();
        }
        if frag.thing != Arg::None {
            c.thing = frag.thing.clone();
            c.qty = frag.qty;
            c.owner = frag.owner.clone();
        }
        if frag.place != Arg::None {
            c.place = frag.place.clone();
        }
        if frag.coins.is_some() {
            c.coins = frag.coins;
        }
        if last.is_none() {
            self.low += 40;
        }
        // after a price said ("The bread costs 3 coins."), "What about the eggs?" asks their price
        if c.pred == Concept::Cost && frag.thing != Arg::None && last.as_ref().is_some_and(|u| u.act == Act::Assert) {
            c.coins = None;
            return say(Act::AskWh(Wh::HowMuch), c);
        }
        let act = match last.as_ref().map(|u| u.act) {
            Some(a @ (Act::AskWh(_) | Act::AskIf | Act::Request)) => a,
            _ => Act::AskIf,
        };
        say(act, c)
    }

    /// "how goes the road", "how is the road going", "is the road finished".
    fn status_question_ahead(&mut self) -> bool {
        let save = self.i;
        let ok = self.status_question().is_some();
        self.i = save;
        ok
    }

    fn status_question(&mut self) -> Option<Utterance> {
        let how = self.t(0) == "how";
        if how {
            if !(self.t(1) == "goes" || self.is_be(1)) {
                return None;
            }
            self.i += 2;
        } else {
            self.i += 1;
        }
        let np = self.np()?;
        if !matches!(np.arg, Arg::Thing { concept: Concept::Road, .. }) {
            return None;
        }
        if how {
            self.eat("going");
        } else if !matches!(self.t(0), "finished" | "done" | "built" | "complete" | "completed" | "ready") {
            return None;
        } else {
            self.i += 1;
        }
        if !self.end() {
            return None;
        }
        self.note(&np);
        let mut c = Content::new(Concept::Build);
        c.patient = Arg::Asked;
        c.thing = np.arg;
        say(Act::AskWh(Wh::What), c)
    }

    fn wh_question(&mut self) -> Option<Utterance> {
        let w0 = self.t(0).to_string();
        self.i += 1;
        if (w0 == "what" || w0 == "how") && self.t(0) == "about" {
            self.i += 1;
            return self.follow_up_about();
        }
        let wh = match w0.as_str() {
            "who" => Wh::Who,
            "what" => Wh::What,
            "whose" => Wh::Whose,
            "where" => Wh::Where,
            "when" => Wh::When,
            "why" => Wh::Why,
            "how" if self.eat("much") => Wh::HowMuch,
            "how" if self.eat("many") => Wh::HowMany,
            _ => {
                self.i -= 1;
                self.unsupported_here();
                return None;
            }
        };
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        // bare: "Why?", "Where?", "How much?"
        if self.end() {
            let last = self.cx.last.as_ref().and_then(|u| u.content.clone());
            self.low += 35;
            let content = match (wh, last) {
                (Wh::HowMuch, l) => {
                    let mut k = Content::new(Concept::Cost);
                    if let Some(l) = l {
                        k.thing = l.thing;
                        k.qty = l.qty;
                    }
                    Some(k)
                }
                (_, l) => l,
            };
            return Some(Utterance { act: Act::AskWh(wh), content, cue: None });
        }
        if wh == Wh::HowMuch && self.t(0) == "for" {
            self.i += 1;
            let np = self.np()?;
            self.note(&np);
            c.pred = Concept::Cost;
            c.thing = np.arg;
            c.qty = np.qty;
            c.owner = np.owner.unwrap_or(Arg::None);
            return say(Act::AskWh(wh), c);
        }
        // the noun a wh-word carries
        let mut carried = false;
        if (matches!(wh, Wh::Whose | Wh::HowMany) || (wh == Wh::HowMuch && !self.is_be(0))) && self.nominal(0) {
            if let Some(np) = self.np() {
                carried = true;
                c.thing = np.arg;
                if wh == Wh::Whose {
                    c.owner = Arg::Asked;
                }
            }
        }
        let ask = Act::AskWh(wh);
        if self.is_be(0) {
            self.i += 1;
            m.be = true;
            while self.t(0) == "not" {
                c.neg = true;
                self.i += 1;
            }
            let mut who_name = false;
            c.pred = Concept::Be;
            if wh == Wh::Whose {
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
                if matches!(self.t(0), "this" | "that" | "it") && !self.nominal(1) {
                    self.i += 1;
                }
            } else if wh == Wh::HowMuch {
                c.pred = Concept::Cost;
                if let Some(np) = self.np() {
                    self.note(&np);
                    c.thing = np.arg;
                    c.qty = np.qty;
                    if let Some(o) = np.owner {
                        c.owner = o;
                    }
                }
            } else if !carried && self.np_start(0) {
                let np = self.np()?;
                who_name = wh == Wh::Who && is_person_arg(&np.arg) && !matches!(np.arg, Arg::Name(_));
                self.set_subject(&mut c, np);
                match wh {
                    Wh::Who | Wh::What => c.thing = Arg::Asked,
                    Wh::Where => c.place = Arg::Asked,
                    _ => {}
                }
            } else if wh == Wh::HowMany {
                if self.t(0) == "there" {
                    self.i += 1;
                }
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
            } else {
                c.agent = Arg::Asked;
            }
            if !self.args(&mut c, &m) {
                return None;
            }
            if who_name {
                c.pred = Concept::Name;
                c.owner = std::mem::replace(&mut c.agent, Arg::None);
            }
            finalize(&mut c);
            return say(ask, c);
        }
        let aux = self.t(0).to_string();
        if matches!(aux.as_str(), "do" | "does" | "did") || modal_of(&aux).is_some() {
            let k = if self.t(1) == "not" { 2 } else { 1 };
            let modal = modal_of(&aux);
            let inversion = self.w.get(self.i + k).is_some_and(|n| {
                self.np_start(k)
                    && !(modal.is_some()
                        && n.vb.is_some()
                        && !n.fw
                        && !n.name
                        && n.num.is_none()
                        && !DETS.contains(&n.t.as_str()))
            });
            self.i += 1;
            m.modal = modal;
            if !inversion {
                c.agent = Arg::Asked;
                if !self.after_aux(&mut c, &mut m) {
                    self.unsupported_here();
                    return None;
                }
                if !self.args(&mut c, &m) {
                    return None;
                }
                finalize(&mut c);
                return say(ask, c);
            }
            while self.t(0) == "not" {
                c.neg = true;
                self.i += 1;
            }
            let subj = self.np()?;
            let subj_arg = subj.arg.clone();
            self.set_subject(&mut c, subj);
            if !self.after_aux(&mut c, &mut m) {
                self.unsupported_here();
                return None;
            }
            match wh {
                Wh::What => c.thing = Arg::Asked,
                Wh::Who => c.patient = Arg::Asked,
                Wh::Where => c.place = Arg::Asked,
                _ => {}
            }
            if !self.args(&mut c, &m) {
                return None;
            }
            if wh == Wh::Why && aux == "do" && c.neg && subj_arg == Arg::Third(4) {
                c.neg = false;
                finalize(&mut c);
                return say(Act::Propose, c);
            }
            finalize(&mut c);
            return say(ask, c);
        }
        // subject gap with a plain verb: "Who told you that?"
        if self.w.get(self.i).is_some_and(|w| w.vb.is_some()) {
            c.agent = Arg::Asked;
            if !self.after_aux(&mut c, &mut m) {
                self.unsupported_here();
                return None;
            }
            if !self.args(&mut c, &m) {
                return None;
            }
            finalize(&mut c);
            return say(ask, c);
        }
        self.unsupported_here();
        None
    }

    fn inverted(&mut self) -> Option<Utterance> {
        let aux = self.t(0).to_string();
        self.i += 1;
        let mut c = Content::new(Concept::Be);
        let mut m = Meta { modal: modal_of(&aux), be: BE.contains(&aux.as_str()), ..Meta::default() };
        while self.t(0) == "not" {
            c.neg = true;
            self.i += 1;
        }
        let subj_arg;
        if m.be && self.t(0) == "there" {
            self.i += 1;
            let np = self.np()?;
            subj_arg = np.arg.clone();
            self.set_subject(&mut c, np);
            c.pred = Concept::Be;
            while self.t(0) == "not" {
                c.neg = true;
                self.i += 1;
            }
        } else {
            let np = self.np()?;
            subj_arg = np.arg.clone();
            self.set_subject(&mut c, np);
            if m.modal == Some(Modal::Would) && subj_arg == Arg::Addressee && self.t(0) == "like" {
                self.i += 1;
                let np = self.np()?;
                self.note(&np);
                let mut o = Content::new(Concept::Give);
                o.agent = Arg::Speaker;
                o.patient = Arg::Addressee;
                o.thing = np.arg;
                o.qty = np.qty;
                o.coins = np.coins;
                if let Some(ow) = np.owner {
                    o.owner = ow;
                }
                if !self.args(&mut o, &m) {
                    return None;
                }
                return say(Act::Offer, o);
            }
            if !self.after_aux(&mut c, &mut m) {
                self.unsupported_here();
                return None;
            }
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        finalize(&mut c);
        if aux == "did" && c.frame.is_none() {
            c.frame = Some(Frame {
                tense: Some(crate::mcl::Tense::Past),
                aspect: None,
                modality: crate::mcl::Modality::None,
                act: None,
                message: None,
            });
        }
        let you = subj_arg == Arg::Addressee;
        // "Will you be tired?", "Will you see the river?", "Will you need help?": a state or an event that is not
        // done as a favour is a question of the future, not a request
        let favour_be = c.pred == Concept::Be && matches!(c.quality, Some(Quality::Ready | Quality::Good | Quality::Fine | Quality::Well | Quality::Sure | Quality::Right));
        let not_a_favour = matches!(c.pred, Concept::Need | Concept::See | Concept::Arrive | Concept::Know) || (c.pred == Concept::Be && !favour_be);
        let act = match m.modal {
            Some(Modal::Will) if you && aux != "shall" && not_a_favour => Act::AskIf,
            Some(Modal::Can | Modal::Would | Modal::Will) if you => {
                self.alt = Some(Utterance { act: Act::AskIf, content: Some(c.clone()), cue: None });
                Act::Request
            }
            Some(Modal::Can) if subj_arg == Arg::Speaker => Act::Request,
            Some(Modal::Will) if subj_arg == Arg::Speaker && aux == "shall" => Act::Offer,
            Some(Modal::Will | Modal::Should) if subj_arg == Arg::Third(4) => Act::Propose,
            _ => Act::AskIf,
        };
        say(act, c)
    }

    fn imperative(&mut self) -> Option<Utterance> {
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        c.agent = Arg::Addressee;
        if self.t(0) == "do" && self.t(1) == "not" {
            self.i += 1;
        }
        if !self.after_aux(&mut c, &mut m) {
            self.unsupported_here();
            return None;
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        finalize(&mut c);
        say(Act::Request, c)
    }

    /// A predicate adjective after "is": "good", "very ready".
    fn quality(&mut self, c: &mut Content) {
        let mut k = 0;
        while IGNORE.contains(&self.t(k)) || self.t(k) == "so" {
            k += 1;
        }
        let Some(q) = quality_of(self.t(k)) else { return };
        let after = self.t(k + 1);
        if self.i + k + 1 >= self.w.len() || matches!(after, "," | "and" | "but" | "now") {
            self.i += k + 1;
            c.quality = Some(q);
        }
    }

    fn warn_ahead(&self) -> bool {
        matches!(
            (self.t(0), self.t(1)),
            ("beware", _) | ("careful", _) | ("watch", "out") | ("be", "careful")
        )
    }

    /// "Watch out for the river.", "Beware of the boar.", "Be careful, the bridge is broken."
    fn warning(&mut self, end: char) -> Option<Utterance> {
        self.i += if matches!(self.t(0), "watch" | "be") { 2 } else { 1 };
        while self.t(0) == "," {
            self.i += 1;
        }
        if matches!(self.t(0), "of" | "for" | "with") {
            self.i += 1;
        }
        if self.end() {
            return Some(Utterance { act: Act::Warn, content: None, cue: None });
        }
        let save = self.i;
        if let Some(np) = self.np() {
            if self.end() {
                self.note(&np);
                let mut c = Content::new(Concept::Be);
                c.agent = np.arg;
                c.qty = np.qty;
                return say(Act::Warn, c);
            }
        }
        self.i = save;
        let (u, _) = self.content_sentence(end)?;
        let c = u.content?;
        say(Act::Warn, c)
    }

    /// "The baker said ...", "they said ...", "someone told me ...": the source
    /// of a report, with the words consumed up to the reported clause.
    fn report_source(&mut self) -> Option<Arg> {
        let k = (1..=4).find(|k| matches!(self.t(*k), "said" | "says" | "told"))?;
        let (save, was_ambiguous) = (self.i, self.ambiguous);
        let told = self.t(k) == "told";
        let ok = self.np().filter(|np| self.i == save + k && np.arg != Arg::Speaker && np.arg != Arg::Addressee);
        let Some(np) = ok else {
            self.i = save;
            self.ambiguous = was_ambiguous;
            return None;
        };
        self.i += 1;
        if told && !(self.eat("me") || self.eat("us") || self.eat("you")) {
            self.i = save;
            self.ambiguous = was_ambiguous;
            return None;
        }
        self.eat("that");
        while self.t(0) == "," {
            self.i += 1;
        }
        Some(np.arg)
    }

    fn decl(&mut self, end: char) -> Option<Utterance> {
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        // a leading time: "Tomorrow, I can bring wood" or "Tomorrow."
        let save = self.i;
        let mut lead = None;
        if let Some(t) = self.time() {
            while self.t(0) == "," {
                self.i += 1;
            }
            if self.end() {
                c.time = t;
                return self.finish_fragment(c, end);
            }
            lead = Some(t);
            if !self.np_start(0) {
                self.i = save;
                lead = None;
            }
        }
        let there = self.t(0) == "there" && self.is_be(1);
        let np = if there {
            self.i += 1;
            None
        } else {
            self.np()
        };
        let subj = np.as_ref().map_or(Arg::None, |n| n.arg.clone());
        let had_np = np.is_some();
        if let Some(np) = np.clone() {
            self.set_subject(&mut c, np);
        }
        let save = self.i;
        let has_verb = (there || had_np) && self.verb_phrase(&mut c, &mut m);
        if there && has_verb {
            c.pred = Concept::Be;
            if !self.args(&mut c, &m) {
                return None;
            }
            if c.thing != Arg::None && c.agent == Arg::None {
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
            }
            finalize(&mut c);
            return say(Act::Assert, c);
        }
        if has_verb && c.pred == Concept::Be && m.be && !there {
            self.quality(&mut c);
        }
        if !has_verb {
            // "No, I won't." / "I can't.": a refusal with nothing refused
            if subj == Arg::Speaker
                && c.neg
                && matches!(m.modal, Some(Modal::Will | Modal::Can))
                && self.end()
                && m.nots == 1
            {
                return Some(Utterance { act: Act::Refuse, content: None, cue: None });
            }
            self.i = save;
            return self.fragment(np, end);
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        // "I'd like two loaves.", "I would like a loaf.": the polite want of the thing, as "I want" says it (never a liking)
        if subj == Arg::Speaker && c.pred == Concept::Like && m.modal == Some(Modal::Would) && !c.neg {
            c.pred = Concept::Want;
        }
        if subj == Arg::Speaker && c.pred == Concept::Want && c.neg && m.comp {
            // "I don't want to sell it": the inner verb is what is refused
            if let Arg::Thing { concept, .. } = c.thing {
                c.pred = concept;
                c.thing = Arg::None;
                if c.patient != Arg::None && !is_person_arg(&c.patient) {
                    c.thing = std::mem::replace(&mut c.patient, Arg::None);
                }
                m.refuse = true;
                c.neg = false;
            }
        }
        let refusing = subj == Arg::Speaker
            && (m.refuse
                || c.neg && m.modal == Some(Modal::Will)
                || c.neg && m.modal == Some(Modal::Can)
                || c.neg && m.going);
        if refusing && (m.nots > 1 || m.refuse && c.neg) {
            self.unsupported_here();
            return None;
        }
        if c.time == Time::None {
            if let Some(t) = lead {
                c.time = t;
            }
        }
        finalize(&mut c);
        let future = matches!(c.time, Time::Tomorrow | Time::Later | Time::Day(_));
        let act = if refusing {
            c.neg = false;
            Act::Refuse
        } else if subj == Arg::Speaker && !m.promise && m.modal == Some(Modal::Will) && !c.neg && !future && c.pred == Concept::Sell
            && (c.patient != Arg::None || c.coins.is_some()) {
            // "I will sell you two loaves for six coins": an offer, not a promise
            Act::Offer
        } else if subj == Arg::Speaker && !m.promise && m.modal == Some(Modal::Will) && c.pred == Concept::Buy {
            // Stating a future purchase alone creates no obligation to the listener.
            if c.time == Time::None { c.time = Time::Later; }
            Act::Assert
        } else if subj == Arg::Speaker && (m.promise || m.modal == Some(Modal::Will)) {
            Act::Promise
        } else if subj == Arg::Speaker && m.modal == Some(Modal::Can) {
            if !c.neg && future {
                Act::Promise
            } else {
                Act::Offer
            }
        } else if subj == Arg::Speaker && m.modal.is_none() && !c.neg && matches!(c.pred, Concept::Sell | Concept::Lend) {
            Act::Offer
        } else if subj == Arg::Third(4) && matches!(m.modal, Some(Modal::Can | Modal::Should | Modal::Would)) {
            Act::Propose
        } else if end == '?' {
            Act::AskIf
        } else {
            Act::Assert
        };
        if m.going && c.time == Time::None && act != Act::Refuse {
            c.time = Time::Later;
        }
        say(act, c)
    }

    /// A line without a verb: a price, an answer, a bare question.
    fn fragment(&mut self, np: Option<Np>, end: char) -> Option<Utterance> {
        let mut c = Content::new(Concept::Be);
        let m = Meta::default();
        if let Some(np) = np {
            self.note(&np);
            if let Some(n) = np.coins {
                c.coins = Some(n);
            }
            c.qty = np.qty;
            if let Some(o) = np.owner {
                c.owner = o;
            }
            c.thing = np.arg;
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        self.finish_fragment(c, end)
    }

    fn finish_fragment(&mut self, c: Content, end: char) -> Option<Utterance> {
        if let Some(u) = self.answer_fragment(&c) {
            return Some(u);
        }
        if c.coins.is_some() && matches!(c.thing, Arg::Thing { .. }) {
            let mut o = Content::new(Concept::Sell);
            o.agent = Arg::Speaker;
            o.thing = c.thing;
            o.qty = c.qty;
            o.owner = c.owner;
            o.coins = c.coins;
            o.time = c.time;
            return say(Act::Offer, o);
        }
        if end == '?' && matches!(c.thing, Arg::Thing { .. }) {
            let mut q = Content::new(Concept::Have);
            q.agent = Arg::Addressee;
            q.thing = c.thing;
            q.qty = c.qty;
            q.owner = c.owner;
            self.low += 40;
            return say(Act::AskIf, q);
        }
        self.nothing = true;
        if let (Some(a), Some(b)) = (self.w.first(), self.w.last()) {
            if self.unsup.is_none() {
                self.unsup = Some((a.s, b.e));
            }
        }
        None
    }

    fn is_imperative(&self) -> bool {
        if self.t(0) == "do" && self.t(1) == "not" {
            return true;
        }
        let Some(w) = self.w.get(self.i) else { return false };
        let Some((_, f)) = w.vb else { return false };
        if f != Form::Base || w.fw {
            return false;
        }
        let next_verb = self.w.get(self.i + 1).is_some_and(|x| x.vb.is_some_and(|(_, f)| f != Form::Base) && x.nn.is_none());
        let aux_next = self.is_be(1) || modal_of(self.t(1)).is_some() || matches!(self.t(1), "do" | "does" | "did");
        !(w.nn.is_some() && (aux_next || next_verb))
    }

    /// One sentence with its certainty.
    fn content_sentence(&mut self, end: char) -> Option<Sent> {
        let mut cert = Certainty::Sure;
        if self.eat_seq(&["i", "think"]) || self.eat_seq(&["i", "believe"]) {
            cert = Certainty::Think;
            self.eat("that");
        } else if self.eat_seq(&["i", "heard"]) || self.eat_seq(&["they", "say"]) {
            cert = Certainty::Heard;
            self.eat("that");
        } else if self.eat_seq(&["i", "guess"]) {
            cert = Certainty::Guess;
            self.eat("that");
        } else if matches!(self.t(0), "maybe" | "perhaps" | "possibly" | "probably") {
            self.i += 1;
            cert = Certainty::Guess;
        } else if self.eat_seq(&["i", "do", "not", "know"]) {
            if self.eat("if") || self.eat("whether") {
                let (u, _) = self.content_sentence('.')?;
                u.content.as_ref()?;
                return Some((u, Certainty::DontKnow));
            }
            return Some((Utterance { act: Act::Assert, content: None, cue: None }, Certainty::DontKnow));
        } else if self.eat_seq(&["i", "have", "no", "idea"])
            || self.eat_seq(&["no", "idea"])
            || self.eat_seq(&["i", "am", "not", "sure"])
            || self.eat_seq(&["not", "sure"])
        {
            return Some((Utterance { act: Act::Assert, content: None, cue: None }, Certainty::DontKnow));
        }
        while self.t(0) == "," {
            self.i += 1;
        }
        if cert != Certainty::Sure && self.end() {
            return None;
        }
        if cert == Certainty::Sure {
            if let Some(source) = self.report_source() {
                if self.end() {
                    return None;
                }
                let (mut u, _) = self.content_sentence(end)?;
                if let Some(c) = u.content.as_mut() {
                    c.source = source;
                }
                return Some((u, Certainty::Heard));
            }
        }
        self.have_no();
        let first = self.t(0).to_string();
        let u = match first.as_str() {
            "which" if self.t(1) == "one" && self.w.len() == self.i + 5 && self.t(2) == "do" && self.t(3) == "you" && self.t(4) == "mean" => {
                self.i += 5;
                let mut c = Content::new(Concept::Be);
                c.thing = Arg::Asked;
                say(Act::Clarify, c)
            }
            "what" if matches!(self.t(1), "a" | "an") && quality_of(self.t(2)).is_some() && self.nominal(3) && self.w.len() == self.i + 4 => {
                let q = quality_of(self.t(2));
                self.i += 3;
                let np = self.np()?;
                let mut c = Content::new(Concept::Be);
                c.agent = np.arg;
                if let Arg::Thing { det, .. } = &mut c.agent {
                    *det = Det::The;
                }
                c.quality = q;
                say(Act::Exclaim, c)
            }
            _ if self.too_dear_ahead() => self.too_dear(),
            "beware" | "careful" | "watch" | "be" if self.warn_ahead() => self.warning(end),
            "because" => {
                self.i += 1;
                let inner = self.clause_decl()?;
                let mut k = Content::new(Concept::Be);
                k.reason = Some(Box::new(inner));
                say(Act::Assert, k)
            }
            "let" if self.t(1) == "us" || self.t(1) == "me" => {
                let us = self.t(1) == "us";
                self.i += 2;
                let mut c = Content::new(Concept::Be);
                let mut m = Meta::default();
                c.agent = if us { Arg::Third(4) } else { Arg::Speaker };
                if !self.after_aux(&mut c, &mut m) || !self.args(&mut c, &m) {
                    self.unsupported_here();
                    return None;
                }
                finalize(&mut c);
                say(if us { Act::Propose } else { Act::Request }, c)
            }
            "call" if self.t(1) == "me" => {
                self.i += 2;
                let np = self.np()?;
                let mut c = Content::new(Concept::Name);
                c.owner = Arg::Speaker;
                c.thing = np.arg;
                say(Act::Assert, c)
            }
            "do" if self.t(1) == "you" && self.t(2) == "mean" => {
                self.i += 3;
                let np = self.np()?;
                let mut c = Content::new(Concept::Be);
                c.thing = np.arg;
                c.qty = np.qty;
                say(Act::Clarify, c)
            }
            "i" if self.t(1) == "mean" => {
                self.i += 2;
                let np = self.np()?;
                let mut c = Content::new(Concept::Be);
                c.thing = np.arg;
                c.qty = np.qty;
                say(Act::Clarify, c)
            }
            "how" | "is" | "are" if self.status_question_ahead() => self.status_question(),
            "who" | "what" | "whose" | "where" | "when" | "why" | "how" => self.wh_question(),
            "do" | "does" | "did" if self.np_start(if self.t(1) == "not" { 2 } else { 1 }) => self.inverted(),
            "can" | "could" | "will" | "would" | "shall" | "should" | "may" | "might" | "must" => self.inverted(),
            _ if self.is_be(0) => self.inverted(),
            _ if self.is_imperative() => self.imperative(),
            _ => self.decl(end),
        };
        u.map(|u| (u, cert))
    }

    /// Whether the last of several words is who the sentence is said to ("mate") and no part of it: one of a few words, or
    /// with the switch `peel` on one of the list of addresses (peel.rs), where it can be one.
    fn addressed(&self) -> bool {
        let n = self.w.len();
        let (word, before) = (self.w[n - 1].t.as_str(), self.w[n - 2].t.as_str());
        if super::peel::peel_enabled() {
            super::peel::addresses(word, before, before == ",")
        } else {
            matches!(word, "mate" | "pal" | "buddy" | "mister" | "sir" | "madam" | "lad")
        }
    }

    /// Social acts and prefixes, then the content.
    fn sentence(&mut self, end: char) -> Option<Sent> {
        // vocatives
        if self.w.len() > 1 && self.w[0].name && self.w[1].t == "," {
            self.w.drain(0..2);
        }
        let n = self.w.len();
        if n > 1 && self.w[n - 1].name && self.w[n - 2].t == "," {
            self.w.truncate(n - 2);
        }
        // a vocative of address ("mate") and a thanks tacked on after a comma are dropped:
        // "I'm fine, thanks." is a statement about oneself
        while self.w.len() > 1 && self.addressed() {
            self.w.pop();
            if self.w.last().is_some_and(|w| w.t == ",") {
                self.w.pop();
            }
        }
        loop {
            let n = self.w.len();
            if n > 2 && self.w[n - 1].t == "then" {
                self.w.pop();
                if self.w.last().is_some_and(|w| w.t == ",") {
                    self.w.pop();
                }
            } else if n > 2 && self.w[n - 2].t == "," && self.w[n - 1].t == "thanks" {
                self.w.truncate(n - 2);
            } else if n > 3 && self.w[n - 3].t == "," && self.w[n - 2].t == "thank" && self.w[n - 1].t == "you" {
                self.w.truncate(n - 3);
            } else {
                break;
            }
        }
        let mut prefix: Option<Act> = None;
        for _ in 0..6 {
            let words: Vec<String> = self.w[self.i..].iter().filter(|w| w.t != ",").map(|w| w.t.clone()).collect();
            if words.is_empty() {
                break;
            }
            let refs: Vec<&str> = words.iter().map(String::as_str).collect();
            if let Some(content) = see_you(&refs) {
                return Some((Utterance { act: Act::Farewell, content: Some(content), cue: None }, Certainty::Sure));
            }
            if let Some(u) = social(&refs, end) {
                return Some((u, Certainty::Sure));
            }
            let (n, act) = match (refs[0], refs.get(1).copied().unwrap_or("")) {
                ("hello" | "hi" | "hey" | "greetings", "there" | "everyone") => (2, Some(Act::Greet)),
                ("hello" | "hi" | "hey" | "greetings", _) => (1, Some(Act::Greet)),
                ("good", "morning" | "day" | "evening" | "afternoon") => (2, Some(Act::Greet)),
                ("thanks", _) => (1, Some(Act::Thank)),
                ("thank", "you") => (2, Some(Act::Thank)),
                ("sorry", _) => (1, Some(Act::Apologize)),
                ("excuse" | "pardon", "me") => (2, Some(Act::Apologize)),
                ("yes" | "yeah" | "ok" | "okay" | "sure" | "certainly" | "agreed" | "alright" | "gladly", _) => {
                    (1, Some(Act::Accept))
                }
                ("of", "course") | ("all", "right") => (2, Some(Act::Accept)),
                ("no" | "nope", _) => (1, Some(Act::Refuse)),
                ("oh" | "wow" | "ah", _) => (1, Some(Act::Exclaim)),
                ("well" | "please", _) => (1, None),
                ("and" | "so", _) if refs.len() > 1 => (1, None),
                ("just", "so") if refs.get(2) == Some(&"you") && refs.get(3) == Some(&"know") => (4, None),
                ("say", _) if self.w.get(self.i + 1).is_some_and(|w| w.t == ",") => (1, None),
                _ => break,
            };
            let mut left = n;
            while left > 0 {
                if self.w[self.i].t != "," {
                    left -= 1;
                }
                self.i += 1;
            }
            while self.t(0) == "," {
                self.i += 1;
            }
            if prefix.is_none() {
                prefix = act;
            }
            if self.end() {
                break;
            }
        }
        if self.end() {
            return prefix.map(|a| (Utterance { act: a, content: None, cue: None }, Certainty::Sure));
        }
        let start = self.i;
        match self.content_sentence(end) {
            Some((mut u, cert)) => {
                if prefix == Some(Act::Exclaim) && u.act == Act::Assert {
                    u.act = Act::Exclaim;
                }
                if prefix == Some(Act::Accept)
                    && (u.act == Act::Promise || (u.act == Act::Assert && u.content.as_ref().is_some_and(|c|
                        c.pred == Concept::Buy && !c.neg && c.time == Time::Later)))
                    && u.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker && matches!(c.pred, Concept::Buy | Concept::Take | Concept::Pay))
                {
                    // "Yes, I will buy it.": an acceptance, not a promise
                    u = Utterance { act: Act::Accept, content: None, cue: None };
                }
                Some((u, cert))
            }
            None => {
                // "No, im asking if you want to buy.": a yes or a no in front of a whole clause that could not be read
                // is not a bare answer; the clause stays unsupported and the line has no reading of this reader.
                let rest: Vec<&W> = self.w.get(start..).unwrap_or(&[]).iter().filter(|w| w.t != ",").collect();
                if matches!(prefix, Some(Act::Accept | Act::Refuse)) && rest.len() >= 3 && rest.iter().any(|w| w.vb.is_some()) {
                    if self.unsup.is_none() {
                        if let (Some(a), Some(b)) = (rest.first(), rest.last()) {
                            self.unsup = Some((a.s, b.e));
                        }
                    }
                    return None;
                }
                if self.nothing && prefix.is_some() {
                    self.unsup = None;
                }
                prefix.map(|a| (Utterance { act: a, content: None, cue: None }, Certainty::Sure))
            }
        }
    }
}

/// Whether a concept is one of the seven days of the week.
pub(super) fn is_weekday(c: Concept) -> bool {
    matches!(c, Concept::Monday | Concept::Tuesday | Concept::Wednesday | Concept::Thursday | Concept::Friday | Concept::Saturday | Concept::Sunday)
}

fn see_you(words: &[&str]) -> Option<Content> {
    if words.len() == 3 && words[0] == "see" && words[1] == "you" {
        let t = match words[2] {
            "tomorrow" => Time::Tomorrow,
            "later" | "soon" => Time::Later,
            "today" => Time::Today,
            _ => return None,
        };
        let mut c = Content::new(Concept::See);
        c.agent = Arg::Speaker;
        c.patient = Arg::Addressee;
        c.time = t;
        return Some(c);
    }
    None
}

/// A social utterance with no content.
fn bare(act: Act) -> Utterance {
    Utterance { act, content: None, cue: None }
}

fn with(act: Act, c: Content) -> Utterance {
    Utterance { act, content: Some(c), cue: None }
}

/// "How are you?": a question about the state of the addressee. The convention
/// is `AskWh(What)` over `Be`, agent the addressee, quality `Fine`.
pub(super) fn wellbeing() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Addressee;
    c.quality = Some(Quality::Fine);
    c
}

/// "How is it going?": `AskWh(What)` over `Go`, agent "it".
pub(super) fn going() -> Content {
    let mut c = Content::new(Concept::Go);
    c.agent = Arg::Third(2);
    c
}

/// "Nice to meet you": a `Greet` over `Meet` (speaker meets addressee).
pub(super) fn meeting() -> Content {
    let mut c = Content::new(Concept::Meet);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c
}

/// "Long time no see", "good to see you": a `Greet` over `See`.
pub(super) fn seeing() -> Content {
    let mut c = Content::new(Concept::See);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c
}

/// "You're welcome", "no problem", "happy to help": an `Exclaim` over `HelpV` (speaker helps addressee).
pub(super) fn welcome() -> Content {
    let mut c = Content::new(Concept::HelpV);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c
}

/// "Never mind", "no harm done", "it's fine": an `Exclaim` over `Be`, agent "it", quality `Fine`.
pub(super) fn reassurance() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.quality = Some(Quality::Fine);
    c
}

/// "I am sorry to hear that", "that is too bad": an `Exclaim` over `Be`, agent "it", quality `Bad`.
pub(super) fn pity() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.quality = Some(Quality::Bad);
    c
}

/// "I am glad", "that is good": an `Exclaim` over `Be`, agent "it", quality `Good`.
pub(super) fn gladness() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.quality = Some(Quality::Good);
    c
}

/// "I see": an `Exclaim` over `See`, the speaker seeing "it".
pub(super) fn understanding() -> Content {
    let mut c = Content::new(Concept::See);
    c.agent = Arg::Speaker;
    c.thing = Arg::Third(2);
    c
}

/// "Are you sure?": `AskIf` over `Be`, agent the addressee, quality `Sure`.
pub(super) fn sure_question() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Addressee;
    c.quality = Some(Quality::Sure);
    c
}

/// "Say that again": a `Clarify` or a `Request` over `Say`, agent the addressee, "it" the thing.
fn repeat_it() -> Content {
    let mut c = Content::new(Concept::Say);
    c.agent = Arg::Addressee;
    c.thing = Arg::Third(2);
    c
}

const APOLOGY_HEADS: [&[&str]; 9] = [
    &["i", "am", "so", "sorry"],
    &["i", "am", "very", "sorry"],
    &["i", "am", "sorry"],
    &["my", "apologies"],
    &["please", "forgive", "me"],
    &["forgive", "me"],
    &["apologies"],
    &["sorry"],
    &["excuse", "me"],
];

/// A line that is only a social act (or a social act with a short tail), as a reading.
fn social(words: &[&str], end: char) -> Option<Utterance> {
    let line = words.join(" ");
    let question = end == '?';
    // an apology followed by a clause: "Sorry, I didn't catch that." asks to hear it again
    for head in APOLOGY_HEADS {
        let rest = words.get(head.len()..).unwrap_or(&[]);
        let about_me = matches!(rest, ["i", "did", "not", ..] | ["i", "was" | "forgot" | "am" | "should" | "could" | "made" | "broke", ..]);
        if words.len() > head.len() && words[..head.len()] == *head && about_me {
            let heard = rest.len() >= 4
                && rest[1] == "did"
                && rest[2] == "not"
                && matches!(rest[3], "catch" | "hear" | "understand" | "get" | "follow");
            return Some(bare(if heard { Act::Clarify } else { Act::Apologize }));
        }
    }
    // thanks that refuse: "Thanks, but I'm fine."
    if matches!(words.first(), Some(&"thanks")) && words.get(1) == Some(&"but") && words.len() > 2 {
        return Some(bare(Act::Refuse));
    }
    if (words.starts_with(&["thanks", "for"]) || words.starts_with(&["thank", "you", "for"])) && words.len() > 3 {
        return Some(bare(Act::Thank));
    }
    if words.starts_with(&["welcome", "to"]) && words.len() <= 5 {
        return Some(bare(Act::Greet));
    }
    // "could you repeat that", "can you say that again, please"
    if matches!(words.first(), Some(&("could" | "can" | "would" | "will"))) && words.get(1) == Some(&"you") {
        let rest: Vec<&str> = words[2..].iter().copied().filter(|w| *w != "please").collect();
        if matches!(rest.as_slice(), ["repeat", "that" | "it"] | ["say", "that" | "it", "again"] | ["say", "again"] | ["repeat"]) {
            return Some(with(Act::Request, repeat_it()));
        }
    }
    let go_on = matches!(line.as_str(), "go on" | "carry on" | "keep going" | "tell me more" | "continue" | "go ahead");
    if go_on {
        let mut c = Content::new(Concept::Say);
        c.agent = Arg::Addressee;
        return Some(with(Act::Request, c));
    }
    for head in [&["nice", "to", "meet", "you"][..], &["pleased", "to", "meet", "you"], &["good", "to", "meet", "you"], &["glad", "to", "meet", "you"]] {
        if words.len() > head.len() && words.starts_with(head) && matches!(words[head.len()], "i" | "my") {
            return Some(with(Act::Greet, meeting()));
        }
    }
    if matches!(line.as_str(), "that is good to hear" | "good to hear" | "glad to hear it" | "that is good news" | "that is great to hear" | "i am glad to hear that" | "glad to hear that") {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Third(2);
        c.quality = Some(Quality::Good);
        return Some(with(Act::Exclaim, c));
    }
    Some(match line.as_str() {
        "nice to meet you" | "pleased to meet you" | "good to meet you" | "glad to meet you" | "nice meeting you"
        | "pleased to meet you too" | "nice to meet you too" | "it is nice to meet you" | "it is a pleasure"
        | "a pleasure to meet you" | "pleasure to meet you" => with(Act::Greet, meeting()),
        "long time no see" | "good to see you" | "nice to see you" | "good to see you again" | "nice to see you again"
        | "it is good to see you" => with(Act::Greet, seeing()),
        "how are you" | "how are you doing" | "how are you doing today" | "how are you today" | "how do you do"
        | "how have you been" | "how is your day" | "how is your day going" | "how are you feeling"
        | "and you" | "and how are you" | "what about you" | "how about you" | "how are you doing this morning" => {
            with(Act::AskWh(Wh::What), wellbeing())
        }
        "how is it going" | "how is it going today" | "how are things" | "how is life" | "how is everything"
        | "how is everything going" | "how are things going" | "what is up" | "what is new" | "what is going on"
        | "how is business" => with(Act::AskWh(Wh::What), going()),
        "how come" => bare(Act::AskWh(Wh::Why)),
        "really" | "is that so" | "is that right" | "is that true" | "oh really" | "seriously" | "are you serious"
        | "you do not say" | "truly" => bare(Act::AskIf),
        "are you sure" | "are you certain" | "are you quite sure" | "are you really sure" => {
            with(Act::AskIf, sure_question())
        }
        "no problem" | "not at all" | "you are welcome" | "you are very welcome" | "happy to help" | "glad to help"
        | "my pleasure" | "with pleasure" | "any time" | "no worries" | "anytime" | "do not mention it"
        | "it was nothing" | "pleased to help" | "glad i could help" => with(Act::Exclaim, welcome()),
        "never mind" | "forget it" | "it does not matter" | "no harm done" | "it is fine" | "that is fine"
        | "it is all right" | "that is all right" | "it is okay" | "that is okay" | "it is nothing"
        | "do not worry about it" | "do not worry" | "it is alright" | "that is alright" => {
            with(Act::Exclaim, reassurance())
        }
        "i am sorry to hear that" | "i am sorry to hear it" | "i am so sorry to hear that" | "i am very sorry to hear that" | "that is too bad" | "what a shame" | "that is a pity" | "too bad" => {
            with(Act::Exclaim, pity())
        }
        "i am glad" | "i am so glad" | "i am very glad" | "i am glad to hear that" => {
            with(Act::Exclaim, gladness())
        }
        "i see" | "oh i see" => with(Act::Exclaim, understanding()),
        "congratulations" | "good luck" | "well done" | "cheers" | "bless you" | "well met" | "hooray" | "bravo"
        | "nice one" | "good for you" | "all the best" | "best of luck" => bare(Act::Exclaim),
        "maybe later" | "maybe another time" | "not now" | "another time" | "perhaps later" | "some other time" => {
            bare(Act::Propose)
        }
        "hello" | "hi" | "hey" | "greetings" | "good morning" | "good day" | "good evening" | "good afternoon"
        | "hello there" | "hi there" | "hey there" | "welcome" | "hello everyone" | "hi everyone" | "morning"
        | "afternoon" | "evening" | "howdy" | "yo" | "hiya" | "well hello" | "well hello there" => bare(Act::Greet),
        "bye" | "goodbye" | "good bye" | "farewell" | "see you" | "see you later" | "see you soon" | "see you tomorrow"
        | "good night" | "goodnight" | "take care" | "bye bye" | "bye for now" | "bye now" | "have a good day"
        | "have a nice day" | "have a good one" | "have a good evening" | "have a good night" | "safe travels"
        | "safe journey" | "see you around" | "so long" | "until next time" | "until later" | "later" | "cheerio"
        | "fare well" | "have a safe trip" | "take it easy" => bare(Act::Farewell),
        "thanks" | "thank you" | "thanks a lot" | "thank you very much" | "thank you so much" | "thanks so much"
        | "many thanks" | "thanks very much" | "i really appreciate it" | "i appreciate it" | "much appreciated"
        | "thank you kindly" | "i am grateful" | "i am very grateful" | "thanks again" | "thank you again"
        | "thanks a million" | "i appreciate that" | "i really appreciate that" => bare(Act::Thank),
        "sorry" | "pardon" | "pardon me" | "what" | "excuse me" if question => bare(Act::Clarify),
        "sorry" | "i am sorry" | "i am very sorry" | "i am so sorry" | "excuse me" | "pardon me" | "my apologies"
        | "i apologize" | "i apologise" | "sorry about that" | "i am sorry about that" | "i am sorry for that"
        | "sorry for that" | "please forgive me" | "forgive me" | "apologies" | "oops" | "my bad" | "my fault"
        | "i am so sorry about that" | "sorry about this" | "i am sorry about this" | "sorry for the trouble" => {
            bare(Act::Apologize)
        }
        "yes" | "ok" | "okay" | "sure" | "of course" | "certainly" | "agreed" | "deal" | "all right" | "alright"
        | "gladly" | "yes please" | "yes of course" | "yes sure" | "i accept" | "fine" | "yes gladly" | "sure thing"
        | "done" | "here you are" | "right" | "exactly" | "indeed" | "definitely" | "absolutely" | "i agree"
        | "that is right" | "that is true" | "true" | "quite so" | "good idea" | "sounds good" | "why not"
        | "very well" | "all right then" | "okay then" | "sure why not" | "by all means" | "naturally"
        | "that sounds good" | "that works" => bare(Act::Accept),
        "no" | "nope" | "no thanks" | "no thank you" | "i refuse" | "never" | "no way" | "certainly not"
        | "of course not" | "not really" | "i do not think so" | "absolutely not" => bare(Act::Refuse),
        "what do you mean" | "i do not understand" | "say that again" | "say again" | "what was that"
        | "which one" | "which" | "what" | "huh" | "pardon" | "come again" | "again" | "i do not get it"
        | "i beg your pardon" | "could you say that again" | "say it again"
        | "i did not catch that" | "i did not hear that" | "what was that again" | "can you say that again"
        | "repeat that" | "please repeat that" | "say that again please" | "sorry what" => bare(Act::Clarify),
        "oh" | "wow" | "ah" | "oh no" | "oh dear" | "goodness" | "my goodness" | "oh my" | "hmm" | "uh oh" => {
            bare(Act::Exclaim)
        }
        _ => return None,
    })
}

/// Normalisations shared by every clause.
fn finalize(c: &mut Content) {
    if c.pred == Concept::Cost && c.thing == Arg::None && c.agent != Arg::None {
        c.thing = std::mem::replace(&mut c.agent, Arg::None);
    }
    if c.pred == Concept::Be && c.coins.is_some() && c.thing == Arg::None {
        c.pred = Concept::Cost;
        c.thing = std::mem::replace(&mut c.agent, Arg::None);
    }
    if c.pred == Concept::Be {
        if matches!(c.agent, Arg::Thing { concept: Concept::Name, .. }) {
            c.pred = Concept::Name;
            c.agent = Arg::None;
        } else if matches!(c.thing, Arg::Name(_)) && is_person_arg(&c.agent) {
            c.pred = Concept::Name;
            c.owner = std::mem::replace(&mut c.agent, Arg::None);
        }
    }
}

fn roles_missing(u: &Utterance, cx: &LanguageContext) -> Vec<Role> {
    let Some(c) = &u.content else { return Vec::new() };
    let mut out = Vec::new();
    // A noun answering "which one" fills a theme without asserting an actor.
    let item_answer = u.act == Act::Assert && c.pred == Concept::Be && matches!(c.thing, Arg::Thing { .. })
        && cx.last.as_ref().is_some_and(|last| last.act == Act::Clarify && last.content.as_ref()
            .is_some_and(|q| q.pred == Concept::Be && q.thing == Arg::Asked && q.agent == Arg::None));
    if !item_answer && !matches!(c.pred, Concept::Cost | Concept::Name) && c.agent == Arg::None && c.reason.is_none() && !(u.act == Act::Clarify && c.thing == Arg::Asked) && !(c.pred == Concept::Build && c.patient == Arg::Asked) {
        out.push(Role::Agent);
    }
    let needs_thing = matches!(
        c.pred,
        Concept::Want
            | Concept::Need
            | Concept::Have
            | Concept::Own
            | Concept::Give
            | Concept::Take
            | Concept::Steal
            | Concept::Bring
            | Concept::Borrow
            | Concept::Lend
            | Concept::Buy
            | Concept::Sell
            | Concept::Cost
            | Concept::Build
            | Concept::Cut
            | Concept::Make
            | Concept::Find
            | Concept::Eat
            | Concept::Pay
    );
    if needs_thing && c.thing == Arg::None && c.coins.is_none() {
        out.push(Role::Thing);
    }
    out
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
        let mut prev_unk = false;
        for w in &words {
            if w.unk {
                match (prev_unk, spans.last_mut()) {
                    (true, Some(last)) => last.1 = w.e,
                    _ => spans.push((w.s, w.e)),
                }
            }
            prev_unk = w.unk;
        }
        let mut p = P { cx, w: words, i: 0, ambiguous: false, unsup: None, nothing: false, low: 0, alt: None, attr: None };
        let res = p.sentence(end);
        let n_unknown = spans.len() as u32;
        unknown.extend(spans);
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
                Act::Greet | Act::Farewell | Act::Thank | Act::Apologize | Act::Accept | Act::Refuse | Act::Exclaim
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
