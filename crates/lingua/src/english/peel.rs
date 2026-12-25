//! Words of talk (docs/lingua.md 22.18): "So, Alta, what do you usually do then?" asks "What do you do?".
//!
//! One layer takes off what people add to a line in talk and gives what stays, the core, with a mark for each
//! thing taken off; `read.rs` reads the core and applies the marks. The words are data, `languages/en/discourse/peel.ron`,
//! which says how a row is written. Three kinds of words come off:
//!
//! * noise ("so", "tell me", a name, "then", "exactly", "actually"): the core means what the line means;
//! * what is social (a greeting before a question, "again", ", right?"): the same question, answered in another way;
//! * how often ("usually", "every day"): the core asked as a habit.
//!
//! The line is read left to right and the longest row wins, in the order of the file, so the result is the same on every
//! run. At least two words always stay. Nothing here reads a meaning: this file knows words and commas only, and uses
//! nothing of the crate, so `tools/peel-probe` builds it alone.
//!
//! Each row has a [`Sort`] in the file: a filler or a hedge comes off silently, and a focus, a time or a place that comes off
//! is a loss the reader can see ([`Peeled::losses`]). The rows themselves are read in `peel/table.rs`.

use std::cell::Cell;

const DATA: &str = include_str!(concat!(env!("OUT_DIR"), "/en/peel.txt"));

pub use crate::peel_kinds::{Kind};

/// Where a row of `[soft]` is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    Start,
    Any,
    End,
}

/// The sort of a word of talk, the first word of each row of the file: noise and softening come off silently, and a
/// restriction, a time, or a place that comes off is a loss the reader reports ([`Peeled::losses`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    /// No effect on what the line says: "so", "well", "actually", "really".
    Filler,
    /// A softening or a courtesy of the speaker: "please", "may I ask", "I was wondering".
    Hedge,
    /// A restriction, contrast or emphasis: "exactly", "just", "and", a tag question.
    Focus,
    /// A time or how often: "then", "again", "usually".
    Time,
    /// A place: "over here".
    Place,
}

impl Sort {
    /// Whether taking it off is a loss the reader reports.
    pub fn is_loss(self) -> bool {
        matches!(self, Sort::Focus | Sort::Time | Sort::Place)
    }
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
    /// The sort of the row the words came from.
    pub sort: Sort,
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

