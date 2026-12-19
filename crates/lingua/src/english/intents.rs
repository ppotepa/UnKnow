//! Paraphrase classes (the gap audit, packets 1 and 5): a data file, `data/intents.txt`, says which
//! wordings of a line mean one thing, and what line the reader already reads for it.
//!
//! The file is read once into plain vectors in file order (no hash map, no floats, no clock), and a
//! line is matched left to right with the first way that fits, so the result is the same on every
//! run. The words of courtesy that come off a line first ("could you tell me", "please") are the section `[soft]` of
//! `languages/en/peel.txt` (peel.rs). Four kinds of section:
//!
//! ```text
//! [casual]            exact spellings -> words:  whats = what is
//! [lead]              what repeats an earlier line:  as i said
//! [words]             @job = job | work | trade        a class of words, used in patterns; the world's files add
//!                     to some of them (classes.rs)
//! [intent name]       canonical: What do you do?       the line the reader reads
//!                     what (is|are) your @job          a pattern of the whole line
//!                     how do you {x} a living > ...    a pattern with its own canonical line
//! ```
//!
//! A pattern is words, `(a|b|c)` a choice (words of one choice may be several), `[x y]` optional
//! words, `@class` a class of `[words]`, and `{name}` a slot of one to three words that the
//! canonical line repeats (`{n}` is one number). The whole line must match. Where several patterns
//! match, the one with most words of its own wins, then the earlier in the file. A class is used
//! only where the line as typed has no clean reading, unless it is marked `always` (`[intent job always]`):
//! those replace a reading the line has, because that reading is a wrong one or one that nothing answers.

use std::sync::OnceLock;

const DATA: &str = include_str!("../../data/intents.txt");

/// A word of the line: how it compares (lowercase) and how it is copied into a canonical line.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Word {
    t: String,
    o: String,
}

#[derive(Clone, Debug)]
enum Part {
    Lit(String),
    /// Choices, each a sequence of words (an optional part has an empty one last).
    Alt(Vec<Vec<String>>),
    Slot(String, Option<Vec<String>>),
    Number(String),
}

#[derive(Clone, Debug)]
struct Pattern {
    parts: Vec<Part>,
    /// The canonical line of this row, or none for the intent's own.
    canonical: Option<String>,
    /// Words of its own, for the tie between two patterns.
    weight: usize,
}

#[derive(Clone, Debug)]
struct Intent {
    name: String,
    soft: bool,
    reads: String,
    examples: Vec<String>,
    canonical: String,
    patterns: Vec<Pattern>,
}

#[derive(Clone, Debug)]
struct Soft {
    parts: Vec<Part>,
    before_wh: bool,
}

struct Data {
    casual: Vec<(String, Vec<String>)>,
    start: Vec<Soft>,
    any: Vec<Soft>,
    end: Vec<Soft>,
    lead: Vec<Soft>,
    intents: Vec<Intent>,
}

/// What a class gave for a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matched {
    /// The class.
    pub name: String,
    /// The line the reader reads in its place.
    pub line: String,
    /// Whether the class is used only when the line as typed has no clean reading.
    pub soft: bool,
}

const WH: &[&str] = &["what", "where", "who", "whom", "whose", "when", "how", "which", "why", "if", "whether"];
/// Words a slot does not start with.
const SLOT_NOT_FIRST: &[&str] = &[
    "is", "are", "am", "was", "were", "do", "does", "did", "can", "could", "will", "would", "to", "in", "on", "at", "for", "of", "and", "or", "you", "i", "we", "it", "them", "that",
    "this", "these", "those", "one", "me", "my", "your", "he", "she", "they", "yes", "no", "not", "please", "thanks",
];

const NUMBERS: &[&str] = &[
    "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "twenty", "a", "an", "some", "few",
];

/// The file, with its classes of words as they are written or, with the graph of the world on, filled from it (classes.rs).
fn data() -> &'static Data {
    static WRITTEN: OnceLock<Data> = OnceLock::new();
    static FILLED: OnceLock<Data> = OnceLock::new();
    if super::classes::filled() {
        FILLED.get_or_init(|| parse(DATA, super::classes::more))
    } else {
        WRITTEN.get_or_init(|| parse(DATA, |_| Vec::new()))
    }
}

fn words_of(s: &str) -> Vec<String> {
    s.split_whitespace().map(|w| w.to_string()).collect()
}

