//! `form_index.rs`: the three sorted tables the engine searches by binary search, made once at build time.
//!
//! - `FORM_INDEX`: `(spelling, row, form)` for every form of every row of `ENTRIES`. `row` is the place of the row in
//!   `ENTRIES` (the lexicon rows without `forms_only`, in order); `form` is the place of the form in the list the engine's
//!   `english::morph::forms` makes for that row. The table is sorted by spelling bytes, then row, then form. That key is
//!   also the order in which the old scan of the lexicon found the readings of one spelling: rows in table order, forms
//!   of a row in list order.
//! - `BY_LEMMA`: `(lemma, row)`, sorted by lemma; the rows of one lemma stay in table order.
//! - `BY_CONCEPT`: `(concept name, row)`, sorted by name; the rows of one concept stay in table order.
//!
//! The forms are made as the engine makes them: the forms a row gives itself first, then the rules of
//! `morphology/rules.ron`, run by the interpreter `grammar::morph` over the same tables `morph_rules.rs` writes.

use std::collections::BTreeSet;
use std::fmt::Write;

use grammar::morph as g;

use crate::schema::morphology as s;
use crate::schema::{Cat, Form, Word};
use crate::{Diag, Package};

/// The compiler's own word classes, as in `morph_rules.rs`.
const MASS: &str = "@mass";
const PLURAL_FORMS: &str = "@plural_forms";

/// The forms of a verb that the tables name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Vf {
    Base,
    Third,
    Past,
    Part,
    Ing,
}

const VERB_FORMS: [(Vf, &str); 5] =
    [(Vf::Base, ""), (Vf::Third, "verb.third"), (Vf::Past, "verb.past"), (Vf::Part, "verb.part"), (Vf::Ing, "verb.ing")];

/// The text of `form_index.rs`. Called only when the manifest names the rules of forms.
pub(super) fn text(p: &Package) -> Result<String, Vec<Diag>> {
    let Some((_, m)) = &p.morphology else { return Ok(String::new()) };
    let words: Vec<&Word> = p.lexicon.iter().flat_map(|(_, part)| part.words.iter()).collect();
    let rows: Vec<&Word> = words.iter().copied().filter(|w| !w.forms_only).collect();
    let too_long = |what: &str, n: usize| {
        vec![Diag::new("form_index.rs", 0, format!("{what} has {n} entries; an index of u16 holds at most {}", u16::MAX))]
    };
    if rows.len() > u16::MAX as usize {
        return Err(too_long("the lexicon", rows.len()));
    }

    let lex = Lex::new(&words, m);
    let mut forms: Vec<(String, u16, u16)> = Vec::new();
    for (row, word) in rows.iter().enumerate() {
        let list = lex.forms(word);
        if list.len() > u16::MAX as usize {
            return Err(too_long(&format!("the row of {}", word.lemma), list.len()));
        }
        for (at, spelling) in list.into_iter().enumerate() {
            forms.push((spelling, row as u16, at as u16));
        }
    }
    forms.sort();

    let mut by_lemma: Vec<(&str, u16)> = rows.iter().enumerate().map(|(r, w)| (w.lemma.as_str(), r as u16)).collect();
    by_lemma.sort();
    let mut by_concept: Vec<(&str, u16)> =
        rows.iter().enumerate().filter_map(|(r, w)| w.concept.as_deref().map(|c| (c, r as u16))).collect();
    by_concept.sort();

    let mut out = String::new();
    let _ = writeln!(
        out,
        "/// Every form of every row of `ENTRIES`: spelling, row, place of the form in the row's list of forms (see\n/// `english::morph::forms`). Sorted by spelling bytes, then row, then place: the order of the readings of one spelling.\npub static FORM_INDEX: &[(&str, u16, u16)] = &["
    );
    for (spelling, row, at) in &forms {
        let _ = writeln!(out, "    ({spelling:?}, {row}, {at}),");
    }
    out.push_str("];\n\n");
    let pairs = |doc: &str, name: &str, list: &[(&str, u16)]| {
        let mut t = format!("/// {doc}\npub static {name}: &[(&str, u16)] = &[\n");
        for (key, row) in list {
            let _ = writeln!(t, "    ({key:?}, {row}),");
        }
        t.push_str("];\n");
        t
    };
    out.push_str(&pairs("Every lemma with the rows of `ENTRIES` it has, sorted by lemma, rows in table order.", "BY_LEMMA", &by_lemma));
    out.push('\n');
    out.push_str(&pairs(
        "Every concept name with the rows of `ENTRIES` that have it, sorted by name, rows in table order.",
        "BY_CONCEPT",
        &by_concept,
    ));
    Ok(out)
}

