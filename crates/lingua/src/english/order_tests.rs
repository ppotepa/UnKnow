//! Tests of the order of an English clause (packet 4L5).

use super::order::{clause_words, Rule, Slot, Strength, RULES};
use super::plan::{AdjunctKind, Arg, Case, Clause, ClauseType, Det, Function, NounGroup, NounHead, Number, Person, Prep, Pronoun, Tense, VerbGroup};
use crate::mcl::Role;

/// A present, simple, affirmative group of a verb.
fn verb(lemma: &'static str) -> VerbGroup {
    VerbGroup { lemma, tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: None, negative: false }
}

/// A noun group with a noun head; "?" is the placeholder of the asked argument.
fn noun(det: Det, lemma: &'static str) -> Arg {
    Arg::Noun(NounGroup {
        det,
        adjectives: Vec::new(),
        head: NounHead::Noun(lemma),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

fn pronoun(person: Person, number: Number, case: Case, sex: Option<bool>) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(Pronoun { person, number, case, sex }),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

fn she() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Subject, Some(false))
}

fn her() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Object, Some(false))
}

fn he() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Subject, Some(true))
}

fn you() -> Arg {
    pronoun(Person::Second, Number::Singular, Case::Subject, None)
}

fn it() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Object, None)
}

fn me() -> Arg {
    pronoun(Person::First, Number::Singular, Case::Object, None)
}

fn asked() -> Arg {
    noun(Det::None, "?")
}

fn clause(kind: ClauseType, verb: VerbGroup, args: Vec<(Function, Arg)>, adjuncts: Vec<(AdjunctKind, Arg)>) -> Clause {
    Clause { kind, verb, args, adjuncts, joined: Vec::new() }
}

fn say(c: &Clause) -> String {
    clause_words(c).expect("the clause is ordered").join(" ")
}

#[test]
fn statements_in_order() {
    let give = || verb("give");
    let her_bread = clause(
        ClauseType::Statement,
        give(),
        vec![(Function::Subject, she()), (Function::Object, noun(Det::Possessive(Pronoun { person: Person::Third, number: Number::Singular, case: Case::Subject, sex: Some(false) }), "bread"))],
        vec![],
    );
    assert_eq!(say(&her_bread), "she gives her bread");
    let bread_to_her = clause(
        ClauseType::Statement,
        give(),
        vec![(Function::Subject, she()), (Function::Object, noun(Det::None, "bread")), (Function::Prep(Prep::To), her())],
        vec![],
    );
    assert_eq!(say(&bread_to_her), "she gives bread to her");
    // The listing of the parts does not decide the order: the object comes after the second object.
    let reversed = clause(
        ClauseType::Command,
        give(),
        vec![(Function::Object, noun(Det::None, "bread")), (Function::SecondObject, her())],
        vec![],
    );
    assert_eq!(say(&reversed), "give her bread");
    let made = clause(
        ClauseType::Statement,
        VerbGroup { tense: Tense::Past, ..verb("make") },
        vec![(Function::Subject, noun(Det::The, "smith")), (Function::Object, noun(Det::A, "axe"))],
        vec![(AdjunctKind::Time, Arg::Adj("yesterday"))],
    );
    assert_eq!(say(&made), "the smith made an axe yesterday");
    // A place is said before a time, whatever the listing.
    let there = clause(
        ClauseType::Statement,
        VerbGroup { tense: Tense::Past, ..verb("make") },
        vec![(Function::Subject, noun(Det::The, "smith")), (Function::Object, noun(Det::A, "axe"))],
        vec![(AdjunctKind::Time, Arg::Adj("yesterday")), (AdjunctKind::Place, Arg::Adj("there"))],
    );
    assert_eq!(say(&there), "the smith made an axe there yesterday");
}

#[test]
fn yes_no_questions() {
    let know = clause(
        ClauseType::YesNo,
        verb("know"),
        vec![(Function::Subject, she()), (Function::Object, noun(Det::The, "smith"))],
        vec![],
    );
    assert_eq!(say(&know), "does she know the smith");
    let open = clause(
        ClauseType::YesNo,
        verb("be"),
        vec![(Function::Subject, noun(Det::The, "shop")), (Function::Complement, Arg::Adj("open"))],
        vec![],
    );
    assert_eq!(say(&open), "is the shop open");
    let gone = clause(
        ClauseType::YesNo,
        VerbGroup { perfect: true, ..verb("go") },
        vec![(Function::Subject, he())],
        vec![],
    );
    assert_eq!(say(&gone), "has he gone");
}

