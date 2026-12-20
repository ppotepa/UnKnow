use super::*;
use crate::english::entry::entries_for;
use crate::english::lexicon as lex;
use crate::english::{Engine, LanguageContext, LanguageEngine};

/// Every (word, class) of the table with its lemma.
fn all() -> Vec<(&'static str, &'static Class, &'static str, &'static [&'static str])> {
    CLASSES.iter().flat_map(|c| words(c).map(move |(l, own, irr)| (l, c, own, irr))).collect()
}

/// The table's words that a spelling can be, with the features of each.
fn matches(word: &str) -> Vec<(&'static str, Features)> {
    let mut out = Vec::new();
    for (lemma, c, _, irr) in all() {
        if could_be(lemma, irr, word) {
            for (form, f) in spellings(c.cat, lemma, irr) {
                if form == word {
                    out.push((lemma, f));
                }
            }
        }
    }
    out
}

#[test]
fn every_concept_is_in_the_legend() {
    for c in CLASSES {
        assert!(legend::concept(c.concept).is_some(), "class {} has no legend concept {}", c.name, c.concept);
        if matches!(c.cat, Cat::Noun | Cat::Verb) {
            assert!(c.reading.is_some(), "class {} has no reading", c.name);
        }
    }
    for (lemma, c, own, _) in all() {
        if !own.is_empty() {
            assert!(legend::concept(own).is_some(), "{lemma} has no legend concept {own}");
        }
        assert!(legend::concept(legend_name(c, own)).is_some(), "{lemma}");
    }
}

#[test]
fn no_word_is_written_twice_or_repeats_the_lexicon() {
    let mut seen: Vec<(&str, Cat)> = Vec::new();
    for (lemma, c, _, _) in all() {
        assert!(!seen.contains(&(lemma, c.cat)), "{lemma} is written twice");
        seen.push((lemma, c.cat));
        let hit = lex::lookup(lemma);
        let in_reader = match c.cat {
            Cat::Noun => hit.noun.is_some(),
            Cat::Verb => hit.verb.is_some(),
            _ => false,
        };
        // the harm verbs are written here and in the lexicon alike (4S6 gave the lexicon `attack`)
        assert!(!in_reader || EXEMPT.contains(&lemma), "{lemma} is in lexicon.rs");
        if !EXEMPT.contains(&lemma) {
            assert!(!entries_for(lemma).any(|e| e.cat == c.cat), "{lemma} is a 3L7 entry");
        }
    }
}

#[test]
fn every_form_reads_back_to_its_word() {
    for (lemma, c, own, irr) in all() {
        for (form, f) in spellings(c.cat, lemma, irr) {
            let back = matches(&form);
            assert!(back.contains(&(lemma, f)), "{form} does not read back to {lemma} as {f:?} ({own})");
        }
    }
}

#[test]
fn irregular_forms_are_listed_as_written() {
    for (lemma, c, _, irr) in all() {
        if irr.is_empty() {
            continue;
        }
        for form in irr {
            assert!(spellings(c.cat, lemma, irr).iter().any(|(s, _)| s == form), "{lemma}: {form}");
        }
    }
}

#[test]
fn the_harm_verbs_have_their_concepts() {
    let concept = |w: &str| table_hit(w).verb.map(|(c, _)| c);
    assert!(all().iter().any(|(l, _, _, _)| *l == "steal"));
    assert!(matches("stole").contains(&("steal", Features::Verb(VForm::Past))));
    assert!(matches("attacked").contains(&("attack", Features::Verb(VForm::Past))));
    assert!(concept("steal").is_some());
    assert!(concept("attacked").is_some());
    assert!(concept("hit").is_some());
    assert!(concept("rob").is_some());
}

#[test]
fn the_table_is_about_three_thousand_words() {
    let n = all().len();
    assert!(n >= 2500, "only {n} words");
}

#[test]
fn a_word_known_by_class_reads() {
    // "tanner" is in the table only (a trade noun, no word of the reader's lexicon).
    let r = Engine.analyze("Mara met the tanner.", &LanguageContext::everything());
    let first = r.readings.first().expect("a reading");
    assert_eq!(first.utt.content.as_ref().expect("a clause").pred, EConcept::Meet);
    assert!(r.unknown.is_empty());
}

fn pred_of(line: &str) -> (EConcept, bool) {
    let r = Engine.analyze(line, &LanguageContext::everything());
    let first = r.readings.first().unwrap_or_else(|| panic!("no reading of {line}"));
    let c = first.utt.content.as_ref().unwrap_or_else(|| panic!("no clause in {line}"));
    (c.pred, c.neg)
}

#[test]
fn mara_stole_the_bread_reads_as_stealing_and_taking_is_only_its_view() {
    // The content is the theft; it is not read as a plain taking.
    assert_eq!(pred_of("Mara stole the bread.").0, EConcept::Steal);
    // The Take view is separate: the lexicon's general concept of a theft, and the legend's `KindOf`.
    assert_eq!(lex::general(EConcept::Steal), Some(EConcept::Take));
    assert!(crate::mcl::dict::is_a(EConcept::Steal.mcl(), EConcept::Take.mcl()));
    // The view does not go back: a taking is not a theft.
    assert_eq!(pred_of("Mara took the bread.").0, EConcept::Take);
    assert_ne!(pred_of("Mara took the bread.").0, EConcept::Steal);
}

#[test]
fn he_took_it_but_did_not_steal_it_keeps_the_two_apart() {
    // Two lines of one story: a taking is asserted, and a theft is denied. Neither becomes the other.
    let took = pred_of("Mara took the bread.");
    let denied = pred_of("Mara did not steal the bread.");
    assert_eq!(took, (EConcept::Take, false));
    assert_eq!(denied, (EConcept::Steal, true));
}

#[test]
fn the_other_theft_verbs_read_as_stealing_too() {
    assert_eq!(pred_of("Mara pilfered the bread.").0, EConcept::Steal);
}
