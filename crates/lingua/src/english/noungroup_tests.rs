//! Tests of the noun group and the pronoun (packet 4L4).

use super::noungroup::{article_a, choose_pronoun, noun_words, pronoun_word};
use super::plan::{Case, Det, NounGroup, NounHead, Number, Person, Pronoun};

fn noun(det: Det, lemma: &'static str, number: Number) -> NounGroup {
    NounGroup { det, adjectives: Vec::new(), head: NounHead::Noun(lemma), number, quantity: None, of: None, relative: None, and: None }
}

fn name(text: &str) -> NounGroup {
    NounGroup { head: NounHead::Name(text.to_string()), ..noun(Det::None, "x", Number::Singular) }
}

fn pron(person: Person, number: Number) -> NounGroup {
    NounGroup { head: NounHead::Pronoun(Pronoun { person, number, case: Case::Subject, sex: None }), ..noun(Det::None, "x", Number::Singular) }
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

// ---- B03C: mass nouns, units and amounts (O04.02) ----

/// A unit counted, with the mass noun it measures in its "of" phrase: "two bags of flour".
fn measured(det: Det, unit: &'static str, quantity: Option<u32>, mass: NounGroup) -> NounGroup {
    NounGroup { quantity, of: Some(Box::new(mass)), ..noun(det, unit, Number::Singular) }
}

#[test]
fn a_mass_noun_is_some_and_a_countable_noun_is_a_or_a_number() {
    assert_eq!(say(&noun(Det::Some, "flour", Number::Singular)), "some flour");
    assert_eq!(say(&noun(Det::A, "flour", Number::Singular)), "some flour");
    assert_eq!(say(&noun(Det::None, "flour", Number::Singular)), "flour");
    assert_eq!(say(&noun(Det::The, "flour", Number::Singular)), "the flour");
    assert_eq!(say(&counted(Det::None, "apple", 2)), "two apples");
    assert_eq!(say(&noun(Det::A, "apple", Number::Singular)), "an apple");
    assert_eq!(say(&noun(Det::A, "apple", Number::Plural)), "some apples");
    assert_eq!(say(&noun(Det::None, "apple", Number::Plural)), "apples");
    // Bread is mass, a loaf is not: the contrast of the card.
    assert_eq!(say(&noun(Det::A, "bread", Number::Singular)), "some bread");
    assert_eq!(say(&noun(Det::A, "loaf", Number::Singular)), "a loaf");
    assert_eq!(say(&counted(Det::None, "loaf", 2)), "two loaves");
}

#[test]
fn an_amount_of_a_mass_noun_is_counted_in_its_unit() {
    let flour = || noun(Det::None, "flour", Number::Singular);
    assert_eq!(say(&measured(Det::None, "bag", Some(2), flour())), "two bags of flour");
    assert_eq!(say(&measured(Det::None, "bag", Some(1), flour())), "one bag of flour");
    assert_eq!(say(&measured(Det::A, "bag", None, flour())), "a bag of flour");
    assert_eq!(say(&measured(Det::The, "bag", Some(2), flour())), "the two bags of flour");
    assert_eq!(say(&measured(Det::None, "loaf", Some(3), noun(Det::None, "bread", Number::Singular))), "three loaves of bread");
    assert_eq!(say(&measured(Det::None, "bag", Some(13), flour())), "13 bags of flour");
}

#[test]
fn the_amount_belongs_to_the_unit_and_never_to_the_mass() {
    // The unit takes the number and the plural; the mass inside "of" is written as it is.
    let two_bags = measured(Det::None, "bag", Some(2), noun(Det::None, "flour", Number::Singular));
    let words = noun_words(&two_bags);
    assert_eq!(words, ["two", "bags", "of", "flour"]);
    let of = two_bags.of.as_deref().expect("the mass is in the 'of' phrase");
    assert_eq!(of.quantity, None);
    assert_eq!(noun_words(of), ["flour"]);
    // One group per unit: the mass noun keeps a singular head, whatever number the unit has.
    let plural_mass = measured(Det::None, "bag", Some(2), noun(Det::None, "flour", Number::Plural));
    assert_eq!(say(&plural_mass), "two bags of flour");
}

#[test]
fn a_number_put_straight_on_a_mass_noun_is_refused_by_the_plan() {
    use super::plan::{Arg, Clause, ClauseType, Function, Tense, VerbGroup};
    let have = |object: NounGroup| Clause {
        kind: ClauseType::Statement,
        verb: VerbGroup { lemma: "have", tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: None, negative: false },
        args: vec![
            (Function::Subject, Arg::Noun(NounGroup { head: NounHead::Pronoun(Pronoun { person: Person::First, number: Number::Singular, case: Case::Subject, sex: None }), ..noun(Det::None, "x", Number::Singular) })),
            (Function::Object, Arg::Noun(object)),
        ],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    };
    // "I have two flour" is no English; "two bags of flour" and "two apples" are.
    assert!(have(counted(Det::None, "flour", 2)).check().is_err());
    assert!(have(counted(Det::None, "bread", 1)).check().is_err());
    assert!(have(measured(Det::None, "bag", Some(2), noun(Det::None, "flour", Number::Singular))).check().is_ok());
    assert!(have(counted(Det::None, "apple", 2)).check().is_ok());
    assert!(have(noun(Det::Some, "flour", Number::Singular)).check().is_ok());
}

// ---- D-R5-1: a second head joined by "and" ----

#[test]
fn two_heads_joined_by_and_are_said_in_order_each_with_its_own_words() {
    let pair = NounGroup { and: Some(Box::new(name("Tom"))), ..name("Mira") };
    assert_eq!(noun_words(&pair), ["Mira", "and", "Tom"]);
    let you_and_i = NounGroup { and: Some(Box::new(pron(Person::First, Number::Singular))), ..pron(Person::Second, Number::Singular) };
    assert_eq!(noun_words(&you_and_i), ["you", "and", "I"]);
    let things = NounGroup { and: Some(Box::new(noun(Det::The, "baker", Number::Singular))), ..noun(Det::The, "smith", Number::Singular) };
    assert_eq!(noun_words(&things), ["the", "smith", "and", "the", "baker"]);
    // A group with no second head says no "and".
    assert!(!noun_words(&name("Mira")).contains(&"and".to_string()));
}

// ---- R5.1 S1.6: both heads kept, each with its own words (decision 310, writing side) ----

fn with_and(first: NounGroup, second: NounGroup) -> NounGroup {
    NounGroup { and: Some(Box::new(second)), ..first }
}

#[test]
fn two_heads_of_one_kind_are_both_written_each_with_its_own_article_adjective_and_quantity() {
    // The same kind twice: neither head is merged into the other, and the article follows each head's own next word.
    let twice = with_and(noun(Det::A, "axe", Number::Singular), noun(Det::A, "axe", Number::Singular));
    assert_eq!(noun_words(&twice), ["an", "axe", "and", "an", "axe"]);
    // A red one and another of the same kind: the adjective belongs to its head only.
    let mut red = noun(Det::A, "axe", Number::Singular);
    red.adjectives = vec!["red"];
    let mixed = with_and(red.clone(), noun(Det::A, "axe", Number::Singular));
    assert_eq!(noun_words(&mixed), ["a", "red", "axe", "and", "an", "axe"]);
    let reversed = with_and(noun(Det::A, "axe", Number::Singular), red);
    assert_eq!(noun_words(&reversed), ["an", "axe", "and", "a", "red", "axe"]);
    // Quantities are counted per head: two loaves and one loaf.
    let counts = with_and(counted(Det::None, "loaf", 2), counted(Det::None, "loaf", 1));
    assert_eq!(noun_words(&counts), ["two", "loaves", "and", "one", "loaf"]);
    // A pronoun and a name keep their own words: "I and Mira" (the order of the heads is the plan's, not rewritten here).
    let speaker = with_and(pron(Person::First, Number::Singular), name("Mira"));
    assert_eq!(noun_words(&speaker), ["I", "and", "Mira"]);
    let words = noun_words(&twice);
    assert_eq!(words.iter().filter(|w| *w == "axe").count(), 2, "both heads are present");
}
