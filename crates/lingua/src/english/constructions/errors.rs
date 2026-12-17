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