/// The words of a pattern with the casual spellings written out, as the line's words are.
fn spelled(ws: Vec<String>, casual: &[(String, Vec<String>)]) -> Vec<String> {
    let mut out = Vec::new();
    for w in ws {
        match casual.iter().find(|(k, _)| *k == w) {
            Some((_, to)) => out.extend(to.iter().cloned()),
            None => out.push(w),
        }
    }
    out
}

/// A pattern text into parts; `classes` are the `[words]` classes read so far.
fn pattern(src: &str, classes: &[(String, Vec<Vec<String>>)], casual: &[(String, Vec<String>)]) -> (Vec<Part>, usize) {
    let mut parts = Vec::new();
    let mut weight = 0;
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let close = |open: char, shut: char, from: usize| -> usize {
            let mut j = from;
            while j < chars.len() && chars[j] != shut {
                j += 1;
            }
            assert!(j < chars.len(), "intents.txt: {open} not closed in `{src}`");
            assert!(!chars[from..j].iter().any(|c| matches!(c, '(' | '[' | '{')), "intents.txt: nested {open} in `{src}`");
            j
        };
        match c {
            '(' => {
                let j = close('(', ')', i + 1);
                let body: String = chars[i + 1..j].iter().collect();
                let alts: Vec<Vec<String>> = body.split('|').map(|a| spelled(words_of(a.trim()), casual)).collect();
                weight += alts.iter().map(|a| a.len()).min().unwrap_or(0);
                parts.push(Part::Alt(alts));
                i = j + 1;
            }
            '[' => {
                let j = close('[', ']', i + 1);
                let body: String = chars[i + 1..j].iter().collect();
                let mut alts: Vec<Vec<String>> = body.split('|').map(|a| spelled(words_of(a.trim()), casual)).collect();
                alts.push(Vec::new());
                parts.push(Part::Alt(alts));
                i = j + 1;
            }
            '{' => {
                let j = close('{', '}', i + 1);
                let name: String = chars[i + 1..j].iter().collect();
                if name == "n" {
                    parts.push(Part::Number(name));
                } else if let Some((n, class)) = name.split_once(':') {
                    // `{place:placen}`: the last word of the slot is one of the class
                    let c = classes.iter().find(|(k, _)| k == class).unwrap_or_else(|| panic!("intents.txt: no class {class}"));
                    parts.push(Part::Slot(n.to_string(), Some(c.1.iter().filter_map(|a| a.last().cloned()).collect())));
                } else {
                    parts.push(Part::Slot(name, None));
                }
                i = j + 1;
            }
            '@' => {
                let mut j = i + 1;
                while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                    j += 1;
                }
                let name: String = chars[i + 1..j].iter().collect();
                let class = classes.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("intents.txt: no class @{name}"));
                weight += class.1.iter().map(|a| a.len()).min().unwrap_or(0);
                parts.push(Part::Alt(class.1.clone()));
                i = j;
            }
            _ => {
                let mut j = i;
                while j < chars.len() && !chars[j].is_whitespace() && !matches!(chars[j], '(' | '[' | '{' | '@') {
                    j += 1;
                }
                let w: String = chars[i..j].iter().collect();
                for x in spelled(vec![w], casual) {
                    weight += 1;
                    parts.push(Part::Lit(x));
                }
                i = j;
            }
        }
    }
    (parts, weight)
}