    /// The marks whose taking off is a loss the reader reports (a focus, a time, a place); fillers and hedges are not.
    pub fn losses(&self) -> Vec<&Mark> {
        self.marks.iter().filter(|m| m.sort.is_loss()).collect()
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

const WH: [&str; 10] = word_list!(PEEL_WH);
const AUX: [&str; 24] = word_list!(PEEL_AUX);
/// Words after which a single word at the end is no address but a part of the line ("Who is my friend?").
// "He is a close friend.", "Tom is my only friend.": a word that describes the noun after it
const NO_ADDRESS_AFTER: [&str; 68] = word_list!(PEEL_NO_ADDRESS_AFTER);
/// Words that begin a subject: after a question word they make the question one that is told ("Tell me where the inn is.").
const SUBJECT: [&str; 22] = word_list!(PEEL_SUBJECT);
/// Past forms that end the sense of "then" as a word of talk, beside "did", "was", "had" and the words in "-ed".
const PAST: [&str; 28] = word_list!(PEEL_PAST);
/// Words with which "again" is a time and not a question put again ("When will you come again?").
const AGAIN_IS_TIME: [&str; 18] = word_list!(PEEL_AGAIN_IS_TIME);

#[path = "peel/table.rs"]
mod table;
pub use table::{addresses, courtesies};
pub(crate) use table::topic_opener;
#[cfg(test)]
pub(crate) use table::lists;
use table::{rows, Row};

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

    fn take(&mut self, kind: Kind, sort: Sort, at: usize, n: usize, grade: Option<u8>) {
        let (a, b) = (self.keep[at], self.keep[at + n - 1]);
        let span = (self.toks[a].s, self.toks[b].e);
        self.marks.push(Mark { kind, text: self.text[span.0..span.1].to_string(), span, grade, sort });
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
            // "Yes, I do.": the word before a short answer is part of it
            let reply = self.keep.len() == n + 2 && (is_aux(self.t(n)) || is_aux(self.t(n + 1)));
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
                self.take(r.kind, r.sort, 0, words, None);
                return true;
            }
        }
        let n = self.names_at(0, names);
        if n > 0 && self.keep.len() >= n + 2 && (self.comma(n - 1) || is_wh(self.t(n))) {
            self.take(Kind::Address, Sort::Filler, 0, n, None);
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
                        // "I am a baker, are you?" asks back: nobody tags their own statement with "you"
                        && !(r.kind == Kind::Tag && self.t(len - 1) == "you" && matches!(self.t(0), "i" | "we" | "im" | "ive" | "ill"))
                }
            };
            if ok {
                self.take(r.kind, r.sort, at, n, None);
                return true;
            }
        }
        // A name at the end is an address only after a comma: "Where is Alta?" asks about her.
        let n = self.keep.iter().rev().take_while(|&&i| has(names, &self.toks[i].t)).count();
        if n > 0 && len >= n + 2 && self.comma(len - n - 1) {
            self.take(Kind::Address, Sort::Filler, len - n, n, None);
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
                    self.take(r.kind, r.sort, at, n, r.grade);
                    return true;
                }
            }
        }
        false
    }

    /// "The bread, is it fresh?": a thing named before a comma, with its pronoun after it, is taken off to stand in the
    /// pronoun's place. Gives the pronoun and what is written for it.
    fn fronted(&mut self) -> Option<(String, String)> {
        let comma = (1..FRONTED_WORDS).find(|&at| self.comma(at))?;
        if !DETERMINERS.contains(&self.t(0)) || self.keep.len() < comma + 3 {
            return None;
        }
        let at = (comma + 1..self.keep.len()).find(|&at| {
            let (word, before) = (self.t(at), self.t(at - 1));
            // "Is there any?", "There is none.": that "there" is no place
            matches!(word, "it" | "he" | "she") || (word == "there" && !matches!(before, "is" | "are") && !matches!(self.t(at + 1), "is" | "are"))
        })?;
        let pronoun = self.t(at).to_string();
        let way = pronoun == "there" && GOING.contains(&self.t(at - 1));
        let (first, last) = (self.keep[0], self.keep[comma]);
        let named = &self.text[self.toks[first].s..self.toks[last].e];
        let mut chars = named.chars();
        let lower: String = chars.next().into_iter().flat_map(char::to_lowercase).chain(chars).collect();
        let thing = if way { format!("to {lower}") } else { lower };
        self.take(Kind::Open, Sort::Filler, 0, comma + 1, None);
        Some((pronoun, thing))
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

/// Whether the word alone opens, greets or softens a line, so that its capital makes it nobody's name.
pub fn talk_word(word: &str) -> bool {
    let alone = |r: &Row| matches!(r.kind, Kind::Open | Kind::Greet | Kind::Middle) && matches!(r.words.as_slice(), [w] if w == word);
    rows().iter().any(alone) || courtesies().iter().any(|c| c.words == word)
}

/// Whether the word is one of talk by itself: any one-word row of any section of the table, whatever its conditions. A
/// listener holds such a word, so it is never taken for one it does not know.
pub fn holds_word(word: &str) -> bool {
    let w: String = word.chars().filter(|c| !is_apostrophe(*c)).flat_map(char::to_lowercase).collect();
    table::one_word(&w) || courtesies().iter().any(|c| c.words == w)
}

/// The most words of a thing named before a comma, and the words such a naming starts with.
const FRONTED_WORDS: usize = 3;
const DETERMINERS: [&str; 9] = ["the", "this", "that", "my", "your", "his", "her", "our", "their"];
/// Verbs of going, after which "there" is a way to the place.
const GOING: [&str; 4] = ["get", "go", "walk", "come"];

/// The core with the first `pronoun` written as `thing`, with a capital where it opens the line.
fn in_place(core: &str, pronoun: &str, thing: &str) -> String {
    let mut done = false;
    let words: Vec<String> = core
        .split(' ')
        .enumerate()
        .map(|(k, w)| {
            let bare = w.trim_end_matches(|c: char| !c.is_alphanumeric());
            if done || !bare.eq_ignore_ascii_case(pronoun) {
                return w.to_string();
            }
            done = true;
            let mut said = thing.chars();
            let said: String = match said.next() {
                Some(c) if k == 0 => c.to_uppercase().chain(said).collect(),
                first => first.into_iter().chain(said).collect(),
            };
            format!("{said}{}", &w[bare.len()..])
        })
        .collect();
    words.join(" ")
}

/// The line without its words of talk, or none when it has none. `names` are the names the line may be spoken to
/// (the listener's and the speaker's own), whole or word by word, in any case.
pub fn peel(text: &str, names: &[&str]) -> Option<Peeled> {
    let toks = tokens(text)?;
    let names: Vec<String> = names.iter().flat_map(|n| n.split_whitespace()).map(|n| n.chars().filter(|c| !is_apostrophe(*c)).flat_map(char::to_lowercase).collect()).collect();
    let mut w = Work { text, toks: &toks, keep: (0..toks.len()).collect(), marks: Vec::new() };
    while w.start(&names) || w.end(&names) || w.inside() {}
    let fronted = w.fronted();
    if w.marks.is_empty() {
        return None;
    }
    let mut core = w.core()?;
    if let Some((pronoun, thing)) = fronted {
        core = in_place(&core, &pronoun, &thing);
    }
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

#[cfg(test)]
mod tests;
#[cfg(test)]
mod loss_tests;
