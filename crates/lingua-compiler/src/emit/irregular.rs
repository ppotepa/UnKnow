//! `irregular.rs`: the six tables of forms that rules do not give, made from the typed forms of the lexicon
//! (docs/lingua.md 22.22). Rows are in lexicon order: the parts in manifest order, then the rows of each part.

use crate::schema::{Cat, Form};
use crate::{Diag, Package};

/// The text of `irregular.rs`.
pub(super) fn text(p: &Package) -> Result<String, Vec<Diag>> {
    let mut verbs: Vec<String> = Vec::new();
    let mut nouns: Vec<String> = Vec::new();
    let mut mass: Vec<String> = Vec::new();
    let mut variant_verbs: Vec<String> = Vec::new();
    let mut variant_nouns: Vec<String> = Vec::new();
    let mut adjs: Vec<String> = Vec::new();
    let mut other_forms: Vec<String> = Vec::new();
    let mut diags: Vec<Diag> = Vec::new();
    for (file, part) in &p.lexicon {
        for word in &part.words {
            let lemma = word.lemma.as_str();
            match word.cat {
                Cat::Verb => {
                    if let (Some(past), Some(part)) = (&word.past, &word.part) {
                        verbs.push(format!("    ({lemma:?}, {past:?}, {part:?}),\n"));
                    }
                    if let Some(third) = &word.third {
                        other_forms.push(format!("    ({lemma:?}, VForm::Third, {third:?}),\n"));
                    }
                    if let Some(ing) = &word.ing {
                        other_forms.push(format!("    ({lemma:?}, VForm::Ing, {ing:?}),\n"));
                    }
                }
                Cat::Noun => {
                    if let Some(plural) = &word.plural {
                        nouns.push(format!("    ({lemma:?}, {plural:?}),\n"));
                    }
                    if word.mass {
                        mass.push(format!("{lemma:?}"));
                    }
                }
                Cat::Adj => {
                    if let (Some(comparative), Some(superlative)) = (&word.comparative, &word.superlative) {
                        adjs.push(format!("    ({lemma:?}, {comparative:?}, {superlative:?}),\n"));
                    }
                }
                Cat::Adv => {}
            }
            for (form, spelling) in &word.variants {
                let target = match (word.cat, form) {
                    (Cat::Noun, Form::Plural) => {
                        variant_nouns.push(format!("    ({lemma:?}, {spelling:?}),\n"));
                        continue;
                    }
                    (Cat::Verb, Form::Base) => "Base",
                    (Cat::Verb, Form::Third) => "Third",
                    (Cat::Verb, Form::Past) => "Past",
                    (Cat::Verb, Form::Participle) => "Participle",
                    (Cat::Verb, Form::Ing) => "Ing",
                    _ => {
                        let message = format!("{lemma}: variant {form:?} does not fit a {:?}", word.cat);
                        diags.push(Diag::new(file.as_str(), p.texts.get(file).map_or(0, |text| crate::locate(text, lemma)), message));
                        continue;
                    }
                };
                variant_verbs.push(format!("    ({lemma:?}, {spelling:?}, VForm::{target}),\n"));
            }
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    let table = |doc: &str, name: &str, ty: &str, rows: &[String]| {
        format!("/// {doc}\npub const {name}: [{ty}; {}] = [\n{}];\n\n", rows.len(), rows.concat())
    };
    let mut out = String::new();
    out.push_str(&table("Irregular verbs: base, past, participle.", "IRREGULAR_VERBS", "(&str, &str, &str)", &verbs));
    out.push_str(&table("Irregular nouns: singular, plural.", "IRREGULAR_NOUNS", "(&str, &str)", &nouns));
    out.push_str(&format!(
        "/// Nouns whose plural is the same word (masses, and words only said in the plural).\npub const UNCOUNTABLE: [&str; {}] = [{}];\n\n",
        mass.len(),
        mass.join(", ")
    ));
    out.push_str(&table(
        "Other spellings of a verb form: lemma, form, which form it is.",
        "VARIANT_VERBS",
        "(&str, &str, VForm)",
        &variant_verbs,
    ));
    out.push_str(&table("Other plurals of a noun: singular, plural.", "VARIANT_NOUNS", "(&str, &str)", &variant_nouns));
    out.push_str(&table(
        "Adjectives with their own comparative and superlative: base, comparative, superlative.",
        "IRREGULAR_ADJS",
        "(&str, &str, &str)",
        &adjs,
    ));
    out.push_str(&table(
        "Third-person and \"-ing\" forms a verb row gives itself: lemma, form, text.",
        "OTHER_FORMS",
        "(&str, VForm, &str)",
        &other_forms,
    ));
    Ok(out.trim_end().to_string() + "\n")
}

#[cfg(test)]
#[path = "irregular_tests.rs"]
mod tests;
