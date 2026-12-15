//! Hedges and softeners (packet 5L4): "I think", "maybe", "probably", "as far as I know" give the
//! certainty of the line, "please", "would you mind", "if you don't mind" its polite manner. Both
//! are read from the formulas of 5L8 ([`super::super::super::formula`]), at the start of the line
//! or at its end, or as a single adverb inside it; what is left is read as the line.

use super::super::super::formula::{Does, Kind};
use super::super::super::Certainty;
use super::super::super::Register;
use crate::mcl::Certainty as MC;

/// A line with its hedges and softeners taken off.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peeled {
    pub rest: String,
    pub certainty: Option<Certainty>,
    pub polite: bool,
}

pub(super) fn certainty(c: MC) -> Certainty {
    match c {
        MC::Sure => Certainty::Sure,
        MC::Think => Certainty::Think,
        MC::Heard => Certainty::Heard,
        MC::Guess => Certainty::Guess,
        MC::DontKnow => Certainty::DontKnow,
    }
}

/// The words of a line with their byte spans, the marks on their ends left out of the span.
fn units(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, ch) in text.char_indices().chain(std::iter::once((text.len(), ' '))) {
        if ch.is_whitespace() {
            if let Some(s) = start.take() {
                let w = &text[s..i];
                let trimmed = w.trim_end_matches(|c: char| ",.!?;:".contains(c));
                out.push((s, s + trimmed.len().max(1).min(w.len())));
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    out
}

/// Softeners that open a request: they are read as a request ([`super::request`]), not peeled, for
/// what remains would be a statement ("you could spare some bread").
const OPENERS: [&str; 7] = [
    "would you mind",
    "could you possibly",
    "would you be so kind",
    "i was wondering if",
    "would it be possible",
    "do you think you could",
    "i'd appreciate it if",
];

/// Lead-ins the table of formulas lacks, with the certainty each gives (none: it only frames the
/// line, as "to be honest" and "never mind" do, and is left out).
const EXTRA: [(&str, Option<Certainty>); 9] = [
    ("in my opinion", Some(Certainty::Think)),
    ("it goes without saying", Some(Certainty::Sure)),
    ("it goes without saying that", Some(Certainty::Sure)),
    ("as far as i can tell", Some(Certainty::Think)),
    ("to be honest", None),
    ("to tell you the truth", None),
    ("never mind", None),
    ("i promise", None),
    ("i gather", Some(Certainty::Think)),
];

/// What a text is when it is a hedge or a softener: a certainty, or politeness.
fn kind_of(text: &str) -> Option<(Option<Certainty>, bool)> {
    let key = key_of(text);
    if let Some((_, c)) = EXTRA.iter().find(|(t, _)| *t == key) {
        return Some((*c, false));
    }
    table().get(&key).copied()
}

/// A text without case, final mark or extra spacing, and with a curly apostrophe made straight.
fn key_of(text: &str) -> String {
    let t = text.trim().trim_end_matches(|c: char| ",.!?;:".contains(c)).to_lowercase().replace('\u{2019}', "'");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

type Entry = (Option<Certainty>, bool);

/// The hedges and softeners of the table of formulas, by key, made once.
fn table() -> &'static std::collections::HashMap<String, Entry> {
    static T: std::sync::OnceLock<std::collections::HashMap<String, Entry>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut m = std::collections::HashMap::new();
        for f in super::super::super::formula::readings() {
            if OPENERS.contains(&key_of(f.text).as_str()) {
                continue;
            }
            match (f.kind, f.does) {
                (_, Does::Certainty(c)) => {
                    m.insert(key_of(f.text), (Some(certainty(c)), false));
                }
                (Kind::Softener, Does::Register(Register::Polite)) => {
                    m.insert(key_of(f.text), (None, true));
                }
                _ => {}
            }
        }
        m
    })
}

/// The words that carry a certainty or politeness alone, inside a line.
fn adverb(w: &str) -> Option<(Option<Certainty>, bool)> {
    Some(match w.to_lowercase().as_str() {
        "probably" => (Some(Certainty::Think), false),
        "maybe" | "perhaps" => (Some(Certainty::Guess), false),
        "apparently" => (Some(Certainty::Heard), false),
        "please" | "kindly" | "possibly" => (None, true),
        _ => return None,
    })
}

