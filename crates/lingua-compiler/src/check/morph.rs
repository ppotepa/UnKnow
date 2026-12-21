//! The checks of the rules of regular forms: names, classes, and that each rule's example is taken by it.

use super::{at_least_one, diag, text_of};
use crate::diag::Cursor;
use crate::schema::morphology as s;
use crate::schema::{Cat, Form};
use crate::{Diag, Package};
use grammar::morph as g;
use std::collections::BTreeSet;

/// The paradigms every package of rules has, in the order the engine names them.
const PARADIGMS: [&str; 7] =
    ["verb.third", "verb.past", "verb.part", "verb.ing", "noun.plural", "adj.comparative", "adj.superlative"];

/// The classes the compiler makes from the lexicon.
const MASS: &str = "@mass";
const PLURAL_FORMS: &str = "@plural_forms";

pub(super) fn check(p: &Package, out: &mut Vec<Diag>) {
    let Some((rel, m)) = &p.morphology else { return };
    let text = text_of(p, rel);
    let before = out.len();
    letters(p, rel, text, &m.letters, out);
    classes(p, rel, text, m, out);
    paradigms(p, rel, text, m, out);
    if out.len() == before {
        examples(p, rel, text, m, out);
    }
}

fn lower(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_lowercase())
}

fn letters(p: &Package, rel: &str, text: &str, l: &s::Letters, out: &mut Vec<Diag>) {
    let line = at_least_one(Cursor::new(text).next_raw("letters"));
    let fields = [
        ("vowels", &l.vowels),
        ("not_first", &l.not_first),
        ("silent_final", &l.silent_final),
        ("silent_kept_after", &l.silent_kept_after),
        ("never_doubled", &l.never_doubled),
    ];
    for (name, value) in fields {
        if !lower(value) {
            out.push(diag(p, rel, line, format!("letters.{name} {value:?} is not ASCII lower case")));
        }
    }
    if l.vowels.is_empty() {
        out.push(diag(p, rel, line, "letters.vowels is empty".to_string()));
    }
    for (letter, before) in &l.not_after {
        for value in [letter, before] {
            if value.len() != 1 || !lower(value) {
                out.push(diag(p, rel, line, format!("letters.not_after {value:?} is not one ASCII lower case letter")));
            }
        }
    }
}

fn classes(p: &Package, rel: &str, text: &str, m: &s::Morphology, out: &mut Vec<Diag>) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut cursor = Cursor::new(text);
    for class in &m.classes {
        let name = class.name.as_str();
        let line = at_least_one(cursor.next(Some("name"), name));
        if name.starts_with('@') {
            out.push(diag(p, rel, line, format!("class {name}: a name that starts with @ is made by the compiler")));
        }
        if !seen.insert(name) {
            out.push(diag(p, rel, line, format!("class {name} is given twice")));
        }
        if class.words.is_empty() {
            out.push(diag(p, rel, line, format!("class {name} has no word")));
        }
        for word in class.words.iter().filter(|w| w.is_empty() || !lower(w)) {
            out.push(diag(p, rel, line, format!("class {name}: word {word:?} is not ASCII lower case")));
        }
    }
}

/// The line of each rule of the paradigm called `name`: the line of its example, which is written once to a rule.
fn rule_lines(text: &str, paradigm: &s::Paradigm) -> (u32, Vec<u32>) {
    let mut cursor = Cursor::new(text);
    let head = at_least_one(cursor.next(Some("name"), &paradigm.name));
    let lines = paradigm
        .rules
        .iter()
        .map(|rule| match cursor.next_raw(&format!("example: ({:?}", rule.example.0)) {
            0 => head,
            line => line,
        })
        .collect();
    (head, lines)
}

/// The classes a condition asks about, each with whether the test is under a `Not`.
fn class_refs<'a>(c: &'a s::Cond, negated: bool, found: &mut Vec<(&'a str, bool)>) {
    match c {
        s::Cond::InClass(name) | s::Cond::EndsWithClass(name) => found.push((name, negated)),
        s::Cond::Not(inner) => class_refs(inner, !negated, found),
        s::Cond::All(list) | s::Cond::Any(list) => list.iter().for_each(|inner| class_refs(inner, negated, found)),
        _ => {}
    }
}

