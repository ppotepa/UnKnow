//! Word forms by rule, both ways.
//!
//! [`verb_form`], [`noun_form`] and [`adj_form`] write a form from a lemma: by rule, unless the
//! word is in the irregular tables of [`super::irregular`]. [`analyse`] reads a spelling back: every
//! lemma of the lexicon ([`super::entry::ENTRIES`]) it can come from, with the features of the form.

use super::entry::{Entry, ENTRIES};
use super::irregular::{
    IRREGULAR_ADJS, IRREGULAR_NOUNS, IRREGULAR_VERBS, UNCOUNTABLE, VARIANT_NOUNS, VARIANT_VERBS,
};

/// The category of a word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cat {
    Noun,
    Verb,
    Adj,
    Adv,
}

/// The forms of a verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VForm {
    Base,
    Third,
    Past,
    Participle,
    Ing,
}

/// The forms of a noun.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NForm {
    Singular,
    Plural,
}

/// The forms of an adjective.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AForm {
    Plain,
    Comparative,
    Superlative,
}

/// What a spelling is a form of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Features {
    Verb(VForm),
    Noun(NForm),
    Adj(AForm),
    /// A word with one form.
    Other,
}

/// One reading of a spelling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Analysis {
    pub lemma: &'static str,
    pub cat: Cat,
    pub features: Features,
}

fn is_vowel_at(w: &[u8], i: usize) -> bool {
    match w[i] {
        b'a' | b'e' | b'i' | b'o' => true,
        b'u' => !(i > 0 && w[i - 1] == b'q'),
        b'y' => i > 0,
        _ => false,
    }
}

/// The number of syllables, by vowel groups: a silent final "e" does not count.
fn syllables(word: &str) -> usize {
    let w = word.as_bytes();
    let mut n = 0;
    let mut in_group = false;
    for i in 0..w.len() {
        let v = is_vowel_at(w, i);
        if v && !in_group {
            n += 1;
        }
        in_group = v;
    }
    let len = w.len();
    if len >= 3 && w[len - 1] == b'e' && !is_vowel_at(w, len - 2) {
        let after_le = w[len - 2] == b'l' && !is_vowel_at(w, len - 3);
        if !after_le && n > 1 {
            n -= 1;
        }
    }
    n.max(1)
}

/// Verbs of more than one syllable whose last syllable is stressed: the last consonant doubles.
const STRESSED_LAST: [&str; 27] = [
    "begin", "admit", "commit", "omit", "permit", "submit", "transmit", "remit", "prefer", "refer", "defer",
    "confer", "infer", "transfer", "occur", "incur", "recur", "regret", "equip", "deter", "upset", "unplug",
    "unzip", "unwrap", "outwit", "format", "forget",
];

/// Words that double a final consonant although they are longer than one syllable, and "program" and the like.
const DOUBLING_EXTRA: [&str; 5] = ["kidnap", "handicap", "worship", "program", "hiccup"];

/// Words in "-c" that take "k" before "-ed" and "-ing".
const C_TO_CK: [&str; 5] = ["panic", "picnic", "mimic", "traffic", "frolic"];

/// Nouns in "-o" that take "-es".
const ES_O: [&str; 7] = ["potato", "tomato", "hero", "echo", "veto", "torpedo", "volcano"];

/// Adjectives of two syllables (not in "-y", "-le", "-ow") that still take "-er" and "-est".
const TWO_SYLLABLE_ER: [&str; 5] = ["clever", "common", "polite", "handsome", "tender"];

/// Adjectives that are not graded.
const NO_GRADE: [&str; 11] =
    ["left", "right", "same", "false", "broken", "closed", "wooden", "alive", "alone", "afraid", "dead"];

fn consonant_before_y(w: &[u8]) -> bool {
    let n = w.len();
    n >= 2 && w[n - 1] == b'y' && !is_vowel_at(w, n - 2) && w[n - 2] != b'y'
}

