//! Tests of the English clause plan and of the echo language (packet 4L2).

use super::plan::{
    Arg, Case, Clause, ClauseType, Det, Embed, EchoLanguage, Function, Number, NounGroup,
    NounHead, Person, Pronoun, Tense, VerbGroup,
};
use crate::mcl::{Context, Manner, Message, Register, Role};
use crate::plan::Language;

const EXAMPLES: &str = include_str!("../../../../languages/mcl-examples.txt");

/// Every message of the examples: each `mcl:` line and each `msg:` of an answer.
fn example_messages() -> Vec<&'static str> {
    let mut v = Vec::new();
    for line in EXAMPLES.lines() {
        if let Some(r) = line.strip_prefix("mcl: ") {
            v.push(r);
        } else if let Some((_, r)) = line.split_once(" msg: ") {
            v.push(r);
        }
    }
    v
}

fn manner() -> Manner {
    Manner { register: Register::Plain, brevity: 0, broken: false, cut_off: false }
}

fn verb(lemma: &'static str, tense: Tense) -> VerbGroup {
    VerbGroup {
        lemma,
        tense,
        perfect: false,
        progressive: false,
        passive: false,
        modal: None,
        negative: false,
    }
}

fn bare(kind: ClauseType, lemma: &'static str) -> Clause {
    Clause { kind, verb: verb(lemma, Tense::Present), args: Vec::new(), adjuncts: Vec::new(), joined: Vec::new() }
}

fn noun(det: Det, word: &'static str) -> NounGroup {
    NounGroup {
        det,
        adjectives: Vec::new(),
        head: NounHead::Noun(word),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    }
}

fn np(det: Det, word: &'static str) -> Arg {
    Arg::Noun(noun(det, word))
}

fn pronoun(person: Person, case: Case) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(Pronoun { person, number: Number::Singular, case, sex: None }),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

#[test]
fn echo_language_round_trips_the_worked_examples() {
    let lang = EchoLanguage;
    let cx = Context::default();
    let examples = example_messages();
    assert!(examples.len() >= 60, "found {} examples", examples.len());
    for text in examples {
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        let p = lang.plan(&m, &cx, manner()).expect("the echo plans every message");
        let words = lang.words(&p);
        assert_eq!(words, m.spell(), "{text}");
        let read = lang.read(&words, &cx);
        assert_eq!(read.len(), 1, "{words}");
        let (rp, span) = &read[0];
        assert_eq!((span.start, usize::from(span.len)), (0, words.len()), "{words}");
        assert_eq!(lang.meaning(rp, &cx), m, "{text}");
        assert_eq!(lang.meaning(&p, &cx), m, "{text}");
    }
}

#[test]
fn clause_check_refuses() {
    // Two subjects.
    let mut two = bare(ClauseType::Statement, "sleep");
    two.args = vec![
        (Function::Subject, pronoun(Person::First, Case::Subject)),
        (Function::Subject, pronoun(Person::Third, Case::Subject)),
    ];
    assert_eq!(two.check(), Err("two subjects"));

    // Four adjectives in one noun group; three are allowed.
    let mut four = noun(Det::The, "bread");
    four.adjectives = vec!["big", "old", "red", "new"];
    let mut adj = bare(ClauseType::Statement, "eat");
    adj.args = vec![(Function::Object, Arg::Noun(four.clone()))];
    assert_eq!(adj.check(), Err("more than three adjectives in a noun group"));
    four.adjectives.pop();
    adj.args = vec![(Function::Object, Arg::Noun(four))];
    assert_eq!(adj.check(), Ok(()));

    // Depth: a clause wrapped in complements. Six clauses deep is allowed, seven is refused.
    let wrap = |inner: Clause| {
        let mut outer = bare(ClauseType::Statement, "know");
        outer.args = vec![(Function::Complement, Arg::Clause(Box::new(inner), Embed::That))];
        outer
    };
    let mut deep = bare(ClauseType::Statement, "rain");
    for _ in 0..5 {
        deep = wrap(deep);
    }
    assert_eq!(deep.check(), Ok(()));
    let too_deep = wrap(deep);
    assert_eq!(too_deep.check(), Err("clauses nest deeper than six"));
}

#[test]
fn a_clause_of_each_type_builds_and_checks() {
    // Statement: "I have bread."
    let mut statement = bare(ClauseType::Statement, "have");
    statement.args = vec![
        (Function::Subject, pronoun(Person::First, Case::Subject)),
        (Function::Object, np(Det::None, "bread")),
    ];

    // Yes-no: "Do you have bread?" (the "do" is composed later, from the verb group).
    let mut yes_no = bare(ClauseType::YesNo, "have");
    yes_no.args = vec![
        (Function::Subject, pronoun(Person::Second, Case::Subject)),
        (Function::Object, np(Det::None, "bread")),
    ];

    // Wh: "Who has bread?", the role asked is the agent, its question word stands as the subject.
    let mut wh = bare(ClauseType::Wh(Role::Agent), "have");
    wh.args = vec![
        (Function::Subject, np(Det::None, "who")),
        (Function::Object, np(Det::None, "bread")),
    ];

    // Command: "Eat the bread."
    let mut command = bare(ClauseType::Command, "eat");
    command.args = vec![(Function::Object, np(Det::The, "bread"))];

    // Exclamation: "It is good!"
    let mut exclamation = bare(ClauseType::Exclamation, "be");
    exclamation.args = vec![
        (Function::Subject, pronoun(Person::Third, Case::Subject)),
        (Function::Complement, Arg::Adj("good")),
    ];

    for clause in [statement, yes_no, wh, command, exclamation] {
        assert_eq!(clause.check(), Ok(()), "{:?}", clause.kind);
    }
}
