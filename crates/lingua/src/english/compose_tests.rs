//! Tests of the words out (packet 4L6): capitals, end marks, commas and contractions of a clause
//! plan's text.

use super::compose::{compose, compose_in, contract, style_of, Style};
use super::plan::{AdjunctKind, Arg, Case, Clause, ClauseType, Det, Function, Join, NounGroup, NounHead, Number, Person, Prep, Pronoun, Tense, VerbGroup};
use crate::mcl::{Manner, Register, Role};

const ON: Style = Style { contract: true };
const OFF: Style = Style { contract: false };

/// A present, simple, affirmative group of a verb.
fn verb(lemma: &'static str) -> VerbGroup {
    VerbGroup { lemma, tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: None, negative: false }
}

/// A noun group with a noun head, singular, no quantity.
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

/// A plural noun group with no determiner.
fn plural(lemma: &'static str) -> Arg {
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun(lemma), number: Number::Plural, quantity: None, of: None, relative: None, and: None })
}

/// A singular noun group with a quantity: "one egg", "four eggs".
fn counted(q: u32, lemma: &'static str) -> Arg {
    let number = if q == 1 { Number::Singular } else { Number::Plural };
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun(lemma), number, quantity: Some(q), of: None, relative: None, and: None })
}

/// A name, which takes no determiner.
fn name(text: &str) -> Arg {
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Name(text.to_string()), number: Number::Singular, quantity: None, of: None, relative: None, and: None })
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

fn i() -> Arg {
    pronoun(Person::First, Number::Singular, Case::Subject, None)
}

fn me() -> Arg {
    pronoun(Person::First, Number::Singular, Case::Object, None)
}

fn you() -> Arg {
    pronoun(Person::Second, Number::Singular, Case::Subject, None)
}

fn she() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Subject, Some(false))
}

fn he() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Subject, Some(true))
}

fn it() -> Arg {
    pronoun(Person::Third, Number::Singular, Case::Subject, None)
}

fn they() -> Arg {
    pronoun(Person::Third, Number::Plural, Case::Subject, None)
}

fn we() -> Arg {
    pronoun(Person::First, Number::Plural, Case::Subject, None)
}

/// A word of a complement or an adjunct that is not a noun: "here", "shut", "yesterday".
fn word(w: &'static str) -> Arg {
    Arg::Adj(w)
}

/// The placeholder of the asked argument.
fn asked() -> Arg {
    noun(Det::None, "?")
}

fn clause(kind: ClauseType, verb: VerbGroup, args: Vec<(Function, Arg)>, adjuncts: Vec<(AdjunctKind, Arg)>) -> Clause {
    Clause { kind, verb, args, adjuncts, joined: Vec::new() }
}

fn text(c: &Clause, style: Style) -> String {
    compose(c, style).expect("the plan composes")
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| (*w).to_string()).collect()
}

#[test]
fn marks_and_capitals() {
    let does_she_know = clause(
        ClauseType::YesNo,
        verb("know"),
        vec![(Function::Subject, she()), (Function::Object, noun(Det::The, "smith"))],
        vec![],
    );
    assert_eq!(text(&does_she_know, OFF), "Does she know the smith?");

    let give_me_bread = clause(
        ClauseType::Command,
        verb("give"),
        vec![(Function::SecondObject, me()), (Function::Object, noun(Det::The, "bread"))],
        vec![],
    );
    assert_eq!(text(&give_me_bread, OFF), "Give me the bread.");

    let i_know = clause(ClauseType::Statement, verb("know"), vec![(Function::Subject, i())], vec![]);
    assert_eq!(text(&i_know, OFF), "I know.");

    let made = clause(
        ClauseType::Statement,
        VerbGroup { tense: Tense::Past, ..verb("make") },
        vec![(Function::Subject, noun(Det::The, "smith")), (Function::Object, noun(Det::A, "axe"))],
        vec![(AdjunctKind::Time, word("yesterday"))],
    );
    assert_eq!(text(&made, OFF), "The smith made an axe yesterday.");

    // A name keeps the capital it is given; the first letter is capital in any case.
    let ana = clause(ClauseType::Statement, verb("know"), vec![(Function::Subject, name("Ana")), (Function::Object, noun(Det::The, "smith"))], vec![]);
    assert_eq!(text(&ana, OFF), "Ana knows the smith.");
}

