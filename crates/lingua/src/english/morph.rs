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
