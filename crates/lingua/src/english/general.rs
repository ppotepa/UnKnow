//! General vocabulary (packet 5L7): about 3,000 lemmas with a part of speech, a class, the
//! nearest concept of the legend (`docs/mcl-legend.tsv`) and, for an irregular word, its forms as
//! 3L7 writes them (past and participle for a verb, plural for a noun, comparative and superlative
//! for an adjective).
//!
//! The reader looks a word up here after its own lexicon ([`super::lexicon`]), through [`after`],
//! and only for a word that lexicon does not know at all. A word known only by its class therefore
//! never breaks a reading: a noun or verb of the table takes its legend concept where the reader's
//! 115 concepts have a word for it, and otherwise the concept of its class. Adjectives and adverbs
//! are written and checked here; the reader does not take them yet (its quality path is in
//! `lexicon.rs`, outside this packet).
//!
//! The words are written class by class from the writer's own knowledge, with no outside list. A
//! lemma is written once: not in `lexicon.rs`, not among the 3L7 entries of `entry.rs`, except the
//! four harm verbs the packet names ([`EXEMPT`]), which the reader needs and 3L7 holds without a
//! reader concept.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use super::adapt::from_legend;
use super::lexicon::{self as lex, Form, Hit};
use super::morph::{self, AForm, Cat, Features, NForm, VForm};
use super::Concept as EConcept;
use crate::mcl::legend;

/// One class of words: a part of speech, the legend concept its words take by default, the
/// English concept the reader takes when a word's own legend concept has no English word, and
/// its words.
pub struct Class {
    /// The class's name for the reader of the table; the tests report it.
    #[allow(dead_code)]
    pub name: &'static str,
    pub cat: Cat,
    /// The legend concept of a word of the class with no nearer one (`docs/mcl-legend.tsv`).
    pub concept: &'static str,
    /// The concept the reader takes for a noun or verb of the class whose legend concept has no
    /// English word. `None` for adjectives and adverbs.
    pub reading: Option<EConcept>,
    /// Words that take the class's concept and whose forms follow the rules of `morph`.
    pub plain: &'static [&'static str],
    /// Words with a concept of their own (`""` for the class's) and their irregular forms: past
    /// and participle for a verb, the plurals for a noun (the lemma itself for a mass noun), the
    /// comparative and superlative for an adjective; none for a word that is regular.
    pub own: &'static [(&'static str, &'static str, &'static [&'static str])],
}

#[cfg(test)]
/// The harm verbs the packet names. 3L7 holds them in `entry.rs`, but the reader reads only
/// `lexicon.rs` and this table, so they are written here with their reader concepts.
/// Words written here and in the entries alike: the harm verbs, and `wish`, which the composer of `Op::Wishes` needs (6L1).
const EXEMPT: [&str; 7] = ["steal", "attack", "hit", "rob", "wish", "threaten", "pray"];

// The table, class by class: written by `lingua-compiler` from `languages/en/lexicon/general-*.ron`.
include!(concat!(env!("OUT_DIR"), "/general_classes.rs"));

/// The spellings of a word with their features. An irregular form is one of the word's own list;
/// the rest follow the rules of [`morph`].
fn spellings(cat: Cat, lemma: &str, irr: &[&str]) -> Vec<(String, Features)> {
    let mut out = vec![(lemma.to_string(), Features::Other)];
    match cat {
        Cat::Verb => {
            out[0].1 = Features::Verb(VForm::Base);
            out.push((morph::verb_form(lemma, VForm::Third), Features::Verb(VForm::Third)));
            let past = irr.first().map_or_else(|| morph::verb_form(lemma, VForm::Past), |s| s.to_string());
            let part = irr.get(1).or(irr.first()).map_or_else(|| morph::verb_form(lemma, VForm::Participle), |s| s.to_string());
            out.push((past, Features::Verb(VForm::Past)));
            out.push((part, Features::Verb(VForm::Participle)));
            out.push((morph::verb_form(lemma, VForm::Ing), Features::Verb(VForm::Ing)));
            for v in irr.iter().skip(2) {
                out.push((v.to_string(), Features::Verb(VForm::Past)));
            }
        }
        Cat::Noun => {
            out[0].1 = Features::Noun(NForm::Singular);
            if irr.is_empty() {
                out.push((morph::noun_form(lemma, NForm::Plural), Features::Noun(NForm::Plural)));
            }
            for p in irr {
                out.push((p.to_string(), Features::Noun(NForm::Plural)));
            }
        }
        Cat::Adj => {
            out[0].1 = Features::Adj(AForm::Plain);
            if irr.is_empty() {
                for f in [AForm::Comparative, AForm::Superlative] {
                    if let Some(s) = morph::adj_form(lemma, f) {
                        out.push((s, Features::Adj(f)));
                    }
                }
            }
            for (i, s) in irr.iter().enumerate() {
                let f = if i == 0 { AForm::Comparative } else { AForm::Superlative };
                out.push((s.to_string(), Features::Adj(f)));
            }
        }
        Cat::Adv => {}
    }
    out
}

