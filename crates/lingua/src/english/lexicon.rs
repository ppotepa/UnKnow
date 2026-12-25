//! The closed lexicon: the spellings of the concepts of [`crate::concepts`], and the function words.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use super::Quality;
use crate::concepts::Concept::{self, *};
use super::Time as TimeKind;

/// Which form of a verb a word is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Base,
    Third,
    Past,
    Ing,
}

/// One lexicon entry. Nouns: `w` is singular and plural. Verbs: base, third
/// person, past, participle, "-ing".
pub struct Lex {
    pub c: Concept,
    pub verb: bool,
    pub w: [&'static str; 5],
    pub alt: &'static [&'static str],
    pub alt_pl: &'static [&'static str],
    pub gen: Option<Concept>,
    pub mass: bool,
    pub person: bool,
}

// The table: the first spelling of each form is the one that is said.
include!(concat!(env!("OUT_DIR"), "/core_words.rs"));

/// The spellings of two words that are read as one unit before any single word: the entries of `LEX`
/// that hold a space, and the times of `TIME_UNITS`. The tokenizer joins them; a test keeps this list the
/// same as the two tables, so the composer, which writes from `LEX`, spells what the reader reads.
pub const UNITS: &[&str] = &word_list!(UNITS);

/// The times that are spelled by more than one word, and the time they are: "these days" is now.
pub const TIME_UNITS: &[(&str, TimeKind)] = &pair_list!(TIME_UNITS, TimeKind);

/// The time a word or unit spells among those of `TIME_UNITS` and the single words that mean a period
/// up to now ("lately", "recently").
pub fn time_unit(t: &str) -> Option<super::Time> {
    if matches!(t, "lately" | "recently") {
        return Some(super::Time::Now);
    }
    TIME_UNITS.iter().find(|(w, _)| *w == t).map(|(_, k)| k.clone())
}

/// The entry of a concept.
pub fn entry(c: Concept) -> &'static Lex {
    LEX.iter().find(|l| l.c == c).expect("every concept has an entry")
}

/// True for the nouns that name people.
pub fn is_person(c: Concept) -> bool {
    !c.is_verb() && entry(c).person
}

/// The next more general concept, if any.
pub fn general(c: Concept) -> Option<Concept> {
    entry(c).gen
}

/// A noun spelling: singular or plural.
pub fn noun_word(c: Concept, plural: bool) -> &'static str {
    let e = entry(c);
    e.w[usize::from(plural)]
}

/// A verb spelling.
pub fn verb_word(c: Concept, f: Form) -> &'static str {
    let e = entry(c);
    match f {
        Form::Base => e.w[0],
        Form::Third => e.w[1],
        Form::Past => e.w[2],
        Form::Ing => e.w[4],
    }
}

/// What the lexicon says of a spelling.
#[derive(Clone, Copy, Default, Debug)]
pub struct Hit {
    pub noun: Option<(Concept, bool)>,
    pub verb: Option<(Concept, Form)>,
}

/// The form an alternative spelling of a verb is: the irregular pasts by name, the rest by their ending.
fn alt_form(word: &str) -> Form {
    if matches!(word, "got" | "gotten" | "kept" | "drank" | "drunk" | "spent" | "led" | "shown" | "fought") {
        Form::Past
    } else if word.ends_with("ing") {
        Form::Ing
    } else if word.ends_with("ed") {
        Form::Past
    } else if word.ends_with('s') && !word.ends_with("ss") {
        Form::Third
    } else {
        Form::Base
    }
}

/// Looks a lower-case word up.
pub fn lookup(word: &str) -> Hit {
    index().get(word).copied().unwrap_or_default()
}

