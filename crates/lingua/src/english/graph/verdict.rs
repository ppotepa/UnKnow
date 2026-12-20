//! What is right or wrong with a line, and how a villager asks about it (docs/lingua.md#chart-reader).
//!
//! A line cut short is asked about by the open slot it stops at ("Where is what?"); a word the grammar does
//! not know is asked about by the class its slot needs ("What is a zorb?"). A slip (agreement, a verb form)
//! is a verdict beside the reading: the line is still read.

/// The slot a line stops at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Subject,
    Verb,
    Predicate,
    Noun,
    AfterPrep,
    Complement,
    Other,
}

/// What is the trouble with a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The line stops at an open slot. `said` are its words as written; `verb` and `need` are the verb and
    /// the roles it needs, when the slot is the object of a verb.
    Open { slot: Slot, said: Vec<String>, verb: Option<String>, need: Option<String> },
    /// A word the grammar cannot place, by the class its slot needs.
    Unknown { span: (usize, usize), class: String },
    /// A word the grammar does not expect here.
    Unexpected { span: (usize, usize), expected: Vec<String> },
}

/// The trouble, and whether the reader is sure of it (a certain trouble replaces a reading that is not sure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub kind: Kind,
    pub certain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlipKind {
    Agreement,
    VerbForm,
}

/// A mistake in a line that is read anyway: its span, and the words that would be right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slip {
    pub kind: SlipKind,
    pub span: (usize, usize),
    pub better: String,
}

/// What the grammar says of a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Correct,
    Slip(Vec<Slip>),
    Broken(Trouble),
    Unread,
}

/// The question a villager asks about a trouble, with a capital and a question mark; `None` when no question
/// names the trouble (an unexpected word, or a slot that is not asked about).
pub fn question(t: &Trouble, line: &str) -> Option<String> {
    match &t.kind {
        Kind::Open { slot, said, verb, need } => {
            if said.is_empty() && *slot != Slot::Complement {
                return None;
            }
            match slot {
                Slot::Subject => Some(ask(with_what(said.clone()))),
                Slot::Verb | Slot::Predicate => Some(ask(with_what(flipped(said)))),
                Slot::Noun => {
                    let last = said.last()?.clone();
                    Some(ask(with_what(flipped(&[last]))))
                }
                Slot::AfterPrep => Some(ask(after_prep(said))),
                Slot::Complement => {
                    let verb = verb.as_deref()?;
                    let wh = complement_wh(need.as_deref().unwrap_or(""));
                    Some(ask(vec![verb.to_string(), wh.to_string()]))
                }
                Slot::Other => None,
            }
        }
        Kind::Unknown { span, class } => {
            let word = line.get(span.0..span.1)?.to_lowercase();
            // "What is a zorb?" asks about a thing, so only after "the", "a" or "my"; elsewhere the word may be a mass
            // noun or no noun at all, and "What do you mean, fun?" is always right.
            let before = line.get(..span.0)?.split_whitespace().next_back().map(str::to_lowercase);
            let thing = matches!(before.as_deref(), Some("a" | "an" | "the" | "my" | "your" | "his" | "her" | "our" | "their"));
            if class == "N" && thing {
                if word.chars().count() > 3 && word.ends_with('s') && !word.ends_with("ss") {
                    Some(ask(vec!["what".into(), "are".into(), word]))
                } else {
                    let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
                    Some(ask(vec!["what".into(), "is".into(), article.into(), word]))
                }
            } else {
                Some(ask(vec!["what".into(), "do".into(), "you".into(), "mean,".into(), word]))
            }
        }
        Kind::Unexpected { .. } => None,
    }
}

/// The words with "what" at the end (the question word of a slot of a thing).
fn with_what(mut words: Vec<String>) -> Vec<String> {
    words.push("what".into());
    words
}

/// The question after a preposition: "To do what?" after a verb of wanting, "To where?", "From where?", else "With what?".
fn after_prep(said: &[String]) -> Vec<String> {
    let lower: Vec<String> = said.iter().map(|w| w.to_lowercase()).collect();
    let last = lower.last().map(String::as_str).unwrap_or("");
    let before = lower.len().checked_sub(2).map(|i| lower[i].as_str());
    const WANTS: [&str; 13] =
        ["want", "wants", "wanted", "like", "need", "needs", "have", "has", "going", "try", "trying", "hope", "plan"];
    if last == "to" && before.is_some_and(|b| WANTS.contains(&b)) {
        return vec!["to".into(), "do".into(), "what".into()];
    }
    if matches!(last, "to" | "from") {
        return vec![last.to_string(), "where".into()];
    }
    vec![last.to_string(), "what".into()]
}

/// Which question word a verb's missing object takes, by the roles it needs (a whole word of `need`).
fn complement_wh(need: &str) -> &'static str {
    let roles: Vec<&str> = need.split(|c: char| !c.is_alphabetic()).collect();
    let has = |r: &str| roles.contains(&r);
    if has("recipient") && !has("theme") {
        "who"
    } else if has("goal") || has("place") || has("source") {
        "where"
    } else {
        "what"
    }
}

/// The words of a line with the speaker and the one spoken to changed places: "I" becomes "you", "you" "I",
/// "me" "you", "my" "your", "mine" "yours", "myself" "yourself", "am" "are". Then "are" beside the new "I" is "am",
/// "were" beside the new "I" is "was", and "was" beside the new "you" is "were". The other words stay as written.
pub fn flipped(words: &[String]) -> Vec<String> {
    let mut out: Vec<String> = words.iter().map(|w| swap(w)).collect();
    for i in 0..out.len() {
        let beside = |word: &str| (i > 0 && out[i - 1] == word) || out.get(i + 1).is_some_and(|n| n == word);
        let next = match out[i].to_lowercase().as_str() {
            "are" if beside("I") => "am",
            "were" if beside("I") => "was",
            "was" if beside("you") => "were",
            _ => continue,
        };
        out[i] = next.to_string();
    }
    out
}

fn swap(w: &str) -> String {
    match w.to_lowercase().as_str() {
        "i" => "you".into(),
        "you" => "I".into(),
        "me" => "you".into(),
        "my" => "your".into(),
        "your" => "my".into(),
        "mine" => "yours".into(),
        "yours" => "mine".into(),
        "myself" => "yourself".into(),
        "yourself" => "myself".into(),
        "am" => "are".into(),
        _ => w.to_string(),
    }
}

/// Whether a subject and a verb agree: the person and number tags (1s to 3p) of the two share one, or either side
/// has none.
pub fn agrees(subject: &[&str], verb: &[&str]) -> bool {
    const PERSONS: [&str; 6] = ["1s", "2s", "3s", "1p", "2p", "3p"];
    let s: Vec<&str> = subject.iter().copied().filter(|t| PERSONS.contains(t)).collect();
    let v: Vec<&str> = verb.iter().copied().filter(|t| PERSONS.contains(t)).collect();
    s.is_empty() || v.is_empty() || s.iter().any(|t| v.contains(t))
}

/// A question from its words: a capital for the first word, "I" always a capital, a question mark at the end.
fn ask(words: Vec<String>) -> String {
    let mut words: Vec<String> = words.into_iter().map(|w| if w == "i" { "I".to_string() } else { w }).collect();
    if let Some(first) = words.first_mut() {
        let mut chars = first.chars();
        if let Some(h) = chars.next() {
            *first = h.to_uppercase().collect::<String>() + chars.as_str();
        }
    }
    format!("{}?", words.join(" "))
}
