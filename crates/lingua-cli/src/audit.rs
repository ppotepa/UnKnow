//! `lingua LANG audit words [--json] [--only KIND]`: the English words that the places of the package hold, one line a
//! key. A key is a spelling and a category. The places are the lexicon (L), the core table of the concepts (C) and the
//! general words (G); the world's words are outside the package and are not read.
//!
//! The verdict says how the places that hold a key agree: `one` (one place), `same`, `concept` (the places give different
//! concepts), `forms` (different special forms), `forms-missing` (one place gives no forms where another gives some), and
//! the `+` joins of these. The rules are those of `scripts/langpack/word_sources.py`: a form that the rules of English
//! spelling give is not special, and the alternative spellings of the core table are not counted.

use std::collections::{BTreeMap, BTreeSet};

use lingua_compiler::schema::Cat;
use lingua_compiler::Package;

use crate::filters::Options;
use crate::json;

/// The verdicts, in the order the summary prints them.
const VERDICTS: [&str; 7] = ["one", "same", "concept", "forms", "forms-missing", "concept+forms", "concept+forms-missing"];

/// The places the audit reads, in the order they are printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    Lexicon,
    Core,
    General,
}

impl Place {
    fn letter(self) -> char {
        match self {
            Place::Lexicon => 'L',
            Place::Core => 'C',
            Place::General => 'G',
        }
    }
}

/// What one place says about a key: the concepts it gives and its special forms.
#[derive(Debug, Default)]
struct Slot {
    concepts: BTreeSet<String>,
    forms: BTreeSet<String>,
}

/// Each key (spelling and category) with the places that hold it.
type Slots = BTreeMap<(String, &'static str), BTreeMap<Place, Slot>>;

/// One line of the audit: a key, the places that hold it, the concept of each, and the verdict.
#[derive(Debug)]
struct Line {
    spelling: String,
    category: &'static str,
    places: String,
    concepts: String,
    verdict: String,
}

/// One `audit words` question: every key, or with `--only` the keys of one verdict.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub only: Option<String>,
    pub json: bool,
}

/// Reads the options after `audit`: `words`, then `--only KIND` and `--json`.
pub fn parse(options: &[String]) -> Result<Request, String> {
    let Some((sub, rest)) = options.split_first() else {
        return Err("audit needs words".to_string());
    };
    if sub.as_str() != "words" {
        return Err(format!("audit takes words, not {sub}"));
    }
    let mut request = Request::default();
    let mut reader = Options::new(rest);
    while let Some(option) = reader.next_option() {
        match option {
            "--only" => {
                let kind = reader.value(option)?;
                if !VERDICTS.contains(&kind) {
                    return Err(format!("--only takes one of {}; not {kind}", VERDICTS.join(", ")));
                }
                request.only = Some(kind.to_string());
            }
            "--json" => request.json = true,
            other => return Err(format!("audit words takes --only KIND and --json; not {other}")),
        }
    }
    Ok(request)
}

/// The answer to `audit words`: the lines (only those of `--only`), then the counts; or with `--json` one object.
pub fn answer(package: &Package, request: &Request) -> Result<String, String> {
    let slots = read(package);
    let all = lines(&slots);
    let counts = counts(&slots, &all);
    let shown: Vec<&Line> =
        all.iter().filter(|line| request.only.as_deref().is_none_or(|kind| kind == line.verdict)).collect();
    Ok(if request.json { json_text(&shown, &counts) } else { text(&shown, &counts) })
}

fn category_name(cat: Cat) -> &'static str {
    match cat {
        Cat::Noun => "noun",
        Cat::Verb => "verb",
        Cat::Adj => "adjective",
        Cat::Adv => "adverb",
    }
}

/// Reads the three places. The lexicon is every part the manifest names; a word's forms are its typed fields.
fn read(package: &Package) -> Slots {
    let mut slots = Slots::new();
    for (_, part) in &package.lexicon {
        for word in &part.words {
            let category = category_name(word.cat);
            let mut forms: Vec<String> = [
                &word.third,
                &word.past,
                &word.part,
                &word.ing,
                &word.plural,
                &word.comparative,
                &word.superlative,
            ]
            .into_iter()
            .flatten()
            .cloned()
            .collect();
            forms.extend(word.variants.iter().map(|(_, text)| text.clone()));
            let special = special_forms(&word.lemma, category, &forms, None);
            add(&mut slots, Place::Lexicon, &word.lemma, category, word.concept.as_deref().unwrap_or(""), special);
        }
    }
    for (_, part) in &package.core {
        for row in &part.rows {
            let Some((base, rest)) = row.forms.split_first() else {
                continue;
            };
            let category = if row.verb { "verb" } else { "noun" };
            let mut special = special_forms(base, category, rest, None);
            if !row.verb {
                // An alternative plural is judged against its own alternative singular, or the base.
                for (index, plural) in row.alt_pl.iter().enumerate() {
                    let anchor = row.alt.get(index).map_or(base.as_str(), String::as_str);
                    special.extend(special_forms(base, category, std::slice::from_ref(plural), Some(anchor)));
                }
            }
            add(&mut slots, Place::Core, base, category, &row.concept, special);
        }
    }
    for (_, part) in &package.general {
        for class in &part.classes {
            let category = category_name(class.cat);
            for word in &class.plain {
                add(&mut slots, Place::General, word, category, &class.concept, BTreeSet::new());
            }
            for own in &class.own {
                let concept = own.concept.as_deref().unwrap_or(&class.concept);
                let special = special_forms(&own.word, category, &own.forms, None);
                add(&mut slots, Place::General, &own.word, category, concept, special);
            }
        }
    }
    slots
}

