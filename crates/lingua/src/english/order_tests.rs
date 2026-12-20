//! Tests of the order of an English clause (packet 4L5).

use super::order::{clause_words, shared_subject_words, subject_agreement, Rule, Slot, Strength, RULES};
use super::plan::{AdjunctKind, Arg, Case, Clause, ClauseType, Det, Embed, Function, NounGroup, NounHead, Number, Person, Prep, Pronoun, Tense, VerbGroup};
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
        and: None,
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
        and: None,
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

// ---- B03C: embedded questions, passives and shared subjects (O04.05, O04.07, O04.10) ----

fn i() -> Arg {
    pronoun(Person::First, Number::Singular, Case::Subject, None)
}

fn named(text: &str) -> Arg {
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Name(text.to_string()), number: Number::Singular, quantity: None, of: None, relative: None, and: None })
}

fn past(lemma: &'static str) -> VerbGroup {
    VerbGroup { tense: Tense::Past, ..verb(lemma) }
}

/// "Where is the mill?" as a clause, the asked place being the complement.
fn where_is_the_mill() -> Clause {
    clause(
        ClauseType::Wh(Role::Place),
        verb("be"),
        vec![(Function::Subject, noun(Det::The, "mill")), (Function::Complement, asked())],
        vec![],
    )
}

#[test]
fn a_question_embedded_in_a_polite_question_keeps_statement_order_and_its_target() {
    assert_eq!(say(&where_is_the_mill()), "where is the mill");
    // "Do you know where the mill is?": the verb follows its subject, the question word stays first.
    let polite = clause(
        ClauseType::YesNo,
        verb("know"),
        vec![(Function::Subject, you()), (Function::Object, Arg::Clause(Box::new(where_is_the_mill()), Embed::Wh(Role::Place)))],
        vec![],
    );
    assert_eq!(say(&polite), "do you know where the mill is");
    // The same words as the direct question, the order of "is" and "the mill" apart.
    let direct: Vec<String> = clause_words(&where_is_the_mill()).expect("ordered");
    let embedded: Vec<String> = clause_words(&polite).expect("ordered");
    for word in ["where", "the", "mill", "is"] {
        assert!(direct.iter().any(|w| w == word) && embedded.iter().any(|w| w == word), "{word}");
    }
    assert!(!embedded.iter().any(|w| w == "?"), "the placeholder of the asked place is not written");
    // An asked subject keeps the question word as the subject: "do you know who sells bread".
    let who_sells = clause(
        ClauseType::Wh(Role::Agent),
        verb("sell"),
        vec![(Function::Subject, asked()), (Function::Object, noun(Det::None, "bread"))],
        vec![],
    );
    let polite_who = clause(
        ClauseType::YesNo,
        verb("know"),
        vec![(Function::Subject, you()), (Function::Object, Arg::Clause(Box::new(who_sells), Embed::Wh(Role::Agent)))],
        vec![],
    );
    assert_eq!(say(&polite_who), "do you know who sells bread");
}

#[test]
fn a_yes_no_question_and_its_report_say_the_same_thing_with_the_same_negation() {
    for negative in [false, true] {
        let inner = |kind: ClauseType| {
            clause(
                kind,
                VerbGroup { negative, ..past("sell") },
                vec![(Function::Subject, named("Mira")), (Function::Object, it())],
                vec![],
            )
        };
        let asked_directly = say(&inner(ClauseType::YesNo));
        let report = clause(
            ClauseType::Statement,
            past("ask"),
            vec![(Function::Subject, i()), (Function::Object, Arg::Clause(Box::new(inner(ClauseType::YesNo)), Embed::Whether))],
            vec![],
        );
        let reported = say(&report);
        if negative {
            assert_eq!(asked_directly, "did Mira not sell it");
            assert_eq!(reported, "I asked whether Mira did not sell it");
        } else {
            assert_eq!(asked_directly, "did Mira sell it");
            assert_eq!(reported, "I asked whether Mira sold it");
        }
    }
}

