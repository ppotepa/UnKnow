//! Words of talk (docs/lingua.md#words-of-talk): "So, Alta, what do you usually do then?" asks "What do you do?".
//!
//! One layer takes off what people add to a line in talk and gives what stays, the core, with a mark for each
//! thing taken off; `read.rs` reads the core and applies the marks. The words are data, `languages/en/peel.txt`,
//! which says how a row is written. Three kinds of words come off:
//!
//! * noise ("so", "tell me", a name, "then", "exactly", "actually"): the core means what the line means;
//! * what is social (a greeting before a question, "again", ", right?"): the same question, answered in another way;
//! * how often ("usually", "every day"): the core asked as a habit.
//!
//! The line is read left to right and the longest row wins, in the order of the file, so the result is the same on every
//! run. At least two words always stay. Nothing here reads a meaning: this file knows words and commas only, and uses
//! nothing of the crate, so `tools/peel-probe` builds it alone.

use std::cell::Cell;
use std::sync::OnceLock;

const DATA: &str = include_str!("../../../../languages/en/peel.txt");

/// What kind of word of talk a mark is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Before the line: "so", "tell me", "by the way".
    Open,
    /// "hello", "hey", "good morning" before something else.
    Greet,
    /// Who is spoken to: a name, "friend".
    Address,
    /// After the line: "then", "exactly", "if I may ask".
    Tail,
    /// "again" after a question already asked.
    Again,
    /// "..., right?": a statement to be confirmed.
    Tag,
    /// Inside the line: "actually", "the heck".
    Middle,
    /// How often: "usually", "every day".
    Often,
    /// Courtesy round the line: "could you tell me", "..., thanks".
    Soft,
}

/// Where a row of `[soft]` is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Start,
    Any,
    End,
}

/// A wording of courtesy, for the reader of classes (`intents.rs`), which takes them off with this layer on or off.
pub struct Courtesy {
    /// The wording, as a line of the file.
    pub words: String,
    pub place: Place,
    /// Only before a question word ("do you know where ...").
    pub before_wh: bool,
}

/// One thing taken off a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mark {
    pub kind: Kind,
    /// The words as typed.
    pub text: String,
    /// Their bytes in the line.
    pub span: (usize, usize),
    /// How often, 0 to 100, for [`Kind::Often`].
    pub grade: Option<u8>,
}

/// A line without its words of talk.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Peeled {
    /// What stays, with its own end mark.
    pub core: String,
    /// What was taken off, in the order of the line.
    pub marks: Vec<Mark>,
}

impl Peeled {
    pub fn has(&self, kind: Kind) -> bool {
        self.marks.iter().any(|m| m.kind == kind)
    }
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
}

/// The switch of this layer in the reader (this thread): off by default, and with it off every line is read as before.
pub fn set_peel(on: bool) {
    ON.with(|c| c.set(on));
}

/// Whether the reader takes the words of talk off (it does not, by default).
pub fn peel_enabled() -> bool {
    ON.with(|c| c.get())
}

/// The most words of a line this layer looks at.
const MAX_WORDS: usize = 24;

