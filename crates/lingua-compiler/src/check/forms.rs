//! The checks of the typed forms of a word: a form fits its category, pairs come together, a form is spelt as a word.

use super::{diag, text_of};
use crate::diag::Cursor;
use crate::schema::{Cat, Form, Register, Word};
use crate::{Diag, Package};

pub(super) fn check(p: &Package, out: &mut Vec<Diag>) {
    for (rel, part) in &p.lexicon {
        let mut cursor = Cursor::new(text_of(p, rel));
        for word in &part.words {
            let line = cursor.next(Some("lemma"), &word.lemma);
            for message in problems(word) {
                out.push(diag(p, rel, line.max(1), format!("{}: {message}", word.lemma)));
            }
        }
    }
}

/// Whether a variant's `Form` belongs to a word of this category.
fn fits(cat: Cat, form: Form) -> bool {
    match cat {
        Cat::Verb => matches!(form, Form::Base | Form::Third | Form::Past | Form::Participle | Form::Ing),
        Cat::Noun => matches!(form, Form::Plural),
        _ => false,
    }
}

/// A form is non-empty lower case without a space: letters, `-` and `'`.
fn spelt(form: &str) -> bool {
    !form.is_empty() && form.bytes().all(|b| b.is_ascii_lowercase() || b == b'-' || b == b'\'')
}

/// What is wrong with the forms of one word, in a fixed order.
fn problems(word: &Word) -> Vec<String> {
    let mut found = Vec::new();
    let cat = word.cat;
    let given = [
        ("third", &word.third, cat == Cat::Verb),
        ("past", &word.past, cat == Cat::Verb),
        ("part", &word.part, cat == Cat::Verb),
        ("ing", &word.ing, cat == Cat::Verb),
        ("plural", &word.plural, cat == Cat::Noun),
        ("comparative", &word.comparative, cat == Cat::Adj),
        ("superlative", &word.superlative, cat == Cat::Adj),
    ];
    for (name, form, allowed) in given {
        let Some(form) = form else { continue };
        if !allowed {
            found.push(format!("{name} does not fit a {cat:?}"));
        }
        if !spelt(form) {
            found.push(format!("invalid {name} form {form:?}"));
        }
    }
    if word.past.is_some() != word.part.is_some() {
        found.push("past and part come together".to_string());
    }
    if word.comparative.is_some() != word.superlative.is_some() {
        found.push("comparative and superlative come together".to_string());
    }
    if word.mass && cat != Cat::Noun {
        found.push(format!("mass does not fit a {cat:?}"));
    }
    if word.mass && word.plural.is_some() {
        found.push("mass excludes plural".to_string());
    }
    for (form, text) in &word.variants {
        if !fits(cat, *form) {
            found.push(format!("variant {form:?} does not fit a {cat:?}"));
        }
        if !spelt(text) {
            found.push(format!("invalid variant form {text:?}"));
        }
    }
    if word.forms_only {
        if word.concept.is_some() {
            found.push("a forms_only row has no concept".to_string());
        }
        if word.class.is_some() {
            found.push("a forms_only row has no class".to_string());
        }
        if word.register != Register::Neutral {
            found.push("a forms_only row has the neutral register".to_string());
        }
    }
    found
}