#[test]
fn contractions_in_speech() {
    let i_dont_know = clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("know") }, vec![(Function::Subject, i())], vec![]);
    assert_eq!(text(&i_dont_know, ON), "I don't know.");
    assert_eq!(text(&i_dont_know, OFF), "I do not know.");

    let she_isnt = clause(
        ClauseType::Statement,
        VerbGroup { negative: true, ..verb("be") },
        vec![(Function::Subject, she())],
        vec![(AdjunctKind::Place, word("here"))],
    );
    assert_eq!(text(&she_isnt, ON), "She isn't here.");

    let he_cant = clause(
        ClauseType::Statement,
        VerbGroup { modal: Some(super::plan::Modal::Can), negative: true, ..verb("go") },
        vec![(Function::Subject, he())],
        vec![],
    );
    assert_eq!(text(&he_cant, ON), "He can't go.");

    let they_gone = clause(ClauseType::Statement, VerbGroup { perfect: true, ..verb("go") }, vec![(Function::Subject, they())], vec![]);
    assert_eq!(text(&they_gone, ON), "They've gone.");
    assert_eq!(text(&they_gone, OFF), "They have gone.");

    let we_come = clause(ClauseType::Statement, VerbGroup { tense: Tense::Future, ..verb("come") }, vec![(Function::Subject, we())], vec![]);
    assert_eq!(text(&we_come, ON), "We'll come.");

    let im_here = clause(ClauseType::Statement, verb("be"), vec![(Function::Subject, i())], vec![(AdjunctKind::Place, word("here"))]);
    assert_eq!(text(&im_here, ON), "I'm here.");

    // The rules of the word list itself: "have" contracts only before a participle.
    assert_eq!(contract(&words(&["I", "have", "bread"])), words(&["I", "have", "bread"]));
    assert_eq!(contract(&words(&["I", "have", "gone", "home"])), words(&["I've", "gone", "home"]));
    assert_eq!(contract(&words(&["I", "am", "not", "here"])), words(&["I'm", "not", "here"]));
    // A question's first word takes only "not" (capitals are the composer's, not this function's).
    assert_eq!(contract(&words(&["is", "not", "it"])), words(&["isn't", "it"]));
    assert_eq!(contract(&words(&["do", "not", "you"])), words(&["don't", "you"]));
    assert_eq!(contract(&words(&["is", "it"])), words(&["is", "it"]));
    assert_eq!(contract(&words(&["we", "will", "not", "go"])), words(&["we", "won't", "go"]));
    assert_eq!(contract(&words(&["it", "would", "be"])), words(&["it'd", "be"]));
}

#[test]
fn no_contraction_at_the_end() {
    // "Yes, I am." keeps its words: a contraction never reaches the end of the clause.
    assert_eq!(contract(&words(&["I", "am"])), words(&["I", "am"]));
    assert_eq!(contract(&words(&["I", "know", "who", "you", "are"])), words(&["I", "know", "who", "you", "are"]));
    assert_eq!(contract(&words(&["I", "do", "not"])), words(&["I", "do", "not"]));
    assert_eq!(contract(&words(&["I", "cannot"])), words(&["I", "cannot"]));

    let i_am = clause(ClauseType::Statement, verb("be"), vec![(Function::Subject, i())], vec![]);
    assert_eq!(text(&i_am, ON), "I am.");
}