const WH: [&str; 10] = ["what", "who", "whom", "whose", "where", "when", "why", "which", "how", "wat"];
const AUX: [&str; 24] = [
    "do", "does", "did", "is", "are", "am", "was", "were", "have", "has", "had", "can", "could", "will", "would", "shall", "should", "may", "might",
    "must", "dont", "doesnt", "didnt", "isnt",
];
/// Words after which a single word at the end is no address but a part of the line ("Who is my friend?").
const NO_ADDRESS_AFTER: [&str; 68] = [
    "a", "an", "the", "my", "your", "his", "her", "its", "our", "their", "this", "that", "these", "those", "some", "any", "no", "every", "each", "one",
    "of", "to", "for", "with", "from", "by", "in", "on", "at", "about", "like", "as", "and", "or", "but", "good", "best", "old", "new", "dear", "true",
    "is", "are", "be", "am", "was",
    // "He is a close friend.", "Tom is my only friend.": a word that describes the noun after it
    "only", "close", "real", "great", "little", "fellow", "other", "another", "own", "special", "loyal", "faithful", "trusted", "bad", "kind", "same",
    "such", "what", "which", "whose", "first", "last",
];
/// Words that begin a subject: after a question word they make the question one that is told ("Tell me where the inn is.").
const SUBJECT: [&str; 22] = [
    "the", "a", "an", "my", "your", "his", "her", "its", "our", "their", "this", "that", "these", "those", "i", "you", "he", "she", "it", "we", "they", "there",
];
/// Past forms that end the sense of "then" as a word of talk, beside "did", "was", "had" and the words in "-ed".
const PAST: [&str; 28] = [
    "did", "didnt", "was", "wasnt", "had", "went", "came", "said", "saw", "got", "gave", "took", "made", "found", "told", "left", "met", "sold", "bought",
    "brought", "knew", "thought", "heard", "lost", "ate", "slept", "kept", "began",
];
/// Words with which "again" is a time and not a question put again ("When will you come again?").
const AGAIN_IS_TIME: [&str; 18] = [
    "when", "why", "will", "would", "can", "could", "shall", "should", "may", "might", "must", "see", "meet", "come", "go", "visit", "back", "try",
];

struct Row {
    kind: Kind,
    words: Vec<String>,
    question: bool,
    comma: bool,
    comma_or_question: bool,
    not_past: bool,
    after_wh: bool,
    free: bool,
    not_before: Vec<String>,
    not_after: Vec<String>,
    grade: Option<u8>,
    /// A row of `[soft]` that is said at the end of a line.
    last: bool,
}

/// The file: what this layer takes off, the longest first within the order of the file, and the courtesies in their order.
struct Lists {
    rows: Vec<Row>,
    soft: Vec<Courtesy>,
}

fn file() -> &'static Lists {
    static L: OnceLock<Lists> = OnceLock::new();
    L.get_or_init(|| parse(DATA))
}

fn rows() -> &'static [Row] {
    &file().rows
}

/// The wordings of courtesy, in the order of the file.
pub fn courtesies() -> &'static [Courtesy] {
    &file().soft
}

/// Whether a word that ends a sentence is who it is said to ("..., mate") and no part of it, by the list of addresses: for the
/// reader of one sentence, which also reads parts of lines this layer never sees. `before` is the word in front of it.
pub fn addresses(word: &str, before: &str, comma: bool) -> bool {
    let fits = |r: &Row| r.kind == Kind::Address && matches!(r.words.as_slice(), [w] if w == word);
    rows().iter().any(|r| fits(r) && (comma || (r.free && !NO_ADDRESS_AFTER.contains(&before) && !before.contains(is_apostrophe))))
}

