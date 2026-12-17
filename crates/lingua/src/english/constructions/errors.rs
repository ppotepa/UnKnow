//! Errors by profile (packet 6L4): a learner's slips in a line already composed. A slip is made after
//! the composition, never above the speaker's level (`Slip::up_to`), and at the rate the profile's
//! accuracy gives. The default profile (accuracy 1000) never slips, so the text is returned as it is.

use crate::english::irregular::IRREGULAR_VERBS;
use crate::english::morph::{analyse, Cat, Features, VForm};
use crate::mcl::profile::{Level, Profile};
use kernel::{draw_below, stream, Hash64};

/// The kinds of slip.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Slip { Article, Agreement, Tense, Regular, Preposition }

impl Slip {
    /// Every slip.
    pub const ALL: [Slip; 5] = [Slip::Article, Slip::Agreement, Slip::Tense, Slip::Regular, Slip::Preposition];

    /// The highest speaking level that still makes this slip (C1 and C2 make none).
    pub fn up_to(self) -> Level {
        match self {
            Slip::Agreement => Level::A2,
            Slip::Article | Slip::Tense | Slip::Regular => Level::B1,
            Slip::Preposition => Level::B2,
        }
    }
}

const SALT: u64 = 0x6C4_5115;

/// A word of the text: its place in bytes.
struct Tok {
    at: usize,
    end: usize,
}

fn tokens(text: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        let w = c.is_alphabetic() || c == '\'' || c == '\u{2019}';
        match (w, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push(Tok { at: s, end: i });
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push(Tok { at: s, end: text.len() });
    }
    out
}

/// The replacement with the capital of the first letter of the original.
fn like(orig: &str, new: &str) -> String {
    if orig.chars().next().is_some_and(char::is_uppercase) {
        let mut c = new.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
    } else {
        new.to_string()
    }
}

fn replace(text: &str, t: &Tok, new: &str) -> String {
    format!("{}{}{}", &text[..t.at], like(&text[t.at..t.end], new), &text[t.end..])
}

fn regular_past(base: &str) -> String {
    if base.ends_with('e') {
        format!("{base}d")
    } else if base.ends_with('y') && base.len() > 1 && !"aeiou".contains(&base[base.len() - 2..base.len() - 1]) {
        format!("{}ied", &base[..base.len() - 1])
    } else {
        format!("{base}ed")
    }
}

/// The place of a slip: the token and what takes its place (empty: the word goes).
fn places(text: &str, toks: &[Tok], kind: Slip) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        let word = &text[t.at..t.end];
        let low = word.to_lowercase();
        let new: Option<String> = match kind {
            Slip::Article => matches!(low.as_str(), "the" | "a" | "an").then(String::new),
            Slip::Preposition => match low.as_str() {
                "at" => Some("in".to_string()),
                "in" | "on" => Some("at".to_string()),
                _ => None,
            },
            Slip::Agreement => match low.as_str() {
                "is" => Some("are".to_string()),
                "has" => Some("have".to_string()),
                "does" => Some("do".to_string()),
                "doesn't" => Some("don't".to_string()),
                "isn't" => Some("aren't".to_string()),
                _ => {
                    let a = analyse(&low);
                    let third = a.iter().find(|x| x.cat == Cat::Verb && x.features == Features::Verb(VForm::Third));
                    match third {
                        Some(x) if a.iter().all(|y| y.cat == Cat::Verb) && x.lemma != "be" && x.lemma != low => Some(x.lemma.to_string()),
                        _ => None,
                    }
                }
            },
            Slip::Tense => {
                let a = analyse(&low);
                let past = a.iter().find(|x| x.cat == Cat::Verb && x.features == Features::Verb(VForm::Past));
                match past {
                    Some(x) if a.iter().all(|y| y.cat == Cat::Verb && matches!(y.features, Features::Verb(VForm::Past) | Features::Verb(VForm::Participle))) && x.lemma != "be" && x.lemma != low => {
                        Some(x.lemma.to_string())
                    }
                    _ => None,
                }
            }
            Slip::Regular => IRREGULAR_VERBS
                .iter()
                .find(|v| v.1 == low && v.0 != low && v.0 != "be" && analyse(&low).iter().all(|y| y.cat == Cat::Verb))
                .map(|v| regular_past(v.0)),
        };
        if let Some(n) = new {
            out.push((i, n));
        }
    }
    out
}

fn apply(text: &str, toks: &[Tok], (i, new): &(usize, String)) -> String {
    let t = &toks[*i];
    if !new.is_empty() {
        return replace(text, t, new);
    }
    // A word that goes takes one space with it, and the next word takes its capital.
    let rest = text[t.end..].trim_start_matches(' ');
    let head = &text[..t.at];
    let mut r = rest.chars();
    let fixed: String = if text[t.at..t.end].chars().next().is_some_and(char::is_uppercase) && head.is_empty() {
        r.next().map(|f| f.to_uppercase().chain(r).collect()).unwrap_or_default()
    } else {
        rest.to_string()
    };
    format!("{head}{fixed}")
}