#[test]
fn joined_clauses_take_commas() {
    // "but" and "so" always take a comma; the joined clause is composed in statement order.
    let went_but_shut = Clause {
        joined: vec![(
            Join::But,
            clause(ClauseType::Statement, VerbGroup { tense: Tense::Past, ..verb("be") }, vec![(Function::Subject, it()), (Function::Complement, word("shut"))], vec![]),
        )],
        ..clause(
            ClauseType::Statement,
            VerbGroup { tense: Tense::Past, ..verb("go") },
            vec![(Function::Subject, i()), (Function::Prep(Prep::To), noun(Det::The, "mill"))],
            vec![],
        )
    };
    assert_eq!(text(&went_but_shut, OFF), "I went to the mill, but it was shut.");

    // Two short clauses, the second with its own subject: no comma before "and".
    let bakes_and_sells = Clause {
        joined: vec![(Join::And, clause(ClauseType::Statement, verb("sell"), vec![(Function::Subject, he())], vec![]))],
        ..clause(ClauseType::Statement, verb("bake"), vec![(Function::Subject, she())], vec![])
    };
    assert_eq!(text(&bakes_and_sells, OFF), "She bakes and he sells.");

    // The first clause has more than four words, the second its own subject: a comma before "and".
    let and_she_stayed = Clause {
        joined: vec![(Join::And, clause(ClauseType::Statement, verb("stay"), vec![(Function::Subject, she())], vec![]))],
        ..clause(
            ClauseType::Statement,
            VerbGroup { tense: Tense::Past, ..verb("go") },
            vec![(Function::Subject, i()), (Function::Prep(Prep::To), noun(Det::The, "mill"))],
            vec![],
        )
    };
    assert_eq!(text(&and_she_stayed, OFF), "I went to the mill, and she stays.");

    // A subordinate clause follows the main clause with no comma.
    let stayed_because = Clause {
        joined: vec![(Join::Sub("because"), clause(ClauseType::Statement, VerbGroup { tense: Tense::Past, ..verb("be") }, vec![(Function::Subject, it()), (Function::Complement, word("cold"))], vec![]))],
        ..clause(ClauseType::Statement, VerbGroup { tense: Tense::Past, ..verb("stay") }, vec![(Function::Subject, i())], vec![])
    };
    assert_eq!(text(&stayed_because, ON), "I stayed because it was cold.");
}

