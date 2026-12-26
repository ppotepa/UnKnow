//! The token classes of the words of a line (docs/lingua.md 20.2a, 20.7).
//!
//! `languages/en/function/classes.ron` gives the function words and the verbs not said without an object: each
//! row is a word, its class, its features and the lemma the class gives. [`classify`] adds to them the classes
//! that the morphology and the lexicon give, so a word can have several classes (a word of two classes
//! follows both). The chart reader gives each class to the grammar; a class with penalty is a guess.

use super::super::entry::entries_for;
use super::super::frame::is_name;
use super::super::lexicon::number_word;
use super::super::morph::{self, Cat, Features, NForm, VForm};
use super::super::token::{tokenize, Tok, TK};
use super::super::worldread::worldgraph_enabled;
use crate::kept::{kept, Store};
use std::cell::RefCell;
use std::sync::OnceLock;

const DATA: &str = include_str!(concat!(env!("OUT_DIR"), "/en/classes.tsv"));

/// One row of `classes.tsv`.
pub struct Row {
    pub word: &'static str,
    pub class: &'static str,
    pub feats: Vec<&'static str>,
    /// The lemma the class gives ("be" for the copula), or empty.
    pub gives: &'static str,
}

/// The rows of `classes.tsv`, in file order. A row that is not four columns panics with its line number.
pub fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| parse(DATA)).as_slice()
}

fn parse(src: &'static str) -> Vec<Row> {
    let mut out = Vec::new();
    for (i, line) in src.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&'static str> = line.split('\t').collect();
        if f.len() != 4 {
            panic!("classes.tsv line {}: expected 4 columns, found {}", i + 1, f.len());
        }
        if f[0].is_empty() || f[1].is_empty() {
            panic!("classes.tsv line {}: a word and a class are needed", i + 1);
        }
        out.push(Row { word: f[0], class: f[1], feats: f[2].split_whitespace().collect(), gives: f[3] });
    }
    out
}

/// A token class of a word: its class, its features, the lemma it gives, and how far it is a guess
/// (0 is the sure reading; the chart adds the penalty to the cost of a parse that uses it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cls {
    pub class: &'static str,
    pub feats: Vec<&'static str>,
    pub lemma: Option<&'static str>,
    pub penalty: u8,
}

/// A relational noun whose head and prepositional complement name roles of an event.
/// This is lexical metadata; the clause chart supplies the actual arguments from its parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RelationNoun {
    pub event: &'static str,
    pub head_role: crate::mcl::Role,
    pub preposition: &'static str,
    pub complement_role: crate::mcl::Role,
}

const RELATION_NOUNS: &[(&str, RelationNoun)] = &[(
    "owner",
    RelationNoun {
        event: "own",
        head_role: crate::mcl::Role::Agent,
        preposition: "of",
        complement_role: crate::mcl::Role::Theme,
    },
)];

/// The relation a noun names, when it has a structurally parsed complement.
pub(super) fn relation_noun(lemma: &str) -> Option<RelationNoun> {
    RELATION_NOUNS.iter().find(|(word, _)| *word == lemma).map(|(_, relation)| *relation)
}

/// A word of the line: how it compares (lower case), how it is written, its byte span, whether it is capitalised,
/// and its classes. A word with no class is kept (the chart reads it as an open word, or not at all).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word {
    pub text: String,
    pub orig: String,
    pub span: (usize, usize),
    pub cap: bool,
    pub cls: Vec<Cls>,
}

thread_local! {
    /// The words of the lines asked about and the classes of the words met. Both are made of the text and the lexicon
    /// alone, but for one switch: with the world's graph on, its nouns are words of the lexicon.
    static LINES: RefCell<Store<(String, bool), Vec<Word>>> = const { RefCell::new(Store::new(4096)) };
    static WORDS: RefCell<Store<(String, String, bool), Vec<Cls>>> = const { RefCell::new(Store::new(8192)) };
}