#[test]
fn a_passive_keeps_the_thing_as_subject_and_the_doer_after_by() {
    let active = |negative: bool| {
        clause(
            ClauseType::Statement,
            VerbGroup { negative, ..past("sell") },
            vec![(Function::Subject, named("Mira")), (Function::Object, it())],
            vec![],
        )
    };
    assert_eq!(say(&active(true)), "Mira did not sell it");
    let passive = clause(
        ClauseType::Statement,
        VerbGroup { negative: true, passive: true, ..past("sell") },
        vec![(Function::Subject, it()), (Function::Prep(Prep::By), named("Mira"))],
        vec![],
    );
    assert_eq!(say(&passive), "it was not sold by Mira");
    // With the agent unknown, nothing follows the participle.
    let unknown_agent = clause(
        ClauseType::Statement,
        VerbGroup { passive: true, ..past("sell") },
        vec![(Function::Subject, noun(Det::The, "bread"))],
        vec![],
    );
    assert_eq!(say(&unknown_agent), "the bread was sold");
}

#[test]
fn a_passive_does_not_swap_the_buyer_and_the_seller() {
    // "Tom bought the bread from Mira": the buyer is the doer, the seller the source.
    let active = clause(
        ClauseType::Statement,
        past("buy"),
        vec![(Function::Subject, named("Tom")), (Function::Object, noun(Det::The, "bread")), (Function::Prep(Prep::From), named("Mira"))],
        vec![],
    );
    assert_eq!(say(&active), "Tom bought the bread from Mira");
    let passive = clause(
        ClauseType::Statement,
        VerbGroup { passive: true, ..past("buy") },
        vec![(Function::Subject, noun(Det::The, "bread")), (Function::Prep(Prep::From), named("Mira")), (Function::Prep(Prep::By), named("Tom"))],
        vec![],
    );
    let said = say(&passive);
    assert_eq!(said, "the bread was bought from Mira by Tom");
    assert_ne!(said, "the bread was bought from Tom by Mira");
}

#[test]
fn a_clause_with_no_subject_of_its_own_takes_the_agreement_of_the_subject_it_shares() {
    let did_not_sell = |lemma: VerbGroup| clause(ClauseType::Statement, lemma, vec![(Function::Object, it())], vec![]);
    let present = VerbGroup { negative: true, ..verb("sell") };
    let agreement_of = |subject: Arg| subject_agreement(&clause(ClauseType::Statement, verb("bake"), vec![(Function::Subject, subject)], vec![])).expect("a subject");
    let (person, number) = agreement_of(she());
    let words = shared_subject_words(&did_not_sell(present.clone()), &person, &number).expect("ordered");
    assert_eq!(words.join(" "), "does not sell it");
    let (person, number) = agreement_of(pronoun(Person::Third, Number::Plural, Case::Subject, None));
    let words = shared_subject_words(&did_not_sell(present.clone()), &person, &number).expect("ordered");
    assert_eq!(words.join(" "), "do not sell it");
    let (person, number) = agreement_of(named("Mira"));
    let words = shared_subject_words(&did_not_sell(VerbGroup { tense: Tense::Past, ..present.clone() }), &person, &number).expect("ordered");
    assert_eq!(words.join(" "), "did not sell it");
    // A clause with a subject of its own keeps it; a question or a command shares nothing.
    let own = clause(ClauseType::Statement, verb("sell"), vec![(Function::Subject, she())], vec![]);
    let words = shared_subject_words(&own, &Person::Third, &Number::Plural).expect("ordered");
    assert_eq!(words.join(" "), "she sells");
    let question = clause(ClauseType::YesNo, verb("sell"), vec![(Function::Object, it())], vec![]);
    assert!(shared_subject_words(&question, &Person::Third, &Number::Singular).is_err());
    // Nothing to share where the subject is asked or missing.
    assert_eq!(subject_agreement(&clause(ClauseType::Wh(Role::Agent), verb("sell"), vec![(Function::Subject, asked())], vec![])), None);
    assert_eq!(subject_agreement(&clause(ClauseType::Statement, verb("sell"), vec![], vec![])), None);
}

// ---- D-R5-1: a subject of two heads joined by "and" ----

/// The first group with the second joined to it by "and".
fn and(first: Arg, second: Arg) -> Arg {
    let (Arg::Noun(mut a), Arg::Noun(b)) = (first, second) else { panic!("two noun groups") };
    a.and = Some(Box::new(b));
    Arg::Noun(a)
}

fn first_person_plural_is(c: &Clause) -> bool {
    subject_agreement(c) == Some((Person::First, Number::Plural))
}