/// The text the old realizer (`Engine.realize`, the pairs of packet 0L2) says for a sentence that a
/// clause plan can also express. Each line names the pair it comes from. The old realizer
/// contracts a negation, so these are composed with contractions on, and it writes "I will" in full
/// where the composer contracts to "I'll": those lines are not here.
#[test]
fn old_lines_compose_alike() {
    let lines: Vec<(&str, Clause, &str)> = vec![
        // pred_need_want A
        ("pred_need_want A", clause(ClauseType::Statement, verb("need"), vec![(Function::Subject, i()), (Function::Object, noun(Det::None, "bread"))], vec![]), "I need bread."),
        // pred_have_own A
        ("pred_have_own A", clause(ClauseType::YesNo, verb("have"), vec![(Function::Subject, you()), (Function::Object, plural("axe"))], vec![]), "Do you have axes?"),
        // pred_have_own B
        ("pred_have_own B", clause(ClauseType::YesNo, verb("own"), vec![(Function::Subject, you()), (Function::Object, plural("axe"))], vec![]), "Do you own axes?"),
        // pred_give_lend A
        (
            "pred_give_lend A",
            clause(
                ClauseType::YesNo,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("give") },
                vec![(Function::Subject, you()), (Function::SecondObject, me()), (Function::Object, plural("axe"))],
                vec![],
            ),
            "Can you give me axes?",
        ),
        // pred_sell_buy A
        ("pred_sell_buy A", clause(ClauseType::Wh(Role::Theme), verb("sell"), vec![(Function::Subject, you()), (Function::Object, asked())], vec![]), "What do you sell?"),
        // agent_speaker_he B
        ("agent_speaker_he B", clause(ClauseType::Statement, verb("have"), vec![(Function::Subject, he()), (Function::Object, noun(Det::None, "bread"))], vec![]), "He has bread."),
        // agent_she_they A
        ("agent_she_they A", clause(ClauseType::Statement, verb("eat"), vec![(Function::Subject, she()), (Function::Object, noun(Det::None, "bread"))], vec![]), "She eats bread."),
        // agent_she_they B
        ("agent_she_they B", clause(ClauseType::Statement, verb("eat"), vec![(Function::Subject, they()), (Function::Object, noun(Det::None, "bread"))], vec![]), "They eat bread."),
        // thing_cost_bread_egg A
        (
            "thing_cost_bread_egg A",
            clause(ClauseType::Wh(Role::Amount), verb("cost"), vec![(Function::Subject, noun(Det::None, "bread"))], vec![(AdjunctKind::Reason, asked())]),
            "How much does bread cost?",
        ),
        // neg_have B
        (
            "neg_have B",
            clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("have") }, vec![(Function::Subject, i()), (Function::Object, noun(Det::None, "bread"))], vec![]),
            "I don't have bread.",
        ),
        // neg_he_eats B
        (
            "neg_he_eats B",
            clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("eat") }, vec![(Function::Subject, he()), (Function::Object, noun(Det::None, "bread"))], vec![]),
            "He doesn't eat bread.",
        ),
        // time_go_yesterday_tomorrow A
        (
            "time_go_yesterday_tomorrow A",
            clause(ClauseType::Statement, VerbGroup { tense: Tense::Past, ..verb("go") }, vec![(Function::Subject, i())], vec![(AdjunctKind::Time, word("yesterday"))]),
            "I went yesterday.",
        ),
        // qty_request_1_4 A
        (
            "qty_request_1_4 A",
            clause(
                ClauseType::YesNo,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("give") },
                vec![(Function::Subject, you()), (Function::SecondObject, me()), (Function::Object, counted(1, "egg"))],
                vec![],
            ),
            "Can you give me one egg?",
        ),
        // qty_request_1_4 B
        (
            "qty_request_1_4 B",
            clause(
                ClauseType::YesNo,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("give") },
                vec![(Function::Subject, you()), (Function::SecondObject, me()), (Function::Object, counted(4, "egg"))],
                vec![],
            ),
            "Can you give me four eggs?",
        ),
        // thing_offer_bread_milk B
        (
            "thing_offer_bread_milk B",
            clause(
                ClauseType::Statement,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("sell") },
                vec![(Function::Subject, i()), (Function::SecondObject, you()), (Function::Object, noun(Det::None, "milk"))],
                vec![],
            ),
            "I can sell you milk.",
        ),
        // time_need_today_tomorrow A
        (
            "time_need_today_tomorrow A",
            clause(ClauseType::Statement, verb("need"), vec![(Function::Subject, i()), (Function::Object, noun(Det::None, "bread"))], vec![(AdjunctKind::Time, word("today"))]),
            "I need bread today.",
        ),
        // time_borrow_until_none A
        (
            "time_borrow_until_none A",
            clause(
                ClauseType::YesNo,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("borrow") },
                vec![(Function::Subject, i()), (Function::Object, plural("axe")), (Function::Prep(Prep::Until), word("tomorrow"))],
                vec![],
            ),
            "Can I borrow axes until tomorrow?",
        ),
        // patient_speaker_man B
        (
            "patient_speaker_man B",
            clause(
                ClauseType::YesNo,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("give") },
                vec![(Function::Subject, you()), (Function::SecondObject, plural("man")), (Function::Object, noun(Det::None, "bread"))],
                vec![],
            ),
            "Can you give men bread?",
        ),
        // thing_request_bread_salt B
        (
            "thing_request_bread_salt B",
            clause(
                ClauseType::YesNo,
                VerbGroup { modal: Some(super::plan::Modal::Can), ..verb("give") },
                vec![(Function::Subject, you()), (Function::SecondObject, me()), (Function::Object, noun(Det::None, "salt"))],
                vec![],
            ),
            "Can you give me salt?",
        ),
    ];
    for (id, plan, old) in &lines {
        assert_eq!(text(plan, ON), *old, "pair {id}");
    }
}