/// Records what a place says about a key. An empty concept is no concept.
fn add(
    slots: &mut Slots,
    place: Place,
    spelling: &str,
    category: &'static str,
    concept: &str,
    forms: BTreeSet<String>,
) {
    let slot = slots.entry((spelling.to_string(), category)).or_default().entry(place).or_default();
    if !concept.is_empty() {
        slot.concepts.insert(concept.to_string());
    }
    slot.forms.extend(forms);
}

/// One line per key, in key order.
fn lines(slots: &Slots) -> Vec<Line> {
    slots
        .iter()
        .map(|((spelling, category), places)| Line {
            spelling: spelling.clone(),
            category,
            places: places.keys().map(|place| place.letter()).collect(),
            concepts: places
                .iter()
                .map(|(place, slot)| format!("{}={}", place.letter(), concept_text(slot)))
                .collect::<Vec<String>>()
                .join(" "),
            verdict: verdict_of(places),
        })
        .collect()
}

fn concept_text(slot: &Slot) -> String {
    if slot.concepts.is_empty() {
        return "-".to_string();
    }
    slot.concepts.iter().map(String::as_str).collect::<Vec<&str>>().join("|")
}

/// The verdict of a key held by one or more places.
fn verdict_of(places: &BTreeMap<Place, Slot>) -> String {
    if places.len() == 1 {
        return "one".to_string();
    }
    let concept_sets: BTreeSet<&BTreeSet<String>> =
        places.values().map(|slot| &slot.concepts).filter(|set| !set.is_empty()).collect();
    let form_sets: BTreeSet<&BTreeSet<String>> =
        places.values().map(|slot| &slot.forms).filter(|set| !set.is_empty()).collect();
    let with_forms = places.values().filter(|slot| !slot.forms.is_empty()).count();
    let mut parts = Vec::new();
    if concept_sets.len() > 1 {
        parts.push("concept");
    }
    if form_sets.len() > 1 {
        parts.push("forms");
    } else if with_forms > 0 && with_forms < places.len() {
        parts.push("forms-missing");
    }
    if parts.is_empty() {
        "same".to_string()
    } else {
        parts.join("+")
    }
}

/// The counts of the summary: the keys, the keys of each place, the lines of each verdict (over all keys, not only
/// those `--only` keeps), and the keys that two places both hold.
fn counts(slots: &Slots, all: &[Line]) -> Vec<(String, usize)> {
    let mut out = vec![("keys".to_string(), slots.len())];
    for place in [Place::Lexicon, Place::Core, Place::General] {
        let holding = slots.values().filter(|places| places.contains_key(&place)).count();
        out.push((format!("place-{}", place.letter()), holding));
    }
    for verdict in VERDICTS {
        out.push((format!("verdict-{verdict}"), all.iter().filter(|line| line.verdict == verdict).count()));
    }
    for (a, b) in [(Place::Lexicon, Place::Core), (Place::Lexicon, Place::General), (Place::Core, Place::General)] {
        let both = slots.values().filter(|places| places.contains_key(&a) && places.contains_key(&b)).count();
        out.push((format!("pair-{}-{}", a.letter(), b.letter()), both));
    }
    out
}

fn text(lines: &[&Line], counts: &[(String, usize)]) -> String {
    let mut rows: Vec<String> = lines
        .iter()
        .map(|line| [line.spelling.as_str(), line.category, &line.places, &line.concepts, &line.verdict].join("\t"))
        .collect();
    rows.extend(counts.iter().map(|(name, count)| format!("count\t{name}\t{count}")));
    rows.join("\n") + "\n"
}

