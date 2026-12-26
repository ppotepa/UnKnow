//! Surface wording for a listener's request to clarify a line.

use super::Repair;
use crate::plan::{Clarification, ClarificationStyle, ClarificationWords, Unasked};

/// Compatibility names for goods that have no corresponding physical kind.
const GOODS: [&str; 18] = word_list!(CLARIFY_GOODS);

/// The word of a span of the line, lower case.
fn word(line: &str, span: (usize, usize)) -> String {
    line.get(span.0..span.1).unwrap_or("").trim().to_lowercase()
}

/// The classes of words that only build a sentence (languages/en/function/classes.ron).
const CLOSED: [&str; 15] = ["DET", "PRON", "POSS", "PREP", "CONJ", "MOD", "COP", "DO", "HAVE", "NOT", "PLEASE", "YES", "WH", "QUANT", "THERE"];

/// Whether a word is one no question can be about by saying it: a word of the grammar or a particle ("up", "off").
fn is_function_word(w: &str) -> bool {
    super::lexicon::is_function(w) || crate::english::graph::classes::classify(w).first()
        .is_some_and(|x| !x.cls.is_empty() && x.cls.iter().all(|c| CLOSED.contains(&c.class) || c.feats.contains(&"particle")))
}

/// The word of a span as it is said back: in the case it was typed in, except that the capital which only opens a sentence
/// is not kept.
fn echo(line: &str, span: (usize, usize)) -> String {
    let written = line.get(span.0..span.1).unwrap_or("").trim();
    let opens = line.get(..span.0).is_some_and(|b| b.trim_end().is_empty() || b.trim_end().ends_with(['.', '!', '?']));
    if opens { written.to_lowercase() } else { written.to_string() }
}

/// Whether the language holds the word of the span as it stands in the line: a form of the lexicon or of the general table,
/// a word of the grammar ("ago") or of talk ("actually"), or a name by its capital ("San"). No clarification names such a
/// word: the resident knows it, so whatever it did not follow is something else (docs/lingua.md, invariant I1).
pub(super) fn held(line: &str, span: (usize, usize)) -> bool {
    let written = line.get(span.0..span.1).unwrap_or("").trim();
    let low = written.to_lowercase();
    !super::morph::analyse(&low).is_empty() || super::lexicon::is_function(&low) || super::peel::holds_word(&low)
        || super::general::holds(&low) || super::frame::is_name(written)
}

/// Whether a typed noun is already a plural, by the morphology: the lexicon and the world's nouns say so of the forms they hold; of
/// any other word, it is one when some stem has it for its regular plural and no entry holds it as a singular.
fn is_plural(w: &str) -> bool {
    use super::morph::{analyse, noun_form, Features, NForm};
    let readings = analyse(w);
    if !readings.is_empty() {
        return readings.iter().any(|r| r.features == Features::Noun(NForm::Plural));
    }
    let stems = [w.strip_suffix("ies").map(|s| format!("{s}y")), w.strip_suffix("es").map(str::to_string), w.strip_suffix('s').map(str::to_string)];
    stems.into_iter().flatten().any(|stem| stem != w && analyse(&stem).iter().all(|r| r.features != Features::Noun(NForm::Plural)) && noun_form(&stem, NForm::Plural) == w)
}

/// A thing the line names, as a stock is told of: a count noun typed with "a", "an" or a possessive is said in the plural
/// ("a saddle" is "saddles"); a plural, a mass noun typed bare or with "the" or "any" is said as it was typed.
fn counted(line: &str, span: (usize, usize)) -> String {
    let w = word(line, span);
    let before = line.get(..span.0).and_then(|b| b.split_whitespace().next_back()).map(str::to_lowercase);
    match before.as_deref() {
        Some("a" | "an" | "my" | "your" | "his" | "her" | "our" | "their") if !w.is_empty() && !w.contains(' ') && !is_plural(&w) => {
            super::morph::noun_form(&w, super::morph::NForm::Plural)
        }
        _ => w,
    }
}

/// The noun group a span names, as it was typed: the determiner it had, the noun, and whether it is plural. The plural is
/// for the indefinite ("a map" is "maps"); "the barn" keeps its article and number. None when the span is not one noun.
struct Group { det: Option<String>, noun: String, plural: bool }