/// Every word of a class: the plain ones with the class's concept, then the others.
fn words(c: &Class) -> impl Iterator<Item = (&'static str, &'static str, &'static [&'static str])> + '_ {
    c.plain.iter().map(|w| (*w, "", &[][..])).chain(c.own.iter().copied())
}

/// The legend name a word stands for: its own, else its class's.
fn legend_name(c: &Class, own: &'static str) -> &'static str {
    if own.is_empty() {
        c.concept
    } else {
        own
    }
}

/// Whether the table has the spelling, as any part of speech and any form of it.
pub(super) fn holds(word: &str) -> bool {
    CLASSES.iter().any(|c| words(c).any(|(lemma, _, irr)| could_be(lemma, irr, word) && spellings(c.cat, lemma, irr).iter().any(|(form, _)| form == word)))
}

/// Keep the specific dictionary concept when checking a proposed noun definition.
pub(super) fn noun_concept(word: &str) -> Option<crate::mcl::Concept> {
    CLASSES.iter().filter(|c| c.cat == Cat::Noun).find_map(|c| {
        let (_, own, _) = words(c).find(|(lemma, _, _)| *lemma == word)?;
        legend::concept(legend_name(c, own))
    })
}

/// The reader's concept of a noun or verb: the English concept of its legend concept, else the
/// class's reading.
fn reading(c: &Class, own: &'static str) -> Option<EConcept> {
    legend::concept(legend_name(c, own)).and_then(from_legend).or(c.reading)
}

/// Whether a spelling can be a form of a word, by the same cheap test `morph::analyse` uses: the
/// start of a rule form is the start of the lemma, and an irregular form is listed.
fn could_be(lemma: &str, irr: &[&str], word: &str) -> bool {
    let keep = lemma.len().saturating_sub(2);
    word.get(..keep) == lemma.get(..keep) || irr.contains(&word)
}

/// The reader's own reading of a spelling in this table: the noun or verb it can be.
fn table_hit(word: &str) -> Hit {
    index().get(word).copied().unwrap_or_default()
}

/// Every spelling of the table's nouns and verbs with what the reader takes it for, made once: the table never changes.
fn index() -> &'static BTreeMap<String, Hit> {
    static INDEX: OnceLock<BTreeMap<String, Hit>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut all: BTreeMap<String, Hit> = BTreeMap::new();
        for c in CLASSES.iter().filter(|c| matches!(c.cat, Cat::Noun | Cat::Verb)) {
            for (lemma, own, irr) in words(c) {
                let Some(r) = reading(c, own) else { continue };
                for (form, f) in spellings(c.cat, lemma, irr) {
                    if !could_be(lemma, irr, &form) {
                        continue;
                    }
                    match f {
                        Features::Noun(n) => {
                            all.entry(form).or_default().noun.get_or_insert((r, n == NForm::Plural));
                        }
                        // A participle that is not also a past form ("stolen") is not offered to the reader:
                        // the reader's clause for "was" + participle fails on it, where an unknown word read.
                        Features::Verb(v) if v != VForm::Participle => {
                            let f = match v {
                                VForm::Base => Form::Base,
                                VForm::Third => Form::Third,
                                VForm::Past | VForm::Participle => Form::Past,
                                VForm::Ing => Form::Ing,
                            };
                            all.entry(form).or_default().verb.get_or_insert((r, f));
                        }
                        _ => {}
                    }
                }
            }
        }
        all
    })
}

/// The reader's lookup: its own lexicon first; this table only for a word the lexicon does not
/// know at all (a word it knows as one part of speech is not given a second one here, which would
/// change how the reader parses it: "cost" is a verb of the lexicon, not a noun as well).
pub(super) fn after(hit: Hit, word: &str) -> Hit {
    // A quality of the lexicon is read as a quality (an unknown word placed where a quality goes),
    // so the table never takes it: "cool" stays a quality, as before.
    if hit.noun.is_some() || hit.verb.is_some() || lex::quality_word(word).is_some() {
        return hit;
    }
    table_hit(word)
}

#[cfg(test)]
mod tests;