// ---- B03C: shared subjects, negation, time anchors, mass nouns and the port (O04.04, O04.06, O04.09, O04.10) ----

/// A clause with no subject of its own, as a joined clause that shares the subject before it.
fn predicate(kind: ClauseType, v: VerbGroup, args: Vec<(Function, Arg)>) -> Clause {
    clause(kind, v, args, vec![])
}

fn past(lemma: &'static str) -> VerbGroup {
    VerbGroup { tense: Tense::Past, ..verb(lemma) }
}

fn not_past(lemma: &'static str) -> VerbGroup {
    VerbGroup { negative: true, ..past(lemma) }
}

#[test]
fn a_joined_clause_with_no_subject_shares_the_subject_and_keeps_its_own_negation() {
    let baked = |joined: Vec<(Join, Clause)>| Clause {
        joined,
        ..clause(ClauseType::Statement, past("bake"), vec![(Function::Subject, name("Mira")), (Function::Object, noun(Det::None, "bread"))], vec![])
    };
    let did_not_sell = predicate(ClauseType::Statement, not_past("sell"), vec![(Function::Object, it())]);
    assert_eq!(text(&baked(vec![(Join::And, did_not_sell.clone())]), OFF), "Mira baked bread and did not sell it.");
    assert_eq!(text(&baked(vec![(Join::And, did_not_sell.clone())]), ON), "Mira baked bread and didn't sell it.");
    // "but" takes its comma whether the subject is shared or not.
    assert_eq!(text(&baked(vec![(Join::But, did_not_sell.clone())]), OFF), "Mira baked bread, but did not sell it.");
    let sold = predicate(ClauseType::Statement, past("sell"), vec![(Function::Object, it())]);
    assert_eq!(text(&baked(vec![(Join::And, sold)]), OFF), "Mira baked bread and sold it.");
    let they_bake = Clause {
        joined: vec![(Join::And, predicate(ClauseType::Statement, VerbGroup { negative: true, ..verb("sell") }, vec![(Function::Object, it())]))],
        ..clause(ClauseType::Statement, verb("bake"), vec![(Function::Subject, they()), (Function::Object, noun(Det::None, "bread"))], vec![])
    };
    assert_eq!(text(&they_bake, OFF), "They bake bread and do not sell it.");
    let came = Clause {
        joined: vec![
            (Join::And, predicate(ClauseType::Statement, past("see"), vec![(Function::Object, noun(Det::The, "mill"))])),
            (Join::But, predicate(ClauseType::Statement, not_past("buy"), vec![(Function::Object, it())])),
        ],
        ..clause(ClauseType::Statement, past("come"), vec![(Function::Subject, i())], vec![])
    };
    assert_eq!(text(&came, OFF), "I came and saw the mill, but did not buy it.");
}

#[test]
fn a_joined_clause_with_its_own_subject_keeps_its_own_verb_and_negation() {
    let she_bakes_he_does_not_sell = Clause {
        joined: vec![(Join::But, clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("sell") }, vec![(Function::Subject, he()), (Function::Object, it())], vec![]))],
        ..clause(ClauseType::Statement, verb("bake"), vec![(Function::Subject, she()), (Function::Object, noun(Det::None, "bread"))], vec![])
    };
    assert_eq!(text(&she_bakes_he_does_not_sell, OFF), "She bakes bread, but he does not sell it.");
    assert_eq!(text(&she_bakes_he_does_not_sell, ON), "She bakes bread, but he doesn't sell it.");
}

