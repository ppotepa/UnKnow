//! The forms of a name (card H6): each line that says who the speaker is reads as the same
//! assertion, the speaker's name, as "My name is X" does. The reader is the English analysis
//! (`english::analyze`), so the test reads through `Engine`, as `english::tests::best` does.

use crate::english::{Act, Arg, Concept, Content, Engine, LanguageContext, LanguageEngine, Reading};

/// The first reading of a line, as the table tests read it.
fn best(text: &str) -> Option<Reading> {
    Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next()
}

/// "My name is X" as the reader means it: a name with the speaker as owner.
fn name_of_speaker(name: &str) -> Content {
    let mut c = Content::new(Concept::Name);
    c.owner = Arg::Speaker;
    c.thing = Arg::Name(name.to_string());
    c
}

/// Each line, the name it gives the speaker (`Some`) or no reading at all (`None`). The lead-in
/// "Let me introduce myself" and its kin read as nothing alone (docs/lingua.md 22.20).
const CASES: &[(&str, Option<&str>)] = &[
    ("My name is Anna.", Some("Anna")),
    ("I am Anna.", Some("Anna")),
    ("I'm called Anna.", Some("Anna")),
    ("Call me Tomas.", Some("Tomas")),
    ("You can call me Tom.", Some("Tom")),
    ("People call me Tomas.", Some("Tomas")),
    ("Everyone calls me Ilka.", Some("Ilka")),
    ("They call me Red.", Some("Red")),
    ("The name is Ilka.", Some("Ilka")),
    ("Name's Ilka.", Some("Ilka")),
    ("My name's Brann.", Some("Brann")),
    ("Anna is my name.", Some("Anna")),
    ("My first name is Oren.", Some("Oren")),
    ("My full name is Oren Vale.", Some("Oren Vale")),
    ("This is Mira speaking.", Some("Mira")),
    ("It's me, Mira.", Some("Mira")),
    ("Let me introduce myself.", None),
    ("Allow me to introduce myself.", None),
    ("I should introduce myself.", None),
    ("Let me introduce myself: I'm Mira.", Some("Mira")),
    ("Allow me to introduce myself. I am Mira.", Some("Mira")),
    ("I should introduce myself. My name is Kael.", Some("Kael")),
];

#[test]
fn name_forms_read_as_my_name_is() {
    let mut bad = Vec::new();
    for &(text, name) in CASES {
        let got = best(text);
        match (name, got) {
            (Some(name), Some(r)) if r.utt.act == Act::Assert && r.utt.content == Some(name_of_speaker(name)) => {}
            // the lead-in is courtesy and tells nothing
            (None, Some(r)) if r.utt.act == Act::Greet && r.utt.content.is_none() => {}
            (want, got) => bad.push(format!(
                "{text:?}\n   got  {:?}\n   want {:?}",
                got.map(|r| (r.utt.act, r.utt.content)),
                want.map(|n| (Act::Assert, name_of_speaker(n))),
            )),
        }
    }
    assert!(bad.is_empty(), "{} of {} name forms differ:\n{}", bad.len(), CASES.len(), bad.join("\n"));
}

#[test]
fn the_lead_in_tells_nothing_and_its_clause_reads_the_name() {
    // Alone, the opening is no fact; before a name clause, the clause's reading comes first.
    assert!(best("Let me introduce myself.").is_some_and(|r| r.utt.act == Act::Greet && r.utt.content.is_none()));
    let r = best("Allow me to introduce myself. I am Mira.").expect("the name clause");
    assert_eq!(r.utt.content, Some(name_of_speaker("Mira")));
}

#[test]
fn where_from_asks_where_one_comes_from() {
    for (text, who) in [("Where are you from?", Arg::Addressee), ("Where am I from?", Arg::Speaker), ("Where do you come from?", Arg::Addressee)] {
        let r = best(text).unwrap_or_else(|| panic!("{text}: no reading"));
        assert!(matches!(r.utt.act, Act::AskWh(_)), "{text}");
        let c = r.utt.content.clone().unwrap_or_else(|| panic!("{text}: no content"));
        // the place the person is from is what is asked (`mem-where-from`, `mem-where-come` of self-1.ron)
        assert_eq!((c.pred, c.agent), (Concept::Come, who), "{text}");
        let m = crate::english::speech::heard(&r).0;
        let asked = |role: crate::mcl::Role| matches!(&m.nodes[0], crate::mcl::Node::Ev { roles, .. } if roles.iter().any(|(r, id)| *r == role && matches!(m.nodes[usize::from(id.0)], crate::mcl::Node::En(crate::mcl::Ent::Asked))));
        assert!(asked(crate::mcl::Role::Place), "{text}: {}", m.spell());
    }
}

#[test]
fn a_name_with_a_question_back_reads_the_name() {
    // "I'm Kael, and you?": the name the statement gives; the question back is not answered.
    for text in ["I'm Kael, and you?", "I'm Kael and you?", "I am Kael, and you?"] {
        let r = best(text).unwrap_or_else(|| panic!("{text}: no reading"));
        assert_eq!(r.utt.act, Act::Assert, "{text}");
        assert_eq!(r.utt.content, Some(name_of_speaker("Kael")), "{text}");
    }
}

#[test]
fn a_hedge_between_subject_and_verb_is_no_part_of_the_clause() {
    // "Hi, I'm Kael. I just arrived.": the second sentence is read as it is read alone, the hedge being no part of the clause.
    let cx = LanguageContext::everything();
    let a = Engine.analyze("Hi, I'm Kael. I just arrived.", &cx);
    assert_eq!(a.sentences.len(), 2, "two sentences read");
    let alone = Engine.analyze("I just arrived.", &cx);
    assert_eq!(a.sentences[1], alone.sentences[0]);
    let c = a.sentences[1].utt.content.as_ref().expect("the sentence has content");
    assert_eq!(c.agent, Arg::Speaker);
}

#[test]
fn an_introduction_that_joins_two_facts_keeps_both_in_the_order_said() {
    // Both clauses are forms of `about_me`; the line is read whole, one message for each fact with the span of its own words, so
    // the turn path keeps two moves and drops none. (Old code took only the first reading of the first form and read no fact
    // from a joined line, so no analysis carried both.)
    let line = "I work as a baker and I was born in Varn.";
    let a = Engine.analyze(line, &LanguageContext::everything());
    assert_eq!(a.sentences.len(), 2, "{a:?}");
    assert_eq!(a.seq.messages.len(), 2, "{a:?}");
    let said: Vec<&str> = a.seq.messages.iter().map(|m| &line[m.span.0..m.span.1]).collect();
    assert_eq!(said, ["I work as a baker", "I was born in Varn"]);
    let preds: Vec<Concept> = a.sentences.iter().map(|r| r.utt.content.as_ref().expect("a fact").pred).collect();
    assert_eq!(preds, [Concept::Be, Concept::Come]);
    assert!(a.seq.messages.iter().all(|m| m.clear()), "no part left unread: {a:?}");
}
