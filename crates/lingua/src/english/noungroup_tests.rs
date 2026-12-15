//! Tests of the noun group and the pronoun (packet 4L4).

use super::noungroup::{article_a, choose_pronoun, noun_words, pronoun_word};
use super::plan::{Case, Det, NounGroup, NounHead, Number, Person, Pronoun};

fn noun(det: Det, lemma: &'static str, number: Number) -> NounGroup {
    NounGroup { det, adjectives: Vec::new(), head: NounHead::Noun(lemma), number, quantity: None, of: None, relative: None }
}

fn counted(det: Det, lemma: &'static str, quantity: u32) -> NounGroup {
    NounGroup { quantity: Some(quantity), ..noun(det, lemma, Number::Singular) }
}

fn say(n: &NounGroup) -> String {
    noun_words(n).join(" ")
}

#[test]
fn determiners_and_articles() {
    assert_eq!(say(&noun(Det::A, "loaf", Number::Singular)), "a loaf");
    assert_eq!(say(&noun(Det::A, "axe", Number::Singular)), "an axe");
    assert_eq!(say(&noun(Det::A, "hour", Number::Singular)), "an hour");
    assert_eq!(say(&noun(Det::A, "unit", Number::Singular)), "a unit");
    assert_eq!(say(&noun(Det::The, "bread", Number::Singular)), "the bread");
    assert_eq!(say(&noun(Det::Some, "water", Number::Singular)), "some water");
    assert_eq!(say(&noun(Det::No, "coin", Number::Plural)), "no coins");
    assert_eq!(say(&noun(Det::Every, "day", Number::Singular)), "every day");
    assert_eq!(say(&noun(Det::These, "loaf", Number::Plural)), "these loaves");
    assert_eq!(article_a("hour"), "an");
    assert_eq!(article_a("unit"), "a");
    assert_eq!(article_a("apple"), "an");
    assert_eq!(article_a("European"), "a");
    assert_eq!(article_a(""), "a");
}

#[test]
fn quantities_and_plurals() {
    assert_eq!(say(&counted(Det::None, "loaf", 1)), "one loaf");
    assert_eq!(say(&counted(Det::A, "loaf", 1)), "one loaf");
    assert_eq!(say(&counted(Det::None, "loaf", 2)), "two loaves");
    assert_eq!(say(&counted(Det::None, "knife", 12)), "twelve knives");
    assert_eq!(say(&counted(Det::None, "man", 13)), "13 men");
    assert_eq!(say(&counted(Det::None, "coin", 20)), "20 coins");
    assert_eq!(say(&counted(Det::None, "child", 3)), "three children");
    assert_eq!(say(&counted(Det::None, "sheep", 2)), "two sheep");
    assert_eq!(say(&noun(Det::A, "loaf", Number::Plural)), "some loaves");
}

#[test]
fn adjectives_in_order() {
    let mut axes = counted(Det::The, "axe", 2);
    axes.adjectives = vec!["old"];
    assert_eq!(say(&axes), "the two old axes");
    let mut axe = noun(Det::A, "axe", Number::Singular);
    axe.adjectives = vec!["big", "old", "rusty"];
    assert_eq!(say(&axe), "a big old rusty axe");
    let mut oven = noun(Det::A, "oven", Number::Singular);
    oven.adjectives = vec!["old", "iron"];
    assert_eq!(say(&oven), "an old iron oven");
}

#[test]
fn of_and_possessive() {
    let mut axe = noun(Det::The, "axe", Number::Singular);
    axe.of = Some(Box::new(noun(Det::The, "smith", Number::Singular)));
    assert_eq!(say(&axe), "the axe of the smith");
    let owner = |person, number, sex| Det::Possessive(Pronoun { person, number, case: Case::Subject, sex });
    let mut home = noun(owner(Person::First, Number::Singular, None), "home", Number::Singular);
    assert_eq!(say(&home), "my home");
    home.det = owner(Person::Third, Number::Plural, None);
    assert_eq!(say(&home), "their home");
    let bread = noun(owner(Person::Third, Number::Singular, Some(false)), "bread", Number::Singular);
    assert_eq!(say(&bread), "her bread");
    let axe = noun(owner(Person::Third, Number::Singular, Some(true)), "axe", Number::Singular);
    assert_eq!(say(&axe), "his axe");
}

fn pronoun_row(person: Person, number: Number, sex: Option<bool>, words: [&str; 4]) {
    let cases = [Case::Subject, Case::Object, Case::Possessive, Case::Reflexive];
    for (case, want) in cases.into_iter().zip(words) {
        let p = Pronoun { person: person.clone(), number: number.clone(), case, sex };
        assert_eq!(pronoun_word(&p), want);
    }
}

#[test]
fn pronouns_by_context() {
    pronoun_row(Person::First, Number::Singular, None, ["I", "me", "my", "myself"]);
    pronoun_row(Person::Second, Number::Singular, None, ["you", "you", "your", "yourself"]);
    pronoun_row(Person::Third, Number::Singular, Some(true), ["he", "him", "his", "himself"]);
    pronoun_row(Person::Third, Number::Singular, Some(false), ["she", "her", "her", "herself"]);
    pronoun_row(Person::Third, Number::Singular, None, ["it", "it", "its", "itself"]);
    pronoun_row(Person::First, Number::Plural, None, ["we", "us", "our", "ourselves"]);
    pronoun_row(Person::Third, Number::Plural, None, ["they", "them", "their", "themselves"]);

    let said = |speaker, addressee, sex, number, case| pronoun_word(&choose_pronoun(speaker, addressee, sex, number, case));
    assert_eq!(said(true, false, None, Number::Singular, Case::Subject), "I");
    assert_eq!(said(false, true, None, Number::Singular, Case::Object), "you");
    assert_eq!(said(false, false, Some(true), Number::Singular, Case::Object), "him");
    assert_eq!(said(false, false, Some(false), Number::Singular, Case::Subject), "she");
    assert_eq!(said(false, false, None, Number::Singular, Case::Subject), "they");
    assert_eq!(said(false, false, None, Number::Singular, Case::Object), "them");
    assert_eq!(said(true, false, None, Number::Plural, Case::Subject), "we");
}

#[test]
fn uncountables_never_take_a_or_s() {
    assert_eq!(say(&noun(Det::A, "bread", Number::Singular)), "some bread");
    assert_eq!(say(&noun(Det::A, "water", Number::Plural)), "some water");
    assert_eq!(say(&noun(Det::None, "bread", Number::Plural)), "bread");
    assert_eq!(say(&noun(Det::The, "water", Number::Plural)), "the water");
    assert_eq!(say(&noun(Det::None, "wood", Number::Plural)), "wood");
    assert_eq!(say(&noun(Det::None, "news", Number::Plural)), "news");
}