fn trim_start(s: &str) -> &str {
    let mut s = s.trim_start_matches(|c: char| c.is_whitespace() || ",;:".contains(c));
    if let Some(r) = s.strip_prefix("that ") {
        s = r;
    }
    s
}

/// The line with its leading and trailing hedges and softeners and its single hedge adverbs taken
/// off, and what they said. The line itself when there is none, or when nothing would remain.
pub fn peel(text: &str) -> Peeled {
    let mut rest = text.trim().to_string();
    let mut certainty = None;
    let mut polite = false;
    let mark = rest.chars().last().filter(|c| ".?!".contains(*c));
    for _ in 0..3 {
        let u = units(&rest);
        let mut done = false;
        // the front
        for k in (1..=6.min(u.len().saturating_sub(1))).rev() {
            let prefix = &rest[..u[k - 1].1];
            if let Some((c, p)) = kind_of(prefix) {
                let after = trim_start(&rest[u[k - 1].1..]).to_string();
                if after.chars().any(char::is_alphanumeric) {
                    certainty = certainty.or(c);
                    polite |= p;
                    rest = after;
                    done = true;
                    break;
                }
            }
        }
        if done {
            continue;
        }
        // the end
        let u = units(&rest);
        for k in (1..=5.min(u.len().saturating_sub(1))).rev() {
            let from = u[u.len() - k].0;
            if let Some((c, p)) = kind_of(&rest[from..]) {
                let before = rest[..from].trim_end_matches(|c: char| c.is_whitespace() || ",;:".contains(c)).to_string();
                if before.chars().any(char::is_alphanumeric) {
                    certainty = certainty.or(c);
                    polite |= p;
                    rest = format!("{before}{}", mark.unwrap_or('.'));
                    done = true;
                    break;
                }
            }
        }
        if !done {
            break;
        }
    }
    // a single adverb inside the line
    let u = units(&rest);
    if u.len() > 1 {
        for (i, (s, e)) in u.iter().enumerate() {
            if i == 0 && u.len() < 3 {
                continue;
            }
            if let Some((c, p)) = adverb(&rest[*s..*e]) {
                certainty = certainty.or(c);
                polite |= p;
                let before = rest[..*s].trim_end().to_string();
                let after = rest[*e..].trim_start_matches(|c: char| c == ',' || c.is_whitespace()).to_string();
                rest = if after.is_empty() || after.starts_with(['.', '?', '!']) {
                    format!("{before}{after}")
                } else {
                    format!("{before} {after}")
                };
                break;
            }
        }
    }
    if !rest.chars().any(char::is_alphanumeric) {
        return Peeled { rest: text.to_string(), certainty: None, polite: false };
    }
    Peeled { rest, certainty, polite }
}

/// Hedges are peeled before the kinds are tried (see [`super::read`]); this kind never reads a
/// line by itself.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peels_the_front_the_end_and_the_middle() {
        let p = peel("I think the bread is good.");
        assert_eq!((p.rest.as_str(), p.certainty, p.polite), ("the bread is good.", Some(Certainty::Think), false));
        let p = peel("Maybe later.");
        assert_eq!(p.rest, "later.");
        let p = peel("The bread is probably good.");
        assert_eq!((p.rest.as_str(), p.certainty), ("The bread is good.", Some(Certainty::Think)));
        let p = peel("I'd rather not talk about it, if you don't mind.");
        assert_eq!((p.rest.as_str(), p.polite), ("I'd rather not talk about it.", true));
        let p = peel("Give me bread, please.");
        assert_eq!((p.rest.as_str(), p.polite), ("Give me bread.", true));
        let p = peel("I'm afraid I can't pay you right now.");
        assert_eq!((p.rest.as_str(), p.certainty), ("I can't pay you right now.", Some(Certainty::Think)));
        let p = peel("I don't know.");
        assert_eq!(p.rest, "I don't know.");
    }
}