#[test]
fn a_subject_is_shared_only_by_a_statement_after_and_or_but() {
    let no_subject = predicate(ClauseType::Statement, past("sell"), vec![(Function::Object, it())]);
    let stayed = |join: Join, head: ClauseType| Clause {
        joined: vec![(join, no_subject.clone())],
        ..clause(head, past("bake"), vec![(Function::Subject, she()), (Function::Object, noun(Det::None, "bread"))], vec![])
    };
    assert!(compose(&stayed(Join::Sub("because"), ClauseType::Statement), OFF).is_err());
    assert!(compose(&stayed(Join::So, ClauseType::Statement), OFF).is_err());
    assert!(compose(&stayed(Join::And, ClauseType::YesNo), OFF).is_err());
    assert!(compose(&stayed(Join::Or, ClauseType::Statement), OFF).is_ok());
}

#[test]
fn a_question_and_its_report_are_composed_from_one_plan() {
    let mira_sold_it = |kind: ClauseType| clause(kind, past("sell"), vec![(Function::Subject, name("Mira")), (Function::Object, it())], vec![]);
    assert_eq!(text(&mira_sold_it(ClauseType::YesNo), OFF), "Did Mira sell it?");
    let report = clause(
        ClauseType::Statement,
        past("ask"),
        vec![(Function::Subject, i()), (Function::Object, Arg::Clause(Box::new(mira_sold_it(ClauseType::YesNo)), super::plan::Embed::Whether))],
        vec![],
    );
    assert_eq!(text(&report, OFF), "I asked whether Mira sold it.");
    // "Where is the mill?" and "Do you know where the mill is?".
    let where_is = clause(ClauseType::Wh(Role::Place), verb("be"), vec![(Function::Subject, noun(Det::The, "mill")), (Function::Complement, asked())], vec![]);
    assert_eq!(text(&where_is, ON), "Where is the mill?");
    let polite = clause(
        ClauseType::YesNo,
        verb("know"),
        vec![(Function::Subject, you()), (Function::Object, Arg::Clause(Box::new(where_is), super::plan::Embed::Wh(Role::Place)))],
        vec![],
    );
    assert_eq!(text(&polite, ON), "Do you know where the mill is?");
}

#[test]
fn an_active_negation_and_its_passive_say_the_same_thing_about_the_same_roles() {
    let active = clause(ClauseType::Statement, not_past("sell"), vec![(Function::Subject, name("Mira")), (Function::Object, it())], vec![]);
    assert_eq!(text(&active, OFF), "Mira did not sell it.");
    assert_eq!(text(&active, ON), "Mira didn't sell it.");
    let passive = clause(
        ClauseType::Statement,
        VerbGroup { passive: true, ..not_past("sell") },
        vec![(Function::Subject, it()), (Function::Prep(Prep::By), name("Mira"))],
        vec![],
    );
    assert_eq!(text(&passive, OFF), "It was not sold by Mira.");
    assert_eq!(text(&passive, ON), "It wasn't sold by Mira.");
}

#[test]
fn a_time_anchor_and_the_aspect_say_habitual_ongoing_and_completed_apart() {
    let bake = |v: VerbGroup, when: Arg| clause(ClauseType::Statement, v, vec![(Function::Subject, she()), (Function::Object, noun(Det::None, "bread"))], vec![(AdjunctKind::Time, when)]);
    let verb_with = |tense: Tense, perfect: bool, progressive: bool| VerbGroup { tense, perfect, progressive, ..verb("bake") };
    assert_eq!(text(&bake(verb("bake"), noun(Det::Every, "day")), OFF), "She bakes bread every day.");
    assert_eq!(text(&bake(verb_with(Tense::Present, false, true), word("now")), OFF), "She is baking bread now.");
    assert_eq!(text(&bake(verb_with(Tense::Present, true, false), word("today")), OFF), "She has baked bread today.");
    assert_eq!(text(&bake(verb_with(Tense::Past, false, false), word("yesterday")), OFF), "She baked bread yesterday.");
    assert_eq!(text(&bake(verb_with(Tense::Past, true, true), word("yesterday")), OFF), "She had been baking bread yesterday.");
    assert_eq!(text(&bake(verb_with(Tense::Future, false, false), word("tomorrow")), OFF), "She will bake bread tomorrow.");
    assert_eq!(text(&bake(verb("bake"), word("tomorrow")), OFF), "She bakes bread tomorrow.");
    let would = VerbGroup { modal: Some(super::plan::Modal::Would), ..past("bake") };
    assert_eq!(text(&bake(would, word("tomorrow")), OFF), "She would bake bread tomorrow.");
}