fn paradigms(p: &Package, rel: &str, text: &str, m: &s::Morphology, out: &mut Vec<Diag>) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let known: BTreeSet<&str> = m.classes.iter().map(|c| c.name.as_str()).chain([MASS, PLURAL_FORMS]).collect();
    for paradigm in &m.paradigms {
        let name = paradigm.name.as_str();
        let (head, lines) = rule_lines(text, paradigm);
        if !PARADIGMS.contains(&name) {
            out.push(diag(p, rel, head, format!("paradigm {name} is none of {}", PARADIGMS.join(", "))));
        }
        if !seen.insert(name) {
            out.push(diag(p, rel, head, format!("paradigm {name} is given twice")));
        }
        for (index, rule) in paradigm.rules.iter().enumerate() {
            let mut refs = Vec::new();
            class_refs(&rule.when, false, &mut refs);
            for (class, _) in refs {
                if !known.contains(class) {
                    out.push(diag(p, rel, lines[index], format!("{name} rule {}: no class {class}", index + 1)));
                }
            }
        }
    }
    let at = at_least_one(Cursor::new(text).next_raw("paradigms"));
    for name in PARADIGMS.iter().filter(|name| !seen.contains(**name)) {
        out.push(diag(p, rel, at, format!("paradigm {name} is missing")));
    }
}

/// The words the lexicon gives the compiler's own classes: the mass nouns, and every plural text.
fn lexicon_classes(p: &Package) -> (BTreeSet<String>, BTreeSet<String>) {
    let (mut mass, mut plurals) = (BTreeSet::new(), BTreeSet::new());
    for (_, part) in &p.lexicon {
        for word in part.words.iter().filter(|w| w.cat == Cat::Noun) {
            if word.mass {
                mass.insert(word.lemma.clone());
            }
            plurals.extend(word.plural.iter().cloned());
            plurals.extend(word.variants.iter().filter(|(form, _)| *form == Form::Plural).map(|(_, text)| text.clone()));
        }
    }
    (mass, plurals)
}

fn leak_str(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn leak_list(list: Vec<g::Cond>) -> &'static [g::Cond] {
    Box::leak(list.into_boxed_slice())
}

/// The condition as the interpreter reads it, with each class name turned into its index in `names`.
fn cond(c: &s::Cond, names: &[String]) -> g::Cond {
    let index = |name: &String| names.iter().position(|n| n == name).unwrap_or(usize::MAX) as u16;
    let all = |list: &[s::Cond]| leak_list(list.iter().map(|inner| cond(inner, names)).collect());
    match c {
        s::Cond::Always => g::Cond::Always,
        s::Cond::Is(t) => g::Cond::Is(leak_str(t)),
        s::Cond::EndsWith(t) => g::Cond::EndsWith(leak_str(t)),
        s::Cond::EndsWithAny(list) => {
            g::Cond::EndsWithAny(Box::leak(list.iter().map(|t| leak_str(t)).collect::<Vec<_>>().into_boxed_slice()))
        }
        s::Cond::InClass(name) => g::Cond::InClass(index(name)),
        s::Cond::EndsWithClass(name) => g::Cond::EndsWithClass(index(name)),
        s::Cond::ConsonantBefore(t) => g::Cond::ConsonantBefore(leak_str(t)),
        s::Cond::Cvc => g::Cond::Cvc,
        s::Cond::Syllables(n) => g::Cond::Syllables(*n),
        s::Cond::Not(inner) => g::Cond::Not(Box::leak(Box::new(cond(inner, names)))),
        s::Cond::All(list) => g::Cond::All(all(list)),
        s::Cond::Any(list) => g::Cond::Any(all(list)),
    }
}

fn op(o: &s::Op) -> g::Op {
    match o {
        s::Op::Keep => g::Op::Keep,
        s::Op::Append(t) => g::Op::Append(leak_str(t)),
        s::Op::Replace(n, t) => g::Op::Replace(*n, leak_str(t)),
        s::Op::Double(t) => g::Op::Double(leak_str(t)),
        s::Op::Nothing => g::Op::Nothing,
    }
}