fn parse(src: &str) -> Lists {
    let mut out: Vec<Row> = Vec::new();
    let mut soft: Vec<Courtesy> = Vec::new();
    let mut kind = None;
    for raw in src.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            kind = Some(match h {
                "open" => Kind::Open,
                "greet" => Kind::Greet,
                "address" => Kind::Address,
                "tail" => Kind::Tail,
                "again" => Kind::Again,
                "tag" => Kind::Tag,
                "middle" => Kind::Middle,
                "often" => Kind::Often,
                "soft" => Kind::Soft,
                other => panic!("peel.txt: section `{other}`"),
            });
            continue;
        }
        let kind = kind.unwrap_or_else(|| panic!("peel.txt: row `{line}` before a section"));
        let mut row = Row {
            kind, words: Vec::new(), question: false, comma: false, comma_or_question: false, not_past: false, after_wh: false, free: false,
            not_before: Vec::new(), not_after: Vec::new(), grade: None, last: false,
        };
        let (mut place, mut before_wh) = (None, false);
        // which list a plain word goes to: the wording, the words it may not stand before, or after, or the grade
        let mut into = ' ';
        for w in line.split_whitespace() {
            match w {
                "!" | "<" | "=" => into = w.chars().next().unwrap_or(' '),
                "~q" => row.question = true,
                "~c" => row.comma = true,
                "~p" => row.comma_or_question = true,
                "~now" => row.not_past = true,
                "~wh" => row.after_wh = true,
                "~free" => row.free = true,
                "~start" => place = Some(Place::Start),
                "~any" => place = Some(Place::Any),
                "~end" => place = Some(Place::End),
                "~ask" => before_wh = true,
                _ if w.starts_with('~') => panic!("peel.txt: condition `{w}` in `{line}`"),
                _ => match into {
                    '!' => row.not_before.push(w.to_string()),
                    '<' => row.not_after.push(w.to_string()),
                    '=' => row.grade = Some(w.parse().unwrap_or_else(|_| panic!("peel.txt: grade in `{line}`"))),
                    _ => row.words.push(w.to_string()),
                },
            }
        }
        assert!(!row.words.is_empty() && (kind == Kind::Often) == row.grade.is_some(), "peel.txt: row `{line}`");
        assert!((kind == Kind::Soft) == place.is_some(), "peel.txt: place in `{line}`");
        if let Some(place) = place {
            soft.push(Courtesy { words: row.words.join(" "), place, before_wh });
            // A word said at any place is left to the reader of classes. The others come off as noise does: before a
            // question or a comma, and at the end after a comma ("Who says thanks?").
            if place == Place::Any {
                continue;
            }
            row.last = place == Place::End;
            row.comma = row.last;
            row.comma_or_question = !row.last;
        }
        out.push(row);
    }
    out.sort_by_key(|r| std::cmp::Reverse(r.words.len()));
    Lists { rows: out, soft }
}

/// A word of the line: how it compares (lower case, no apostrophes) and where it stands.
struct Tok {
    t: String,
    s: usize,
    e: usize,
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}' | '\u{2018}')
}

/// The words of a line, or none for a line this layer leaves alone: one with a quotation, a picture or a symbol in it.
fn tokens(text: &str) -> Option<Vec<Tok>> {
    let plain = |c: char| c.is_alphanumeric() || c.is_whitespace() || is_apostrophe(c) || matches!(c, '?' | '!' | '.' | ',' | ';' | ':' | '-' | '\u{2013}' | '\u{2014}' | '\u{2026}');
    if !text.chars().all(plain) {
        return None;
    }
    let mut out: Vec<Tok> = Vec::new();
    let mut open = false;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let inside = open && is_apostrophe(c) && chars.peek().is_some_and(|(_, n)| n.is_alphanumeric());
        if !c.is_alphanumeric() && !inside {
            open = false;
            continue;
        }
        if !open {
            out.push(Tok { t: String::new(), s: i, e: i });
            open = true;
        }
        if let Some(t) = out.last_mut() {
            t.e = i + c.len_utf8();
            if !inside {
                t.t.extend(c.to_lowercase());
            }
        }
    }
    (out.len() <= MAX_WORDS).then_some(out)
}

fn is_wh(t: &str) -> bool {
    WH.iter().any(|w| t.strip_prefix(w).is_some_and(|rest| matches!(rest, "" | "s" | "re" | "d" | "ll")))
}

fn is_aux(t: &str) -> bool {
    AUX.contains(&t)
}

fn has(list: &[String], t: &str) -> bool {
    list.iter().any(|w| w == t)
}

/// The line while words are taken off it: the words that stay, by their places in `toks`.
struct Work<'a> {
    text: &'a str,
    toks: &'a [Tok],
    keep: Vec<usize>,
    marks: Vec<Mark>,
}

