//! The lines of the tables dump: the lexicon tables, the valency and irregular tables, the concept
//! table, the general classes and the public lists of words and small tables of `english`.

use super::field;
use crate::english::clarify::SHORT_NAMED;
use crate::english::constructions::{read::KINDS as CONSTRUCTION_KINDS, IDIOM_SIZES};
use crate::english::entry::{Entry, ENTRIES, VERB_OVERLAY};
use crate::english::formula::TABLE as FORMULAS;
use crate::english::frames::VALENCY;
use crate::english::general::CLASSES;
use crate::english::irregular::{IRREGULAR_ADJS, IRREGULAR_NOUNS, IRREGULAR_VERBS, UNCOUNTABLE, VARIANT_NOUNS, VARIANT_VERBS};
use crate::english::lexicon::{LEX, QUALITY_WORDS, TIME_UNITS, UNITS};
use crate::english::order::RULES as ORDER_RULES;
use crate::english::roles::{SEASON_WORDS, WEATHER_VERBS};
use crate::english::say_number;

/// One line for a row of a lexicon table, with the table's name first.
fn entry_line(table: &str, e: &Entry) -> String {
    format!(
        "{table}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}",
        field(e.lemma),
        e.cat,
        e.concept,
        e.irregular,
        e.class,
        e.register,
        e.level
    )
}

/// Every line of the tables dump, in the order of the tables.
pub(super) fn table_lines() -> Vec<String> {
    let mut out = Vec::new();
    for e in ENTRIES.iter() {
        out.push(entry_line("ENTRIES", e));
    }
    for e in VERB_OVERLAY.iter() {
        out.push(entry_line("VERB_OVERLAY", e));
    }
    for v in VALENCY.iter() {
        out.push(format!("VALENCY\t{}\t{:?}\t{:?}", field(v.lemma), v.class, v.patterns));
    }
    for &(base, past, part) in IRREGULAR_VERBS.iter() {
        out.push(format!("IRREGULAR_VERBS\t{}\t{}\t{}", field(base), field(past), field(part)));
    }
    for &(sing, plural) in IRREGULAR_NOUNS.iter() {
        out.push(format!("IRREGULAR_NOUNS\t{}\t{}", field(sing), field(plural)));
    }
    for &(base, comp, sup) in IRREGULAR_ADJS.iter() {
        out.push(format!("IRREGULAR_ADJS\t{}\t{}\t{}", field(base), field(comp), field(sup)));
    }
    for &w in UNCOUNTABLE.iter() {
        out.push(format!("UNCOUNTABLE\t{}", field(w)));
    }
    for &(lemma, form, f) in VARIANT_VERBS.iter() {
        out.push(format!("VARIANT_VERBS\t{}\t{}\t{:?}", field(lemma), field(form), f));
    }
    for &(lemma, form) in VARIANT_NOUNS.iter() {
        out.push(format!("VARIANT_NOUNS\t{}\t{}", field(lemma), field(form)));
    }
    for row in LEX.iter() {
        out.push(format!(
            "LEX\t{:?}\t{}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{}",
            row.c, row.verb, row.w, row.alt, row.alt_pl, row.gen, row.mass, row.person
        ));
    }
    for class in CLASSES.iter() {
        out.push(format!("GENERAL_CLASS\t{}\t{:?}\t{}\t{:?}", field(class.name), class.cat, field(class.concept), class.reading));
        for &w in class.plain.iter() {
            out.push(format!("GENERAL_WORD\t{}\t{}\t\"\"\t[]", field(class.name), field(w)));
        }
        for &(lemma, own, irr) in class.own.iter() {
            out.push(format!("GENERAL_WORD\t{}\t{}\t{}\t{:?}", field(class.name), field(lemma), field(own), irr));
        }
    }
    for w in UNITS.iter() {
        out.push(format!("UNITS\t{}", field(w)));
    }
    for (w, t) in TIME_UNITS.iter() {
        out.push(format!("TIME_UNITS\t{}\t{t:?}", field(w)));
    }
    for (w, q) in QUALITY_WORDS.iter() {
        out.push(format!("QUALITY_WORDS\t{}\t{q:?}", field(w)));
    }
    for n in 0..=100 {
        out.push(format!("SAY_NUMBER\t{n}\t{}", field(&say_number(n))));
    }
    for &w in crate::english::lexicon::FUNCTION.iter() {
        out.push(format!("FUNCTION\t{}", field(w)));
    }
    for &w in crate::english::lexicon::ONES.iter() {
        out.push(format!("ONES\t{}", field(w)));
    }
    for &w in WEATHER_VERBS.iter() {
        out.push(format!("WEATHER_VERBS\t{}", field(w)));
    }
    for &w in SEASON_WORDS.iter() {
        out.push(format!("SEASON_WORDS\t{}", field(w)));
    }
    for &w in SHORT_NAMED.iter() {
        out.push(format!("SHORT_NAMED\t{}", field(w)));
    }
    for &k in CONSTRUCTION_KINDS.iter() {
        out.push(format!("CONSTRUCTION_KINDS\t{}", field(k)));
    }
    for &n in IDIOM_SIZES.iter() {
        out.push(format!("IDIOM_SIZES\t{n}"));
    }
    for row in FORMULAS.iter() {
        out.push(format!("FORMULA\t{row:?}"));
    }
    for rule in ORDER_RULES.iter() {
        out.push(format!("ORDER_RULE\t{rule:?}"));
    }
    out
}