/// `more` gives the words of a class beside those its row writes.
fn parse(src: &str, more: fn(&str) -> Vec<Vec<String>>) -> Data {
    let mut d = Data { casual: Vec::new(), start: Vec::new(), any: Vec::new(), end: Vec::new(), lead: Vec::new(), intents: Vec::new() };
    let mut classes: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    let mut section = String::new();
    for raw in src.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')).filter(|h| matches!(*h, "casual" | "words" | "lead") || h.starts_with("intent ")) {
            section = h.trim().to_string();
            if let Some(rest) = section.strip_prefix("intent ") {
                let mut it = rest.split_whitespace();
                let name = it.next().unwrap_or("").to_string();
                let soft = !it.any(|w| w == "always");
                d.intents.push(Intent { name, soft, reads: String::new(), examples: Vec::new(), canonical: String::new(), patterns: Vec::new() });
            }
            continue;
        }
        match section.as_str() {
            "casual" => {
                let (k, v) = line.split_once('=').unwrap_or_else(|| panic!("intents.txt: casual row `{line}`"));
                d.casual.push((k.trim().to_string(), words_of(v)));
            }
            "words" => {
                let (k, v) = line.split_once('=').unwrap_or_else(|| panic!("intents.txt: words row `{line}`"));
                let name = k.trim().trim_start_matches('@').to_string();
                let mut list: Vec<Vec<String>> = v.split('|').map(|a| words_of(a.trim())).collect();
                list.extend(more(&name));
                classes.push((name, list));
            }
            "lead" => {
                let (parts, _) = pattern(line, &classes, &d.casual);
                d.lead.push(Soft { parts, before_wh: false });
            }
            s if s.starts_with("intent ") => {
                let it = d.intents.last_mut().expect("intent");
                if let Some(c) = line.strip_prefix("canonical:") {
                    it.canonical = c.trim().to_string();
                } else if let Some(c) = line.strip_prefix("reads:") {
                    it.reads = c.trim().to_string();
                } else if let Some(c) = line.strip_prefix("e:") {
                    it.examples.push(c.trim().to_string());
                } else {
                    let (p, canon) = match line.split_once('>') {
                        Some((p, c)) => (p.trim(), Some(c.trim().to_string())),
                        None => (line, None),
                    };
                    let (parts, weight) = pattern(p, &classes, &d.casual);
                    it.patterns.push(Pattern { parts, canonical: canon, weight });
                }
            }
            other => panic!("intents.txt: row `{line}` in section `{other}`"),
        }
    }
    // The courtesies, with their casual spellings written out as the line's are.
    for c in super::peel::courtesies() {
        let (parts, _) = pattern(&c.words, &[], &d.casual);
        let s = Soft { parts, before_wh: c.before_wh };
        match c.place {
            super::peel::Place::Start => d.start.push(s),
            super::peel::Place::Any => d.any.push(s),
            super::peel::Place::End => d.end.push(s),
        }
    }
    for i in &d.intents {
        assert!(!i.canonical.is_empty() || i.patterns.iter().all(|p| p.canonical.is_some()), "intents.txt: intent {} has no canonical line", i.name);
    }
    d
}

// ---- the words of a line ----

fn lower(s: &str) -> String {
    s.chars().flat_map(|c| c.to_lowercase()).collect()
}

/// The words of a line: punctuation and apostrophes gone, case folded for comparing, the casual
/// spellings written out.
fn words(text: &str) -> Vec<Word> {
    // A line with a picture, an emoticon or a symbol in it is not a wording: the cue is part of the line.
    if text.chars().any(|c| !(c.is_alphanumeric() || c.is_whitespace() || matches!(c, '?' | '!' | '.' | ',' | '\'' | '"' | '-' | '\u{2019}' | '\u{2018}' | '\u{201C}' | '\u{201D}'))) {
        return Vec::new();
    }
    let mut raw: Vec<String> = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c.is_alphanumeric() {
            cur.push(c);
        } else if matches!(c, '\'' | '\u{2019}' | '\u{2018}') && !cur.is_empty() {
            // kept inside a word: "we're" is a form of its own, an odd one loses it below
            cur.push('\'');
        } else if !cur.is_empty() {
            raw.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        raw.push(cur);
    }
    let d = data();
    let mut out = Vec::new();
    for w in raw {
        let w = w.trim_end_matches('\'').to_string();
        let t = lower(&w);
        // a form with its apostrophe is looked up as it is; a form with none in the table loses it
        let t = if d.casual.iter().any(|(k, _)| *k == t) { t } else { t.replace('\'', "") };
        let w = if t.contains('\'') { w } else { w.replace('\'', "") };
        // "heeeello" and "pleeease": three of a letter are one
        let t = squeeze(&t);
        if let Some((_, to)) = d.casual.iter().find(|(k, _)| *k == t) {
            for x in to {
                out.push(Word { t: x.clone(), o: x.clone() });
            }
        } else {
            // a name keeps its capital; shouting and odd case are folded
            let o = if t == lower(&w) && w.chars().skip(1).all(|c| !c.is_uppercase()) { w } else { t.clone() };
            out.push(Word { t, o });
        }
    }
    out
}

/// Three or more of one letter in a row become one ("pleeease" is "pleease" here, then the
/// casual rows may list it); two are kept.
fn squeeze(w: &str) -> String {
    let c: Vec<char> = w.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let mut j = i;
        while j < c.len() && c[j] == c[i] {
            j += 1;
        }
        let run = if c[i].is_alphabetic() && j - i >= 3 { 1 } else { j - i };
        for _ in 0..run {
            out.push(c[i]);
        }
        i = j;
    }
    out
}