#[test]
fn wh_questions() {
    let want = clause(
        ClauseType::Wh(Role::Theme),
        verb("want"),
        vec![(Function::Subject, you()), (Function::Object, asked())],
        vec![],
    );
    assert_eq!(say(&want), "what do you want");
    let live = clause(
        ClauseType::Wh(Role::Place),
        verb("live"),
        vec![(Function::Subject, noun(Det::The, "smith"))],
        vec![(AdjunctKind::Place, asked())],
    );
    assert_eq!(say(&live), "where does the smith live");
    let knows = clause(
        ClauseType::Wh(Role::Agent),
        verb("know"),
        vec![(Function::Subject, asked()), (Function::Object, noun(Det::The, "way"))],
        vec![],
    );
    assert_eq!(say(&knows), "who knows the way");
    // The asked recipient is a preposition's complement: "who", and the preposition stays at the end.
    let given = clause(
        ClauseType::Wh(Role::Recipient),
        VerbGroup { tense: Tense::Past, ..verb("give") },
        vec![(Function::Subject, you()), (Function::Object, it()), (Function::Prep(Prep::To), asked())],
        vec![],
    );
    assert_eq!(say(&given), "who did you give it to");
    // The asked object of a person is "who" too: spoken English.
    let seen = clause(
        ClauseType::Wh(Role::Patient),
        verb("see"),
        vec![(Function::Subject, you()), (Function::Object, asked())],
        vec![],
    );
    assert_eq!(say(&seen), "who do you see");
    let cost = clause(
        ClauseType::Wh(Role::Amount),
        verb("be"),
        vec![(Function::Subject, noun(Det::The, "bread")), (Function::Complement, asked())],
        vec![],
    );
    assert_eq!(say(&cost), "how much is the bread");
    let come = clause(
        ClauseType::Wh(Role::Time),
        VerbGroup { tense: Tense::Future, ..verb("come") },
        vec![(Function::Subject, you())],
        vec![(AdjunctKind::Time, asked())],
    );
    assert_eq!(say(&come), "when will you come");
}

#[test]
fn commands() {
    let bread = clause(
        ClauseType::Command,
        verb("give"),
        vec![(Function::Object, noun(Det::The, "bread")), (Function::SecondObject, me())],
        vec![],
    );
    assert_eq!(say(&bread), "give me the bread");
    let not_go = clause(ClauseType::Command, VerbGroup { negative: true, ..verb("go") }, vec![], vec![]);
    assert_eq!(say(&not_go), "do not go");
}

#[test]
fn rules_are_consistent() {
    let required: Vec<&Rule> = RULES.iter().filter(|r| r.strength == Strength::Required).collect();
    for a in &required {
        assert!(a.before != a.after, "a rule puts a part before itself: {:?}", a.note);
        for b in &required {
            assert!(!(a.before == b.after && a.after == b.before), "two required rules contradict: {:?}", a.note);
        }
    }
    // No cycle among the required rules: repeatedly a slot that no edge leads to is removed with its edges.
    let mut edges: Vec<(Slot, Slot)> = required.iter().map(|r| (r.before.clone(), r.after.clone())).collect();
    while !edges.is_empty() {
        let source = edges.iter().map(|(b, _)| b).find(|b| !edges.iter().any(|(_, a)| a == *b)).cloned();
        match source {
            Some(s) => edges.retain(|(b, _)| *b != s),
            None => panic!("the required rules form a cycle"),
        }
    }
    // Every slot is in some rule.
    let slots = [
        Slot::QuestionWord,
        Slot::Aux,
        Slot::Subject,
        Slot::Verb,
        Slot::Object,
        Slot::SecondObject,
        Slot::Complement,
        Slot::Prep(Prep::To),
        Slot::Adjunct(AdjunctKind::Time),
        Slot::Adjunct(AdjunctKind::Place),
        Slot::Adjunct(AdjunctKind::Manner),
        Slot::Adjunct(AdjunctKind::Reason),
        Slot::Embedded,
    ];
    for s in &slots {
        assert!(RULES.iter().any(|r| r.before == *s || r.after == *s), "no rule for {s:?}");
    }
}
