//! Surface wording for a listener's request to clarify a line.

use super::Repair;
use crate::plan::{Clarification, ClarificationStyle, ClarificationWords};

/// Compatibility names for goods that have no corresponding physical kind.
const GOODS: [&str; 18] = ["cheese", "butter", "ale", "beer", "wine", "honey", "cake", "pie", "soup", "sugar", "oil", "ham", "sausage", "cider", "jam", "tea", "cream", "fruit"];

/// The word of a span of the line, lower case.
fn word(line: &str, span: (usize, usize)) -> String {
    line.get(span.0..span.1).unwrap_or("").trim().to_lowercase()
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// What was caught of a line with words lost ("..."): "The bakery, you said?"
fn half_heard(line: &str) -> Option<String> {
    if !line.contains("...") {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let clean = |w: &str| w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
    let caught = words.windows(2).find(|w| matches!(clean(w[0]).as_str(), "the" | "a" | "an") && clean(w[1]).len() > 2 && !w[1].contains("..."));
    if let Some(w) = caught {
        return Some(format!("{} {}, you said?", cap(&clean(w[0])), clean(w[1])));
    }
    let best = words.iter().map(|w| clean(w)).filter(|w| w.len() > 3).max_by_key(|w| w.len())?;
    Some(format!("{}, you said?", cap(&best)))
}

/// The pronoun of a person in the line, when the reference that could not be settled is one.
fn is_person_ref(line: &str) -> bool {
    line.split(|c: char| !c.is_alphabetic()).any(|w| matches!(w.to_lowercase().as_str(), "he" | "she" | "him" | "her" | "his" | "hers" | "they" | "them"))
}

pub fn request(repair: Option<&Repair>) -> Clarification<'_> {
    match repair {
        Some(Repair::UnknownWord((start, end)) | Repair::ClassWord((start, end))) => Clarification::Word {
            start: *start, end: *end, class_only: matches!(repair, Some(Repair::ClassWord(_))),
        },
        Some(Repair::Ambiguous(question)) => Clarification::Alternative(question),
        Some(_) => Clarification::Reference,
        None => Clarification::Partial,
    }
}

pub(super) fn unmodelled_goods(line: &str, request: Clarification<'_>) -> bool {
    let Clarification::Word { start, end, .. } = request else { return false };
    GOODS.contains(&word(line, (start, end)).as_str())
}

pub(super) fn wording(line: &str, request: Clarification<'_>, style: ClarificationStyle) -> Option<ClarificationWords> {
    let (text, clause) = match style {
        ClarificationStyle::NoStock => {
            let Clarification::Word { start, end, .. } = request else { return None };
            let goods = word(line, (start, end));
            if goods.is_empty() { return None; }
            return Some(ClarificationWords { text: format!("I don't have {goods}."), clause: false, asks: false });
        }
        ClarificationStyle::Standard => match request {
            Clarification::Word { start, end, class_only } => {
                let repair = if class_only { Repair::ClassWord((start, end)) } else { Repair::UnknownWord((start, end)) };
                (super::repair_question(&repair, line), false)
            }
            Clarification::Reference => ("Which one do you mean?".into(), true),
            Clarification::Alternative(question) => (question.into(), true),
            Clarification::Partial => return None,
        },
        ClarificationStyle::NameGap { variant } => named(line, request, variant)?,
    };
    Some(ClarificationWords { text, clause, asks: true })
}

fn named(line: &str, request: Clarification<'_>, seed: u64) -> Option<(String, bool)> {
    match request {
        Clarification::Word { start, end, class_only } => {
            let w = word(line, (start, end));
            if w.is_empty() {
                return None;
            }
            if super::repair_word_is_non_noun(&w, class_only) {
                return Some((format!("What do you mean, {w}?"), false));
            }
            if let Some(question) = super::noun_repair_question(&w) {
                return Some((question, false));
            }
            let before = line.get(..start).unwrap_or("").trim_end().to_lowercase();
            if !w.contains(' ') && (before.ends_with(" a") || before.ends_with(" an") || before.ends_with(" the") || before == "a" || before == "the") {
                let art = if before.ends_with("the") { "The" } else if before.ends_with(" an") || before == "an" { "An" } else { "A" };
                let lower = art.to_lowercase();
                return Some((
                    match seed % 3 {
                        0 if art != "The" => format!("What is {lower} {w}?"),
                        0 | 1 => format!("{art} what?"),
                        _ => format!("{art} {w}? What is that?"),
                    },
                    false,
                ));
            }
            Some((format!("What do you mean, {w}?"), false))
        }
        Clarification::Reference => {
            Some((if is_person_ref(line) { "Who?".to_string() } else { "Which one?".to_string() }, true))
        }
        Clarification::Alternative(question) => Some((question.into(), true)),
        Clarification::Partial => half_heard(line).map(|text| (text, true)),
    }
}

/// What a resident says to a line it could not follow, when it has said "Pardon?" already: it asks for the
/// part that is missing.
pub const SHORT_NAMED: [&str; 5] = ["Which part?", "I lost you there.", "Say it another way?", "Which word?", "What do you mean by that?"];


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repair_names_each_trouble() {
        let repair = |r: Option<&Repair>, line: &str, have, variant| {
            let request = request(r);
            let style = if have && unmodelled_goods(line, request) { ClarificationStyle::NoStock }
                else { ClarificationStyle::NameGap { variant } };
            wording(line, request, style).map(|words| (words.text, words.clause))
        };
        let word = |line: &str, w: &str| {
            let s = line.find(w).unwrap();
            (s, s + w.len())
        };
        let line = "Do you have a pen?";
        let r = Repair::UnknownWord(word(line, "pen"));
        assert!(["What is a pen?", "A what?", "A pen? What is that?"].contains(&repair(Some(&r), line, true, 0).unwrap().0.as_str()));
        let line = "Do you sell cheese?";
        assert_eq!(repair(Some(&Repair::UnknownWord(word(line, "cheese"))), line, true, 0).unwrap().0, "I don't have cheese.");
        assert_eq!(repair(Some(&Repair::UnresolvedReferent), "Can I buy it?", false, 0).unwrap().0, "Which one?");
        assert_eq!(repair(Some(&Repair::AmbiguousReferent), "Is he here?", false, 0).unwrap().0, "Who?");
        assert_eq!(repair(None, "Do you sell the ... at the bakery?", false, 0).unwrap().0, "The bakery, you said?");
        assert_eq!(repair(None, "Do you sell bread?", false, 0), None);
        assert_eq!(half_heard("Bran stole ... from ..."), Some("Stole, you said?".to_string()));
    }
}

#[cfg(test)]
#[test]
fn an_unfamiliar_adjective_is_asked_about_without_an_article() {
    let line = "The evening is pleasant.";
    let request = Clarification::Word { start: 15, end: 23, class_only: false };
    for style in [ClarificationStyle::Standard, ClarificationStyle::NameGap { variant: 0 }] {
        let words = wording(line, request, style).unwrap();
        assert_eq!(words.text, "What do you mean, pleasant?");
    }
}