/// True where the last consonant is doubled before a vowel suffix.
fn doubles(word: &str) -> bool {
    let w = word.as_bytes();
    let n = w.len();
    if n < 3 {
        return false;
    }
    let last = w[n - 1];
    if is_vowel_at(w, n - 1) || matches!(last, b'w' | b'x' | b'y') {
        return false;
    }
    if !is_vowel_at(w, n - 2) || is_vowel_at(w, n - 3) {
        return false;
    }
    let syl = syllables(word);
    if syl == 1 {
        return true;
    }
    if word.ends_with("parallel") {
        return false;
    }
    // British spelling: "travelled", "cancelled".
    if last == b'l' {
        return true;
    }
    STRESSED_LAST.iter().chain(DOUBLING_EXTRA.iter()).any(|s| word.ends_with(s))
}

fn add_suffix(word: &str, suffix: &str) -> String {
    // A suffix that starts with a vowel: "-ed", "-ing", "-er", "-est" and "-ier".
    let w = word.as_bytes();
    if C_TO_CK.contains(&word) {
        return format!("{word}k{suffix}");
    }
    if doubles(word) {
        let last = w[w.len() - 1] as char;
        return format!("{word}{last}{suffix}");
    }
    format!("{word}{suffix}")
}

/// The form of a verb: by rule, unless the verb is irregular.
pub fn verb_form(lemma: &str, f: VForm) -> String {
    if f == VForm::Base {
        return lemma.to_string();
    }
    if let Some(t) = IRREGULAR_VERBS.iter().find(|t| t.0 == lemma) {
        match f {
            VForm::Past => return t.1.to_string(),
            VForm::Participle => return t.2.to_string(),
            _ => {}
        }
    }
    match (lemma, f) {
        ("be", VForm::Third) => return "is".to_string(),
        ("be", VForm::Ing) => return "being".to_string(),
        ("have", VForm::Third) => return "has".to_string(),
        _ => {}
    }
    let w = lemma.as_bytes();
    let n = w.len();
    let ends = |s: &str| lemma.ends_with(s);
    match f {
        VForm::Base => lemma.to_string(),
        VForm::Third => {
            if ends("s") || ends("x") || ends("z") || ends("ch") || ends("sh") || ends("o") {
                format!("{lemma}es")
            } else if consonant_before_y(w) {
                format!("{}ies", &lemma[..n - 1])
            } else {
                format!("{lemma}s")
            }
        }
        VForm::Past | VForm::Participle => {
            if ends("e") {
                format!("{lemma}d")
            } else if consonant_before_y(w) {
                format!("{}ied", &lemma[..n - 1])
            } else {
                add_suffix(lemma, "ed")
            }
        }
        VForm::Ing => {
            if ends("ie") {
                format!("{}ying", &lemma[..n - 2])
            } else if ends("e") && !(ends("ee") || ends("ye") || ends("oe")) {
                format!("{}ing", &lemma[..n - 1])
            } else {
                add_suffix(lemma, "ing")
            }
        }
    }
}

/// The form of a noun: by rule, unless the noun is irregular or has one form for both numbers.
pub fn noun_form(lemma: &str, f: NForm) -> String {
    if f == NForm::Singular {
        return lemma.to_string();
    }
    if UNCOUNTABLE.contains(&lemma) {
        return lemma.to_string();
    }
    if let Some(t) = IRREGULAR_NOUNS.iter().find(|t| t.0 == lemma) {
        return t.1.to_string();
    }
    // A word that already is an irregular plural takes no second ending: "children", never "childrens".
    if IRREGULAR_NOUNS.iter().any(|t| t.1 == lemma) {
        return lemma.to_string();
    }
    // Compounds of "man" and "woman": "chairman", "chairmen".
    for (key, pl) in [("woman", "women"), ("man", "men")] {
        if lemma.len() > key.len()
            && lemma.ends_with(key)
            && !matches!(lemma, "human" | "german" | "roman" | "shaman" | "talisman" | "ottoman" | "norman")
        {
            return format!("{}{}", &lemma[..lemma.len() - key.len()], pl);
        }
    }
    let w = lemma.as_bytes();
    let n = w.len();
    let ends = |s: &str| lemma.ends_with(s);
    if lemma == "quiz" {
        return "quizzes".to_string();
    }
    if ends("s") || ends("x") || ends("z") || ends("ch") || ends("sh") || ES_O.contains(&lemma) {
        format!("{lemma}es")
    } else if consonant_before_y(w) {
        format!("{}ies", &lemma[..n - 1])
    } else {
        format!("{lemma}s")
    }
}