#[test]
fn a_compound_subject_is_plural_and_takes_the_plural_verb() {
    let mira_and_tom = || and(named("Mira"), named("Tom"));
    let sell = clause(ClauseType::Statement, verb("sell"), vec![(Function::Subject, mira_and_tom()), (Function::Object, noun(Det::None, "bread"))], vec![]);
    assert_eq!(say(&sell), "Mira and Tom sell bread");
    assert_eq!(subject_agreement(&sell), Some((Person::Third, Number::Plural)));
    // One name alone is still singular: the compound is what changes the verb.
    let one = clause(ClauseType::Statement, verb("sell"), vec![(Function::Subject, named("Mira")), (Function::Object, noun(Det::None, "bread"))], vec![]);
    assert_eq!(say(&one), "Mira sells bread");
    let sold = clause(ClauseType::Statement, past("sell"), vec![(Function::Subject, mira_and_tom()), (Function::Object, noun(Det::None, "bread"))], vec![]);
    assert_eq!(say(&sold), "Mira and Tom sold bread");
}

#[test]
fn a_question_with_a_compound_subject_puts_the_plural_auxiliary_before_both_heads() {
    let ask = |negative: bool| {
        clause(
            ClauseType::YesNo,
            VerbGroup { negative, ..verb("sell") },
            vec![(Function::Subject, and(named("Mira"), named("Tom"))), (Function::Object, noun(Det::None, "bread"))],
            vec![],
        )
    };
    assert_eq!(say(&ask(false)), "do Mira and Tom sell bread");
    // Negation is kept, and the auxiliary stays plural.
    assert_eq!(say(&ask(true)), "do Mira and Tom not sell bread");
    let statement = clause(
        ClauseType::Statement,
        VerbGroup { negative: true, ..verb("sell") },
        vec![(Function::Subject, and(named("Mira"), named("Tom"))), (Function::Object, noun(Det::None, "bread"))],
        vec![],
    );
    assert_eq!(say(&statement), "Mira and Tom do not sell bread");
}

#[test]
fn a_compound_subject_with_a_speaker_takes_the_earlier_person() {
    let were = clause(
        ClauseType::Statement,
        past("be"),
        vec![(Function::Subject, and(named("Mira"), i())), (Function::Prep(Prep::At), noun(Det::The, "mill"))],
        vec![],
    );
    assert_eq!(say(&were), "Mira and I were at the mill");
    assert!(first_person_plural_is(&were));
    let you_and_i = clause(ClauseType::Statement, verb("be"), vec![(Function::Subject, and(you(), i())), (Function::Prep(Prep::At), noun(Det::The, "mill"))], vec![]);
    assert_eq!(say(&you_and_i), "you and I are at the mill");
    assert!(first_person_plural_is(&you_and_i));
    let you_and_tom = clause(ClauseType::Statement, verb("be"), vec![(Function::Subject, and(you(), named("Tom")))], vec![]);
    assert_eq!(subject_agreement(&you_and_tom), Some((Person::Second, Number::Plural)));
}

#[test]
fn a_compound_subject_is_shared_by_the_clause_joined_after_it() {
    let (person, number) = subject_agreement(&clause(ClauseType::Statement, verb("bake"), vec![(Function::Subject, and(named("Mira"), named("Tom")))], vec![])).expect("a subject");
    let not_sell = clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("sell") }, vec![(Function::Object, it())], vec![]);
    let words = shared_subject_words(&not_sell, &person, &number).expect("ordered");
    assert_eq!(words.join(" "), "do not sell it");
}

// ---- R5.1 S1.6: person precedence, embedded order and agreement after coordination (O04.01, O04.05, O04.10) ----

#[test]
fn the_earlier_person_wins_in_either_order_and_the_number_is_plural_whatever_the_heads() {
    let agree = |subject: Arg| subject_agreement(&clause(ClauseType::Statement, verb("bake"), vec![(Function::Subject, subject)], vec![])).expect("a subject");
    // First before second before third, whichever head is written first.
    assert_eq!(agree(and(i(), you())), (Person::First, Number::Plural));
    assert_eq!(agree(and(you(), i())), (Person::First, Number::Plural));
    assert_eq!(agree(and(she(), you())), (Person::Second, Number::Plural));
    assert_eq!(agree(and(you(), she())), (Person::Second, Number::Plural));
    assert_eq!(agree(and(she(), he())), (Person::Third, Number::Plural));
    // Two mass nouns, each singular alone, are plural together: "bread and water are".
    assert_eq!(agree(noun(Det::None, "bread")), (Person::Third, Number::Singular));
    assert_eq!(agree(and(noun(Det::None, "bread"), noun(Det::None, "water"))), (Person::Third, Number::Plural));
    // The same head twice is still two heads: the pair is plural and both are written.
    let twice = and(noun(Det::A, "axe"), noun(Det::A, "axe"));
    assert_eq!(agree(twice.clone()), (Person::Third, Number::Plural));
    let said = say(&clause(ClauseType::Statement, verb("be"), vec![(Function::Subject, twice), (Function::Prep(Prep::At), noun(Det::The, "mill"))], vec![]));
    assert_eq!(said, "an axe and an axe are at the mill");
    // I plus a third person is one coordinated subject; two separate subject arguments are no subject at all.
    let we = clause(ClauseType::Statement, verb("sell"), vec![(Function::Subject, and(i(), named("Mira"))), (Function::Object, noun(Det::None, "bread"))], vec![]);
    assert_eq!(say(&we), "I and Mira sell bread");
    let double = clause(ClauseType::Statement, verb("sell"), vec![(Function::Subject, i()), (Function::Subject, named("Mira")), (Function::Object, noun(Det::None, "bread"))], vec![]);
    assert_eq!(clause_words(&double), Err("two subjects"));
}