// ---- matching ----

type Caps = Vec<(String, Vec<String>)>;

/// The end of the first way the parts match from `at`, filling `caps`; with `whole` the line must end there.
fn walk(parts: &[Part], toks: &[Word], at: usize, whole: bool, caps: &mut Caps) -> Option<usize> {
    let Some((first, rest)) = parts.split_first() else {
        return if !whole || at == toks.len() { Some(at) } else { None };
    };
    match first {
        Part::Lit(w) => {
            if toks.get(at).is_some_and(|t| t.t == *w) {
                walk(rest, toks, at + 1, whole, caps)
            } else {
                None
            }
        }
        Part::Alt(alts) => {
            for a in alts {
                if at + a.len() <= toks.len() && a.iter().zip(&toks[at..]).all(|(x, t)| *x == t.t) {
                    let mark = caps.len();
                    if let Some(e) = walk(rest, toks, at + a.len(), whole, caps) {
                        return Some(e);
                    }
                    caps.truncate(mark);
                }
            }
            None
        }
        Part::Number(name) => {
            let t = toks.get(at)?;
            if t.t.chars().all(|c| c.is_ascii_digit()) || NUMBERS.contains(&t.t.as_str()) {
                let mark = caps.len();
                caps.push((name.clone(), vec![t.o.clone()]));
                if let Some(e) = walk(rest, toks, at + 1, whole, caps) {
                    return Some(e);
                }
                caps.truncate(mark);
            }
            None
        }
        Part::Slot(name, last) => {
            for n in 1..=3 {
                if at + n > toks.len() {
                    break;
                }
                if last.as_ref().is_some_and(|l| !l.contains(&toks[at + n - 1].t)) {
                    continue;
                }
                // a slot is a thing or a place, never a verb or a pronoun (those go to the readers of the context)
                if SLOT_NOT_FIRST.contains(&toks[at].t.as_str()) {
                    break;
                }
                let mark = caps.len();
                caps.push((name.clone(), toks[at..at + n].iter().map(|t| t.o.clone()).collect()));
                if let Some(e) = walk(rest, toks, at + n, whole, caps) {
                    return Some(e);
                }
                caps.truncate(mark);
            }
            None
        }
    }
}