/// The form of an adjective, or `None` where "more" and "most" are used.
pub fn adj_form(lemma: &str, f: AForm) -> Option<String> {
    if f == AForm::Plain {
        return Some(lemma.to_string());
    }
    if let Some(t) = IRREGULAR_ADJS.iter().find(|t| t.0 == lemma) {
        return Some(if f == AForm::Comparative { t.1 } else { t.2 }.to_string());
    }
    if NO_GRADE.contains(&lemma) {
        return None;
    }
    let w = lemma.as_bytes();
    let n = w.len();
    let syl = syllables(lemma);
    let ends = |s: &str| lemma.ends_with(s);
    let le = ends("le") && n >= 3 && !is_vowel_at(w, n - 3);
    let ok = syl == 1 || (syl == 2 && (consonant_before_y(w) || le || ends("ow") || TWO_SYLLABLE_ER.contains(&lemma)));
    if !ok {
        return None;
    }
    let (er, est) = ("er", "est");
    let sfx = if f == AForm::Comparative { er } else { est };
    Some(if consonant_before_y(w) {
        format!("{}i{}", &lemma[..n - 1], sfx)
    } else if ends("e") {
        format!("{}{}", lemma, &sfx[1..])
    } else if syl == 1 && doubles(lemma) {
        add_suffix(lemma, sfx)
    } else {
        format!("{lemma}{sfx}")
    })
}

/// Every form of an entry, with its features: the lemma, the forms by rule, the irregular ones and the variants.
pub(crate) fn forms(e: &Entry) -> Vec<(String, Features)> {
    let l = e.lemma;
    let mut out: Vec<(String, Features)> = Vec::new();
    match e.cat {
        Cat::Verb => {
            for f in [VForm::Base, VForm::Third, VForm::Past, VForm::Participle, VForm::Ing] {
                out.push((verb_form(l, f), Features::Verb(f)));
            }
            for (lem, form, f) in VARIANT_VERBS.iter() {
                if *lem == l {
                    out.push((form.to_string(), Features::Verb(*f)));
                }
            }
        }
        Cat::Noun => {
            out.push((l.to_string(), Features::Noun(NForm::Singular)));
            out.push((noun_form(l, NForm::Plural), Features::Noun(NForm::Plural)));
            for (lem, form) in VARIANT_NOUNS.iter() {
                if *lem == l {
                    out.push((form.to_string(), Features::Noun(NForm::Plural)));
                }
            }
        }
        Cat::Adj => {
            for f in [AForm::Plain, AForm::Comparative, AForm::Superlative] {
                if let Some(s) = adj_form(l, f) {
                    out.push((s, Features::Adj(f)));
                }
            }
        }
        Cat::Adv => out.push((l.to_string(), Features::Other)),
    }
    out
}

/// Every reading of a spelling: each lemma of the lexicon it can come from, with the features of the form.
pub fn analyse(word: &str) -> Vec<Analysis> {
    // The scan of the whole lexicon is made once for each spelling (the reader asks again and again).
    thread_local! {
        static MEMO: std::cell::RefCell<std::collections::HashMap<String, Vec<Analysis>>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    if let Some(v) = MEMO.with(|m| m.borrow().get(word).cloned()) {
        return v;
    }
    let v = analyse_scan(word);
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 20_000 {
            m.clear();
        }
        m.insert(word.to_string(), v.clone());
    });
    v
}

fn analyse_scan(word: &str) -> Vec<Analysis> {
    let mut out: Vec<Analysis> = Vec::new();
    for e in ENTRIES.iter() {
        // A form by rule keeps the start of the lemma but its last two letters; irregular forms are listed.
        let keep = e.lemma.len().saturating_sub(2);
        let near = word.get(..keep) == Some(&e.lemma[..keep]);
        let listed = e.irregular.is_some_and(|s| s.contains(&word));
        if !near && !listed {
            continue;
        }
        for (form, features) in forms(e) {
            if form == word {
                let a = Analysis { lemma: e.lemma, cat: e.cat, features };
                if !out.contains(&a) {
                    out.push(a);
                }
            }
        }
    }
    out
}

pub(crate) mod rules;

#[cfg(test)]
mod tests;
