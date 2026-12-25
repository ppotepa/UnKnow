//! Word forms by rule, both ways.
//!
//! [`verb_form`], [`noun_form`] and [`adj_form`] write a form from a lemma: by rule, unless the
//! word is in the irregular tables of [`super::irregular`]. [`analyse`] reads a spelling back: every
//! lemma of the lexicon ([`super::entry::ENTRIES`]) it can come from, with the features of the form.

use super::entry::{Entry, ENTRIES};
use super::irregular::{
    IRREGULAR_ADJS, IRREGULAR_NOUNS, IRREGULAR_VERBS, OTHER_FORMS, UNCOUNTABLE, VARIANT_NOUNS, VARIANT_VERBS,
};
use grammar::morph::apply;

/// The category of a word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cat {
    Noun,
    Verb,
    Adj,
    Adv,
}

pub use crate::voice::{NounForm as NForm, VerbForm as VForm};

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

/// A form by the rules of the package, or `None` where the paradigm gives none.
fn by_rule(paradigm: usize, lemma: &str) -> Option<String> {
    apply(&rules::MORPH, paradigm, lemma)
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
    if let Some(t) = OTHER_FORMS.iter().find(|t| t.0 == lemma && t.1 == f) {
        return t.2.to_string();
    }
    let paradigm = match f {
        VForm::Base => unreachable!("the base form returned above"),
        VForm::Third => rules::VERB_THIRD,
        VForm::Past => rules::VERB_PAST,
        VForm::Participle => rules::VERB_PART,
        VForm::Ing => rules::VERB_ING,
    };
    by_rule(paradigm, lemma).unwrap_or_default()
}

/// "grandchild", "grandchildren": a word made of a word of the lexicon and a noun with its own plural takes that plural.
fn compound_plural(lemma: &str) -> Option<String> {
    IRREGULAR_NOUNS.iter().find_map(|(last, plural)| {
        let first = lemma.strip_suffix(last).filter(|f| f.len() >= 3)?;
        super::entry::entries_for(first).next().map(|_| format!("{first}{plural}"))
    })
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
    if let Some(plural) = super::worldread::plural_of(lemma) {
        return plural.to_string();
    }
    if let Some(plural) = compound_plural(lemma) {
        return plural;
    }
    by_rule(rules::NOUN_PLURAL, lemma).unwrap_or_default()
}

/// The form of an adjective, or `None` where "more" and "most" are used.
pub fn adj_form(lemma: &str, f: AForm) -> Option<String> {
    if f == AForm::Plain {
        return Some(lemma.to_string());
    }
    if let Some(t) = IRREGULAR_ADJS.iter().find(|t| t.0 == lemma) {
        return Some(if f == AForm::Comparative { t.1 } else { t.2 }.to_string());
    }
    by_rule(if f == AForm::Comparative { rules::ADJ_COMPARATIVE } else { rules::ADJ_SUPERLATIVE }, lemma)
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
///
/// The spelling is found by binary search in [`index::FORM_INDEX`], which the compiler writes sorted by spelling, then
/// row, then place of the form: the readings come in table order, as the old scan of the lexicon gave them. A reading
/// that two rows share is given once.
pub fn analyse(word: &str) -> Vec<Analysis> {
    let mut out: Vec<Analysis> = Vec::new();
    for &(_, row, at) in index::span(index::FORM_INDEX, word, |r| r.0) {
        let Some(e) = ENTRIES.get(row as usize) else { continue };
        let Some((_, features)) = forms(e).into_iter().nth(at as usize) else { continue };
        let a = Analysis { lemma: e.lemma, cat: e.cat, features };
        if !out.contains(&a) {
            out.push(a);
        }
    }
    if out.is_empty() {
        out = super::worldread::entry_nouns(word);
    }
    out
}

pub(crate) mod index;
pub(crate) mod rules;

#[cfg(test)]
mod tests;