fn group(line: &str, span: (usize, usize)) -> Option<Group> {
    let w = word(line, span);
    if w.is_empty() || w.contains(' ') || !on_boundaries(line, span) {
        return None;
    }
    let det = line.get(..span.0).and_then(|b| b.split_whitespace().next_back()).map(str::to_lowercase)
        .filter(|d| matches!(d.as_str(), "the" | "a" | "an" | "this" | "that" | "my" | "your" | "his" | "her" | "our" | "their" | "some" | "any"));
    let plural = is_plural(&w);
    Some(Group { det, noun: w, plural })
}

impl Group {
    /// The group as the subject of "is" or "are", with the number that goes with it.
    fn subject(&self) -> (String, &'static str) {
        match self.det.as_deref() {
            Some("a" | "an") => (super::morph::noun_form(&self.noun, super::morph::NForm::Plural), "are"),
            Some(d @ ("the" | "this" | "that" | "my" | "your" | "his" | "her" | "our" | "their")) => (format!("{d} {}", self.noun), if self.plural { "are" } else { "is" }),
            _ => (self.noun.clone(), if self.plural { "are" } else { "is" }),
        }
    }
}

/// Whether a span of the line is made of whole words: it starts and ends on a word boundary of the line. A span that cuts a
/// word, or comes from another spelling of the line than the one typed, is not a word that was said, and is never repeated.
pub(super) fn on_boundaries(line: &str, span: (usize, usize)) -> bool {
    let (Some(said), Some(before), Some(after)) = (line.get(span.0..span.1), line.get(..span.0), line.get(span.1..)) else { return false };
    let said = said.trim();
    !said.is_empty()
        && said.chars().next().is_some_and(char::is_alphabetic)
        && said.chars().next_back().is_some_and(char::is_alphabetic)
        && !before.chars().next_back().is_some_and(char::is_alphanumeric)
        && !after.chars().next().is_some_and(char::is_alphanumeric)
}

