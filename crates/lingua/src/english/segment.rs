//! Clause boundaries (docs/lingua.md section 8.1, packet 5L2): a line cut into clauses, each with
//! its span, the word that links it, the clause it hangs on and its verb group.
//!
//! The reader is the composer run backwards. A clause is built around a finite verb group that
//! [`super::chunk::read_verb_group`] reads from the composer's own tables, with a subject read by
//! [`super::chunk::read_noun_group`]. What lies between two verb groups (the "gap") says how the
//! second clause hangs on the first: a coordinator (and, but, or, so), a subordinator (because, if,
//! unless, when, while, although, until, before, after, since, as far as, so that, and the like), a
//! complement ("that", "whether", "if", or a question word after a verb), a relative pronoun after a
//! noun, nothing at all (a zero "that": "tell her I'm here"; a zero relative: "the bread I bought";
//! a new clause after a comma). Two more links are read from the shape of the clause: a tag
//! question ("..., isn't it?") and an inversion ("Never have I seen such bread", "Not only am I
//! hungry", "Had I known").
//!
//! Where the words allow more than one split, [`segment`] returns every one of them, the most
//! likely first: a "that" after a noun is a relative clause or a "that" complement of the noun, an
//! "if" after a verb of asking is a complement or a condition, a "because" after two clauses hangs
//! on the nearer or on the main clause, an "and" joins the clause before it or one above it. No
//! reading is made up: a clause is only cut where it has a verb group the composer writes.
//!
//! Spans are in words, with the punctuation tokens left out ([`Segmentation::words`]). The span of
//! a clause covers its dependents too (a relative clause lies inside the span of the clause it is
//! on); [`Segmentation::own`] gives the words of a clause with its dependents taken out.
//!
//! Not wired into the reader yet: packet 5L4 (`english/read.rs`, the constructions) calls
//! [`segment`]. Until then nothing in the game reads a clause boundary.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

use super::chunk::{read_noun_group, read_verb_group, Form, VerbReading};
use super::irregular::UNCOUNTABLE;
use super::morph::{analyse, Cat, Features, VForm};
use super::plan::{Case, Det, NounHead, Number};