/// The words of a line with their classes, in order. The end of the line is a word of class END with
/// features `q` (a question mark), `stop` (a full stop) or `bang` (an exclamation mark); a line with no
/// mark ends in a word END with all three features and no text.
pub fn classify(text: &str) -> Vec<Word> {
    kept(&LINES, &(text.to_string(), worldgraph_enabled()), || classified(text))
}

fn classified(text: &str) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    for t in tokenize(text) {
        match t.k {
            TK::Punct('?') => close(&mut out, end_mark(&t, "q")),
            TK::Punct('.') => close(&mut out, end_mark(&t, "stop")),
            TK::Punct('!') => close(&mut out, end_mark(&t, "bang")),
            TK::Punct(_) | TK::Cue(_) => {}
            // "No one came.": two words that are one, "nobody"
            TK::Word if t.t == "one" && out.last().is_some_and(|no| no.text == "no") => {
                if let Some(no) = out.pop() {
                    let whole = Tok { t: "nobody".into(), orig: if no.cap { "Nobody".into() } else { "nobody".into() }, s: no.span.0, cap: no.cap, ..t.clone() };
                    let key = (whole.t.clone(), whole.orig.clone(), worldgraph_enabled());
                    out.push(word(&whole, kept(&WORDS, &key, || word_classes(&whole))));
                }
            }
            TK::Num(_) => out.push(word(&t, vec![cls("NUM", &[], None, 0)])),
            TK::Word => {
                let key = (t.t.clone(), t.orig.clone(), worldgraph_enabled());
                out.push(word(&t, kept(&WORDS, &key, || word_classes(&t))));
            }
        }
    }
    // Both words of a capitalised place name can be nouns in isolation.
    // Keep that reading and allow a name only for a recognised pair.
    for j in 1..out.len() {
        if out[j - 1].cap && out[j].cap &&
            super::super::frame::place_name(&[out[j - 1].orig.clone(), out[j].orig.clone()]) {
            for w in &mut out[j - 1..=j] { add(&mut w.cls, cls("NAME", &["3s"], None, 0)); }
        }
        // A name of two words of which one is also a word of the language ("Win Haskley", "Sarner Goods"): beside a
        // word that can only be a name, a capitalised word of an open class may be its other half. At the head of a
        // sentence the capital says nothing, and what the lexicon says of the word stays the first reading (the name is
        // a guess, penalty 2). Inside a sentence the capital is the writer's own mark of a name ("I helped Win Haskley."):
        // there the name is the first reading, and the word of the lexicon the dearer one.
        if out[j - 1].cap && out[j].cap {
            for (name, other) in [(j - 1, j), (j, j - 1)] {
                if super::super::frame::is_name(&out[name].orig) && open_word(&out[other]) {
                    let heads = other == 0 || has(&out[other - 1], "END");
                    if !heads {
                        for c in &mut out[other].cls { c.penalty = c.penalty.saturating_add(1); }
                    }
                    add(&mut out[other].cls, cls("NAME", &["3s"], None, if heads { 2 } else { 0 }));
                }
            }
        }
        // A three-word site is one bounded constituent, never three
        // arbitrary capitalised names. Preserve ordinary noun readings.
        if j >= 2 && out[j - 2..=j].iter().all(|w| w.cap) {
            let span = &mut out[j - 2..=j];
            let label: Vec<_> = span.iter().map(|w| w.orig.clone()).collect();
            if super::super::frame::place_name(&label) && crate::mcl::good_name(&label.join(" ")) {
                // A competing one-word name plus a second noun phrase
                // otherwise wins the equal-cost chart state at the end.
                for c in &mut span[0].cls { c.penalty = c.penalty.saturating_add(1); }
                site(span);
            }
        }
        if j >= 2 && named_with_article(&out[j - 2..=j]) {
            site(&mut out[j - 2..=j]);
        }
    }
    told_names(&mut out);
    if !out.last().is_some_and(|w| has(w, "END")) {
        let len = text.len();
        out.push(Word {
            text: String::new(),
            orig: String::new(),
            span: (len, len),
            cap: false,
            cls: vec![cls("END", &["q", "stop", "bang"], None, 0)],
        });
    }
    out
}