/// The question about a word typed as a noun, from how it was typed: after "a", "an" or a possessive it is a count noun
/// ("What is a pen?"); after "the" it is asked about as written ("What do you mean, internet?"), since "the" says nothing of
/// how many there are; a noun the lexicon holds is a mass noun ("What is wool?") or a count one; of any other word, which may be
/// an adjective or a verb, nothing is assumed ("What do you mean, cheaper?").
pub(super) fn word_question(line: &str, span: (usize, usize), w: &str) -> String {
    let asked = || format!("What do you mean, {}?", echo(line, span));
    let before = line.get(..span.0).and_then(|b| b.split_whitespace().next_back()).map(str::to_lowercase);
    match before.as_deref() {
        Some("the") => asked(),
        // many of them have no "a" before them: "your wares"
        Some("my" | "your" | "his" | "her" | "our" | "their") if is_plural(w) => asked(),
        Some("a" | "an" | "my" | "your" | "his" | "her" | "our" | "their") => super::noun_repair_question(w).unwrap_or_else(|| {
            let article = if w.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
            if w.contains(' ') { asked() } else { format!("What is {article} {w}?") }
        }),
        // A plural is a count noun by its form: "zorbleberries" is asked about as one "zorbleberry".
        _ if w.ends_with('s') && !w.ends_with("ss") && super::noun_repair_question(w).is_some() => super::noun_repair_question(w).unwrap_or_else(asked),
        _ => match super::lexicon::lookup(w).noun {
            Some((concept, false)) if super::lexicon::entry(concept).mass => format!("What is {w}?"),
            Some((_, false)) => super::noun_repair_question(w).unwrap_or_else(|| {
                let article = if w.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
                format!("What is {article} {w}?")
            }),
            _ => asked(),
        },
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// "yours", "mine": a holder said alone, which names no thing.
fn is_possessive(w: &str) -> bool {
    crate::english::graph::classes::classify(w).first().is_some_and(|x| x.cls.iter().any(|c| matches!(c.class, "POSS" | "PRON")))
}

/// What was caught of a line with words lost ("..."): "The bakery, you said?"
fn half_heard(line: &str) -> Option<String> {
    if !line.contains("...") {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let clean = |w: &str| w.trim_matches(|c: char| !c.is_alphabetic()).to_lowercase();
    // a quality says nothing of which thing was meant: "a good ..." has caught no thing
    let quality = |w: &str| super::morph::analyse(w).iter().any(|a| a.cat == super::morph::Cat::Adj);
    let caught = words.windows(2).find(|w| matches!(clean(w[0]).as_str(), "the" | "a" | "an") && clean(w[1]).len() > 2 && !w[1].contains("...")
        && !quality(&clean(w[1])) && !is_function_word(&clean(w[1])));
    if let Some(w) = caught {
        let thing = w[1].trim_matches(|c: char| !c.is_alphabetic());
        return Some(format!("{} {thing}, you said?", cap(&clean(w[0]))));
    }
    // only a thing or a name is said back: a noun of the lexicon, or a capital on a word it does not hold
    let named = |w: &&&str| {
        let word = clean(w);
        let held = super::lexicon::lookup(&word);
        word.len() > 3 && !quality(&word) && !is_function_word(&word) && (held.noun.is_some() || w.starts_with(char::is_uppercase) && words.first() != Some(*w) && held.verb.is_none() && !super::repair_word_is_non_noun(&word, false))
    };
    let best = words.iter().enumerate().filter(|(_, w)| named(w)).max_by_key(|(_, w)| clean(w).len());
    let Some((at, word)) = best else { return Some("Pardon?".to_string()) };
    if !word.starts_with(char::is_uppercase) {
        return Some(format!("{}, you said?", cap(&clean(word))));
    }
    // a name is said back whole, without its possessive ending: "Paskham Farm, you said?"
    let capital = |w: &&str| w.starts_with(char::is_uppercase) && clean(w).len() > 1;
    let from = at - words[..at].iter().rev().take_while(|w| capital(w) && !w.ends_with(['.', ',', '!', '?'])).count();
    let mut to = at + 1;
    while to < words.len() && capital(&words[to]) && !words[to - 1].ends_with(['.', ',', '!', '?']) {
        to += 1;
    }
    let name: Vec<&str> = words[from..to].iter().map(|w| w.trim_matches(|c: char| !c.is_alphabetic())).map(|w| w.strip_suffix("'s").unwrap_or(w)).collect();
    Some(format!("{}, you said?", name.join(" ")))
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
    // A word of the language was not misunderstood, so it is never asked about: what is asked about, if anything, is what was
    // not caught ("... insulted a farmer at ... yesterday"). A word the language does not hold is still asked about by itself.
    // A denial or a not-knowing keeps the word: "I don't have sacks." says what is meant.
    let questions = matches!(style, ClarificationStyle::Standard | ClarificationStyle::NameGap { .. });
    let request = match request {
        Clarification::Word { start, end, .. } if (line.contains("...") || questions && on_boundaries(line, (start, end))) && held(line, (start, end)) => Clarification::Partial,
        other => other,
    };
    let (text, clause) = match style {
        ClarificationStyle::NoStock => {
            let Clarification::Word { start, end, .. } = request else { return None };
            let goods = counted(line, (start, end));
            if goods.is_empty() { return None; }
            return Some(ClarificationWords { text: format!("I don't have {goods}."), clause: false, asks: false });
        }
        ClarificationStyle::Unknown(asked) => {
            let Clarification::Word { start, end, .. } = request else { return None };
            let goods = counted(line, (start, end));
            if goods.is_empty() { return None; }
            // only a thing is known of: "any trusted", "any yours" are no English
            if super::repair_word_is_non_noun(&word(line, (start, end)), false) || is_possessive(&word(line, (start, end))) {
                return None;
            }
            let g = group(line, (start, end))?;
            let text = match asked {
                Unasked::Holder { sells: true } => format!("I don't know who sells {goods}."),
                Unasked::Holder { sells: false } => format!("I don't know who has {goods}."),
                Unasked::Place => {
                    let (subject, verb) = g.subject();
                    format!("I don't know where {subject} {verb}.")
                }
                Unasked::Exists => match g.det.as_deref() {
                    Some(d @ ("a" | "an")) => format!("I don't know of {d} {} here.", g.noun),
                    _ => format!("I don't know of any {} here.", g.noun),
                },
                Unasked::Being => match g.det.as_deref() {
                    Some(d @ ("the" | "this" | "that" | "my" | "your" | "his" | "her" | "our" | "their")) => format!("I don't know {d} {}.", g.noun),
                    _ => format!("I don't know {}.", g.noun),
                },
            };
            return Some(ClarificationWords { text, clause: false, asks: false });
        }
        ClarificationStyle::Standard => match request {
            Clarification::Word { start, end, .. } if is_function_word(&word(line, (start, end))) => ("What do you mean?".into(), false),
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
            if !on_boundaries(line, (start, end)) {
                return Some(("What do you mean?".to_string(), false));
            }
            let w = word(line, (start, end));
            if w.is_empty() {
                return None;
            }
            // only one content word can be asked about by saying it
            if w.contains(' ') || is_function_word(&w) {
                return Some(("What do you mean?".to_string(), false));
            }
            if super::repair_word_is_non_noun(&w, class_only) {
                return Some((format!("What do you mean, {}?", echo(line, (start, end))), false));
            }
            let before = line.get(..start).unwrap_or("").trim_end().to_lowercase();
            // "A what?": after "a" or "an" a single word may be asked about by echoing it, as well as by "What is a ...?".
            if !w.contains(' ') && (before.ends_with(" a") || before.ends_with(" an") || before == "a" || before == "an") {
                let art = if before.ends_with(" an") || before == "an" { "An" } else { "A" };
                let lower = art.to_lowercase();
                return Some((
                    match seed % 3 {
                        0 => format!("What is {lower} {w}?"),
                        // "A what?" whatever article the word had: "what" takes "a".
                        1 => "A what?".to_string(),
                        _ => format!("{art} {w}? What is that?"),
                    },
                    false,
                ));
            }
            Some((word_question(line, (start, end), &w), false))
        }
        Clarification::Reference => {
            Some((if is_person_ref(line) { "Who?".to_string() } else { "Which one?".to_string() }, true))
        }
        Clarification::Alternative(question) => Some((question.into(), true)),
        Clarification::Partial => half_heard(line).map(|text| (text, true)),
    }
}

/// What a resident says to a line it could not follow, when it has said "Pardon?" already: it asks as a person would, and
/// speaks of no word and no part of the line.
pub const SHORT_NAMED: [&str; 5] = ["Sorry?", "I lost you there.", "How do you mean?", "I don't follow.", "What do you mean by that?"];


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
        let line = "Do you have a zorble?";
        let r = Repair::UnknownWord(word(line, "zorble"));
        assert!(["What is a zorble?", "A what?", "A zorble? What is that?"].contains(&repair(Some(&r), line, true, 0).unwrap().0.as_str()));
        let line = "Do you sell cheese?";
        assert_eq!(repair(Some(&Repair::UnknownWord(word(line, "cheese"))), line, true, 0).unwrap().0, "I don't have cheese.");
        assert_eq!(repair(Some(&Repair::UnresolvedReferent), "Can I buy it?", false, 0).unwrap().0, "Which one?");
        assert_eq!(repair(Some(&Repair::AmbiguousReferent), "Is he here?", false, 0).unwrap().0, "Who?");
        assert_eq!(repair(None, "Do you sell the ... at the bakery?", false, 0).unwrap().0, "The bakery, you said?");
        assert_eq!(repair(None, "Do you sell bread?", false, 0), None);
        assert_eq!(half_heard("They stole ... from ..."), Some("Pardon?".to_string()));
        assert_ne!(half_heard("That is a good ... today"), Some("A good, you said?".to_string()));
        assert_eq!(half_heard("I was at Paskham Farm's ... today"), Some("Paskham Farm, you said?".to_string()));
        assert_eq!(half_heard("Did you sell the timber ... or ..."), Some("The timber, you said?".to_string()));
        // a word of the language in a line with words lost was not misunderstood: the hearing is asked about, not the word
        let line = "Kan ... told me that ... insulted Jola ... at ... house today.";
        let lost = repair(Some(&Repair::UnknownWord(word(line, "insulted"))), line, false, 0).unwrap().0;
        assert!(!lost.contains("insulted") && !lost.starts_with("What do you mean"), "{lost}");
        // heard whole, a word of the language is not asked about either; a word it does not hold is, in a line with gaps too
        let line = "Kan Garr told me that Yora insulted Jola today.";
        assert_eq!(repair(Some(&Repair::UnknownWord(word(line, "insulted"))), line, false, 0), None);
        // a word of the grammar and a name of which the other half was lost are held too
        for (line, w) in [("San Dray told me that Yovin Marl ... Lela Harler two ... ago.", "ago"), ("I ... San ... 6 coins today.", "San")] {
            let lost = repair(Some(&Repair::UnknownWord(word(line, w))), line, false, 0).unwrap().0;
            assert!(!lost.starts_with("What do you mean"), "{line}: {lost}");
        }
        let line = "Do you sell ... quuxes?";
        let strange = repair(Some(&Repair::UnknownWord(word(line, "quuxes"))), line, false, 0).unwrap().0;
        assert!(strange.contains("quux"), "{strange}");
    }
}

#[cfg(test)]
#[test]
fn a_span_that_cuts_a_word_is_never_asked_about() {
    let line = "What do you think about love?";
    // the span of "love" in another spelling of the line lands across two words of this one
    let cut = Clarification::Word { start: 21, end: 25, class_only: false };
    for style in [ClarificationStyle::Standard, ClarificationStyle::NameGap { variant: 0 }] {
        assert_eq!(wording(line, cut, style).unwrap().text, "What do you mean?");
    }
    assert!(on_boundaries(line, (24, 28)));
    assert!(!on_boundaries(line, (21, 25)));
}

#[cfg(test)]
#[test]
fn a_noun_is_asked_about_by_how_it_was_typed() {
    let q = |line: &str, w: &str| {
        let start = line.find(w).unwrap();
        word_question(line, (start, start + w.len()), w)
    };
    assert_eq!(q("Do you have a zorble?", "zorble"), "What is a zorble?");
    assert_eq!(q("Do you have my zorble?", "zorble"), "What is a zorble?");
    assert_eq!(q("What is the internet?", "internet"), "What do you mean, internet?");
    assert_eq!(q("Can you make it cheaper?", "cheaper"), "What do you mean, cheaper?");
    assert_eq!(q("How's business?", "business"), "What do you mean, business?");
    assert_eq!(q("Do you have zorbleberries?", "zorbleberries"), "What is a zorbleberry?");
}

#[cfg(test)]
#[test]
fn an_unfamiliar_adjective_is_asked_about_without_an_article() {
    let line = "The evening is glimpy.";
    let request = Clarification::Word { start: 15, end: 21, class_only: false };
    for style in [ClarificationStyle::Standard, ClarificationStyle::NameGap { variant: 0 }] {
        let words = wording(line, request, style).unwrap();
        assert_eq!(words.text, "What do you mean, glimpy?");
    }
}

#[cfg(test)]
#[test]
fn a_held_word_is_never_asked_about() {
    for (line, w) in [("How long have you been cooking?", "cooking"), ("What is a stall?", "stall"), ("Are you actually here?", "actually"), ("I lost my saddle.", "saddle")] {
        let start = line.find(w).unwrap();
        let request = Clarification::Word { start, end: start + w.len(), class_only: true };
        for style in [ClarificationStyle::Standard, ClarificationStyle::NameGap { variant: 0 }] {
            assert!(wording(line, request, style).is_none(), "{line}");
        }
    }
    // a denial still names the thing
    let line = "Do you sell saddles?";
    let start = line.find("saddles").unwrap();
    let request = Clarification::Word { start, end: start + 7, class_only: true };
    assert_eq!(wording(line, request, ClarificationStyle::NoStock).unwrap().text, "I don't have saddles.");
}

#[cfg(test)]
#[test]
fn a_word_of_talk_is_never_unknown() {
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    let line = "Actually zorbles the zorb up.";
    let heard = Engine.analyze(line, &LanguageContext::everything());
    let said: Vec<String> = heard.unknown.iter().map(|&(a, b)| line[a..b].to_lowercase()).collect();
    // a particle may stand with its unknown verb ("zorb up"), never alone
    assert!(said.iter().all(|w| w.contains("zorb")), "{said:?}");
}
#[cfg(test)]
#[test]
fn a_word_is_echoed_in_its_case_and_never_a_function_word() {
    let asked = |line: &str, w: &str| {
        let start = line.find(w).unwrap();
        let request = Clarification::Word { start, end: start + w.len(), class_only: true };
        [ClarificationStyle::Standard, ClarificationStyle::NameGap { variant: 0 }].map(|style| wording(line, request, style).map(|words| words.text))
    };
    for said in asked("Where did you get up?", "up").into_iter().flatten() {
        assert_eq!(said, "What do you mean?");
    }
    assert_eq!(asked("Have you seen Glimpy?", "Glimpy")[1].as_deref(), Some("What do you mean, Glimpy?"));
}
