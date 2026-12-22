//! Tests of the English clause plan and of the echo language (packet 4L2).

use super::plan::{
    Arg, Case, Clause, ClauseType, Det, Embed, EchoLanguage, Function, Number, NounGroup,
    NounHead, Person, Pronoun, Tense, VerbGroup,
};
use crate::mcl::{Context, Manner, Message, Register, Role};
use crate::plan::Language;

const EXAMPLES: &str = include_str!("../../../../docs/mcl-examples.txt");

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
        and: None,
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
        and: None,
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
    // Two separate subject arguments (not joined by "and"; a coordinated subject is one argument).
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

/// A subject group with a second head joined to it by "and".
fn joined(first: Arg, second: Arg) -> Arg {
    let (Arg::Noun(mut a), Arg::Noun(b)) = (first, second) else { panic!("two noun groups") };
    a.and = Some(Box::new(b));
    Arg::Noun(a)
}

#[test]
fn a_subject_of_two_heads_joined_by_and_checks_but_two_separate_subjects_do_not() {
    let sleep = |args: Vec<(Function, Arg)>| {
        let mut c = bare(ClauseType::Statement, "sleep");
        c.args = args;
        c
    };
    let smith = || np(Det::None, "smith");
    let baker = || np(Det::None, "baker");
    // One subject whose head is joined to a second: accepted.
    let coordinated = sleep(vec![(Function::Subject, joined(smith(), baker()))]);
    assert_eq!(coordinated.check(), Ok(()));
    assert!(matches!(&coordinated.args[0].1, Arg::Noun(n) if n.and.is_some()), "the second head is in the plan");
    // Two subject arguments with no joining: still refused.
    assert_eq!(sleep(vec![(Function::Subject, smith()), (Function::Subject, baker())]).check(), Err("two subjects"));
    // Three heads in a chain are accepted, a fourth is refused: three heads at most.
    let three = joined(smith(), joined(baker(), np(Det::None, "miller")));
    assert!(sleep(vec![(Function::Subject, three)]).check().is_ok());
    let four = joined(smith(), joined(baker(), joined(np(Det::None, "miller"), np(Det::None, "cook"))));
    assert_eq!(sleep(vec![(Function::Subject, four)]).check(), Err("a noun group joins three heads at most"));
    // The asked argument is never one head of a pair.
    let asked = joined(smith(), np(Det::None, "?"));
    assert_eq!(sleep(vec![(Function::Subject, asked)]).check(), Err("the asked argument cannot be joined with \"and\""));
}

#[test]
fn a_clause_in_the_second_head_counts_toward_the_depth() {
    // A relative clause inside the second head is checked like one inside the first.
    let mut relative = bare(ClauseType::Statement, "rain");
    relative.args = vec![(Function::Subject, joined(np(Det::None, "smith"), np(Det::None, "baker")))];
    let Arg::Noun(mut inner) = np(Det::The, "miller") else { unreachable!() };
    inner.relative = Some(Box::new(relative));
    let mut outer = bare(ClauseType::Statement, "sleep");
    outer.args = vec![(Function::Subject, joined(np(Det::None, "smith"), Arg::Noun(inner)))];
    assert_eq!(outer.check(), Ok(()));
    let mut too_deep = outer;
    for _ in 0..5 {
        let mut wrap = bare(ClauseType::Statement, "know");
        wrap.args = vec![(Function::Complement, Arg::Clause(Box::new(too_deep), Embed::That))];
        too_deep = wrap;
    }
    assert_eq!(too_deep.check(), Err("clauses nest deeper than six"));
}

// ---- R5.1 S1.6: invalid double subjects against valid coordinated subjects (decision 310, writing side) ----

#[test]
fn an_adjective_or_a_clock_hour_is_refused_as_a_subject_before_generation() {
    let with_subject = |subject: Arg| {
        let mut c = bare(ClauseType::Statement, "sleep");
        c.args = vec![(Function::Subject, subject)];
        c
    };
    assert_eq!(with_subject(Arg::Adj("good")).check(), Err("an adjective or a clock hour is not a subject"));
    assert_eq!(with_subject(Arg::ClockHour { hour: 6, until: false }).check(), Err("an adjective or a clock hour is not a subject"));
    // The valid control: a noun group in the same place checks.
    assert_eq!(with_subject(np(Det::None, "smith")).check(), Ok(()));
    // Order refuses the same plan with a reason of its own, so the two agree that it is unsupported.
    assert!(super::order::clause_words(&with_subject(Arg::Adj("good"))).is_err());
}

#[test]
fn the_double_subject_is_refused_in_a_joined_clause_too_and_the_coordinated_one_is_not() {
    let sleeper = |args: Vec<(Function, Arg)>| {
        let mut c = bare(ClauseType::Statement, "sleep");
        c.args = args;
        c
    };
    let smith = || np(Det::None, "smith");
    let baker = || np(Det::None, "baker");
    let double = sleeper(vec![(Function::Subject, smith()), (Function::Subject, baker())]);
    let coordinated = sleeper(vec![(Function::Subject, joined(smith(), baker()))]);
    // A double subject in a clause joined after a good one is found, not passed over.
    let mut outer = sleeper(vec![(Function::Subject, pronoun(Person::First, Case::Subject))]);
    outer.joined = vec![(super::plan::Join::And, double)];
    assert_eq!(outer.check(), Err("two subjects"));
    // The coordinated subject in the same place is two clauses' worth of people in one subject: valid.
    outer.joined = vec![(super::plan::Join::And, coordinated)];
    assert_eq!(outer.check(), Ok(()));
    assert!(matches!(&outer.joined[0].1.args[0].1, Arg::Noun(n) if n.and.is_some()), "the coordinated head is in the plan");
}