impl Work<'_> {
    fn t(&self, at: usize) -> &str {
        self.keep.get(at).map_or("", |&i| self.toks[i].t.as_str())
    }

    /// What is written between the word that stays at `at` and the next one that stays.
    fn gap(&self, at: usize) -> &str {
        match (self.keep.get(at), self.keep.get(at + 1)) {
            (Some(&a), Some(&b)) => &self.text[self.toks[a].e..self.toks[b].s],
            _ => "",
        }
    }

    /// Whether a comma, a colon, a dash or the end of a sentence stands after the word at `at`, before the next that stays.
    fn comma(&self, at: usize) -> bool {
        let g = self.gap(at);
        g.contains([',', ';', ':', '.', '?', '!', '\u{2013}', '\u{2014}', '\u{2026}']) || g.contains(" -")
    }

    /// Whether the words from `at` ask: a question word, or an auxiliary with a subject after it.
    fn asks(&self, at: usize) -> bool {
        let (first, second) = (self.t(at), self.t(at + 1));
        (is_wh(first) && !(first == "what" && matches!(second, "a" | "an"))) || (is_aux(first) && !matches!(second, "" | "not"))
    }

    /// Whether the words from `at` ask a question of their own and not one that is told ("Tell me where the inn is."):
    /// a question word followed by the start of a subject is the second.
    fn main_question(&self, at: usize) -> bool {
        let (first, second) = (self.t(at), self.t(at + 1));
        self.asks(at) && !(is_wh(first) && !is_aux(second) && SUBJECT.contains(&second))
    }

    /// Whether the line tells of the past, so that "then" is a time in it.
    fn past(&self) -> bool {
        self.keep.iter().any(|&i| {
            let t = &self.toks[i];
            PAST.contains(&t.t.as_str()) || (t.t == "were" && t.e - t.s == 4) || (t.t.len() > 4 && t.t.ends_with("ed") && !t.t.ends_with("eed") && t.t != "hundred")
        })
    }

    /// Whether the words of a row stand together from `at`, with no comma or end of a sentence between them.
    fn fits(&self, r: &Row, at: usize) -> bool {
        r.words.iter().enumerate().all(|(k, w)| self.t(at + k) == w) && (1..r.words.len()).all(|k| !self.comma(at + k - 1))
    }

    /// Whether the word that stays at `at` is written with an apostrophe in it ("Alta's friend").
    fn apostrophe(&self, at: usize) -> bool {
        self.keep.get(at).is_some_and(|&i| self.text[self.toks[i].s..self.toks[i].e].chars().any(is_apostrophe))
    }

    fn names_at(&self, at: usize, names: &[String]) -> usize {
        (at..self.keep.len()).take_while(|&k| has(names, self.t(k))).count()
    }

    /// Whether everything from `at` on is an address: "Hello, my friend." is a greeting and no more.
    fn only_address(&self, at: usize, names: &[String]) -> bool {
        let left = self.keep.len() - at;
        self.names_at(at, names) == left || rows().iter().any(|r| r.kind == Kind::Address && r.words.len() == left && self.fits(r, at))
    }

    fn take(&mut self, kind: Kind, at: usize, n: usize, grade: Option<u8>) {
        let (a, b) = (self.keep[at], self.keep[at + n - 1]);
        let span = (self.toks[a].s, self.toks[b].e);
        self.marks.push(Mark { kind, text: self.text[span.0..span.1].to_string(), span, grade });
        self.keep.drain(at..at + n);
    }

    /// Takes one thing off the start of the line.
    fn start(&mut self, names: &[String]) -> bool {
        for r in rows() {
            let n = r.words.len();
            if !(matches!(r.kind, Kind::Open | Kind::Greet | Kind::Address) || (r.kind == Kind::Soft && !r.last)) || self.keep.len() < n + 2 || !self.fits(r, 0) {
                continue;
            }
            let (comma, asks) = (self.comma(n - 1), self.asks(n));
            // "So do I.", "But are you?": a whole reply, not a question with a word of talk before it
            let reply = self.keep.len() == n + 2 && is_aux(self.t(n));
            let words = match r.kind {
                Kind::Address => (comma || (r.free && asks && self.marks.iter().any(|m| m.kind == Kind::Greet))).then_some(n),
                // "Hello there, Alta.", "Hello again.": the word after the greeting is a part of it
                Kind::Greet => {
                    let n = n + usize::from(!comma && matches!(self.t(n), "there" | "again" | "all"));
                    ((!r.comma || comma) && self.keep.len() >= n + 2 && !self.only_address(n, names)).then_some(n)
                }
                _ => (!reply && (!r.question || asks) && (!r.comma || comma) && (!r.comma_or_question || comma || self.main_question(n)) && !has(&r.not_before, self.t(n)))
                    .then_some(n),
            };
            if let Some(words) = words {
                self.take(r.kind, 0, words, None);
                return true;
            }
        }
        let n = self.names_at(0, names);
        if n > 0 && self.keep.len() >= n + 2 && (self.comma(n - 1) || is_wh(self.t(n))) {
            self.take(Kind::Address, 0, n, None);
            return true;
        }
        false
    }

    /// Takes one thing off the end of the line.
    fn end(&mut self, names: &[String]) -> bool {
        let len = self.keep.len();
        for r in rows() {
            let n = r.words.len();
            if !(matches!(r.kind, Kind::Tail | Kind::Address | Kind::Again | Kind::Tag) || (r.kind == Kind::Soft && r.last)) || len < n + 2 || !self.fits(r, len - n) {
                continue;
            }
            let at = len - n;
            let (comma, before) = (self.comma(at - 1), self.t(at - 1));
            let ok = match r.kind {
                Kind::Address => comma || (r.free && !NO_ADDRESS_AFTER.contains(&before) && !self.apostrophe(at - 1)),
                Kind::Again => is_wh(self.t(0)) && !self.keep.iter().any(|&i| AGAIN_IS_TIME.contains(&self.toks[i].t.as_str())),
                _ => {
                    (!r.question || self.asks(0)) && (!r.comma || comma) && (!r.comma_or_question || comma || self.main_question(0))
                        && !has(&r.not_after, before) && !(r.not_past && self.past())
                        // a tag asks: "You are a baker, right?", and not "Go left, right."
                        && (r.kind != Kind::Tag || self.text[self.toks[self.keep[len - 1]].e..].contains('?'))
                }
            };
            if ok {
                self.take(r.kind, at, n, None);
                return true;
            }
        }
        // A name at the end is an address only after a comma: "Where is Alta?" asks about her.
        let n = self.keep.iter().rev().take_while(|&&i| has(names, &self.toks[i].t)).count();
        if n > 0 && len >= n + 2 && self.comma(len - n - 1) {
            self.take(Kind::Address, len - n, n, None);
            return true;
        }
        false
    }

    /// Takes off one word of how often from anywhere, or one filler from inside.
    fn inside(&mut self) -> bool {
        let len = self.keep.len();
        for r in rows() {
            let n = r.words.len();
            if !matches!(r.kind, Kind::Middle | Kind::Often) || len < n + 2 {
                continue;
            }
            for at in 0..=len - n {
                if !self.fits(r, at) {
                    continue;
                }
                let (before, after) = (if at > 0 { self.t(at - 1) } else { "" }, self.t(at + n));
                let place = r.kind == Kind::Often || (at > 0 && at + n < len);
                let commas = !r.comma || (at > 0 && self.comma(at - 1) && self.comma(at + n - 1));
                let wh = !r.after_wh || (at == 1 && is_wh(before));
                if place && commas && wh && !has(&r.not_after, before) && !has(&r.not_before, after) {
                    self.take(r.kind, at, n, r.grade);
                    return true;
                }
            }
        }
        false
    }

    /// The words that stay, written as one sentence. None when an end of a sentence is left inside it: a line of several
    /// sentences is the business of the reader of sequences.
    fn core(&self) -> Option<String> {
        let (&first, &last) = (self.keep.first()?, self.keep.last()?);
        let mut out = String::with_capacity(self.text.len());
        for (k, &i) in self.keep.iter().enumerate() {
            let w = &self.text[self.toks[i].s..self.toks[i].e];
            // the first letter is a capital again where the line began with one
            let capital = k == 0 && i > 0 && self.text[self.toks[0].s..].starts_with(char::is_uppercase);
            let mut c = w.chars();
            match c.next() {
                Some(a) if capital => {
                    out.extend(a.to_uppercase());
                    out.push_str(c.as_str());
                }
                _ => out.push_str(w),
            }
            if i == last {
                break;
            }
            // between two words that stood together their own space and comma; where something stood between them a space
            let next = self.keep[k + 1];
            let gap = &self.text[self.toks[i].e..self.toks[next].s];
            if gap.contains(['.', '?', '!', '\u{2026}']) {
                return None;
            }
            out.push_str(if next > i + 1 { " " } else { gap });
        }
        // its own end mark: the one written after it, else the one the line ends with
        let mark = |s: &str| s.chars().find(|c| matches!(c, '?' | '!' | '.'));
        let after = self.toks.get(last + 1).map_or(self.text.len(), |t| t.s);
        let mut end = mark(&self.text[self.toks[last].e..after]).or_else(|| self.toks.last().and_then(|t| mark(&self.text[t.e..])));
        // "You are the baker, right?": the question mark is the tag's
        if end == Some('?') && self.marks.iter().any(|m| m.kind == Kind::Tag) && !(is_wh(&self.toks[first].t) || is_aux(&self.toks[first].t)) {
            end = Some('.');
        }
        out.extend(end);
        Some(out)
    }
}