#[test]
fn a_day_word_that_contradicts_the_tense_is_refused_not_written() {
    let bake = |v: VerbGroup, when: Arg| clause(ClauseType::Statement, v, vec![(Function::Subject, she()), (Function::Object, noun(Det::None, "bread"))], vec![(AdjunctKind::Time, when)]);
    let future = VerbGroup { tense: Tense::Future, ..verb("bake") };
    assert!(compose(&bake(future.clone(), word("yesterday")), OFF).is_err());
    assert!(compose(&bake(future, noun(Det::None, "yesterday")), OFF).is_err());
    assert!(compose(&bake(past("bake"), word("tomorrow")), OFF).is_err());
    assert!(compose(&bake(past("bake"), noun(Det::None, "tomorrow")), OFF).is_err());
    assert!(compose(&bake(past("bake"), word("yesterday")), OFF).is_ok());
}

#[test]
fn a_number_goes_on_a_unit_of_a_mass_noun_never_on_the_mass() {
    let have = |object: Arg| clause(ClauseType::Statement, verb("have"), vec![(Function::Subject, i()), (Function::Object, object)], vec![]);
    let flour = || NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun("flour"), number: Number::Singular, quantity: None, of: None, relative: None, and: None };
    let bags = |q: u32| Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun("bag"), number: Number::Plural, quantity: Some(q), of: Some(Box::new(flour())), relative: None, and: None });
    assert_eq!(text(&have(bags(2)), OFF), "I have two bags of flour.");
    assert_eq!(text(&have(noun(Det::Some, "flour")), OFF), "I have some flour.");
    assert_eq!(text(&have(counted(2, "apple")), OFF), "I have two apples.");
    assert!(compose(&have(counted(2, "flour")), OFF).is_err());
}

#[test]
fn a_manner_never_drops_the_negation_of_the_verb() {
    let cut = || Manner { register: Register::Plain, brevity: 0, broken: false, cut_off: true };
    let short = || Manner { register: Register::Plain, brevity: 1, broken: false, cut_off: false };
    let baker = clause(ClauseType::Statement, VerbGroup { negative: true, ..past("sell") }, vec![(Function::Subject, noun(Det::The, "baker")), (Function::Object, noun(Det::None, "bread"))], vec![]);
    // The cut is after the verb group's "not", though a content word (the baker) already came before it.
    assert_eq!(compose_in(&baker, OFF, cut()).expect("cut off"), "The baker did not...");
    let need = clause(ClauseType::Statement, VerbGroup { negative: true, ..verb("need") }, vec![(Function::Subject, i()), (Function::Object, noun(Det::None, "bread"))], vec![]);
    assert_eq!(compose_in(&need, OFF, cut()).expect("cut off"), "I do not need...");
    let line = compose_in(&baker, OFF, short()).expect("short");
    assert!(line.contains("not"), "{line}");
    assert!(line.contains("baker") && line.contains("bread"), "{line}");
}

