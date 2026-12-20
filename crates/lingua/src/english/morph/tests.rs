//! Tests of word forms (B03C, O04.03): every expectation below is written by hand from English
//! grammar, not taken from the tables of `irregular.rs`.

use super::{analyse, noun_form, verb_form, Analysis, Cat, Features, NForm, VForm};

fn read(word: &str, lemma: &'static str, cat: Cat, features: Features) -> bool {
    analyse(word).contains(&Analysis { lemma, cat, features })
}

#[test]
fn regular_and_irregular_verbs_have_the_forms_a_grammar_gives() {
    // lemma, third person, past, participle, "-ing"
    let rows = [
        ("give", "gives", "gave", "given", "giving"),
        ("buy", "buys", "bought", "bought", "buying"),
        ("sell", "sells", "sold", "sold", "selling"),
        ("go", "goes", "went", "gone", "going"),
        ("steal", "steals", "stole", "stolen", "stealing"),
        ("lend", "lends", "lent", "lent", "lending"),
        ("pay", "pays", "paid", "paid", "paying"),
        ("see", "sees", "saw", "seen", "seeing"),
        ("be", "is", "was", "been", "being"),
        ("have", "has", "had", "had", "having"),
        ("carry", "carries", "carried", "carried", "carrying"),
        ("stop", "stops", "stopped", "stopped", "stopping"),
        ("watch", "watches", "watched", "watched", "watching"),
        ("bake", "bakes", "baked", "baked", "baking"),
        ("fix", "fixes", "fixed", "fixed", "fixing"),
        ("tie", "ties", "tied", "tied", "tying"),
        ("visit", "visits", "visited", "visited", "visiting"),
        ("prefer", "prefers", "preferred", "preferred", "preferring"),
    ];
    let mut checked = 0;
    for (lemma, third, past, participle, ing) in rows {
        assert_eq!(verb_form(lemma, VForm::Base), lemma);
        assert_eq!(verb_form(lemma, VForm::Third), third, "third person of {lemma}");
        assert_eq!(verb_form(lemma, VForm::Past), past, "past of {lemma}");
        assert_eq!(verb_form(lemma, VForm::Participle), participle, "participle of {lemma}");
        assert_eq!(verb_form(lemma, VForm::Ing), ing, "-ing of {lemma}");
        checked += 1;
    }
    assert_eq!(checked, 18);
}

#[test]
fn plurals_by_rule_and_by_table() {
    let rows = [
        ("loaf", "loaves"),
        ("knife", "knives"),
        ("child", "children"),
        ("man", "men"),
        ("woman", "women"),
        ("chairman", "chairmen"),
        ("human", "humans"),
        ("bag", "bags"),
        ("box", "boxes"),
        ("bus", "buses"),
        ("city", "cities"),
        ("day", "days"),
        ("apple", "apples"),
        ("coin", "coins"),
        ("sheep", "sheep"),
        // A mass noun has no plural form of its own.
        ("flour", "flour"),
        ("bread", "bread"),
    ];
    for (singular, plural) in rows {
        assert_eq!(noun_form(singular, NForm::Singular), singular);
        assert_eq!(noun_form(singular, NForm::Plural), plural, "plural of {singular}");
    }
}

#[test]
fn an_irregular_plural_takes_no_second_ending() {
    // A plural handed to the plural rule comes back whole: no "childrens", "loavess" or "datas".
    for plural in ["children", "men", "women", "loaves", "knives", "people", "data", "sheep"] {
        assert_eq!(noun_form(plural, NForm::Plural), plural, "second plural of {plural}");
    }
}

#[test]
fn a_spelling_reads_back_to_its_lemma_and_form() {
    assert!(read("gave", "give", Cat::Verb, Features::Verb(VForm::Past)));
    assert!(read("given", "give", Cat::Verb, Features::Verb(VForm::Participle)));
    assert!(read("gives", "give", Cat::Verb, Features::Verb(VForm::Third)));
    assert!(read("giving", "give", Cat::Verb, Features::Verb(VForm::Ing)));
    // "bought" is both the past and the participle of "buy": the reader must keep both readings.
    assert!(read("bought", "buy", Cat::Verb, Features::Verb(VForm::Past)));
    assert!(read("bought", "buy", Cat::Verb, Features::Verb(VForm::Participle)));
    assert!(read("sold", "sell", Cat::Verb, Features::Verb(VForm::Past)));
    assert!(read("sold", "sell", Cat::Verb, Features::Verb(VForm::Participle)));
    assert!(read("carried", "carry", Cat::Verb, Features::Verb(VForm::Past)));
    assert!(read("stopping", "stop", Cat::Verb, Features::Verb(VForm::Ing)));
    assert!(read("loaves", "loaf", Cat::Noun, Features::Noun(NForm::Plural)));
    assert!(read("children", "child", Cat::Noun, Features::Noun(NForm::Plural)));
    assert!(read("apples", "apple", Cat::Noun, Features::Noun(NForm::Plural)));
}

#[test]
fn a_form_inflected_twice_reads_as_nothing() {
    // A regular ending put on an irregular form, or a second ending on a plural.
    for doubled in ["gived", "gaved", "givened", "goed", "wented", "buyed", "boughted", "solded", "childrens"] {
        assert!(analyse(doubled).is_empty(), "{doubled} should have no reading, got {:?}", analyse(doubled));
    }
}

#[test]
fn a_variant_spelling_reads_to_its_lemma_and_a_contraction_or_an_unlisted_word_reads_as_nothing() {
    // Hand-written from English: the second spelling of a form is a reading of the same lemma and form.
    let variants = [
        ("gotten", "get", VForm::Participle),
        ("lain", "lie", VForm::Participle),
        ("learnt", "learn", VForm::Past),
        ("learnt", "learn", VForm::Participle),
        ("proven", "prove", VForm::Participle),
        ("were", "be", VForm::Past),
        ("am", "be", VForm::Base),
    ];
    let mut checked = 0;
    for (spelling, lemma, form) in variants {
        assert!(read(spelling, lemma, Cat::Verb, Features::Verb(form)), "{spelling} is a {form:?} of {lemma}");
        checked += 1;
    }
    assert_eq!(checked, 7);
    // A contraction is not a word form of the lexicon (the reader splits it before it asks), and a made-up word has no lemma.
    for none in ["don't", "isn't", "gonna", "zzyzx", ""] {
        assert!(analyse(none).is_empty(), "{none:?} should have no reading, got {:?}", analyse(none));
    }
    // "gave" is read once, as the past of "give": a reader that kept a second pass would offer a lemma "gave" too.
    assert_eq!(analyse("gave").iter().filter(|a| a.lemma == "give").count(), 1);
    assert!(analyse("gave").iter().all(|a| a.features != Features::Verb(VForm::Base)), "{:?}", analyse("gave"));
}