/// The tables in memory. The compiler is a short tool, so the data is leaked to get `'static` slices.
///
/// `@mass` and `@plural_forms` hold the words of the lexicon and, besides, the example of each rule that asks about
/// them (not under a `Not`): a package without those words can still be checked, and a rule that names such a class
/// is tried on its own example.
fn tables(m: &s::Morphology, lexicon: (BTreeSet<String>, BTreeSet<String>)) -> g::Tables {
    let mut names: Vec<String> = m.classes.iter().map(|c| c.name.clone()).collect();
    let mut words: Vec<BTreeSet<String>> = m.classes.iter().map(|c| c.words.iter().cloned().collect()).collect();
    names.extend([MASS.to_string(), PLURAL_FORMS.to_string()]);
    words.extend([lexicon.0, lexicon.1]);
    for rule in m.paradigms.iter().flat_map(|paradigm| &paradigm.rules) {
        let mut refs = Vec::new();
        class_refs(&rule.when, false, &mut refs);
        for (class, _) in refs.into_iter().filter(|(class, negated)| class.starts_with('@') && !negated) {
            if let Some(at) = names.iter().position(|n| n == class) {
                words[at].insert(rule.example.0.clone());
            }
        }
    }
    let classes: Vec<&'static [&'static str]> = words
        .iter()
        .map(|set| &*Box::leak(set.iter().map(|w| leak_str(w)).collect::<Vec<_>>().into_boxed_slice()))
        .collect();
    let paradigms: Vec<&'static [g::Rule]> = m
        .paradigms
        .iter()
        .map(|paradigm| {
            let rules: Vec<g::Rule> =
                paradigm.rules.iter().map(|r| g::Rule { when: cond(&r.when, &names), then: op(&r.then) }).collect();
            &*Box::leak(rules.into_boxed_slice())
        })
        .collect();
    let byte = |s: &str| s.bytes().next().unwrap_or(0);
    let not_after: Vec<(u8, u8)> = m.letters.not_after.iter().map(|(a, b)| (byte(a), byte(b))).collect();
    let l = &m.letters;
    g::Tables {
        letters: g::Letters {
            vowels: leak_str(&l.vowels),
            not_after: Box::leak(not_after.into_boxed_slice()),
            not_first: leak_str(&l.not_first),
            silent_final: leak_str(&l.silent_final),
            silent_kept_after: leak_str(&l.silent_kept_after),
            never_doubled: leak_str(&l.never_doubled),
        },
        classes: Box::leak(classes.into_boxed_slice()),
        paradigms: Box::leak(paradigms.into_boxed_slice()),
    }
}

/// Each rule's example: the first rule of the paradigm that holds for the word is this rule, and it gives the form.
fn examples(p: &Package, rel: &str, text: &str, m: &s::Morphology, out: &mut Vec<Diag>) {
    let t = tables(m, lexicon_classes(p));
    for (at, paradigm) in m.paradigms.iter().enumerate() {
        let (_, lines) = rule_lines(text, paradigm);
        for (index, rule) in paradigm.rules.iter().enumerate() {
            let (word, form) = (rule.example.0.as_str(), rule.example.1.as_str());
            let who = format!("{} rule {}: example {word:?}", paradigm.name, index + 1);
            let took = t.paradigms[at].iter().position(|r| g::holds(&t, &r.when, word));
            let problem = match took {
                None => Some(format!("{who} is taken by no rule")),
                Some(k) if k != index => Some(format!("{who} is taken by rule {}", k + 1)),
                Some(_) => {
                    let got = g::apply(&t, at, word);
                    let want = if form.is_empty() { None } else { Some(form.to_string()) };
                    (got != want).then(|| format!("{who} gives {got:?}, not {want:?}"))
                }
            };
            if let Some(message) = problem {
                out.push(diag(p, rel, lines[index], message));
            }
        }
    }
}

#[cfg(test)]
#[path = "morph_tests.rs"]
mod tests;
