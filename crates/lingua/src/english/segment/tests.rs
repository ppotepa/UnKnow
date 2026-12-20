use super::*;
use crate::english::compose::{compose, Style};
use crate::english::plan::{
    AdjunctKind, Arg, Clause, ClauseType, Embed, Function, Join, Modal, NounGroup, Person, Pronoun, Tense,
    VerbGroup,
};
use crate::english::token::tokenize;
use crate::mcl::Role;

fn seg(text: &str) -> Vec<Segmentation> {
    let toks = tokenize(text);
    let words: Vec<&str> = toks.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
    segment(&words)
}

/// The links and parents of a cutting, in the order of its segments.
fn shape(s: &Segmentation) -> Vec<Hung> {
    s.segments.iter().map(|g| (g.link, g.parent)).collect()
}

fn has(text: &str, want: &[Hung]) -> bool {
    seg(text).iter().any(|s| shape(s) == want)
}

#[track_caller]
fn first(text: &str) -> Segmentation {
    let mut all = seg(text);
    assert!(!all.is_empty(), "{text}: no reading");
    all.remove(0)
}

const ROOT: Hung = (Link::Root, None);

fn on0(l: Link) -> Hung {
    (l, Some(0))
}

#[test]
fn the_examples_of_the_packet() {
    let s = first("I went to the inn because I was hungry.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Subordinate("because"))]);
    assert_eq!(s.text(&s.segments[1].span), "because i was hungry");
    assert_eq!(s.text(&s.segments[0].verb), "went");

    let s = first("The man who sold me bread is kind.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Relative("who"))]);
    assert_eq!(s.text(s.segments[1].antecedent.as_ref().unwrap()), "the man");
    assert_eq!(s.text(&s.segments[0].verb), "is");
    assert_eq!(s.text(&s.segments[1].verb), "sold");
    assert_eq!(s.own(0), vec!["the", "man", "is", "kind"]);

    let s = first("Do you know where the inn is?");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Complement(Comp::Wh("where")))]);
    assert_eq!(s.segments[0].form, ClauseForm::YesNo);

    let s = first("It's cold, isn't it?");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Tag)]);
    assert_eq!(s.text(&s.segments[1].span), "is not it");

    let s = first("Never have I seen such bread.");
    assert_eq!(shape(&s), vec![ROOT]);
    assert_eq!(s.segments[0].inversion, Some(Inversion::Fronted("never")));
    assert_eq!(s.text(&s.segments[0].verb), "have i seen");
    assert_eq!(s.text(s.segments[0].subject.as_ref().unwrap()), "i");

    let s = first("If you see Mara, tell her I'm here.");
    assert_eq!(
        shape(&s),
        vec![ROOT, on0(Link::Subordinate("if")), on0(Link::Complement(Comp::Zero))]
    );
    assert_eq!(s.segments[0].form, ClauseForm::Command);
    assert_eq!(s.text(&s.segments[0].verb), "tell");
}