fn json_text(lines: &[&Line], counts: &[(String, usize)]) -> String {
    let items: Vec<String> = lines
        .iter()
        .map(|line| {
            json::object(&[
                ("spelling", json::string(&line.spelling)),
                ("category", json::string(line.category)),
                ("places", json::string(&line.places)),
                ("concepts", json::string(&line.concepts)),
                ("verdict", json::string(&line.verdict)),
            ])
        })
        .collect();
    let fields: Vec<(&str, String)> = counts.iter().map(|(name, count)| (name.as_str(), count.to_string())).collect();
    format!("{}\n", json::object(&[("lines", json::array(&items)), ("counts", json::object(&fields))]))
}

// ----------------------------------------------------------- regular spellings

const VOWELS: &str = "aeiou";

fn is_vowel(c: char) -> bool {
    VOWELS.contains(c)
}

/// The letter `k` places from the end of a word (0 is the last).
fn nth_last(word: &str, k: usize) -> Option<char> {
    word.chars().rev().nth(k)
}

/// The word without its last letter.
fn stem(word: &str) -> &str {
    let mut chars = word.chars();
    chars.next_back();
    chars.as_str()
}

/// A word that ends in `y` after a consonant.
fn consonant_y(word: &str) -> bool {
    word.ends_with('y') && nth_last(word, 1).is_some_and(|c| !is_vowel(c))
}

/// The letter a one-syllable word doubles before `-ed` or `-ing`: consonant, vowel, consonant, not `w`, `x` or `y`.
fn doubled(word: &str) -> Option<char> {
    let last = nth_last(word, 0)?;
    let middle = nth_last(word, 1)?;
    let first = nth_last(word, 2)?;
    (!is_vowel(last) && !"wxy".contains(last) && is_vowel(middle) && !is_vowel(first)).then_some(last)
}

fn s_forms(word: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([format!("{word}s"), format!("{word}es")]);
    if consonant_y(word) {
        out.insert(format!("{}ies", stem(word)));
    }
    out
}

fn ed_forms(word: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([format!("{word}ed")]);
    if word.ends_with('e') {
        out.insert(format!("{word}d"));
    }
    if consonant_y(word) {
        out.insert(format!("{}ied", stem(word)));
    }
    if let Some(last) = doubled(word) {
        out.insert(format!("{word}{last}ed"));
    }
    out
}

fn ing_forms(word: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([format!("{word}ing")]);
    if word.ends_with('e') && !word.ends_with("ee") {
        out.insert(format!("{}ing", stem(word)));
    }
    if let Some(last) = doubled(word) {
        out.insert(format!("{word}{last}ing"));
    }
    out
}

fn adj_forms(word: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::from([format!("{word}er"), format!("{word}est")]);
    if word.ends_with('e') {
        out.insert(format!("{word}r"));
        out.insert(format!("{word}st"));
    }
    if consonant_y(word) {
        out.insert(format!("{}ier", stem(word)));
        out.insert(format!("{}iest", stem(word)));
    }
    if let Some(last) = doubled(word) {
        out.insert(format!("{word}{last}er"));
        out.insert(format!("{word}{last}est"));
    }
    out
}

/// The forms of a phrase whose last word takes the rule (a noun of several words).
fn with_last(phrase: &str, rule: fn(&str) -> BTreeSet<String>) -> BTreeSet<String> {
    let (head, last) = match phrase.rfind(' ') {
        Some(at) => (&phrase[..=at], &phrase[at + 1..]),
        None => ("", phrase),
    };
    rule(last).into_iter().map(|form| format!("{head}{form}")).collect()
}

/// The forms of a phrase whose first word takes the rule (a verb of several words).
fn with_first(phrase: &str, rule: fn(&str) -> BTreeSet<String>) -> BTreeSet<String> {
    let (first, rest) = match phrase.find(' ') {
        Some(at) => (&phrase[..at], &phrase[at..]),
        None => (phrase, ""),
    };
    rule(first).into_iter().map(|form| format!("{form}{rest}")).collect()
}

/// Whether the rules of English spelling give `form` for the base (or for its anchor).
fn is_regular(base: &str, category: &str, form: &str, anchor: Option<&str>) -> bool {
    let word = anchor.unwrap_or(base);
    match category {
        "noun" => with_last(word, s_forms).contains(form),
        "verb" => {
            let rules: [fn(&str) -> BTreeSet<String>; 3] = [s_forms, ed_forms, ing_forms];
            rules.iter().any(|rule| with_first(word, *rule).contains(form))
        }
        "adjective" => with_last(word, adj_forms).contains(form),
        _ => false,
    }
}

/// The forms the rules of spelling do not give. A noun form equal to its base is not special: a mass noun is written so.
fn special_forms(base: &str, category: &str, forms: &[String], anchor: Option<&str>) -> BTreeSet<String> {
    let word = anchor.unwrap_or(base);
    forms
        .iter()
        .filter(|form| {
            let form = form.as_str();
            !is_regular(base, category, form, anchor) && !(category == "noun" && form == word)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod tests;