/// The line with at most one slip. None when the draw is below the accuracy (and always for a speaker of
/// accuracy 1000 or of level C1 and above); otherwise one slip among those with `up_to() >= p.speak` that has a
/// place in the text, chosen by a second draw, at a place chosen by a third.
pub fn slip(text: &str, p: &Profile, key: u64) -> (String, Option<Slip>) {
    if p.accuracy >= 1000 || draw_below(p.seed, stream::TALK, key, SALT, 0, 1000) < u32::from(p.accuracy) {
        return (text.to_string(), None);
    }
    let toks = tokens(text);
    let open: Vec<(Slip, Vec<(usize, String)>)> = Slip::ALL
        .iter()
        .filter(|k| k.up_to() >= p.speak)
        .map(|k| (*k, places(text, &toks, *k)))
        .filter(|(_, v)| !v.is_empty())
        .collect();
    if open.is_empty() {
        return (text.to_string(), None);
    }
    let (kind, at) = &open[draw_below(p.seed, stream::TALK, key, SALT ^ 1, 0, open.len() as u32) as usize];
    let place = &at[draw_below(p.seed, stream::TALK, key, SALT ^ 2, 0, at.len() as u32) as usize];
    (apply(text, &toks, place), Some(*kind))
}

/// A key for a text: its hash.
pub fn key_of(text: &str) -> u64 {
    Hash64::new().bytes(text.as_bytes()).finish()
}

const PREPOSITIONS: [&str; 10] = ["in", "at", "on", "to", "from", "into", "of", "for", "with", "by"];
const MODALS: [&str; 9] = ["can", "will", "would", "should", "must", "may", "might", "could", "shall"];
const NOT_NAMES: [&str; 22] = [
    "the", "a", "an", "this", "that", "my", "your", "his", "her", "our", "their", "i", "we", "you", "they", "there", "what", "who",
    "where", "when", "how", "why",
];

/// The line with one slip undone, for each kind that has a place (packet 6L4, the reader's side), the cheapest
/// first and at most eight: a regularised past made irregular again ("goed" to "went"), a base form after he,
/// she, it or a name made third person ("he go" to "he goes", "he are" to "he is"), and a missing article
/// before a known noun after a verb or a preposition ("to inn" to "to the inn"). The reader tries each as the
/// line and keeps the first that it reads.
pub fn mend(text: &str) -> Vec<String> {
    let toks = tokens(text);
    let word = |i: usize| text[toks[i].at..toks[i].end].to_string();
    let mut out: Vec<String> = Vec::new();
    // A regular past of an irregular verb.
    for (i, t) in toks.iter().enumerate() {
        let low = text[t.at..t.end].to_lowercase();
        if !low.ends_with("ed") {
            continue;
        }
        if let Some(v) = IRREGULAR_VERBS.iter().find(|v| v.0 != "be" && v.1 != low && regular_past(v.0) == low) {
            out.push(replace(text, &toks[i], v.1));
        }
    }
    // A base form where the subject asks for the third person.
    for i in 1..toks.len() {
        let subject = word(i - 1);
        let sl = subject.to_lowercase();
        let pronoun = matches!(sl.as_str(), "he" | "she" | "it");
        let name = subject.chars().next().is_some_and(char::is_uppercase)
            && !NOT_NAMES.contains(&sl.as_str())
            && i > 0
            && analyse(&sl).is_empty();
        if !(pronoun || name) {
            continue;
        }
        let w = word(i).to_lowercase();
        if MODALS.contains(&w.as_str()) {
            continue;
        }
        let third = match w.as_str() {
            "are" => Some("is".to_string()),
            "have" => Some("has".to_string()),
            "do" => Some("does".to_string()),
            "don't" => Some("doesn't".to_string()),
            "aren't" => Some("isn't".to_string()),
            "go" => Some("goes".to_string()),
            _ => {
                let a = analyse(&w);
                let base = a.iter().any(|x| x.cat == Cat::Verb && x.features == Features::Verb(VForm::Base) && x.lemma == w);
                let only_verb = a.iter().all(|x| x.cat == Cat::Verb);
                (base && only_verb).then(|| crate::english::morph::verb_form(&w, VForm::Third))
            }
        };
        if let Some(n) = third {
            out.push(replace(text, &toks[i], &n));
        }
    }
    // A missing article before a singular noun that follows a verb or a preposition.
    for i in 1..toks.len() {
        let prev = word(i - 1).to_lowercase();
        let w = word(i).to_lowercase();
        let after_verb = PREPOSITIONS.contains(&prev.as_str())
            || analyse(&prev).iter().any(|x| x.cat == Cat::Verb && matches!(x.features, Features::Verb(_)));
        if !after_verb || prev == "to" && analyse(&w).iter().any(|x| x.cat == Cat::Verb) {
            continue;
        }
        let a = analyse(&w);
        let noun = !a.is_empty()
            && a.iter().all(|x| x.cat == Cat::Noun && x.features == Features::Noun(crate::english::morph::NForm::Singular))
            && !crate::english::irregular::UNCOUNTABLE.contains(&w.as_str());
        if noun {
            out.push(format!("{}the {}", &text[..toks[i].at], &text[toks[i].at..]));
        }
    }
    let mut seen: Vec<String> = Vec::new();
    for c in out {
        if c != text && !seen.contains(&c) {
            seen.push(c);
        }
    }
    seen.truncate(8);
    seen
}