#[test]
fn coordinators_and_subordinators() {
    for (text, link) in [
        ("I went home and I ate.", Link::Coordinate("and")),
        ("I went home, but I was tired.", Link::Coordinate("but")),
        ("You go home or I go home.", Link::Coordinate("or")),
        ("It rained, so I stayed.", Link::Coordinate("so")),
        ("I stayed unless it rained.", Link::Subordinate("unless")),
        ("I stayed when it rained.", Link::Subordinate("when")),
        ("I ate while he slept.", Link::Subordinate("while")),
        ("I stayed although it rained.", Link::Subordinate("although")),
        ("I stayed until he came.", Link::Subordinate("until")),
        ("I ate before he came.", Link::Subordinate("before")),
        ("I ate after he came.", Link::Subordinate("after")),
        ("I have eaten since he came.", Link::Subordinate("since")),
        ("I ate so that he could eat.", Link::Subordinate("so that")),
    ] {
        assert!(has(text, &[ROOT, on0(link)]), "{text}: {:?}", seg(text).iter().map(shape).collect::<Vec<_>>());
    }
    // A noun after "since" is no clause.
    assert_eq!(shape(&first("I have been walking since dawn.")), vec![ROOT]);
    // A coordinated subject is two clauses, one subject each (decision 310).
    assert_eq!(shape(&first("The smith and the baker work here.")), vec![ROOT, on0(Link::Coordinate("and"))]);
    // A coordinated predicate shares the subject.
    let s = first("I went home and bought bread.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Coordinate("and"))]);
    assert!(s.segments[1].elided_subject);
}

#[test]
fn complements_and_relatives() {
    assert!(has("I know that he sold bread.", &[ROOT, on0(Link::Complement(Comp::That))]));
    assert!(has("I know whether he sold bread.", &[ROOT, on0(Link::Complement(Comp::Whether("whether")))]));
    assert!(has("I know what he sold.", &[ROOT, on0(Link::Complement(Comp::Wh("what")))]));
    assert!(has("I know who sold bread.", &[ROOT, on0(Link::Complement(Comp::Wh("who")))]));
    assert!(has("Tell me why he sold bread.", &[ROOT, on0(Link::Complement(Comp::Wh("why")))]));
    assert!(has("I ask how much he sold.", &[ROOT, on0(Link::Complement(Comp::Wh("how")))]));
    assert!(has("I know the man who sold bread.", &[ROOT, on0(Link::Relative("who"))]));
    assert!(has("I know the man that sold bread.", &[ROOT, on0(Link::Relative("that"))]));
    // Zero relative and zero "that".
    assert!(has("I know the bread he sold.", &[ROOT, on0(Link::Relative(""))]));
    assert!(has("I think he sold bread.", &[ROOT, on0(Link::Complement(Comp::Zero))]));
    // "that" after a noun with its own subject: relative or complement of the noun.
    let all = seg("I know the bread that he sold.");
    assert!(all.iter().any(|s| shape(s) == vec![ROOT, on0(Link::Relative("that"))]));
    assert!(all.iter().any(|s| shape(s) == vec![ROOT, on0(Link::Complement(Comp::That))]));
    // A relative clause with a subject: the main verb resumes after it.
    let s = first("The baker, who is old, sells bread.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Relative("who"))]);
    assert_eq!(s.text(&s.segments[0].verb), "sells");
    // A clause that is the subject of the next.
    let s = first("What I need is bread.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Complement(Comp::Wh("what")))]);
    assert!(s.segments[1].as_subject);
    let s = first("That he came surprised me.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Complement(Comp::That))]);
}

#[test]
fn questions_tags_and_inversions() {
    let s = first("What is your best price?");
    assert_eq!(s.segments[0].form, ClauseForm::Wh("what"));
    assert_eq!(s.segments[0].inversion, Some(Inversion::Question));
    let s = first("Where did you buy it?");
    assert_eq!(s.segments[0].form, ClauseForm::Wh("where"));
    let s = first("Who sold you the bread?");
    assert_eq!(s.segments[0].form, ClauseForm::Wh("who"));
    let s = first("How much does it cost?");
    assert_eq!(s.segments[0].form, ClauseForm::Wh("how"));
    assert!(has("You like bread, don't you?", &[ROOT, on0(Link::Tag)]));
    assert!(has("You haven't eaten, have you?", &[ROOT, on0(Link::Tag)]));
    assert!(has("She can swim, can't she?", &[ROOT, on0(Link::Tag)]));
    let s = first("Had I known, I would have come.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Subordinate("if"))]);
    assert_eq!(s.segments[1].inversion, Some(Inversion::Conditional));
    let s = first("Not only am I hungry, but I'm also tired.");
    assert_eq!(shape(&s), vec![ROOT, on0(Link::Coordinate("but"))]);
    assert_eq!(s.segments[0].inversion, Some(Inversion::Fronted("not only")));
    assert_eq!(first("Rarely do we eat meat.").segments[0].inversion, Some(Inversion::Fronted("rarely")));
}

#[test]
fn ambiguous_splits_give_alternatives() {
    // "and" joins the main clause or the "because" clause.
    let all = seg("I left because it rained and we went home.");
    let shapes: Vec<_> = all.iter().map(shape).collect();
    let because = Link::Subordinate("because");
    let and = Link::Coordinate("and");
    assert!(shapes.contains(&vec![ROOT, on0(because), (and, Some(0))]), "{shapes:?}");
    assert!(shapes.contains(&vec![ROOT, on0(because), (and, Some(1))]), "{shapes:?}");
    // "if" after a verb of asking.
    let shapes: Vec<_> = seg("I asked if he came.").iter().map(shape).collect();
    assert_eq!(shapes[0], vec![ROOT, on0(Link::Complement(Comp::Whether("if")))]);
    // Two nestings of "until" under "if".
    assert_eq!(seg("Would it be all right if I waited here until the rain stops?").len(), 2);
}

#[test]
fn nothing_is_made_up() {
    assert!(seg("Good morning!").is_empty());
    assert!(seg("Bread and flour.").is_empty());
    assert!(seg("").is_empty());
}

/// The grammar lines of the corpus (the sets grammarB2 and grammarC1 of the baseline), each with
/// the cutting it should have: links and parents in the order of the segments.
fn corpus_expectations() -> Vec<(&'static str, Vec<Hung>)> {
    use Comp::*;
    let that = Link::Complement(That);
    let r = ROOT;
    vec![
        ("I have been walking since dawn.", vec![r]),
        ("I was told that the inn serves hot meals.", vec![r, on0(that)]),
        ("If I had more money, I would rent a room.", vec![r, on0(Link::Subordinate("if"))]),
        ("If it rains tomorrow, I will stay here.", vec![r, on0(Link::Subordinate("if"))]),
        (
            "The man who sold me this bread said you could help me.",
            vec![r, on0(Link::Relative("who")), on0(Link::Complement(Zero))],
        ),
        ("I wonder whether the shop is still open.", vec![r, on0(Link::Complement(Whether("whether")))]),
        ("Do you know if the smith is working today?", vec![r, on0(Link::Complement(Whether("if")))]),
        ("I should have come earlier.", vec![r]),
        ("The bridge was built last year, wasn't it?", vec![r, on0(Link::Tag)]),
        ("I am going to look for a job tomorrow.", vec![r]),
        ("She told me that you were looking for a helper.", vec![r, on0(that)]),
        ("I haven't eaten anything since yesterday.", vec![r]),
        (
            "I was wondering if you could possibly spare some bread.",
            vec![r, on0(Link::Complement(Whether("if")))],
        ),
        ("Had I known the prices, I would have brought more coins.", vec![r, on0(Link::Subordinate("if"))]),
        ("To be honest, I'm not quite sure what I'm looking for.", vec![r, on0(Link::Complement(Wh("what")))]),
        ("As far as I can tell, nobody here trusts strangers.", vec![r, on0(Link::Subordinate("as far as"))]),
        ("I'd rather not talk about it, if you don't mind.", vec![r, on0(Link::Subordinate("if"))]),
        ("It goes without saying that I'll pay you back.", vec![r, on0(that)]),
        ("Not only am I hungry, but I'm also exhausted.", vec![r, on0(Link::Coordinate("but"))]),
        ("What I really need is a warm bed and a decent meal.", vec![r, on0(Link::Complement(Wh("what")))]),
        ("I can't help thinking that I've made a mistake coming here.", vec![r, on0(that)]),
        (
            "Would it be all right if I waited here until the rain stops?",
            vec![r, on0(Link::Subordinate("if")), (Link::Subordinate("until"), Some(1))],
        ),
        ("I gather you've been running this place for quite a while.", vec![r, on0(Link::Complement(Zero))]),
        ("Let's cut to the chase: what's your best price?", vec![r, on0(Link::Juxtaposed)]),
    ]
}

#[test]
fn the_grammar_lines_of_the_corpus_are_segmented() {
    let file = include_str!("../../../../../docs/chat-english-baseline.tsv");
    let lines: Vec<&str> = file
        .lines()
        .filter(|l| l.starts_with("grammarB2") || l.starts_with("grammarC1"))
        .filter_map(|l| l.split('\t').nth(1))
        .collect();
    let expected = corpus_expectations();
    let (mut done, mut failing, mut alternatives) = (0usize, Vec::new(), 0usize);
    for line in &lines {
        let Some((_, want)) = expected.iter().find(|(l, _)| l == line) else {
            failing.push(format!("{line}: no expectation written"));
            continue;
        };
        let all = seg(line);
        alternatives += all.len();
        if all.iter().any(|s| shape(s) == *want) {
            done += 1;
        } else {
            failing.push(format!("{line}: got {:?}", all.iter().map(shape).collect::<Vec<_>>()));
        }
    }
    println!("grammar lines of the corpus segmented: {done} of {} ({alternatives} readings in all)", lines.len());
    for f in &failing {
        println!("  FAILS {f}");
    }
    assert_eq!(lines.len(), 24);
    assert!(failing.is_empty(), "{failing:?}");
}

#[test]
fn the_table_of_expectations_and_the_grammar_lines_of_the_corpus_are_the_same_set() {
    let file = include_str!("../../../../../docs/chat-english-baseline.tsv");
    let lines: Vec<&str> =
        file.lines().filter(|l| l.starts_with("grammarB2") || l.starts_with("grammarC1")).filter_map(|l| l.split('\t').nth(1)).collect();
    let expected = corpus_expectations();
    let missing: Vec<&str> = lines.iter().copied().filter(|l| !expected.iter().any(|(e, _)| e == l)).collect();
    let stale: Vec<&str> = expected.iter().map(|(e, _)| *e).filter(|e| !lines.contains(e)).collect();
    assert!(missing.is_empty() && stale.is_empty(), "no expectation written for {missing:?}; expectation of no corpus line {stale:?}");
    assert_eq!((lines.len(), expected.len()), (24, 24), "the corpus and its table are recounted");
}

// -----------------------------------------------------------------------------------------
// Every clause combination the composer makes (packets 4L5 and 4L8).

fn pron(person: Person, number: Number) -> NounGroup {
    NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(Pronoun { person, number, case: Case::Subject, sex: None }),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    }
}

fn noun(lemma: &'static str, det: Det) -> NounGroup {
    NounGroup {
        det,
        adjectives: Vec::new(),
        head: NounHead::Noun(lemma),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    }
}

fn subjects() -> Vec<NounGroup> {
    vec![
        pron(Person::First, Number::Singular),
        pron(Person::Second, Number::Singular),
        pron(Person::Third, Number::Plural),
        noun("smith", Det::The),
        noun("baker", Det::A),
    ]
}

fn vg(lemma: &'static str, tense: Tense, perfect: bool, progressive: bool, modal: Option<Modal>, negative: bool) -> VerbGroup {
    VerbGroup { lemma, tense, perfect, progressive, passive: false, modal, negative }
}

/// The verb groups tried for each lemma.
fn groups(lemma: &'static str) -> Vec<VerbGroup> {
    vec![
        vg(lemma, Tense::Present, false, false, None, false),
        vg(lemma, Tense::Past, false, false, None, false),
        vg(lemma, Tense::Future, false, false, None, false),
        vg(lemma, Tense::Present, true, false, None, false),
        vg(lemma, Tense::Present, false, true, None, false),
        vg(lemma, Tense::Present, false, false, Some(Modal::Can), false),
        vg(lemma, Tense::Present, false, false, Some(Modal::Should), true),
        vg(lemma, Tense::Past, false, false, None, true),
    ]
}

fn placeholder() -> Arg {
    Arg::Noun(noun("?", Det::None))
}

/// A clause of a kind: its subject, verb group and a mass noun as its object.
fn clause(kind: ClauseType, subject: &NounGroup, verb: &VerbGroup, object: &'static str) -> Clause {
    let mut args = Vec::new();
    let command = kind == ClauseType::Command;
    if !command {
        args.push((Function::Subject, Arg::Noun(subject.clone())));
    }
    args.push((Function::Object, Arg::Noun(noun(object, Det::None))));
    let mut c = Clause { kind: kind.clone(), verb: verb.clone(), args, adjuncts: Vec::new(), joined: Vec::new() };
    if let ClauseType::Wh(role) = &kind {
        // The asked place: the object, or an adjunct.
        match role {
            Role::Theme | Role::Amount => c.args.last_mut().unwrap().1 = placeholder(),
            Role::Agent => c.args[0].1 = placeholder(),
            _ => c.adjuncts.push((AdjunctKind::Place, placeholder())),
        }
    }
    c
}

type Expect = (&'static str, Link, Option<&'static str>);

fn wh_word(role: &Role) -> &'static str {
    match role {
        Role::Beneficiary | Role::Side | Role::Agent | Role::Patient | Role::Recipient => "who",
        Role::Theme | Role::Topic => "what",
        Role::Source | Role::Goal | Role::Place => "where",
        Role::Time | Role::Until => "when",
        Role::Cause | Role::Purpose => "why",
        Role::Amount | Role::Instrument | Role::Quality => "how",
    }
}

/// What the plan says its segments are: the verb lemma of each clause, its link, and the lemma
/// of the clause it hangs on.
fn expected(c: &Clause, link: Link, parent: Option<&'static str>, out: &mut Vec<Expect>) {
    out.push((c.verb.lemma, link, parent));
    for (join, next) in &c.joined {
        let l = match join {
            Join::And => Link::Coordinate("and"),
            Join::But => Link::Coordinate("but"),
            Join::Or => Link::Coordinate("or"),
            Join::So => Link::Coordinate("so"),
            Join::Sub(w) => Link::Subordinate(w),
        };
        expected(next, l, Some(c.verb.lemma), out);
    }
    for (_, a) in &c.args {
        if let Arg::Clause(inner, e) = a {
            let l = match e {
                Embed::That => Link::Complement(Comp::That),
                Embed::Whether => Link::Complement(Comp::Whether("whether")),
                Embed::Wh(role) => Link::Complement(Comp::Wh(wh_word(role))),
                _ => unreachable!("not written by the composer"),
            };
            expected(inner, l, Some(c.verb.lemma), out);
        }
    }
}

fn lemmas_of(s: &Segment) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = s.readings.iter().map(|r| r.group.lemma).collect();
    v.dedup();
    v
}

fn explains(s: &Segmentation, want: &[Expect]) -> bool {
    if s.segments.len() != want.len() {
        return false;
    }
    want.iter().all(|(lemma, link, parent)| {
        s.segments.iter().any(|g| {
            g.link == *link
                && lemmas_of(g).contains(lemma)
                && match (g.parent, parent) {
                    (None, None) => true,
                    (Some(p), Some(pl)) => lemmas_of(&s.segments[p]).contains(pl),
                    _ => false,
                }
        })
    })
}

/// Composes the plan and segments the text back; counts, and records a failure.
fn round_trip(plan: &Clause, want: &[Expect], fails: &mut Vec<String>, total: &mut usize, ambiguous: &mut usize) {
    for contract in [false, true] {
        let Ok(text) = compose(plan, Style { contract }) else {
            continue;
        };
        *total += 1;
        let all = seg(&text);
        if all.len() > 1 {
            *ambiguous += 1;
        }
        if !all.iter().any(|s| explains(s, want)) {
            fails.push(format!("{text} wants {want:?}; got {:?}", all.iter().map(shape).collect::<Vec<_>>()));
        }
    }
}

const SUBORDINATORS_OF_THE_COMPOSER: [&str; 11] = [
    "because", "unless", "when", "while", "although", "until", "before", "after", "since", "so that", "if",
];

#[test]
fn composer_joins_segment_back() {
    let heads = [
        ClauseType::Statement,
        ClauseType::YesNo,
        ClauseType::Wh(Role::Theme),
        ClauseType::Wh(Role::Time),
        ClauseType::Command,
    ];
    let (mut total, mut ambiguous, mut fails) = (0usize, 0usize, Vec::new());
    let joins: Vec<Join> = vec![Join::And, Join::But, Join::Or, Join::So]
        .into_iter()
        .chain(SUBORDINATORS_OF_THE_COMPOSER.iter().map(|w| Join::Sub(w)))
        .collect();
    let subs = subjects();
    let (hv, sv) = (groups("buy"), groups("sell"));
    for join in &joins {
        let coordinator = !matches!(join, Join::Sub(_));
        let seconds: Vec<ClauseType> = if coordinator {
            vec![ClauseType::Statement, ClauseType::YesNo, ClauseType::Command]
        } else {
            vec![ClauseType::Statement]
        };
        for head in &heads {
            for second in &seconds {
                // A command or a question after a subordinator is not English; after "so" a
                // question is not either.
                for (i, hg) in hv.iter().enumerate() {
                    for j in [i, (i + 3) % 8] {
                        let sg = &sv[j];
                        let a = &subs[(i + j) % subs.len()];
                        let b = &subs[(i * 3 + j + 1) % subs.len()];
                        let mut plan = clause(head.clone(), a, hg, "bread");
                        let next = clause(second.clone(), b, sg, "flour");
                        plan.joined.push((join.clone(), next));
                        let mut want = Vec::new();
                        expected(&plan, Link::Root, None, &mut want);
                        round_trip(&plan, &want, &mut fails, &mut total, &mut ambiguous);
                    }
                }
            }
        }
    }
    println!("joined clauses of the composer: {} of {total} segment back ({ambiguous} with more than one cutting)", total - fails.len());
    for f in fails.iter().take(25) {
        println!("  FAILS {f}");
    }
    assert!(fails.is_empty(), "{} failures", fails.len());
}

#[test]
fn composer_three_clauses_segment_back() {
    let subs = subjects();
    let (hv, sv, tv) = (groups("buy"), groups("sell"), groups("eat"));
    let words: Vec<Join> = vec![Join::And, Join::But, Join::Or, Join::So]
        .into_iter()
        .chain(["because", "while", "when", "before", "unless"].iter().map(|w| Join::Sub(w)))
        .collect();
    let (mut total, mut ambiguous, mut fails) = (0usize, 0usize, Vec::new());
    for j1 in &words {
        for j2 in &words {
            for k in 0..6 {
                let mut plan = clause(ClauseType::Statement, &subs[k % 5], &hv[k], "bread");
                let second = clause(ClauseType::Statement, &subs[(k + 1) % 5], &sv[(k + 2) % 8], "flour");
                let third = clause(ClauseType::Statement, &subs[(k + 2) % 5], &tv[(k + 5) % 8], "meat");
                plan.joined.push((j1.clone(), second));
                plan.joined.push((j2.clone(), third));
                let mut want = Vec::new();
                expected(&plan, Link::Root, None, &mut want);
                round_trip(&plan, &want, &mut fails, &mut total, &mut ambiguous);
            }
        }
    }
    println!("three-clause lines of the composer: {} of {total} segment back ({ambiguous} with more than one cutting)", total - fails.len());
    for f in fails.iter().take(25) {
        println!("  FAILS {f}");
    }
    assert!(fails.is_empty(), "{} failures", fails.len());
}

#[test]
fn composer_embeddings_segment_back() {
    let subs = subjects();
    let (mut total, mut ambiguous, mut fails) = (0usize, 0usize, Vec::new());
    let heads = [ClauseType::Statement, ClauseType::YesNo, ClauseType::Command];
    let mut cases: Vec<(&'static str, Embed, ClauseType)> = Vec::new();
    for v in ["know", "say", "think", "believe"] {
        cases.push((v, Embed::That, ClauseType::Statement));
    }
    for v in ["know", "ask", "wonder"] {
        cases.push((v, Embed::Whether, ClauseType::Statement));
        cases.push((v, Embed::Whether, ClauseType::YesNo));
        for role in [Role::Agent, Role::Theme, Role::Place, Role::Time, Role::Cause, Role::Amount, Role::Instrument] {
            cases.push((v, Embed::Wh(role), ClauseType::Wh(role)));
        }
    }
    let inner_verbs = groups("buy");
    for (verb, embed, inner_kind) in &cases {
        for head in &heads {
            for (i, ig) in inner_verbs.iter().enumerate() {
                for h in [i, (i + 5) % 8] {
                    let hg = &groups(verb)[h];
                    let inner = clause(inner_kind.clone(), &subs[(i + 1) % 5], ig, "bread");
                    let mut outer = clause(head.clone(), &subs[(h + i) % 5], hg, "bread");
                    // The embedded clause takes the place of the object.
                    for (f, a) in outer.args.iter_mut() {
                        if *f == Function::Object {
                            *a = Arg::Clause(Box::new(inner.clone()), embed.clone());
                        }
                    }
                    let mut want = Vec::new();
                    expected(&outer, Link::Root, None, &mut want);
                    round_trip(&outer, &want, &mut fails, &mut total, &mut ambiguous);
                }
            }
        }
    }
    println!("embedded clauses of the composer: {} of {total} segment back ({ambiguous} with more than one cutting)", total - fails.len());
    for f in fails.iter().take(25) {
        println!("  FAILS {f}");
    }
    assert!(fails.is_empty(), "{} failures", fails.len());
}

/// The fronted condition of 4L8, written as words: "If it comes, I will stay."
#[test]
fn composer_fronted_conditions_segment_back() {
    let subs = subjects();
    let (mut total, mut fails) = (0usize, Vec::new());
    let (cv, mv) = (groups("buy"), groups("sell"));
    for (i, cg) in cv.iter().enumerate() {
        for (j, mg) in mv.iter().enumerate() {
            for kind in [ClauseType::Statement, ClauseType::YesNo, ClauseType::Command] {
                let cond = clause(ClauseType::Statement, &subs[(i + j) % 5], cg, "bread");
                let main = clause(kind, &subs[(i * 2 + j) % 5], mg, "flour");
                for contract in [false, true] {
                    let style = Style { contract };
                    let (Ok(a), Ok(b)) = (compose(&cond, style), compose(&main, style)) else {
                        continue;
                    };
                    let a = a.trim_end_matches('.');
                    let mut a_chars = a.chars();
                    let a = match a_chars.next() {
                        Some(f) if a != "I" && !a.starts_with("I ") && !a.starts_with("I'") => {
                            f.to_lowercase().chain(a_chars).collect::<String>()
                        }
                        _ => a.to_string(),
                    };
                    let text = format!("If {a}, {b}");
                    total += 1;
                    let want = [("sell", Link::Root, None), ("buy", Link::Subordinate("if"), Some("sell"))];
                    if !seg(&text).iter().any(|s| explains(s, &want)) {
                        fails.push(format!("{text}: got {:?}", seg(&text).iter().map(shape).collect::<Vec<_>>()));
                    }
                }
            }
        }
    }
    println!("fronted conditions of the composer: {} of {total} segment back", total - fails.len());
    for f in fails.iter().take(25) {
        println!("  FAILS {f}");
    }
    assert!(fails.is_empty(), "{} failures", fails.len());
}
