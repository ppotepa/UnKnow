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
use super::morph::{analyse, AForm, Cat, Features, VForm};
use super::plan::{Case, Det, NounHead, Number};

mod ctx;
mod groups;
use self::groups::find_groups;
mod links;
use self::links::link_all;
use self::links::tag_at;
mod assemble;
pub use self::assemble::segment;
pub use self::assemble::segment_checked;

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
const SUBORDINATORS: [&[&str]; 24] = [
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
pub(super) const ADVERBS: [&str; 24] = [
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
    /// The words as the noun group reader wants them, and whether a word may stand for an adjective.
    npw: Vec<String>,
    adj: Vec<bool>,
    verbish: Vec<bool>,
    before: RefCell<HashMap<(usize, usize), Spans>>,
}

/// A span of words, if there is one.
type Spans = Option<Range<usize>>;

/// A link and the index of the clause it hangs on: the shape of one segment.
#[cfg(test)]
type Hung = (Link, Option<usize>);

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
    analyse(w).is_empty() && is_open_word(w)
}

const PRONOUN_WORDS: [&str; 28] = [
    "i", "me", "my", "myself", "we", "us", "our", "ourselves", "you", "your", "yourself", "yourselves", "he", "him",
    "his", "himself", "she", "her", "herself", "it", "its", "itself", "they", "them", "their", "themselves", "one",
    "mine",
];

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
        && !PRONOUN_WORDS.contains(&w)
}

// ---------------------------------------------------------------------------------------------
// The verb groups of the line.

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

// ---------------------------------------------------------------------------------------------
// Tag questions.

// ---------------------------------------------------------------------------------------------
// The result.

#[cfg(test)]
mod tests;