/// Whether every class of the word is one a name is made of (a noun, a verb, a quality), and none says it is a name. A word
/// that says how sure or when ("Maybe Ada has a room.") is no part of a name.
fn open_word(w: &Word) -> bool {
    !w.cls.is_empty() && w.cls.iter().all(|c| matches!(c.class, "N" | "V" | "ADJ"))
}

/// Marks three words as one name of a place.
fn site(span: &mut [Word]) {
    for (w, class) in span.iter_mut().zip(["SITESTART", "SITEMIDDLE", "SITEHEAD"]) {
        add(&mut w.cls, cls(class, &["3s"], None, 0));
    }
}

/// Whether the words are the name of a place.
pub(in crate::english::graph) fn is_site(words: &[Word]) -> bool {
    match words {
        [a, b, c] => has(a, "SITESTART") && has(b, "SITEMIDDLE") && has(c, "SITEHEAD"),
        [a, b] => super::super::frame::place_name(&[a.orig.clone(), b.orig.clone()]),
        _ => false,
    }
}

/// A place called by its name with the article: two words written with a capital ("the Quiet Barrel"), or the name of a
/// family and the kind of place ("the Brantham house").
pub(in crate::english) fn named_with_article(words: &[Word]) -> bool {
    let [the, first, last] = words else { return false };
    // a capital within the line is a name's, of a family the listener need not have heard of
    let called = super::super::frame::is_name(&first.orig) || morph::analyse(&first.text).is_empty();
    let named = called && super::super::frame::is_place(&last.orig);
    the.text == "the" && first.cap && !has(first, "TOLD") && (last.cap || named)
}

/// Whether the word is a pronoun for one not named ("anybody", "nobody"): the grammar reads it, so it is no unknown word.
pub fn classed(word: &str) -> bool {
    classify(word).first().is_some_and(|w| w.cls.iter().any(|c| c.class == "PRON" && c.feats.iter().any(|f| matches!(*f, "indef" | "all" | "none"))))
}

/// A word in the place of a told name is a name, however it is typed: any word after "my name is", "my names" or "call(ed)
/// me", and after "i am" only a word the lexicon does not know. It is marked TOLD, so the reader of names takes a noun too.
fn told_names(out: &mut [Word]) {
    for j in 1..out.len() {
        let before = |n: usize| j.checked_sub(n).map(|i| out[i].text.as_str());
        let (one, two, three) = (before(1), before(2), before(3));
        let named = one == Some("is") && two == Some("name") || one == Some("names") && two == Some("my") || one == Some("called")
            || one == Some("me") && matches!(two, Some("call" | "calls" | "called"));
        let of_self = one == Some("am") && two.is_some_and(|w| w.eq_ignore_ascii_case("i")) && three != Some("where")
            // an unknown word that ends as a quality or a form of a verb does ("bored", "lokking") is no name
            && !["ed", "ing", "ly", "ful", "ous", "ive", "ble"].iter().any(|end| out[j].text.ends_with(end));
        let w = &out[j];
        let hit = super::super::lexicon::lookup(&w.text);
        let unknown = hit.noun.is_none() && hit.verb.is_none() && !has(w, "ADJ") && !has(w, "ADV") && !super::super::lexicon::is_function(&w.text);
        let letters = w.orig.chars().all(char::is_alphabetic) && w.orig.len() > 1;
        if !(letters && (named && !super::super::lexicon::is_function(&w.text) && !has(w, "ADJ") || of_self && unknown)) {
            continue;
        }
        let w = &mut out[j];
        let mut first = w.orig.chars();
        w.orig = first.next().map(|c| c.to_uppercase().chain(first).collect()).unwrap_or_default();
        w.cap = true;
        add(&mut w.cls, cls("NAME", &["3s"], None, 0));
        add(&mut w.cls, cls("TOLD", &[], None, 0));
    }
}