/// The tables of irregular forms and the interpreter, as the engine holds them.
pub(super) struct Lex<'a> {
    /// Past and participle of the verbs that have both.
    verbs: Vec<(&'a str, &'a str, &'a str)>,
    /// Third person and "-ing" forms a verb gives itself.
    other: Vec<(&'a str, Vf, &'a str)>,
    nouns: Vec<(&'a str, &'a str)>,
    mass: Vec<&'a str>,
    verb_variants: Vec<(&'a str, &'a str, Vf)>,
    noun_variants: Vec<(&'a str, &'a str)>,
    adjs: Vec<(&'a str, &'a str, &'a str)>,
    tables: g::Tables,
    /// The place of each paradigm in `tables`, by name; `usize::MAX` where the file has none.
    verb: [usize; 5],
    noun: usize,
    comparative: usize,
    superlative: usize,
}

impl<'a> Lex<'a> {
    /// The tables as `emit/irregular.rs` writes them, from every word of the lexicon (`forms_only` ones too).
    pub(super) fn new(words: &[&'a Word], m: &s::Morphology) -> Lex<'a> {
        let mut lex = Lex {
            verbs: Vec::new(),
            other: Vec::new(),
            nouns: Vec::new(),
            mass: Vec::new(),
            verb_variants: Vec::new(),
            noun_variants: Vec::new(),
            adjs: Vec::new(),
            tables: tables(m, words),
            verb: [usize::MAX; 5],
            noun: place(m, "noun.plural"),
            comparative: place(m, "adj.comparative"),
            superlative: place(m, "adj.superlative"),
        };
        for (i, (_, name)) in VERB_FORMS.iter().enumerate().skip(1) {
            lex.verb[i] = place(m, name);
        }
        for word in words {
            let lemma = word.lemma.as_str();
            match word.cat {
                Cat::Verb => {
                    if let (Some(past), Some(part)) = (&word.past, &word.part) {
                        lex.verbs.push((lemma, past, part));
                    }
                    if let Some(third) = &word.third {
                        lex.other.push((lemma, Vf::Third, third));
                    }
                    if let Some(ing) = &word.ing {
                        lex.other.push((lemma, Vf::Ing, ing));
                    }
                }
                Cat::Noun => {
                    if let Some(plural) = &word.plural {
                        lex.nouns.push((lemma, plural));
                    }
                    if word.mass {
                        lex.mass.push(lemma);
                    }
                }
                Cat::Adj => {
                    if let (Some(c), Some(sup)) = (&word.comparative, &word.superlative) {
                        lex.adjs.push((lemma, c, sup));
                    }
                }
                Cat::Adv => {}
            }
            for (form, spelling) in &word.variants {
                let v = match (word.cat, form) {
                    (Cat::Noun, Form::Plural) => {
                        lex.noun_variants.push((lemma, spelling));
                        continue;
                    }
                    (Cat::Verb, Form::Base) => Vf::Base,
                    (Cat::Verb, Form::Third) => Vf::Third,
                    (Cat::Verb, Form::Past) => Vf::Past,
                    (Cat::Verb, Form::Participle) => Vf::Part,
                    (Cat::Verb, Form::Ing) => Vf::Ing,
                    // `emit/irregular.rs` reports a variant that does not fit.
                    _ => continue,
                };
                lex.verb_variants.push((lemma, spelling, v));
            }
        }
        lex
    }

    fn by_rule(&self, paradigm: usize, lemma: &str) -> Option<String> {
        if paradigm == usize::MAX {
            return None;
        }
        g::apply(&self.tables, paradigm, lemma)
    }

    fn verb_form(&self, lemma: &str, f: Vf) -> String {
        if f == Vf::Base {
            return lemma.to_string();
        }
        if let Some(t) = self.verbs.iter().find(|t| t.0 == lemma) {
            match f {
                Vf::Past => return t.1.to_string(),
                Vf::Part => return t.2.to_string(),
                _ => {}
            }
        }
        if let Some(t) = self.other.iter().find(|t| t.0 == lemma && t.1 == f) {
            return t.2.to_string();
        }
        let at = VERB_FORMS.iter().position(|(v, _)| *v == f).unwrap_or(0);
        self.by_rule(self.verb[at], lemma).unwrap_or_default()
    }

    fn noun_form(&self, lemma: &str) -> String {
        if self.mass.contains(&lemma) {
            return lemma.to_string();
        }
        if let Some(t) = self.nouns.iter().find(|t| t.0 == lemma) {
            return t.1.to_string();
        }
        self.by_rule(self.noun, lemma).unwrap_or_default()
    }

    fn adj_form(&self, lemma: &str, comparative: bool) -> Option<String> {
        if let Some(t) = self.adjs.iter().find(|t| t.0 == lemma) {
            return Some(if comparative { t.1 } else { t.2 }.to_string());
        }
        self.by_rule(if comparative { self.comparative } else { self.superlative }, lemma)
    }

    /// The spellings of a row in the order of `english::morph::forms`.
    pub(super) fn forms(&self, w: &Word) -> Vec<String> {
        let l = w.lemma.as_str();
        let mut out: Vec<String> = Vec::new();
        match w.cat {
            Cat::Verb => {
                for (f, _) in VERB_FORMS {
                    out.push(self.verb_form(l, f));
                }
                out.extend(self.verb_variants.iter().filter(|v| v.0 == l).map(|v| v.1.to_string()));
            }
            Cat::Noun => {
                out.push(l.to_string());
                out.push(self.noun_form(l));
                out.extend(self.noun_variants.iter().filter(|v| v.0 == l).map(|v| v.1.to_string()));
            }
            Cat::Adj => {
                out.push(l.to_string());
                out.extend(self.adj_form(l, true));
                out.extend(self.adj_form(l, false));
            }
            Cat::Adv => out.push(l.to_string()),
        }
        out
    }
}

/// The place of a paradigm in the file, or `usize::MAX`.
fn place(m: &s::Morphology, name: &str) -> usize {
    m.paradigms.iter().position(|p| p.name == name).unwrap_or(usize::MAX)
}

fn leak_str(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn leak_list(list: Vec<g::Cond>) -> &'static [g::Cond] {
    Box::leak(list.into_boxed_slice())
}

/// The condition as the interpreter reads it, each class name turned into its place in `names`.
fn cond(c: &s::Cond, names: &[String]) -> g::Cond {
    let index = |name: &String| names.iter().position(|n| n == name).unwrap_or(0) as u16;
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

/// The interpreter's tables exactly as `morph_rules.rs` writes them: the classes of the file, then `@mass` and
/// `@plural_forms` made from the lexicon, each sorted byte-wise. The compiler is a short tool, so the data is leaked.
fn tables(m: &s::Morphology, words: &[&Word]) -> g::Tables {
    let (mut mass, mut plurals): (BTreeSet<&str>, BTreeSet<&str>) = (BTreeSet::new(), BTreeSet::new());
    for word in words.iter().filter(|w| w.cat == Cat::Noun) {
        if word.mass {
            mass.insert(word.lemma.as_str());
        }
        plurals.extend(word.plural.as_deref());
        plurals.extend(word.variants.iter().filter(|(form, _)| *form == Form::Plural).map(|(_, t)| t.as_str()));
    }
    let mut names: Vec<String> = m.classes.iter().map(|c| c.name.clone()).collect();
    names.extend([MASS.to_string(), PLURAL_FORMS.to_string()]);
    let mut lists: Vec<BTreeSet<&str>> = m.classes.iter().map(|c| c.words.iter().map(String::as_str).collect()).collect();
    lists.extend([mass, plurals]);
    let classes: Vec<&'static [&'static str]> = lists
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

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
