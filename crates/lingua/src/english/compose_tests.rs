//! Tests of the words out (packet 4L6): capitals, end marks, commas and contractions of a clause
//! plan's text.

use super::compose::{compose, contract, Style};
use super::plan::{AdjunctKind, Arg, Case, Clause, ClauseType, Det, Function, Join, NounGroup, NounHead, Number, Person, Prep, Pronoun, Tense, VerbGroup};
use crate::mcl::Role;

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
    })
}

/// A plural noun group with no determiner.
fn plural(lemma: &'static str) -> Arg {
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun(lemma), number: Number::Plural, quantity: None, of: None, relative: None })
}

/// A singular noun group with a quantity: "one egg", "four eggs".
fn counted(q: u32, lemma: &'static str) -> Arg {
    let number = if q == 1 { Number::Singular } else { Number::Plural };
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Noun(lemma), number, quantity: Some(q), of: None, relative: None })
}

/// A name, which takes no determiner.
fn name(text: &str) -> Arg {
    Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head: NounHead::Name(text.to_string()), number: Number::Singular, quantity: None, of: None, relative: None })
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