fn fill(canonical: &str, caps: &Caps) -> String {
    let mut out = String::new();
    let mut rest = canonical;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else { break };
        let name = &rest[i + 1..i + j];
        if let Some((_, w)) = caps.iter().find(|(n, _)| n == name) {
            out.push_str(&w.join(" "));
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

fn is_wh(w: &Word) -> bool {
    WH.contains(&w.t.as_str())
}

/// The line without its politeness wrappers.
fn soften(toks: Vec<Word>) -> Vec<Word> {
    let d = data();
    let mut toks = toks;
    loop {
        let mut changed = false;
        for s in &d.start {
            let mut caps = Vec::new();
            if let Some(e) = walk(&s.parts, &toks, 0, false, &mut caps) {
                if e > 0 && e < toks.len() && (!s.before_wh || is_wh(&toks[e])) {
                    toks.drain(..e);
                    changed = true;
                    break;
                }
            }
        }
        if !changed {
            break;
        }
    }
    loop {
        let mut changed = false;
        for s in &d.end {
            let n = toks.len();
            for from in 0..n {
                let mut caps = Vec::new();
                if from > 0 && walk(&s.parts, &toks, from, true, &mut caps).is_some() {
                    toks.truncate(from);
                    changed = true;
                    break;
                }
            }
            if changed {
                break;
            }
        }
        if !changed {
            break;
        }
    }
    for s in &d.any {
        let mut at = 0;
        while at < toks.len() {
            let mut caps = Vec::new();
            match walk(&s.parts, &toks, at, false, &mut caps) {
                Some(e) if e > at && toks.len() > e - at => {
                    toks.drain(at..e);
                }
                _ => at += 1,
            }
        }
    }
    toks
}

/// The class a line belongs to and the line to read in its place, if any.
pub fn canonical(text: &str) -> Option<Matched> {
    let d = data();
    let plain = words(text);
    if plain.is_empty() || plain.len() > 14 {
        return None;
    }
    let soft = soften(plain.clone());
    let mut forms = vec![plain];
    if !soft.is_empty() && soft != forms[0] {
        forms.push(soft);
    }
    // (weight, intent index, pattern index) of the best; the earlier form and the earlier row win ties.
    let mut best: Option<(usize, usize, Matched)> = None;
    for toks in &forms {
        for (ii, intent) in d.intents.iter().enumerate() {
            for p in &intent.patterns {
                let mut caps = Vec::new();
                if walk(&p.parts, toks, 0, true, &mut caps).is_some() {
                    let line = fill(p.canonical.as_deref().unwrap_or(&intent.canonical), &caps);
                    if best.as_ref().is_none_or(|(w, _, _)| p.weight > *w) {
                        best = Some((p.weight, ii, Matched { name: intent.name.clone(), line, soft: intent.soft }));
                    }
                }
            }
        }
    }
    best.map(|(_, _, m)| m)
}

/// The line written out: casual spellings and wrappers gone, and the line's own end mark kept.
/// None when that is the line as it stands.
pub fn respelled(text: &str) -> Option<String> {
    let plain = words(text);
    let toks = soften(plain.clone());
    if toks.is_empty() {
        return None;
    }
    // only a changed word counts: commas and case alone are the reader's own business
    let typed: Vec<String> = text.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(lower).collect();
    if typed == toks.iter().map(|t| t.t.clone()).collect::<Vec<_>>() {
        return None;
    }
    let mut out = toks.iter().map(|t| t.o.as_str()).collect::<Vec<_>>().join(" ");
    let mark = text.trim_end().chars().rev().find(|c| matches!(c, '?' | '!' | '.'));
    if let Some(m) = mark {
        out.push(if m == '?' { '?' } else { '.' });
    }
    if out == text.trim() {
        None
    } else {
        Some(out)
    }
}

/// The line to read in place of `line` by the first of a person's own rules (pattern, canonical line) that fits the whole
/// line. The rules are compiled with the file's own pattern compiler on each call (a person holds a handful at most); the end
/// marks of a pattern are dropped, as the words of a line have none.
pub fn match_extra(line: &str, rules: &[(String, String)]) -> Option<String> {
    if rules.is_empty() {
        return None;
    }
    let toks = words(line);
    if toks.is_empty() || toks.len() > 14 {
        return None;
    }
    for (pat, canonical) in rules {
        let src: String = pat.chars().filter(|c| !matches!(c, '?' | '!' | '.' | ',')).flat_map(|c| c.to_lowercase()).collect();
        let braces = src.matches('{').count();
        if src.contains(['(', '[', '@', ':']) || braces != src.matches('}').count() || braces > 1 {
            continue;
        }
        let (parts, _) = pattern(&src, &[], &[]);
        let mut caps = Vec::new();
        if walk(&parts, &toks, 0, true, &mut caps).is_some() {
            return Some(fill(canonical, &caps));
        }
    }
    None
}

/// The names of the classes, in file order (for the tests and the notes).
pub fn names() -> Vec<&'static str> {
    data().intents.iter().map(|i| i.name.as_str()).collect()
}

/// The canonical line of a class, as the file gives it.
pub fn canonical_of(name: &str) -> Option<&'static str> {
    data().intents.iter().find(|i| i.name == name).map(|i| i.canonical.as_str())
}

/// What a class says of its canonical line (act and verb), and the examples it lists.
pub fn spec(name: &str) -> Option<(&'static str, &'static [String])> {
    data().intents.iter().find(|i| i.name == name).map(|i| (i.reads.as_str(), i.examples.as_slice()))
}

/// The line without a lead-in that repeats what was said ("As I said, ..."): what is left of the typed
/// text, from the first word after the lead. None when the line has no such lead or nothing follows it.
pub fn lead_rest(text: &str) -> Option<String> {
    let d = data();
    if d.lead.is_empty() {
        return None;
    }
    // the words with the byte where each one ends
    let mut toks: Vec<Word> = Vec::new();
    let mut ends: Vec<usize> = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        if c.is_alphanumeric() {
            start.get_or_insert(i);
        } else if let Some(b) = start.take() {
            let w = &text[b..i];
            toks.push(Word { t: lower(w), o: w.to_string() });
            ends.push(i);
        }
    }
    for l in &d.lead {
        let mut caps = Vec::new();
        if let Some(n) = walk(&l.parts, &toks, 0, false, &mut caps) {
            if n > 0 && n < toks.len() {
                let rest = text[ends[n - 1]..].trim_start_matches(|c: char| !c.is_alphanumeric());
                if !rest.is_empty() {
                    return Some(rest.to_string());
                }
            }
        }
    }
    None
}
