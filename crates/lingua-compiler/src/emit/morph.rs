//! `morph_rules.rs`: the rules of regular forms as the constant tables `grammar::morph` interprets
//! (docs/lingua.md 22.22).

use crate::diag::file_of;
use crate::schema::morphology as s;
use crate::schema::{Cat, Form};
use crate::{locate, Diag, Package};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt::Write;

/// The classes the compiler makes from the lexicon, after the classes of the file.
const MASS: &str = "@mass";
const PLURAL_FORMS: &str = "@plural_forms";

/// The text of `morph_rules.rs`. Called only when the manifest names the rules.
///
/// The text has no `use` line: the file that includes it imports `grammar::morph::{Cond, Letters, Op, Rule, Tables}`.
/// An error is a rule that names a class that does not exist, or a letter pair that is not two letters.
pub(super) fn text(p: &Package) -> Result<String, Vec<Diag>> {
    let Some((rel, m)) = &p.morphology else { return Ok(String::new()) };
    let (mass, plurals) = lexicon_classes(p);
    let mut classes: Vec<(&str, Vec<&str>)> =
        m.classes.iter().map(|c| (c.name.as_str(), sorted(c.words.iter().map(String::as_str)))).collect();
    classes.push((MASS, sorted(mass.iter().map(String::as_str))));
    classes.push((PLURAL_FORMS, sorted(plurals.iter().map(String::as_str))));

    let diags = RefCell::new(Vec::new());
    let at = |key: &str| locate(p.texts.get(rel).map_or("", String::as_str), key);
    let bad = |key: &str, message: String| diags.borrow_mut().push(Diag::new(file_of(&p.root, rel), at(key), message));

    let mut pairs = String::new();
    for (letter, before) in &m.letters.not_after {
        match (letter.as_bytes(), before.as_bytes()) {
            ([a], [b]) if a.is_ascii_lowercase() && b.is_ascii_lowercase() => {
                let _ = write!(pairs, "(b'{}', b'{}'), ", *a as char, *b as char);
            }
            _ => bad(letter, format!("letters.not_after ({letter:?}, {before:?}) is not two ASCII lower case letters")),
        }
    }

    let index = |name: &str| classes.iter().position(|(n, _)| *n == name);
    let mut out = String::new();
    let l = &m.letters;
    out.push_str("pub static MORPH: Tables = Tables {\n");
    let _ = writeln!(
        out,
        "    letters: Letters {{ vowels: {:?}, not_after: &[{}], not_first: {:?}, silent_final: {:?}, silent_kept_after: {:?}, never_doubled: {:?} }},",
        l.vowels,
        pairs.trim_end_matches([',', ' ']),
        l.not_first,
        l.silent_final,
        l.silent_kept_after,
        l.never_doubled
    );
    out.push_str("    classes: &[\n");
    for (name, words) in &classes {
        let list: Vec<String> = words.iter().map(|w| format!("{w:?}")).collect();
        let _ = writeln!(out, "        &[{}], // {name}", list.join(", "));
    }
    out.push_str("    ],\n    paradigms: &[\n");
    for paradigm in &m.paradigms {
        out.push_str("        &[\n");
        for (number, rule) in paradigm.rules.iter().enumerate() {
            let unknown = |name: &str| {
                bad(name, format!("{} rule {}: no class {name}", paradigm.name, number + 1));
                0
            };
            let when = cond(&rule.when, &|name| index(name).unwrap_or_else(|| unknown(name)));
            let _ = writeln!(out, "            Rule {{ when: {when}, then: {} }},", op(&rule.then));
        }
        out.push_str("        ],\n");
    }
    out.push_str("    ],\n};\n\n");

    for (number, paradigm) in m.paradigms.iter().enumerate() {
        let name = paradigm.name.to_ascii_uppercase().replace('.', "_");
        let _ = writeln!(out, "pub const {name}: usize = {number};");
    }
    out.push_str("\npub const MORPH_EXAMPLES: &[(usize, &str, &str)] = &[\n");
    for (number, paradigm) in m.paradigms.iter().enumerate() {
        for rule in &paradigm.rules {
            let _ = writeln!(out, "    ({number}, {:?}, {:?}),", rule.example.0, rule.example.1);
        }
    }
    out.push_str("];\n");

    let diags = diags.into_inner();
    if diags.is_empty() {
        Ok(out)
    } else {
        Err(diags)
    }
}

fn sorted<'a>(words: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let set: BTreeSet<&str> = words.collect();
    set.into_iter().collect()
}

/// The mass nouns of the lexicon, and every plural text: the `plural` of a noun and its `Plural` variants.
fn lexicon_classes(p: &Package) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut mass, mut plurals) = (BTreeSet::new(), BTreeSet::new());
    for (_, part) in &p.lexicon {
        for word in part.words.iter().filter(|w| w.cat == Cat::Noun) {
            if word.mass {
                mass.insert(word.lemma.clone());
            }
            plurals.extend(word.plural.iter().cloned());
            plurals.extend(word.variants.iter().filter(|(form, _)| *form == Form::Plural).map(|(_, t)| t.clone()));
        }
    }
    (mass, plurals)
}

/// A condition as Rust source; `index` gives the index of a class by its name.
fn cond(c: &s::Cond, index: &dyn Fn(&str) -> usize) -> String {
    let list = |items: &[s::Cond]| items.iter().map(|inner| cond(inner, index)).collect::<Vec<_>>().join(", ");
    match c {
        s::Cond::Always => "Cond::Always".to_string(),
        s::Cond::Is(t) => format!("Cond::Is({t:?})"),
        s::Cond::EndsWith(t) => format!("Cond::EndsWith({t:?})"),
        s::Cond::EndsWithAny(texts) => {
            let items: Vec<String> = texts.iter().map(|t| format!("{t:?}")).collect();
            format!("Cond::EndsWithAny(&[{}])", items.join(", "))
        }
        s::Cond::InClass(name) => format!("Cond::InClass({})", index(name)),
        s::Cond::EndsWithClass(name) => format!("Cond::EndsWithClass({})", index(name)),
        s::Cond::ConsonantBefore(t) => format!("Cond::ConsonantBefore({t:?})"),
        s::Cond::Cvc => "Cond::Cvc".to_string(),
        s::Cond::Syllables(n) => format!("Cond::Syllables({n})"),
        s::Cond::Not(inner) => format!("Cond::Not(&{})", cond(inner, index)),
        s::Cond::All(items) => format!("Cond::All(&[{}])", list(items)),
        s::Cond::Any(items) => format!("Cond::Any(&[{}])", list(items)),
    }
}

fn op(o: &s::Op) -> String {
    match o {
        s::Op::Keep => "Op::Keep".to_string(),
        s::Op::Append(t) => format!("Op::Append({t:?})"),
        s::Op::Replace(n, t) => format!("Op::Replace({n}, {t:?})"),
        s::Op::Double(t) => format!("Op::Double({t:?})"),
        s::Op::Nothing => "Op::Nothing".to_string(),
    }
}

#[cfg(test)]
#[path = "morph_tests.rs"]
mod tests;