/// The name a line consists of, when it is one name and nothing else ("Harlley.", "Bedre Harlley").
pub(in crate::english) fn named_alone(text: &str) -> Option<String> {
    // a line that is a formula of the language ("Hello.", "Thanks.") is that formula, never somebody's name
    if crate::english::formula::formula(text).is_some() {
        return None;
    }
    let words = classify(text);
    let (end, name) = words.split_last()?;
    let only_name = |w: &Word| w.cap && !w.cls.is_empty() && w.cls.iter().all(|c| c.class == "NAME");
    if !(has(end, "END") && matches!(name.len(), 1 | 2) && name.iter().all(only_name)) {
        return None;
    }
    let label = name.iter().map(|w| w.orig.as_str()).collect::<Vec<_>>().join(" ");
    crate::mcl::good_name(&label).then_some(label)
}

/// Whether the word has the class.
pub fn has(w: &Word, class: &str) -> bool {
    w.cls.iter().any(|c| c.class == class)
}

/// Whether the word has the class with the feature the function words give it (languages/en/function/classes.ron).
pub fn marked(w: &Word, class: &str, feature: &str) -> bool {
    w.cls.iter().any(|c| c.class == class && c.feats.contains(&feature))
}

fn cls(class: &'static str, feats: &[&'static str], lemma: Option<&'static str>, penalty: u8) -> Cls {
    Cls { class, feats: feats.to_vec(), lemma, penalty }
}

fn word(t: &Tok, cls: Vec<Cls>) -> Word {
    Word { text: t.t.clone(), orig: t.orig.clone(), span: (t.s, t.e), cap: t.cap, cls }
}

fn end_mark(t: &Tok, feat: &'static str) -> Word {
    Word { text: t.t.clone(), orig: t.orig.clone(), span: (t.s, t.e), cap: false, cls: vec![cls("END", &[feat], None, 0)] }
}

/// Ends the line with the mark. Marks in a row ("??", "?!", "...") are one end, a question when one of them asks.
fn close(out: &mut Vec<Word>, mark: Word) {
    match out.last_mut() {
        Some(last) if has(last, "END") => {
            if mark.cls.iter().any(|c| c.feats.contains(&"q")) {
                last.cls = mark.cls;
            }
        }
        _ => out.push(mark),
    }
}

/// Adds a class unless the word has one of the same class and features already.
fn add(out: &mut Vec<Cls>, c: Cls) {
    if !out.iter().any(|o| o.class == c.class && o.feats == c.feats) {
        out.push(c);
    }
}