/// What a complement clause is introduced by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comp {
    /// "told me that you were": the word is "that".
    That,
    /// "whether" or "if" after a verb of asking or knowing: the word as written.
    Whether(&'static str),
    /// A question word after a verb ("know where the inn is") or opening a clause that is the
    /// subject of the next ("what I need is bread").
    Wh(&'static str),
    /// No word: "tell her I'm here", "I gather you've been running this place".
    Zero,
}

/// How a clause hangs on another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Link {
    /// The main clause of the line (a line cut off may have more than one).
    Root,
    /// and, but, or, so: on the clause it is joined to.
    Coordinate(&'static str),
    /// because, if, unless, when ...: the word (a phrase such as "as far as" is one word here).
    Subordinate(&'static str),
    /// A "that", "whether", question-word or zero complement.
    Complement(Comp),
    /// A relative clause; the word is "who", "which", "that", "whose", "where", "when", or "" for a
    /// zero relative ("the bread I bought").
    Relative(&'static str),
    /// A tag question: ", isn't it?".
    Tag,
    /// A clause set next to another with only a comma or a colon between them.
    Juxtaposed,
}

/// The form of a clause.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClauseForm {
    Statement,
    /// "Do you know ...": operator first, no question word.
    YesNo,
    /// A question word, as the line's main clause ("What is your best price", "Who sold you bread").
    Wh(&'static str),
    Command,
}

/// An inversion of subject and operator that is not a question.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Inversion {
    /// The operator comes first: a question.
    Question,
    /// After a fronted negative or restrictive word: "Never have I seen", "Not only am I".
    Fronted(&'static str),
    /// In place of "if": "Had I known the prices, I would ...".
    Conditional,
}

/// One clause of a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Segment {
    /// The words of the clause with its dependents, as indices into [`Segmentation::words`].
    pub span: Range<usize>,
    pub link: Link,
    /// The word of the link (the first word of a phrase such as "as far as"), if it has one.
    pub link_at: Option<usize>,
    /// The index (in [`Segmentation::segments`]) of the clause it hangs on; none for a main clause.
    pub parent: Option<usize>,
    /// The words of the verb group (for an inversion the subject lies inside this range).
    pub verb: Range<usize>,
    /// Every reading of the verb group.
    pub readings: Vec<VerbReading>,
    /// The words of the subject, when the clause has one of its own.
    pub subject: Option<Range<usize>>,
    pub form: ClauseForm,
    pub inversion: Option<Inversion>,
    /// The noun group a relative clause is on.
    pub antecedent: Option<Range<usize>>,
    /// A clause with no subject of its own after a coordinator: "I went and bought bread".
    pub elided_subject: bool,
    /// A complement before its verb that is the subject of the clause it hangs on: "What I need is
    /// bread".
    pub as_subject: bool,
}

/// One way to cut a line into clauses.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Segmentation {
    /// The words of the line, with no punctuation tokens.
    pub words: Vec<String>,
    /// The mark that ends the line: '.', '?' or '!'.
    pub mark: Option<char>,
    /// The clauses in the order of their first word, a clause before the ones inside it.
    pub segments: Vec<Segment>,
}

impl Segmentation {
    /// The words of a clause with the spans of its dependents taken out.
    pub fn own(&self, i: usize) -> Vec<&str> {
        let s = &self.segments[i];
        (s.span.start..s.span.end)
            .filter(|w| !self.segments.iter().enumerate().any(|(j, d)| j != i && d.parent == Some(i) && d.span.contains(w)))
            .map(|w| self.words[w].as_str())
            .collect()
    }

    /// The text of a span.
    pub fn text(&self, span: &Range<usize>) -> String {
        self.words[span.clone()].join(" ")
    }
}

// ---------------------------------------------------------------------------------------------
// The tables of words.

const COORDINATORS: [&str; 4] = ["and", "but", "or", "so"];

/// Subordinators, longest phrases first.
const SUBORDINATORS: [&[&str]; 25] = [
    &["as", "soon", "as"],
    &["as", "long", "as"],
    &["as", "far", "as"],
    &["so", "that"],
    &["even", "if"],
    &["even", "though"],
    &["in", "case"],
    &["now", "that"],
    &["as", "if"],
    &["as", "though"],
    &["because"],
    &["unless"],
    &["when"],
    &["while"],
    &["although"],
    &["though"],
    &["until"],
    &["till"],
    &["before"],
    &["after"],
    &["since"],
    &["once"],
    &["whereas"],
    &["whenever"],
    &["as"],
];

const WH_WORDS: [&str; 9] = ["what", "who", "whom", "whose", "which", "where", "when", "why", "how"];

/// Words an inverted clause may start with after a fronted word.
const FRONTED: [&str; 9] = ["never", "rarely", "seldom", "hardly", "scarcely", "barely", "little", "nowhere", "neither"];

const AUX: [&str; 21] = [
    "cannot",
    "do", "does", "did", "is", "are", "am", "was", "were", "have", "has", "had", "will", "would", "shall", "should",
    "can", "could", "may", "might", "must",
];

/// Adverbs that may stand inside a verb group or between a subject and its verb.
const ADVERBS: [&str; 24] = [
    "possibly", "really", "just", "also", "never", "always", "still", "even", "probably", "quite", "only", "already",
    "ever", "often", "rather", "simply", "actually", "certainly", "definitely", "usually", "finally", "soon",
    "perhaps", "sometimes",
];

/// Pronoun-like words that stand as a subject but are not noun groups of the composer.
const INDEFINITE: [&str; 12] = [
    "nobody", "everybody", "somebody", "anybody", "everyone", "someone", "anyone", "nothing", "something",
    "everything", "anything", "none",
];

/// Verbs that take a clause with no "that".
const ZERO_THAT: [&str; 36] = [
    "say", "tell", "think", "know", "believe", "hope", "wish", "guess", "suppose", "feel", "mean", "hear", "see",
    "notice", "find", "show", "learn", "remember", "forget", "expect", "gather", "bet", "imagine", "assume",
    "understand", "realize", "promise", "swear", "doubt", "agree", "admit", "decide", "reckon", "trust", "wonder",
    "ask",
];

/// Verbs after which "if", "whether" and a question word start a complement.
const INTERROGATIVE: [&str; 20] = [
    "know", "ask", "wonder", "tell", "see", "remember", "decide", "explain", "show", "learn", "forget",
    "understand", "find", "say", "check", "doubt", "care", "mind", "hear", "think",
];

const TAG_SUBJECTS: [&str; 8] = ["it", "he", "she", "they", "we", "you", "i", "there"];

/// The kind of a link word found between two verb groups.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Marker {
    Coordinator(&'static str),
    Subordinator(&'static str),
    That,
    Whether,
    If,
    Wh(&'static str),
}

/// A marker at a word, with the number of words it takes.
#[derive(Clone, Copy, Debug)]
struct Found {
    at: usize,
    len: usize,
    marker: Marker,
}

// ---------------------------------------------------------------------------------------------
// The line as words.

struct Ctx {
    lc: Vec<String>,
    orig: Vec<String>,
    /// A comma, colon or semicolon stands before the word.
    brk: Vec<bool>,
    colon: Vec<bool>,
    mark: Option<char>,
    verbs: RefCell<HashMap<(usize, usize), Vec<VerbReading>>>,
    nouns: RefCell<HashMap<(usize, usize), bool>>,
    guessed: RefCell<Vec<(usize, usize)>>,
}

/// A finite verb group found in the line.
#[derive(Clone, Debug)]
struct Group {
    /// The first word of the clause when it starts before the subject or the group: a fronted
    /// question word or restrictive word.
    lead: Option<usize>,
    /// The words of the group (with the subject inside, for an inversion).
    lo: usize,
    hi: usize,
    subject: Option<Range<usize>>,
    readings: Vec<VerbReading>,
    form: ClauseForm,
    inversion: Option<Inversion>,
    /// The group was taken without a subject after a relative word or a coordinator or as a command.
    subjectless: bool,
    /// The verb is one the lexicon lacks; `stem` is its word as written.
    guessed: bool,
    stem: String,
}

impl Group {
    fn start(&self) -> usize {
        self.lead.or(self.subject.as_ref().map(|s| s.start).filter(|s| *s < self.lo)).unwrap_or(self.lo)
    }

    fn lemmas(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        for r in &self.readings {
            if !out.contains(&r.group.lemma) {
                out.push(r.group.lemma);
            }
        }
        out
    }

    fn lemma_in(&self, set: &[&str]) -> bool {
        self.lemmas().iter().any(|l| set.contains(l)) || (self.guessed && set.iter().any(|l| self.stem.starts_with(l)))
    }
}

impl Ctx {
    fn new(tokens: &[&str]) -> Ctx {
        let mut lc = Vec::new();
        let mut orig = Vec::new();
        let mut brk = Vec::new();
        let mut colon = Vec::new();
        let mut mark = None;
        let (mut pending, mut pending_colon) = (false, false);
        for t in tokens {
            let t = t.trim();
            if t.is_empty() {
                continue;
            }
            if !t.chars().any(char::is_alphanumeric) {
                match t.chars().next() {
                    Some(',' | ';' | '-' | '\u{2013}' | '\u{2014}') => pending = true,
                    Some(':') => {
                        pending = true;
                        pending_colon = true;
                    }
                    Some(c @ ('.' | '?' | '!')) => mark = Some(c),
                    _ => {}
                }
                continue;
            }
            let word = t.to_lowercase().replace('\u{2019}', "'");
            if word == "not" && lc.last().is_some_and(|w| w == "can") && !pending {
                if let (Some(l), Some(o)) = (lc.last_mut(), orig.last_mut()) {
                    *l = "cannot".to_string();
                    *o = "cannot".to_string();
                }
            } else {
                lc.push(word);
                orig.push(t.to_string());
                brk.push(pending);
                colon.push(pending_colon);
            }
            pending = false;
            pending_colon = false;
        }
        Ctx { lc, orig, brk, colon, mark, verbs: RefCell::new(HashMap::new()), nouns: RefCell::new(HashMap::new()), guessed: RefCell::new(Vec::new()) }
    }

    fn n(&self) -> usize {
        self.lc.len()
    }

    fn is_adv(&self, i: usize) -> bool {
        ADVERBS.contains(&self.lc[i].as_str())
    }

    /// A word as the noun group reader wants it: "I" a capital, a name as written.
    fn np_word(&self, i: usize) -> &str {
        let w = self.lc[i].as_str();
        if w == "i" {
            "I"
        } else if self.orig[i].chars().next().is_some_and(char::is_uppercase) && is_unknown_word(w) {
            self.orig[i].as_str()
        } else {
            w
        }
    }

    /// The readings of the verb group in words lo..hi, with the adverbs inside it left out. A last
    /// word the lexicon has no verb for stands in as a regular verb (see [`Ctx::guess`]).
    fn verb_readings(&self, lo: usize, hi: usize) -> Vec<VerbReading> {
        if let Some(r) = self.verbs.borrow().get(&(lo, hi)) {
            return r.clone();
        }
        let words: Vec<&str> = (lo..hi).filter(|i| !self.is_adv(*i)).map(|i| self.lc[i].as_str()).collect();
        let ends_ok = !words.is_empty() && !self.is_adv(lo) && !self.is_adv(hi - 1);
        let mut out = if ends_ok { read_verb_group(&words) } else { Vec::new() };
        let mut guessed = false;
        if out.is_empty() && ends_ok {
            out = self.guess(lo, hi, &words);
            guessed = !out.is_empty();
        }
        self.verbs.borrow_mut().insert((lo, hi), out.clone());
        if guessed {
            self.guessed.borrow_mut().push((lo, hi));
        }
        out
    }

    /// The last word of a group the lexicon has no verb for, read as a regular verb of its shape
    /// ("gather" as "go", "gathers" as "goes", "gathered" as "went" or "gone", "gathering" as
    /// "going"). Only a word the lexicon does not know, or a noun right after a subject pronoun
    /// ("it rains"), and never a name, a function word or a word of a closed class.
    fn guess(&self, lo: usize, hi: usize, words: &[&str]) -> Vec<VerbReading> {
        let p = hi - 1;
        let u = self.lc[p].as_str();
        let capital = self.orig[p].chars().next().is_some_and(char::is_uppercase);
        if (capital && p > 0) || u.len() < 3 || !u.chars().all(char::is_alphabetic) || !is_open_word(u) {
            return Vec::new();
        }
        let known = analyse(u);
        let after_pronoun = p > 0
            && lo == p
            && matches!(self.lc[p - 1].as_str(), "it" | "he" | "she" | "i" | "you" | "we" | "they");
        let mut out = Vec::new();
        let stand_in_for = |f: VForm| match f {
            VForm::Base => "go",
            VForm::Third => "goes",
            VForm::Past => "went",
            VForm::Participle => "gone",
            VForm::Ing => "going",
        };
        // A verb the lexicon has, in a group the composer refuses ("was wondering"): the group of
        // its stand-in, with the verb's own lemma put back.
        for a in known.iter().filter(|a| a.cat == Cat::Verb) {
            if let Features::Verb(form) = a.features {
                let mut w: Vec<&str> = words.to_vec();
                if let Some(last) = w.last_mut() {
                    *last = stand_in_for(form);
                }
                for mut r in read_verb_group(&w) {
                    r.group.lemma = a.lemma;
                    out.push(r);
                }
            }
        }
        let eligible = known.is_empty() || (known.iter().all(|a| a.cat == Cat::Noun) && after_pronoun);
        if !eligible {
            return out;
        }
        let stand_ins: &[&str] = if u.ends_with("ing") {
            &["going"]
        } else if u.ends_with("ed") {
            &["went", "gone"]
        } else if u.ends_with('s') && !u.ends_with("ss") {
            &["goes"]
        } else {
            &["go"]
        };
        for st in stand_ins {
            let mut w: Vec<&str> = words.to_vec();
            if let Some(last) = w.last_mut() {
                *last = st;
            }
            out.extend(read_verb_group(&w));
        }
        out
    }

    /// Whether the verb group of words lo..hi stands on a verb the lexicon lacks.
    fn is_guessed(&self, lo: usize, hi: usize) -> bool {
        self.guessed.borrow().contains(&(lo, hi))
    }

    /// Whether words lo..hi are a noun group that can be a subject.
    fn subject_np(&self, lo: usize, hi: usize) -> bool {
        if lo >= hi || hi - lo > 8 {
            return false;
        }
        if let Some(v) = self.nouns.borrow().get(&(lo, hi)) {
            return *v;
        }
        let first = self.lc[lo].as_str();
        let indefinite = INDEFINITE.contains(&first)
            && (hi - lo == 1 || (hi - lo == 2 && matches!(self.lc[lo + 1].as_str(), "here" | "there")));
        let ok = indefinite || {
            let words: Vec<&str> = (lo..hi).map(|i| self.np_word(i)).collect();
            read_noun_group(&words).iter().any(|g| match &g.head {
                NounHead::Pronoun(p) => p.case == Case::Subject && words.len() == 1,
                NounHead::Name(_) => true,
                NounHead::Noun(lemma) => {
                    g.det != Det::None
                        || g.quantity.is_some()
                        || g.number == Number::Plural
                        || UNCOUNTABLE.contains(lemma)
                        || g.of.is_some()
                }
            })
        };
        self.nouns.borrow_mut().insert((lo, hi), ok);
        ok
    }

    /// The longest noun group (not a pronoun) that ends right before `end`, no earlier than `from`.
    fn noun_before(&self, from: usize, end: usize) -> Option<Range<usize>> {
        for k in from..end {
            if end - k > 8 || (k + 1..end).any(|x| self.brk[x]) {
                continue;
            }
            let words: Vec<&str> = (k..end).map(|i| self.np_word(i)).collect();
            let ok = read_noun_group(&words).iter().any(|g| {
                !matches!(g.head, NounHead::Pronoun(_))
                    && (g.det != Det::None
                        || g.quantity.is_some()
                        || g.number == Number::Plural
                        || matches!(&g.head, NounHead::Name(_))
                        || matches!(&g.head, NounHead::Noun(l) if UNCOUNTABLE.contains(l)))
            });
            if ok {
                return Some(k..end);
            }
        }
        None
    }

    fn is_pronoun(&self, i: usize) -> bool {
        read_noun_group(&[self.np_word(i)]).iter().any(|g| matches!(g.head, NounHead::Pronoun(_)))
    }

    /// Whether a clause may start at word i: the line starts, or a comma or colon stands before it.
    fn initial(&self, i: usize) -> bool {
        i == 0 || self.brk[i]
    }

    /// The markers that stand in words lo..hi, in order.
    fn markers(&self, lo: usize, hi: usize) -> Vec<Found> {
        let mut out = Vec::new();
        let mut i = lo;
        while i < hi {
            let rest: Vec<&str> = (i..hi).map(|j| self.lc[j].as_str()).collect();
            if let Some(f) = marker_at(i, &rest) {
                i += f.len;
                out.push(f);
            } else {
                i += 1;
            }
        }
        out
    }
}

/// The marker that starts at a word, if one does.
fn marker_at(at: usize, rest: &[&str]) -> Option<Found> {
    let w = *rest.first()?;
    for phrase in SUBORDINATORS.iter() {
        if rest.len() >= phrase.len() && rest[..phrase.len()] == **phrase {
            let word = static_word(phrase);
            return Some(Found { at, len: phrase.len(), marker: Marker::Subordinator(word) });
        }
    }
    let found = |marker: Marker| Some(Found { at, len: 1, marker });
    if let Some(c) = COORDINATORS.iter().find(|c| **c == w) {
        return found(Marker::Coordinator(c));
    }
    match w {
        "that" => found(Marker::That),
        "whether" => found(Marker::Whether),
        "if" => found(Marker::If),
        _ => WH_WORDS.iter().find(|x| **x == w).and_then(|x| found(Marker::Wh(x))),
    }
}

/// The phrase of a subordinator as one static word.
fn static_word(phrase: &[&'static str]) -> &'static str {
    if phrase.len() == 1 {
        return phrase[0];
    }
    let joined = phrase.join(" ");
    SUBORDINATOR_PHRASES.iter().find(|p| **p == joined).copied().unwrap_or(phrase[0])
}

const SUBORDINATOR_PHRASES: [&str; 10] = [
    "as soon as",
    "as long as",
    "as far as",
    "so that",
    "even if",
    "even though",
    "in case",
    "now that",
    "as if",
    "as though",
];

/// A word that neither the lexicon nor the noun group reader knows, and that is no function word:
/// a name when it has a capital.
fn is_unknown_word(w: &str) -> bool {
    analyse(w).is_empty() && read_noun_group(&[w]).is_empty() && is_open_word(w)
}

/// A word of an open class: not a function word of the closed classes.
fn is_open_word(w: &str) -> bool {
    const CLOSED: [&str; 40] = [
        "the", "a", "an", "this", "that", "these", "those", "some", "any", "no", "every", "each", "to", "of", "for",
        "in", "on", "at", "with", "by", "from", "into", "about", "not", "and", "or", "but", "so", "if", "than", "then",
        "there", "here", "very", "too", "yes", "all", "up", "out", "off",
    ];
    !CLOSED.contains(&w)
        && !AUX.contains(&w)
        && !WH_WORDS.contains(&w)
        && !INDEFINITE.contains(&w)
        && !ADVERBS.contains(&w)
        && !SUBORDINATORS.iter().any(|p| p[0] == w)
        && read_noun_group(&[w]).iter().all(|g| !matches!(g.head, NounHead::Pronoun(_)))
}

// ---------------------------------------------------------------------------------------------
// The verb groups of the line.

/// Whether words from `m` on begin a finite statement group (used to tell a command from a subject).
fn statement_group_from(c: &Ctx, m: usize) -> bool {
    (m + 1..=(m + 8).min(c.n())).any(|j| c.verb_readings(m, j).iter().any(|r| r.form == Form::Statement))
}

fn find_groups(c: &Ctx) -> Vec<Group> {
    let n = c.n();
    let mut groups: Vec<Group> = Vec::new();
    let mut i = 0;
    let mut prev_end = 0;
    while i < n {
        let found = inversion_at(c, i, prev_end).or_else(|| plain_at(c, i, prev_end, &groups));
        match found {
            Some(mut g) => {
                g.guessed = g.inversion.is_none() && c.is_guessed(g.lo, g.hi);
                g.stem = (g.lo..g.hi).rev().find(|x| !c.is_adv(*x)).map(|x| c.lc[x].clone()).unwrap_or_default();
                i = g.hi;
                prev_end = g.hi;
                groups.push(g);
            }
            None => i += 1,
        }
    }
    groups
}

/// A group whose operator comes first: a question, a clause after a fronted negative word, or an
/// inverted condition.
fn inversion_at(c: &Ctx, i: usize, prev_end: usize) -> Option<Group> {
    let aux = c.lc[i].as_str();
    if !AUX.contains(&aux) {
        return None;
    }
    // What may stand before the operator: nothing, a question word, a fronted word, "not only".
    let (lead, form_hint): (Option<usize>, Option<(&'static str, bool)>) = if c.initial(i) {
        (None, None)
    } else if i >= 1 && c.initial(i - 1) && WH_WORDS.contains(&c.lc[i - 1].as_str()) {
        (Some(i - 1), WH_WORDS.iter().find(|w| **w == c.lc[i - 1]).map(|w| (*w, true)))
    } else if i >= 1 && c.initial(i - 1) && FRONTED.contains(&c.lc[i - 1].as_str()) {
        (Some(i - 1), FRONTED.iter().find(|w| **w == c.lc[i - 1]).map(|w| (*w, false)))
    } else if i >= 2 && c.initial(i - 2) && c.lc[i - 2] == "not" && c.lc[i - 1] == "only" {
        (Some(i - 2), Some(("not only", false)))
    } else if i >= 3 && c.initial(i - 3) && WH_WORDS.contains(&c.lc[i - 3].as_str()) && is_degree(&c.lc[i - 2], &c.lc[i - 1]) {
        // "how much does it cost", "how long is the road": a question word with one more word.
        (Some(i - 3), WH_WORDS.iter().find(|w| **w == c.lc[i - 3]).map(|w| (*w, true)))
    } else if i >= 2 && c.initial(i - 2) && WH_WORDS.contains(&c.lc[i - 2].as_str()) && is_degree_word(&c.lc[i - 1]) {
        (Some(i - 2), WH_WORDS.iter().find(|w| **w == c.lc[i - 2]).map(|w| (*w, true)))
    } else {
        return None;
    };
    if lead.is_some_and(|l| l < prev_end) || i < prev_end {
        return None;
    }
    let n = c.n();
    let neg_at = i + 1 < n && c.lc[i + 1] == "not";
    for skip_not in [false, true] {
        if skip_not && !neg_at {
            continue;
        }
        let s_lo = i + 1 + usize::from(skip_not);
        for s_hi in s_lo + 1..=(s_lo + 6).min(n) {
            if (s_lo + 1..s_hi).any(|x| c.brk[x]) || !c.subject_np(s_lo, s_hi) {
                continue;
            }
            // The rest of the group: the words after the subject.
            for j in (s_hi..=(s_hi + 7).min(n)).rev() {
                if j > s_hi && c.is_adv(j - 1) {
                    continue;
                }
                let mut words: Vec<&str> = vec![aux];
                if skip_not {
                    words.push("not");
                }
                words.extend((s_hi..j).filter(|x| !c.is_adv(*x)).map(|x| c.lc[x].as_str()));
                let readings: Vec<VerbReading> =
                    read_verb_group(&words).into_iter().filter(|r| r.form == Form::Question).collect();
                if readings.is_empty() {
                    continue;
                }
                // Not a verb group that runs on into a subject-less "to" infinitive.
                let (form, inversion) = match form_hint {
                    Some((w, true)) => (ClauseForm::Wh(w), Some(Inversion::Question)),
                    Some((w, false)) => (ClauseForm::Statement, Some(Inversion::Fronted(static_fronted(w)))),
                    None => {
                        let conditional = i == 0 && matches!(aux, "had" | "were" | "should") && c.mark != Some('?');
                        if conditional {
                            (ClauseForm::Statement, Some(Inversion::Conditional))
                        } else {
                            (ClauseForm::YesNo, Some(Inversion::Question))
                        }
                    }
                };
                return Some(Group {
                    lead,
                    lo: i,
                    hi: j,
                    subject: Some(s_lo..s_hi),
                    readings,
                    form,
                    inversion,
                    subjectless: false,
                    guessed: false,
                    stem: String::new(),
                });
            }
        }
    }
    None
}

fn static_fronted(w: &str) -> &'static str {
    FRONTED.iter().find(|f| **f == w).copied().unwrap_or("not only")
}

/// "how much", "how long", "how many", "how often", "what time", "what kind of": the second word.
fn is_degree(a: &str, b: &str) -> bool {
    is_degree_word(a) && is_degree_word(b)
}

fn is_degree_word(w: &str) -> bool {
    matches!(w, "much" | "many" | "long" | "far" | "often" | "old" | "time" | "kind" | "big" | "soon" | "late" | "money")
        || analyse(w).iter().any(|a| matches!(a.cat, Cat::Noun))
}

/// A group with the subject before it, or with none: after a relative word, after a coordinator, as a
/// command, or as the main verb that follows a clause which is its subject.
fn plain_at(c: &Ctx, i: usize, prev_end: usize, groups: &[Group]) -> Option<Group> {
    if c.is_adv(i) || i < prev_end {
        return None;
    }
    let n = c.n();
    let mut best: Option<(usize, Vec<VerbReading>)> = None;
    for j in (i + 1..=(i + 8).min(n)).rev() {
        if c.is_adv(j - 1) {
            continue;
        }
        let r = c.verb_readings(i, j);
        if !r.is_empty() {
            best = Some((j, r));
            break;
        }
    }
    let (hi, readings) = best?;
    let statement: Vec<VerbReading> = readings.iter().filter(|r| r.form == Form::Statement).cloned().collect();
    let command: Vec<VerbReading> = readings.iter().filter(|r| r.form == Form::Command).cloned().collect();
    // The end of what lies before the group, past the adverbs.
    let mut e = i;
    while e > prev_end && c.is_adv(e - 1) {
        e -= 1;
    }
    let make = |subject: Option<Range<usize>>, readings: Vec<VerbReading>, form: ClauseForm, subjectless: bool| {
        Some(Group { lead: None, lo: i, hi, subject, readings, form, inversion: None, subjectless, guessed: false, stem: String::new() })
    };
    // A subject: the longest noun group right before.
    if !statement.is_empty() && e > prev_end && !c.brk[e.min(n - 1)] || (e == i && e > prev_end && !c.brk[i]) {
        let mut found: Option<usize> = None;
        for k in prev_end..e {
            if (k + 1..e).any(|x| c.brk[x]) {
                continue;
            }
            if c.subject_np(k, e) {
                found = Some(k);
                break;
            }
        }
        if let Some(mut k) = found {
            if !statement.is_empty() {
                // "the smith and the baker work": a coordinated subject at the start of the line.
                if groups.is_empty() && k >= 2 && matches!(c.lc[k - 1].as_str(), "and" | "or") && !c.brk[k - 1] {
                    if let Some(k2) = (prev_end..k - 1).find(|x| c.subject_np(*x, k - 1)) {
                        k = k2;
                    }
                }
                return make(Some(k..e), statement, ClauseForm::Statement, false);
            }
        }
    }
    if statement.is_empty() && command.is_empty() {
        return None;
    }
    // No subject. After a relative word or "that": the word is the subject.
    let prev = if e > prev_end && e >= 1 && !c.brk[e.min(n - 1)] { Some(c.lc[e - 1].as_str()) } else { None };
    if !statement.is_empty() {
        if let Some(p) = prev {
            if matches!(p, "who" | "which" | "that" | "whom") || (matches!(p, "what" | "where" | "when") && e == prev_end + 1 && !groups.is_empty()) {
                return make(None, statement, ClauseForm::Statement, true);
            }
            // After a coordinator: the subject of the clause before it ("I went and bought bread").
            if matches!(p, "and" | "but" | "or") && !groups.is_empty() {
                return make(None, statement, ClauseForm::Statement, true);
            }
        }
        // A wh-question about the subject: "who sold you bread".
        if e >= 1 && e > prev_end && c.initial(e - 1) && WH_WORDS.contains(&c.lc[e - 1].as_str()) && e == i {
            let w = WH_WORDS.iter().find(|w| **w == c.lc[e - 1]).copied().unwrap_or("who");
            if c.mark == Some('?') {
                return Some(Group {
                    lead: Some(e - 1),
                    lo: i,
                    hi,
                    subject: None,
                    readings: statement,
                    form: ClauseForm::Wh(w),
                    inversion: None,
                    subjectless: true,
                    guessed: false,
                    stem: String::new(),
                });
            }
        }
    }
    // A command: at the start of a clause, and no subject and group follow.
    if !command.is_empty() && c.initial(e) && e == i {
        let subject_first = (i + 1..=(i + 6).min(n)).any(|m| c.subject_np(i, m) && statement_group_from(c, m));
        if !subject_first {
            return make(None, command, ClauseForm::Command, true);
        }
    }
    // The main verb after a clause that opens the line and has no verb of its own: "What I need is".
    if !statement.is_empty() && groups.len() == 1 && opens_with_front_marker(c, &groups[0]) && e == prev_end {
        return make(None, statement, ClauseForm::Statement, true);
    }
    // The main verb after a relative clause with the line's first noun group as its subject.
    if !statement.is_empty() && groups.len() == 1 && groups[0].subjectless && opens_with_front_marker(c, &groups[0]) {
        return make(None, statement, ClauseForm::Statement, true);
    }
    None
}

/// Whether a clause starts the line with a "that", "whether" or question-word marker, or has a
/// relative word after the line's first noun group.
fn opens_with_front_marker(c: &Ctx, g: &Group) -> bool {
    let start = g.start();
    c.markers(0, start + 1).iter().any(|f| matches!(f.marker, Marker::That | Marker::Whether | Marker::Wh(_)))
}

// ---------------------------------------------------------------------------------------------
// The links.

/// How a candidate link hangs its clause on the state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hang {
    /// On any clause of the open stack (a subordinate or a coordinated clause).
    Any,
    /// On the nearest open clause (a complement or a relative clause).
    Near,
    /// On no clause: a new main clause, or one set next to the main clause.
    Own,
}

#[derive(Clone, Debug)]
struct Opt {
    link: Link,
    at: Option<usize>,
    hang: Hang,
    antecedent: Option<Range<usize>>,
}

/// The link options of clause k, from what lies between the previous group and this one.
fn link_options(c: &Ctx, groups: &[Group], k: usize) -> Vec<Opt> {
    let g = &groups[k];
    let gap_lo = if k == 0 { 0 } else { groups[k - 1].hi };
    let start = g.start();
    let mut out: Vec<Opt> = Vec::new();
    if g.inversion == Some(Inversion::Conditional) {
        out.push(Opt { link: Link::Subordinate("if"), at: None, hang: Hang::Any, antecedent: None });
        return out;
    }
    if g.lead.is_some() || start < gap_lo {
        out.push(Opt { link: Link::Root, at: None, hang: Hang::Own, antecedent: None });
        return out;
    }
    let found = c.markers(gap_lo, start.max(gap_lo));
    let prev = if k > 0 { Some(&groups[k - 1]) } else { None };
    // The marker nearest the clause that has only the words a marker may have before the subject.
    for f in found.iter().rev() {
        let sub_start = g.subject.as_ref().map_or(g.lo, |s| s.start);
        let between = sub_start.saturating_sub(f.at + f.len);
        let allowed = match f.marker {
            Marker::Wh(w) => match w {
                "how" | "what" | "which" | "whose" | "why" => between <= 3,
                _ => between == 0,
            },
            _ => between == 0,
        };
        if !allowed || f.at + f.len > sub_start.max(f.at + f.len) {
            continue;
        }
        let ant = noun_antecedent(c, gap_lo, f.at);
        let after_pronoun = f.at > gap_lo && c.is_pronoun(f.at - 1) && ant.is_none();
        let interrogative = prev.is_some_and(|p| p.lemma_in(&INTERROGATIVE));
        let tail_short = f.at.saturating_sub(gap_lo) <= 3;
        let has_subject = g.subject.is_some();
        match f.marker {
            Marker::Coordinator(w) => {
                if k > 0 {
                    out.push(Opt { link: Link::Coordinate(w), at: Some(f.at), hang: Hang::Any, antecedent: None });
                } else {
                    continue;
                }
            }
            Marker::Subordinator(w) => {
                out.push(Opt { link: Link::Subordinate(w), at: Some(f.at), hang: Hang::Any, antecedent: None });
            }
            Marker::Whether => out.push(Opt {
                link: Link::Complement(Comp::Whether("whether")),
                at: Some(f.at),
                hang: Hang::Near,
                antecedent: None,
            }),
            Marker::If => {
                let comma = f.at < c.n() && c.brk[f.at];
                if interrogative && tail_short && !comma {
                    out.push(Opt { link: Link::Complement(Comp::Whether("if")), at: Some(f.at), hang: Hang::Near, antecedent: None });
                } else {
                    out.push(Opt { link: Link::Subordinate("if"), at: Some(f.at), hang: Hang::Any, antecedent: None });
                    if interrogative && !comma {
                        out.push(Opt { link: Link::Complement(Comp::Whether("if")), at: Some(f.at), hang: Hang::Near, antecedent: None });
                    }
                }
            }
            Marker::That => {
                if let (Some(a), false) = (ant.clone(), after_pronoun) {
                    out.push(Opt { link: Link::Relative("that"), at: Some(f.at), hang: Hang::Near, antecedent: Some(a) });
                    if has_subject {
                        out.push(Opt { link: Link::Complement(Comp::That), at: Some(f.at), hang: Hang::Near, antecedent: None });
                    }
                } else {
                    out.push(Opt { link: Link::Complement(Comp::That), at: Some(f.at), hang: Hang::Near, antecedent: None });
                }
            }
            Marker::Wh(w) => {
                let relative_word = matches!(w, "who" | "whom" | "which" | "whose" | "where" | "when");
                if relative_word {
                    if let Some(a) = ant.clone() {
                        out.push(Opt { link: Link::Relative(w), at: Some(f.at), hang: Hang::Near, antecedent: Some(a) });
                    }
                }
                if !(relative_word && ant.is_some() && !interrogative) {
                    if w == "when" && !interrogative {
                        out.push(Opt { link: Link::Subordinate("when"), at: Some(f.at), hang: Hang::Any, antecedent: None });
                    } else {
                        out.push(Opt { link: Link::Complement(Comp::Wh(w)), at: Some(f.at), hang: Hang::Near, antecedent: None });
                    }
                } else if w == "when" {
                    out.push(Opt { link: Link::Subordinate("when"), at: Some(f.at), hang: Hang::Any, antecedent: None });
                }
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    // No marker. A command, or a group with no subject, starts a main clause.
    let comma = c.brk[start.min(c.n() - 1)] && start >= gap_lo;
    let colon = c.colon[start.min(c.n() - 1)];
    if g.subject.is_none() || k == 0 {
        out.push(Opt { link: if colon && k > 0 { Link::Juxtaposed } else { Link::Root }, at: None, hang: Hang::Own, antecedent: None });
        return out;
    }
    if !comma && !colon {
        let prev_zero = prev.is_some_and(|p| p.lemma_in(&ZERO_THAT));
        let ant = noun_antecedent(c, gap_lo, start);
        if prev_zero {
            out.push(Opt { link: Link::Complement(Comp::Zero), at: None, hang: Hang::Near, antecedent: None });
        }
        if let Some(a) = ant {
            out.push(Opt { link: Link::Relative(""), at: None, hang: Hang::Near, antecedent: Some(a) });
        }
    }
    if out.is_empty() {
        out.push(Opt { link: Link::Root, at: None, hang: Hang::Own, antecedent: None });
    }
    out
}

/// The noun group (not a pronoun) that ends right before word `end`, no earlier than `from`.
fn noun_antecedent(c: &Ctx, from: usize, end: usize) -> Option<Range<usize>> {
    if end <= from {
        return None;
    }
    c.noun_before(from, end)
}

/// A partial cutting: the links so far and the clauses still open.
#[derive(Clone)]
struct State {
    parent: Vec<Option<usize>>,
    link: Vec<Link>,
    at: Vec<Option<usize>>,
    ante: Vec<Option<Range<usize>>>,
    /// The first word of a clause when it starts earlier than its own group does (a resumed subject).
    lo: Vec<Option<usize>>,
    /// Where a clause is cut short by the resumption of the clause it is inside.
    cut: Vec<Option<usize>>,
    resumed: Vec<bool>,
    as_subject: Vec<bool>,
    stack: Vec<usize>,
    rooted: bool,
}

const MAX_STATES: usize = 48;

fn link_all(c: &Ctx, groups: &[Group]) -> Vec<State> {
    let blank = State {
        parent: Vec::new(),
        link: Vec::new(),
        at: Vec::new(),
        ante: Vec::new(),
        lo: Vec::new(),
        cut: Vec::new(),
        resumed: Vec::new(),
        as_subject: Vec::new(),
        stack: Vec::new(),
        rooted: false,
    };
    let mut states = vec![blank];
    for k in 0..groups.len() {
        let opts = link_options(c, groups, k);
        let mut next: Vec<State> = Vec::new();
        for st in &states {
            for o in &opts {
                expand(c, groups, k, st, o, &mut next);
                if next.len() >= MAX_STATES {
                    break;
                }
            }
        }
        if next.is_empty() {
            return Vec::new();
        }
        next.truncate(MAX_STATES);
        states = next;
    }
    states
}

fn push_clause(st: &mut State, o: &Opt, parent: Option<usize>) {
    st.parent.push(parent);
    st.link.push(o.link);
    st.at.push(o.at);
    st.ante.push(o.antecedent.clone());
    st.lo.push(None);
    st.cut.push(None);
    st.resumed.push(false);
    st.as_subject.push(false);
}

fn expand(c: &Ctx, groups: &[Group], k: usize, st: &State, o: &Opt, out: &mut Vec<State>) {
    let g = &groups[k];
    match o.hang {
        Hang::Own => {
            let mut s = st.clone();
            // A relative clause or a complement that opens the line, and this clause is its main verb.
            if !s.stack.is_empty() && !s.rooted {
                let front = s.stack[0];
                let resumes = matches!(s.link[front], Link::Relative(_))
                    && s.ante[front].is_some()
                    && matches!(o.link, Link::Root)
                    && c.markers(groups[k - 1].hi, g.start()).is_empty();
                push_clause(&mut s, o, None);
                let me = s.parent.len() - 1;
                if resumes {
                    let a = s.ante[front].clone().unwrap_or(0..0);
                    s.lo[me] = Some(a.start);
                    s.resumed[me] = true;
                    s.cut[front] = Some(g.lo.min(g.subject.as_ref().map_or(g.lo, |x| x.start)));
                }
                if matches!(s.link[front], Link::Complement(_)) && g.subject.is_none() {
                    s.as_subject[front] = true;
                }
                s.parent[front] = Some(me);
                s.stack = vec![me];
                s.rooted = true;
                out.push(s);
                return;
            }
            if s.stack.is_empty() {
                push_clause(&mut s, o, None);
                s.stack = vec![s.parent.len() - 1];
                s.rooted = true;
                out.push(s);
                return;
            }
            // Next to the main clause.
            let root = s.stack[0];
            let mut o2 = o.clone();
            if !matches!(o.link, Link::Juxtaposed) {
                o2.link = Link::Juxtaposed;
            }
            push_clause(&mut s, &o2, Some(root));
            s.stack = vec![root, s.parent.len() - 1];
            out.push(s);
        }
        Hang::Near => {
            let mut s = st.clone();
            if s.stack.is_empty() {
                // Opens the line: its parent is the main clause that follows.
                push_clause(&mut s, o, None);
                s.stack = vec![s.parent.len() - 1];
                out.push(s);
                return;
            }
            let top = *s.stack.last().unwrap_or(&0);
            push_clause(&mut s, o, Some(top));
            s.stack.push(s.parent.len() - 1);
            out.push(s);
        }
        Hang::Any => {
            if st.stack.is_empty() {
                let mut s = st.clone();
                push_clause(&mut s, o, None);
                s.stack = vec![s.parent.len() - 1];
                out.push(s);
                return;
            }
            let comma_before = o.at.is_some_and(|a| c.brk[a]);
            let levels: Vec<usize> = if comma_before || matches!(o.link, Link::Coordinate("but" | "so")) {
                (0..st.stack.len()).collect()
            } else {
                (0..st.stack.len()).rev().collect()
            };
            for l in levels {
                let mut s = st.clone();
                let parent = s.stack[l];
                // A condition or an elided-subject conjunct only hangs on the clause before it.
                push_clause(&mut s, o, Some(parent));
                s.stack.truncate(l + 1);
                s.stack.push(s.parent.len() - 1);
                out.push(s);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Tag questions.

/// A tag question at the end of the line: its words, or none. Comma, operator, optional "not",
/// subject pronoun.
fn tag_at(c: &Ctx) -> Option<(usize, Vec<VerbReading>, usize)> {
    let n = c.n();
    for len in [3usize, 2] {
        if n < len + 2 {
            continue;
        }
        let s = n - len;
        if !c.brk[s] || !AUX.contains(&c.lc[s].as_str()) || !TAG_SUBJECTS.contains(&c.lc[n - 1].as_str()) {
            continue;
        }
        if len == 3 && c.lc[s + 1] != "not" {
            continue;
        }
        let mut words: Vec<&str> = vec![c.lc[s].as_str()];
        if len == 3 {
            words.push("not");
        }
        let readings = read_verb_group(&words);
        if readings.is_empty() {
            continue;
        }
        return Some((s, readings, n));
    }
    None
}

// ---------------------------------------------------------------------------------------------
// The result.

/// Every way to cut a line into clauses, the most likely first; none when the line has no verb
/// group the composer writes. `tokens` are the words and punctuation of the line as the tokenizer
/// gives them (contractions already split: "isn't" is "is", "not").
pub fn segment(tokens: &[&str]) -> Vec<Segmentation> {
    let c = Ctx::new(tokens);
    if c.n() == 0 {
        return Vec::new();
    }
    // A tag question is taken off the end first and hung on the main clause afterwards.
    let tag = tag_at(&c);
    let body = Ctx::new(&tokens_without_tag(tokens, &c, tag.as_ref().map(|t| t.0)));
    let groups = find_groups(&body);
    if groups.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Segmentation> = Vec::new();
    for st in link_all(&body, &groups) {
        let seg = build(&body, &groups, &st, tag.as_ref(), &c);
        if !out.contains(&seg) {
            out.push(seg);
        }
    }
    out
}

/// The tokens of the line up to the tag question.
fn tokens_without_tag<'a>(tokens: &[&'a str], c: &Ctx, tag_start: Option<usize>) -> Vec<&'a str> {
    let Some(s) = tag_start else {
        return tokens.to_vec();
    };
    // The word index s is the s-th word token; keep the tokens before the comma that precedes it.
    let mut words = 0usize;
    let mut keep = tokens.len();
    for (i, t) in tokens.iter().enumerate() {
        if t.chars().any(char::is_alphanumeric) {
            if words == s {
                keep = i;
                break;
            }
            words += 1;
        }
    }
    let _ = c;
    let mut out: Vec<&str> = tokens[..keep].to_vec();
    while out.last().is_some_and(|t| !t.chars().any(char::is_alphanumeric)) {
        out.pop();
    }
    out.push("?");
    out
}

fn build(c: &Ctx, groups: &[Group], st: &State, tag: Option<&(usize, Vec<VerbReading>, usize)>, whole: &Ctx) -> Segmentation {
    let m = groups.len();
    // The first word and the end of each clause's own text.
    let own_lo: Vec<usize> = (0..m).map(|k| st.lo[k].unwrap_or_else(|| link_start(c, groups, st, k))).collect();
    let mut lo = own_lo.clone();
    let mut hi = vec![c.n(); m];
    // The end of a clause: the first word of the next clause that does not hang below it.
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by_key(|k| (own_lo[*k], *k));
    let below = |a: usize, b: usize| -> bool {
        // Whether b hangs, directly or not, below a.
        let mut x = st.parent[b];
        while let Some(p) = x {
            if p == a {
                return true;
            }
            x = st.parent[p];
        }
        false
    };
    for (pos, &a) in order.iter().enumerate() {
        let mut end = c.n();
        for &b in &order[pos + 1..] {
            if !below(a, b) {
                end = own_lo[b];
                break;
            }
        }
        hi[a] = st.cut[a].map_or(end, |cut| cut.min(end));
        if hi[a] < groups[a].hi {
            hi[a] = groups[a].hi;
        }
    }
    // A parent covers its dependents, including those before it.
    for _ in 0..m {
        for k in 0..m {
            if let Some(p) = st.parent[k] {
                lo[p] = lo[p].min(lo[k]);
                hi[p] = hi[p].max(hi[k]);
            }
        }
    }
    let mut segments: Vec<Segment> = (0..m)
        .map(|k| {
            let g = &groups[k];
            let resumed_subject = if st.resumed[k] { st.ante.iter().flatten().find(|a| a.start == lo[k]).cloned() } else { None };
            Segment {
                span: lo[k]..hi[k],
                link: st.link[k],
                link_at: st.at[k],
                parent: st.parent[k],
                verb: g.lo..g.hi,
                readings: g.readings.clone(),
                subject: resumed_subject.or_else(|| g.subject.clone()).filter(|s| !(s.start >= g.lo && s.end <= g.hi && g.inversion.is_none())),
                form: g.form,
                inversion: g.inversion,
                antecedent: st.ante[k].clone(),
                elided_subject: g.subjectless && matches!(st.link[k], Link::Coordinate(_)),
                as_subject: st.as_subject[k],
            }
        })
        .collect();
    // The order of the segments: first word, the wider one first.
    let mut idx: Vec<usize> = (0..m).collect();
    idx.sort_by_key(|k| (segments[*k].span.start, std::cmp::Reverse(segments[*k].span.end), *k));
    let mut rank = vec![0usize; m];
    for (r, k) in idx.iter().enumerate() {
        rank[*k] = r;
    }
    let mut sorted: Vec<Segment> = idx.iter().map(|k| segments[*k].clone()).collect();
    for s in &mut sorted {
        s.parent = s.parent.map(|p| rank[p]);
    }
    segments = sorted;
    if let Some((s, readings, _)) = tag {
        let root = segments.iter().position(|s| s.parent.is_none()).unwrap_or(0);
        let words_len = whole.n();
        let verb = *s..*s + if whole.lc[*s + 1] == "not" { 2 } else { 1 };
        segments.push(Segment {
            span: *s..words_len,
            link: Link::Tag,
            link_at: None,
            parent: Some(root),
            verb,
            readings: readings.clone(),
            subject: Some(words_len - 1..words_len),
            form: ClauseForm::YesNo,
            inversion: None,
            antecedent: None,
            elided_subject: false,
            as_subject: false,
        });
        segments[root].span.end = words_len;
    }
    Segmentation { words: whole.lc.clone(), mark: whole.mark, segments }
}

/// The first word of a clause: its link word, or its lead, or its subject, or its verb group.
fn link_start(c: &Ctx, groups: &[Group], st: &State, k: usize) -> usize {
    let g = &groups[k];
    let own = g.start();
    match st.at[k] {
        Some(a) if a < own => a,
        _ => {
            let _ = c;
            own
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::token::tokenize;

    fn seg(text: &str) -> Vec<Segmentation> {
        let toks = tokenize(text);
        let words: Vec<&str> = toks.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
        segment(&words)
    }

    #[test]
    fn show() {
        for l in std::fs::read_to_string("../../docs/chat-english-baseline.tsv").unwrap().lines().filter(|l| l.starts_with("grammar")) {
            let text = l.split('\t').nth(1).unwrap();
            let r = seg(text);
            println!("{text}  -> {} readings", r.len());
            for s in r.iter().take(3) {
                for (i, g) in s.segments.iter().enumerate() {
                    println!("    {i} {:?} p{:?} [{}] verb[{}] {:?}", g.link, g.parent, s.text(&g.span), s.text(&g.verb), g.form);
                }
            }
        }
    }
}

#[cfg(test)]
mod dbg {
    use super::*;
    #[test]
    fn dbg() {
        println!("{:?}", read_noun_group(&["the", "man"]).len());
        let c = Ctx::new(&["The", "man", "who", "sold", "me", "bread"]);
        println!("{:?}", c.noun_before(0, 2));
        println!("{:?}", read_verb_group(&["was", "built"]).len());
        println!("{:?}", read_verb_group(&["sold"]).len());
    }
}