#[test]
fn an_embedded_question_keeps_the_plural_agreement_of_a_compound_subject_and_the_order_of_the_direct_one() {
    let at_the_mill = |kind: ClauseType, subject: Arg| clause(kind, verb("be"), vec![(Function::Subject, subject), (Function::Complement, asked())], vec![]);
    let polite = |inner: Clause| clause(ClauseType::YesNo, verb("know"), vec![(Function::Subject, you()), (Function::Object, Arg::Clause(Box::new(inner), Embed::Wh(Role::Place)))], vec![]);
    let pair = || and(named("Mira"), named("Tom"));
    // Direct: the auxiliary is plural and goes before both heads. Embedded: the verb follows both heads.
    assert_eq!(say(&at_the_mill(ClauseType::Wh(Role::Place), pair())), "where are Mira and Tom");
    assert_eq!(say(&polite(at_the_mill(ClauseType::Wh(Role::Place), pair()))), "do you know where Mira and Tom are");
    // The earlier person of the pair decides the embedded verb as well: "where Mira and I were".
    let was = clause(ClauseType::Wh(Role::Place), past("be"), vec![(Function::Subject, and(named("Mira"), i())), (Function::Complement, asked())], vec![]);
    assert_eq!(say(&polite(was)), "do you know where Mira and I were");
    // One head alone stays singular in the same frame, so the plural above comes from the coordination.
    assert_eq!(say(&polite(at_the_mill(ClauseType::Wh(Role::Place), named("Mira")))), "do you know where Mira is");
}

#[test]
fn a_dependent_clause_agrees_with_its_own_subject_and_the_matrix_with_its_own() {
    // "Mira knows that Tom and I do not sell it": two possible antecedents for "do", the matrix verb is not one of them.
    let inner = |subject: Arg| clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("sell") }, vec![(Function::Subject, subject), (Function::Object, it())], vec![]);
    let matrix = |subject: Arg, inner: Clause| clause(ClauseType::Statement, verb("know"), vec![(Function::Subject, subject), (Function::Object, Arg::Clause(Box::new(inner), Embed::That))], vec![]);
    let plural = matrix(named("Mira"), inner(and(named("Tom"), i())));
    assert_eq!(say(&plural), "Mira knows that Tom and I do not sell it");
    assert_eq!(subject_agreement(&plural), Some((Person::Third, Number::Singular)));
    let single = matrix(named("Mira"), inner(named("Tom")));
    assert_eq!(say(&single), "Mira knows that Tom does not sell it");
    // A plural matrix with a singular dependent subject: each verb takes its own.
    let swapped = matrix(and(named("Mira"), named("Tom")), inner(named("Ilka")));
    assert_eq!(say(&swapped), "Mira and Tom know that Ilka does not sell it");
    assert_eq!(subject_agreement(&swapped), Some((Person::Third, Number::Plural)));
    // The same in a "whether" clause with the past auxiliary.
    let asked_whether = clause(
        ClauseType::Statement,
        past("ask"),
        vec![(Function::Subject, i()), (Function::Object, Arg::Clause(Box::new(clause(ClauseType::YesNo, VerbGroup { negative: true, ..past("sell") }, vec![(Function::Subject, and(named("Mira"), named("Tom"))), (Function::Object, it())], vec![])), Embed::Whether))],
        vec![],
    );
    assert_eq!(say(&asked_whether), "I asked whether Mira and Tom did not sell it");
}