/// The classes of one word of the line.
fn word_classes(t: &Tok) -> Vec<Cls> {
    let mut out: Vec<Cls> = Vec::new();
    // The table's words: every row but the verbs that take an object (those mark a verb below).
    let table: Vec<&Row> = rows().iter().filter(|r| r.word == t.t).collect();
    // a measure ("a bowl of broth") is a noun like any other
    let function = table.iter().any(|r| !matches!(r.class, "VOBJ" | "MEASURE"));
    for r in table.iter().filter(|r| r.class != "VOBJ") {
        let lemma = match r.class {
            "COP" if !r.gives.is_empty() => Some(r.gives),
            "DO" | "HAVE" | "MOD" => Some(r.word),
            _ => None,
        };
        add(&mut out, cls(r.class, &r.feats, lemma, u8::from(r.feats.contains(&"particle"))));
    }
    if number_word(&t.t).is_some() {
        add(&mut out, cls("NUM", &[], None, 0));
    }
    // What the morphology gives: a guess (penalty 2) when the word is also a function word.
    let guess = if function { 2 } else { 0 };
    // A finite form of "be" is the copula and no main verb: "Where is" stops short of its subject.
    let copula = table.iter().any(|r| r.class == "COP");
    for a in morph::analyse(&t.t).into_iter().filter(|a| !(copula && a.cat == Cat::Verb)) {
        let (class, feats): (&'static str, Vec<&'static str>) = match (a.cat, a.features) {
            (Cat::Noun, Features::Noun(n)) => ("N", vec![if n == NForm::Plural { "3p" } else { "3s" }]),
            (Cat::Verb, Features::Verb(f)) => ("V", verb_feats(f)),
            (Cat::Adj, _) => ("ADJ", Vec::new()),
            (Cat::Adv, _) => ("ADV", Vec::new()),
            _ => continue,
        };
        add_lexical(&mut out, class, feats, Some(a.lemma), guess);
    }
    // "goed": a past of a verb that the lexicon spells another way (penalty 3, a learner's form).
    if !out.iter().any(|c| c.class == "V") && t.t.ends_with("ed") {
        let stems = [t.t.strip_suffix("ed"), t.t.strip_suffix('d')];
        for stem in stems.into_iter().flatten() {
            let verb = entries_for(stem).find(|e| e.cat == Cat::Verb);
            if let Some(e) = verb {
                if morph::verb_form(e.lemma, VForm::Past) != t.t {
                    add_lexical(&mut out, "V", vec!["past", "part", "fin"], Some(e.lemma), 3);
                    break;
                }
            }
        }
    }
    if out.iter().any(|c| c.class == "MEASURE") && !out.iter().any(|c| c.class == "N") {
        add(&mut out, cls("N", &[], None, 0));
    }
    if is_name(&t.orig) {
        add(&mut out, cls("NAME", &["3s"], None, 0));
    }
    out
}

/// The features of a verb form, as the chart reads them.
fn verb_feats(f: VForm) -> Vec<&'static str> {
    match f {
        VForm::Base => vec!["base", "fin", "1s", "2s", "1p", "2p", "3p"],
        VForm::Third => vec!["third", "fin", "3s"],
        VForm::Past => vec!["past", "fin"],
        VForm::Participle => vec!["part"],
        VForm::Ing => vec!["ing"],
    }
}

/// Adds a class from the lexicon or from the spelling. A verb whose lemma takes an object (a row of VOBJ)
/// gets the feature `obj`.
fn add_lexical(out: &mut Vec<Cls>, class: &'static str, mut feats: Vec<&'static str>, lemma: Option<&'static str>, penalty: u8) {
    if class == "V" && lemma.is_some_and(|l| rows().iter().any(|r| r.class == "VOBJ" && r.word == l)) {
        feats.push("obj");
    }
    add(out, Cls { class, feats, lemma, penalty });
}

#[cfg(test)]
mod tests {
    /// "Win Haskley", "Sarner Goods": a word of the language written with a capital beside a word that can only be a name.
    #[test]
    fn a_word_of_the_language_beside_a_sure_name_may_be_its_other_half() {
        let named = |text: &str, at: usize| super::has(&super::classify(text)[at], "NAME");
        assert!(named("Win Haskley helped me.", 0) && named("Win Haskley helped me.", 1));
        assert!(named("I went to Sarner Goods.", 4));
        // a word that says how sure is no part of a name, and a word of the language alone is none
        assert!(!named("Maybe Ada has a room.", 0) && !named("Win the game.", 0));
        // inside a sentence the capital marks the name: it is the first reading there, and a guess at the head of the line
        let cost = |text: &str, at: usize| super::classify(text)[at].cls.iter().find(|c| c.class == "NAME").map(|c| c.penalty);
        assert_eq!((cost("I helped Win Haskley today.", 2), cost("Win Haskley helped me.", 0)), (Some(0), Some(2)));
    }

    #[test]
    fn an_indefinite_pronoun_is_no_unknown_word() {
        assert!(super::classed("anybody") && !super::classed("breed") && !super::classed("yours"));
    }
}
