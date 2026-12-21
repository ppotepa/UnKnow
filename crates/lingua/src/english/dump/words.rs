//! The words of the forms dump: the lexicon's entries, the concept table, the general classes and the
//! world packs, each with the forms the writer makes; and the read line of each distinct form.

use super::field;
use crate::english::entry::ENTRIES;
use crate::english::general::CLASSES;
use crate::english::lexicon::LEX;
use crate::english::morph::{adj_form, analyse, noun_form, verb_form, AForm, Cat, NForm, VForm};
use std::collections::BTreeSet;
use worldgraph::source::Pos;

/// The text the dump writes where a category has no such form (an adjective with no comparative).
const NONE: &str = "-";

/// The word lines and the distinct spellings (first seen first) of every source.
#[derive(Default)]
struct Collect {
    words: Vec<String>,
    spellings: Vec<String>,
    seen_word: BTreeSet<(&'static str, String, String, String)>,
    seen_form: BTreeSet<String>,
}

impl Collect {
    /// One line for a word and category of a source; a word line repeats only when its forms differ.
    fn add(&mut self, source: &'static str, lemma: &str, cat: Cat, forms: Vec<String>) {
        let shown: Vec<String> = forms.iter().map(|f| field(f)).collect();
        let shown = shown.join(",");
        if !self.seen_word.insert((source, lemma.to_string(), format!("{cat:?}"), shown.clone())) {
            return;
        }
        self.words.push(format!("{source}\t{}\t{cat:?}\t{shown}", field(lemma)));
        for f in forms {
            if f != NONE && self.seen_form.insert(f.clone()) {
                self.spellings.push(f);
            }
        }
    }
}

/// The forms the writer makes for a word of a category: a verb's base, third, past, participle and
/// "-ing"; a noun's singular and plural; an adjective's plain, comparative and superlative; an
/// adverb's own spelling.
fn forms_of(lemma: &str, cat: Cat) -> Vec<String> {
    match cat {
        Cat::Verb => [VForm::Base, VForm::Third, VForm::Past, VForm::Participle, VForm::Ing]
            .into_iter()
            .map(|f| verb_form(lemma, f))
            .collect(),
        Cat::Noun => [NForm::Singular, NForm::Plural].into_iter().map(|f| noun_form(lemma, f)).collect(),
        Cat::Adj => [AForm::Plain, AForm::Comparative, AForm::Superlative]
            .into_iter()
            .map(|f| adj_form(lemma, f).unwrap_or_else(|| NONE.to_string()))
            .collect(),
        Cat::Adv => vec![lemma.to_string()],
    }
}

/// The spellings the general table makes for a word of its class: the word, its own irregular forms
/// where it has them, and the rules of `morph` for the rest, in the order `general` makes them.
fn general_forms(cat: Cat, lemma: &str, irr: &[&str]) -> Vec<String> {
    let mut out = vec![lemma.to_string()];
    match cat {
        Cat::Verb => {
            out.push(verb_form(lemma, VForm::Third));
            out.push(irr.first().map_or_else(|| verb_form(lemma, VForm::Past), |s| s.to_string()));
            out.push(irr.get(1).or(irr.first()).map_or_else(|| verb_form(lemma, VForm::Participle), |s| s.to_string()));
            out.push(verb_form(lemma, VForm::Ing));
            out.extend(irr.iter().skip(2).map(|s| s.to_string()));
        }
        Cat::Noun => {
            if irr.is_empty() {
                out.push(noun_form(lemma, NForm::Plural));
            }
            out.extend(irr.iter().map(|s| s.to_string()));
        }
        Cat::Adj => {
            if irr.is_empty() {
                out.extend([AForm::Comparative, AForm::Superlative].into_iter().filter_map(|f| adj_form(lemma, f)));
            }
            out.extend(irr.iter().map(|s| s.to_string()));
        }
        Cat::Adv => {}
    }
    out
}

/// Every source of the forms dump, in order: the entries, the concept table, the general classes,
/// then the nouns, verbs and adjectives of the world packs.
fn collect() -> Collect {
    let mut c = Collect::default();
    for e in ENTRIES.iter() {
        c.add("entries", e.lemma, e.cat, forms_of(e.lemma, e.cat));
    }
    for row in LEX.iter() {
        let (cat, spellings): (Cat, Vec<&str>) = if row.verb {
            (Cat::Verb, row.w.iter().copied().chain(row.alt.iter().copied()).collect())
        } else {
            (Cat::Noun, row.w[..2].iter().copied().chain(row.alt.iter().copied()).chain(row.alt_pl.iter().copied()).collect())
        };
        let forms: Vec<String> = spellings.into_iter().filter(|s| !s.is_empty()).map(String::from).collect();
        c.add("lex", row.w[0], cat, forms);
    }
    for class in CLASSES.iter() {
        for &lemma in class.plain.iter() {
            c.add("general", lemma, class.cat, general_forms(class.cat, lemma, &[]));
        }
        for &(lemma, _, irr) in class.own.iter() {
            c.add("general", lemma, class.cat, general_forms(class.cat, lemma, irr));
        }
    }
    for lexeme in worldgraph::graph().words.lexemes.iter() {
        let cat = match lexeme.pos {
            Pos::Noun => Cat::Noun,
            Pos::Verb => Cat::Verb,
            Pos::Adj => Cat::Adj,
            Pos::Adv | Pos::Phrase => continue,
        };
        c.add("world", &lexeme.lemma, cat, forms_of(&lexeme.lemma, cat));
    }
    c
}

/// The word lines of the forms dump, and the read line of each distinct form: how `analyse` reads it.
pub(super) fn forms_lines() -> (Vec<String>, Vec<String>) {
    let c = collect();
    let reads = c.spellings.iter().map(|f| format!("read\t{}\t{:?} of analyse(form)", field(f), analyse(f))).collect();
    (c.words, reads)
}

/// The distinct spellings of the forms dump, first seen first.
pub(super) fn spellings() -> Vec<String> {
    collect().spellings
}