#[test]
fn contractions_write_the_apostrophe_and_keep_a_possessive_apart() {
    let missing = ["dont", "doesnt", "didnt", "isnt", "arent", "wasnt", "werent", "havent", "hasnt", "hadnt", "wont", "wouldnt", "shouldnt", "couldnt", "mustnt", "cant"];
    let subjects = [i(), you(), she(), they(), we()];
    let groups = [
        VerbGroup { negative: true, ..verb("sell") },
        VerbGroup { negative: true, ..past("sell") },
        VerbGroup { negative: true, perfect: true, ..verb("sell") },
        VerbGroup { negative: true, tense: Tense::Future, ..verb("sell") },
        VerbGroup { negative: true, modal: Some(super::plan::Modal::Should), ..verb("sell") },
    ];
    let mut contracted = 0;
    for subject in &subjects {
        for v in &groups {
            let c = clause(ClauseType::Statement, v.clone(), vec![(Function::Subject, subject.clone()), (Function::Object, noun(Det::None, "bread"))], vec![]);
            let on = text(&c, ON);
            let off = text(&c, OFF);
            for w in on.split(' ') {
                assert!(!missing.contains(&w.trim_end_matches('.').to_lowercase().as_str()), "{on}");
            }
            assert!(off.contains(" not ") && !off.contains('\''), "{off}");
            assert!(on.contains("n't"), "{on}");
            contracted += 1;
        }
    }
    assert_eq!(contracted, 25);
    assert_eq!(contract(&words(&["Mira's", "bread", "is", "here"])), words(&["Mira's", "bread", "is", "here"]));
    assert_eq!(contract(&words(&["its", "bread", "is", "here"])), words(&["its", "bread", "is", "here"]));
    assert_eq!(contract(&words(&["it", "is", "here"])), words(&["it's", "here"]));
    assert_eq!(contract(&words(&["she", "is", "here"])), words(&["she's", "here"]));
    assert_eq!(contract(&words(&["the", "baker", "is", "here"])), words(&["the", "baker", "is", "here"]));
    let genitive = clause(
        ClauseType::Statement,
        verb("be"),
        vec![(Function::Subject, Arg::Noun(NounGroup { det: Det::Genitive("Mira".to_string()), adjectives: Vec::new(), head: NounHead::Noun("bread"), number: Number::Singular, quantity: None, of: None, relative: None, and: None }))],
        vec![(AdjunctKind::Place, word("here"))],
    );
    assert_eq!(text(&genitive, ON), "Mira's bread is here.");
}

/// The wording entry of the port: a typed message to its English line.
fn worded(text: &str) -> String {
    use super::constructions::{nobody, say, Who};
    use crate::mcl::{Ent, Message};
    let parity = |e: &Ent| match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    };
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
    say(&m, &who, ON).unwrap_or_else(|g| panic!("{text}: {g:?}"))
}

#[test]
fn the_port_words_a_negation_and_a_passive_with_an_unknown_doer() {
    let head = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None";
    assert_eq!(worded(&format!("{head} | n0 Ev Sell agent:n1 theme:n2 t:past | n1 En speaker | n2 En D Bread")), "I sold bread.");
    assert_eq!(worded(&format!("{head} | n0 Ev Sell agent:n1 theme:n2 t:past neg | n1 En speaker | n2 En D Bread")), "I didn't sell bread.");
    // The doer nobody names is left out, and the thing sold is the subject.
    assert_eq!(worded(&format!("{head} | n0 Ev Sell agent:n1 theme:n2 t:past | n1 En unknown | n2 En D Bread given")), "The bread was sold.");
    assert_eq!(worded(&format!("{head} | n0 Ev Sell agent:n1 theme:n2 t:past neg | n1 En unknown | n2 En D Bread given")), "The bread wasn't sold.");
    let ask = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None";
    assert_eq!(worded(&format!("{ask} | n0 Ev Sell agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread")), "Did you sell bread?");
}

#[test]
fn only_the_formal_speaker_says_every_word_whole() {
    use crate::marks::Register;
    let words: Vec<String> = ["i", "am", "a", "farmer"].iter().map(|w| w.to_string()).collect();
    for register in [Register::Curt, Register::Plain, Register::Warm] {
        assert!(style_of(register).contract);
    }
    assert!(!style_of(Register::Polite).contract);
    assert_eq!(contract(&words), ["i'm", "a", "farmer"]);
}