/// Every spelling of the lexicon with what it is: the first entry that has it as a verb and the first that has it as a
/// noun, and in one entry the forms before the other spellings and the singular before the plural.
fn index() -> &'static BTreeMap<&'static str, Hit> {
    static INDEX: OnceLock<BTreeMap<&'static str, Hit>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut all: BTreeMap<&'static str, Hit> = BTreeMap::new();
        for e in LEX {
            if e.verb {
                let forms = [(0, Form::Base), (1, Form::Third), (2, Form::Past), (3, Form::Past), (4, Form::Ing)];
                for (word, form) in forms.iter().map(|&(i, f)| (e.w[i], f)).chain(e.alt.iter().map(|&w| (w, alt_form(w)))) {
                    all.entry(word).or_default().verb.get_or_insert((e.c, form));
                }
            } else {
                let one = std::iter::once(&e.w[0]).chain(e.alt.iter()).map(|&w| (w, false));
                let many = std::iter::once(&e.w[1]).chain(e.alt_pl.iter()).map(|&w| (w, true));
                for (word, plural) in one.chain(many) {
                    all.entry(word).or_default().noun.get_or_insert((e.c, plural));
                }
            }
        }
        all
    })
}

/// Words that are always understood and always available: they carry no
/// concept of the lexicon.
pub fn is_function(t: &str) -> bool {
    FUNCTION.contains(&t) || number_word(t).is_some() || time_unit(t).is_some()
}

/// The spellings of the qualities added with legend version 2: said after "is" ("the bread is
/// stale") and before a noun ("a stale bread"). A word of the older six qualities ("good",
/// "bad", "fine", "ready", "dangerous", "broken") is read after "is" only and is not here.
pub const QUALITY_WORDS: &[(&str, Quality)] = &pair_list!(QUALITY_WORDS, Quality);

/// The quality a word spells, among those of [`QUALITY_WORDS`].
pub fn quality_word(t: &str) -> Option<Quality> {
    QUALITY_WORDS.iter().find(|(w, _)| *w == t).map(|(_, q)| *q)
}

pub(super) const FUNCTION: &[&str] = &word_list!(FUNCTION);

pub(super) const ONES: [&str; 20] = word_list!(ONES);

/// A number spelt as a word, 0 to 100 and the tens: "seven", "forty", "twenty-five".
pub fn number_word(t: &str) -> Option<u32> {
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    if let Some(i) = ONES.iter().position(|w| *w == t) {
        return Some(i as u32);
    }
    if t == "hundred" {
        return Some(100);
    }
    if let Some(i) = TENS.iter().position(|w| *w == t) {
        return Some(20 + 10 * i as u32);
    }
    let (a, b) = t.split_once('-')?;
    let ten = TENS.iter().position(|w| *w == a)?;
    let one = ONES.iter().position(|w| *w == b).filter(|o| (1..10).contains(o))?;
    Some(20 + 10 * ten as u32 + one as u32)
}

/// A number said in words when small, in digits otherwise.
pub fn say_number(n: u32) -> String {
    if n <= 12 { ONES[n as usize].to_string() } else { n.to_string() }
}

#[cfg(test)]
mod item_term_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The entries read one after another, as the index says it has read them.
    fn scanned(word: &str) -> (Option<(Concept, bool)>, Option<(Concept, Form)>) {
        let verb = LEX.iter().filter(|e| e.verb).find_map(|e| {
            let forms = [Form::Base, Form::Third, Form::Past, Form::Past, Form::Ing];
            match e.w.iter().position(|w| *w == word) {
                Some(i) => Some((e.c, forms[i])),
                None => e.alt.contains(&word).then(|| (e.c, alt_form(word))),
            }
        });
        let noun = LEX.iter().filter(|e| !e.verb).find_map(|e| {
            let one = e.w[0] == word || e.alt.contains(&word);
            (one || e.w[1] == word || e.alt_pl.contains(&word)).then_some((e.c, !one))
        });
        (noun, verb)
    }

    #[test]
    fn every_spelling_of_the_lexicon_is_looked_up_as_a_scan_of_the_entries_finds_it() {
        let spellings = LEX.iter().flat_map(|e| e.w.iter().chain(e.alt).chain(e.alt_pl).copied()).chain(["", "zork", "the"]);
        for word in spellings {
            let hit = lookup(word);
            assert_eq!((hit.noun, hit.verb), scanned(word), "{word:?}");
        }
    }
}