/// The line without its words of talk, or none when it has none. `names` are the names the line may be spoken to
/// (the listener's and the speaker's own), whole or word by word, in any case.
pub fn peel(text: &str, names: &[&str]) -> Option<Peeled> {
    let toks = tokens(text)?;
    let names: Vec<String> = names.iter().flat_map(|n| n.split_whitespace()).map(|n| n.chars().filter(|c| !is_apostrophe(*c)).flat_map(char::to_lowercase).collect()).collect();
    let mut w = Work { text, toks: &toks, keep: (0..toks.len()).collect(), marks: Vec::new() };
    while w.start(&names) || w.end(&names) || w.inside() {}
    if w.marks.is_empty() {
        return None;
    }
    let core = w.core()?;
    let mut marks = w.marks;
    marks.sort_by_key(|m| m.span.0);
    Some(Peeled { core, marks })
}

/// A line of several sentences with the noise taken off each ("I am Tom. So what do you do, mate?"), or none when it is one
/// sentence or nothing came off. A sentence with more than noise on it (a greeting, a tag, how often) stays as it is typed:
/// such a mark speaks of its own sentence, and the marks of a line are those of the whole line.
pub fn peel_each(text: &str, names: &[&str]) -> Option<Peeled> {
    let parts = sentences(text);
    if parts.len() < 2 {
        return None;
    }
    let (mut core, mut marks) = (Vec::new(), Vec::new());
    for (from, to) in parts {
        let piece = &text[from..to];
        let noise = |p: &Peeled| p.marks.iter().all(|m| matches!(m.kind, Kind::Open | Kind::Address | Kind::Tail | Kind::Middle | Kind::Soft));
        match peel(piece, names).filter(noise) {
            Some(p) => {
                core.push(p.core);
                marks.extend(p.marks.into_iter().map(|m| Mark { span: (m.span.0 + from, m.span.1 + from), ..m }));
            }
            None => core.push(piece.trim().to_string()),
        }
    }
    (!marks.is_empty()).then(|| Peeled { core: core.join(" "), marks })
}

/// The sentences of a line by their places, each with its end mark: an end mark counts when a space or the end follows it.
fn sentences(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut from, mut ended) = (0, false);
    for (i, c) in text.char_indices() {
        if ended && c.is_whitespace() {
            out.push((from, i));
            from = i;
        }
        ended = matches!(c, '.' | '?' | '!' | '\u{2026}');
    }
    out.push((from, text.len()));
    out.retain(|&(a, b)| text[a..b].contains(char::is_alphanumeric));
    out
}

/// Whether the file has this wording, whatever its conditions (for the tests that keep the lists of the readers in step).
#[cfg(test)]
pub(crate) fn lists(wording: &str) -> bool {
    let ws: Vec<&str> = wording.split_whitespace().collect();
    rows().iter().any(|r| r.words.iter().map(String::as_str).eq(ws.iter().copied()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core(line: &str) -> String {
        peel(line, &["Alta", "Reed"]).map_or_else(|| line.to_string(), |p| p.core)
    }

    fn kinds(line: &str) -> Vec<Kind> {
        peel(line, &["Alta", "Reed"]).map_or_else(Vec::new, |p| p.marks.iter().map(|m| m.kind).collect())
    }

    #[test]
    fn the_words_of_talk_come_off_in_any_number() {
        for line in [
            "So what do you do?", "Well, what do you do?", "Tell me, what do you do?", "Alta, what do you do?", "What do you do, friend?", "What do you do mate?",
            "What do you do then?", "What do you do, eh?", "What do you do exactly?", "What exactly do you do?", "What do you actually do?",
            "What the heck do you do?", "So, Alta, what do you do then?", "By the way, what do you do, if I may ask?", "Hey friend, what do you do exactly?",
            "Hey! What do you do?", "What do you do? Tell me.", "And what do you do, Alta Reed?", "What do you do, like I said"
        ] {
            if line.ends_with("said") {
                assert_eq!(core(line), line, "words the file does not have stay");
            } else {
                assert_eq!(core(line), "What do you do?", "{line}");
            }
        }
        assert_eq!(core("so what do you do"), "what do you do", "the case and the missing mark stay");
    }

    #[test]
    fn each_thing_taken_off_is_kept_as_a_mark_with_its_place() {
        let line = "Hey, Alta, what do you usually do then?";
        let p = peel(line, &["Alta"]).expect("peeled");
        assert_eq!(p.core, "What do you do?");
        let got: Vec<(Kind, &str)> = p.marks.iter().map(|m| (m.kind, m.text.as_str())).collect();
        assert_eq!(got, [(Kind::Greet, "Hey"), (Kind::Address, "Alta"), (Kind::Often, "usually"), (Kind::Tail, "then")]);
        for m in &p.marks {
            assert_eq!(&line[m.span.0..m.span.1], m.text);
        }
        assert_eq!(p.marks[2].grade, Some(80));
        assert!(p.has(Kind::Often) && !p.has(Kind::Tag));
    }

    #[test]
    fn a_word_that_means_something_stays() {
        for line in [
            "So what?", "Hello, Alta.", "Hello, my friend.", "So long, stranger!", "Well done, Alta!", "What happened then?", "Where did you go then?", "How often do you bake?",
            "Say that again.", "When will you come again?", "Who is the boss?", "Is he your friend?", "Where is Alta?", "So do I.", "Tell me about yourself.", "Yes, I do.",
            "I have a question about the mill.", "Is that right?", "It is not really mine.", "What do you do?", "And you?", "Hello", "", "?!",
        ] {
            let stays = core(line);
            // an address after a comma may go, the rest of the line stays
            let bare = line.replace(", stranger", "").replace(", Alta!", "!");
            assert!(stays == line || stays == bare, "{line} -> {stays}");
        }
        assert_eq!(core("What does \"then\" mean, friend?"), "What does \"then\" mean, friend?", "a quotation is left alone");
        assert_eq!(core("I am Tom. Who are you then?"), "I am Tom. Who are you then?", "two sentences are not one");
    }

    #[test]
    fn a_word_of_talk_that_is_part_of_the_line_stays() {
        // a question that is told is not a question with a word before it
        assert_eq!(core("Tell me where the inn is."), "Tell me where the inn is.");
        assert_eq!(core("Can I ask where the inn is?"), "Can I ask where the inn is?");
        assert_eq!(core("Tell me where is the inn?"), "Where is the inn?");
        // a word to the one spoken to is not the noun it describes
        for line in ["Tom is my only friend.", "He is a close friend.", "Tom is Alta's friend.", "Who is Tom\u{2019}s mate?"] {
            assert_eq!(core(line), line, "{line}");
        }
        // the words of one wording stand together
        assert_eq!(core("Hello, there is bread."), "There is bread.");
        assert_eq!(kinds("Hello, there is bread."), [Kind::Greet]);
        assert_eq!(core("Hello there, Alta."), "Hello there.");
        assert_eq!(core("Hello again, Alta."), "Hello again.");
        assert_eq!(core("Hello there, what do you do?"), "What do you do?");
        // a tag asks
        assert_eq!(core("Go left, right."), "Go left, right.");
        assert_eq!(core("I need bread, yes."), "I need bread, yes.");
        assert_eq!(core("You work here, no?"), "You work here.");
        // "generally" is a frequency, but not in "generally speaking"
        assert_eq!(core("Generally speaking, what do you do?"), "Generally speaking, what do you do?");
        assert_eq!(core("What do you generally do?"), "What do you do?");
    }

    #[test]
    fn courtesy_comes_off_and_a_told_question_keeps_it() {
        assert_eq!(core("Could you tell me, what do you do?"), "What do you do?");
        assert_eq!(kinds("Could you please tell me what is your name?"), [Kind::Soft]);
        assert_eq!(core("What do you do, thanks?"), "What do you do?");
        assert_eq!(core("Who says thanks?"), "Who says thanks?");
        assert_eq!(core("Could you tell me where the inn is?"), "Could you tell me where the inn is?");
        assert_eq!(courtesies().len(), 49);
        assert!(courtesies().iter().any(|c| c.words == "please" && c.place == Place::Any && !c.before_wh));
    }

    #[test]
    fn each_sentence_of_a_line_loses_its_own_noise() {
        let each = |line: &str| peel_each(line, &["Alta", "Reed"]);
        let p = each("I am Tom. So what do you do, mate?").expect("noise came off");
        assert_eq!(p.core, "I am Tom. What do you do?");
        for m in &p.marks {
            assert_eq!(&"I am Tom. So what do you do, mate?"[m.span.0..m.span.1], m.text);
        }
        assert_eq!(each("So what do you do, mate?"), None, "one sentence is the other reader's");
        assert_eq!(each("I am Tom. What do you do?"), None, "nothing came off");
        // how often speaks of its own sentence, so that sentence stays
        assert_eq!(each("So, I am Tom. Do you usually work here?").map(|p| p.core), Some("I am Tom. Do you usually work here?".to_string()));
        // the point in a number ends nothing
        assert_eq!(each("It costs 3.50. Well, who are you?").map(|p| p.core), Some("It costs 3.50. Who are you?".to_string()));
    }

    #[test]
    fn an_address_is_told_from_a_part_of_the_sentence() {
        assert!(addresses("mate", "do", false) && addresses("stranger", "bread", true));
        assert!(!addresses("stranger", "do", false) && !addresses("lad", "the", false) && !addresses("friend", "alta's", false));
        assert!(!addresses("bread", "some", true));
    }

    #[test]
    fn again_and_a_tag_are_social() {
        assert_eq!((core("What was your name again?").as_str(), kinds("What was your name again?")), ("What was your name?", vec![Kind::Again]));
        assert_eq!((core("You are the baker, right?").as_str(), kinds("You are the baker, right?")), ("You are the baker.", vec![Kind::Tag]));
        assert_eq!(core("What do you do, right?"), "What do you do?");
        assert_eq!(core("You're the baker, aren't you?"), "You're the baker.");
    }

    #[test]
    fn how_often_comes_off_from_anywhere() {
        for (line, want) in [
            ("What do you usually do?", "What do you do?"), ("Usually, what do you do?", "What do you do?"), ("Do you feed the hens every day?", "Do you feed the hens?"),
            ("Do you go to the mill most days?", "Do you go to the mill?"), ("Do you often bake bread?", "Do you bake bread?"),
        ] {
            assert_eq!(core(line), want);
            assert_eq!(kinds(line), [Kind::Often], "{line}");
        }
    }

    #[test]
    fn the_file_is_read_and_every_section_has_rows() {
        for k in [Kind::Open, Kind::Greet, Kind::Address, Kind::Tail, Kind::Again, Kind::Tag, Kind::Middle, Kind::Often] {
            assert!(rows().iter().any(|r| r.kind == k), "{k:?}");
        }
        for r in rows() {
            assert!(r.words.iter().all(|w| w.chars().all(|c| c.is_lowercase() || c.is_ascii_digit())), "lower case, no apostrophes: {:?}", r.words);
        }
        assert!(lists("tell me") && !lists("the mill"));
    }
}
