//! Tests of the joined and embedded constructions (packet 4L8): lists, subordinate clauses, the three
//! kinds of if, reported speech, and wanting.

use super::*;
use crate::english::compose::Style;
use crate::mcl::{Ent, Message};

/// The sex of the people of these tests: odd ids are men, even ids women.
fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

/// The text of a message, with the speech contractions on or off.
fn say_in(text: &str, style: Style) -> Result<String, Gap> {
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    say(&m, &who, style)
}

/// The message says `want`, written with contractions when `want` has one (as the table's rows are).
fn check(text: &str, want: &str) {
    let style = Style { contract: want.contains('\'') };
    match say_in(text, style) {
        Ok(got) => assert_eq!(got, want, "{text}"),
        Err(g) => panic!("{want}: {g:?}"),
    }
}

const H: &str = "sp:speaker ad:addressee c:Sure s:None";

#[test]
fn and_or_and_lists() {
    // Two clauses: "and" with no comma, since the first clause is short.
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op And n1 n2 | n1 Ev Feel agent:n3 quality:n4 t:now a:state | n2 Ev Need agent:n3 theme:n5 t:now a:state | n3 En speaker | n4 En D Rest | n5 En D Bed"
        ),
        "I am tired and I need a bed.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Or n1 n2 | n1 Ev Have agent:n3 theme:n4 t:now a:state | n2 Ev Have agent:n3 theme:n5 t:now a:state | n3 En speaker | n4 En D Bread | n5 En D Flour"
        ),
        "I have bread or I have flour.",
    );
    // Three clauses: a comma between each, and a comma before the final "and".
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op And n1 n2 n3 | n1 Ev Have agent:n4 theme:n5 t:now a:state | n2 Ev Have agent:n4 theme:n6 t:now a:state | n3 Ev Have agent:n4 theme:n7 t:now a:state | n4 En speaker | n5 En D Bread | n6 En D Flour | n7 En D Axe"
        ),
        "I have bread, I have flour, and I have an axe.",
    );
    // Four clauses with "or".
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Or n1 n2 n3 n8 | n1 Ev Have agent:n4 theme:n5 t:now a:state | n2 Ev Have agent:n4 theme:n6 t:now a:state | n3 Ev Have agent:n4 theme:n7 t:now a:state | n8 Ev Have agent:n4 theme:n9 t:now a:state | n4 En speaker | n5 En D Bread | n6 En D Flour | n7 En D Axe | n9 En D Key"
        ),
        "I have bread, I have flour, I have an axe, or I have a key.",
    );
    // A negation over a list is not written.
    let m = Message::parse(&format!(
        "mcl1 Assert {H} | n0 Op Not n1 | n1 Op Or n2 n3 | n2 Ev Have agent:n4 theme:n5 t:now a:state | n3 Ev Have agent:n4 theme:n6 t:now a:state | n4 En speaker | n5 En D Bread | n6 En D Flour"
    ))
    .unwrap();
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    assert!(say(&m, &who, Style { contract: true }).is_err());
}

#[test]
fn because_and_time_clauses() {
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Because n1 n2 | n1 Ev Feel agent:n3 quality:n4 t:now a:state | n2 Ev Eat agent:n3 theme:n5 t:past | n3 En speaker | n4 En D Rest | n5 En D Bread"
        ),
        "I am tired because I ate bread.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op SoThat n1 n2 | n1 Ev Come agent:n3 t:now | n2 Ev Eat agent:n3 theme:n4 m:can t:now | n3 En speaker | n4 En D Bread"
        ),
        "I come so that I can eat bread.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Before n1 n2 | n1 Ev Eat agent:n3 theme:n4 t:now | n2 Ev Go agent:n3 t:now | n3 En speaker | n4 En D Bread"
        ),
        "I eat bread before I go.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op After n1 n2 | n1 Ev Go agent:n3 t:now | n2 Ev Eat agent:n3 theme:n4 t:now | n3 En speaker | n4 En D Bread"
        ),
        "I go after I eat bread.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op While n1 n2 | n1 Ev Eat agent:n3 theme:n4 t:now | n2 Ev Stay agent:n3 t:now | n3 En speaker | n4 En D Bread"
        ),
        "I eat bread while I stay.",
    );
    // A negation over a because negates the main clause: the bread is not ready, and the cause stands.
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Not n1 | n1 Op Because n2 n3 | n2 Ev Be theme:n4 quality:n5 t:now a:state | n3 Ev Feel agent:n6 quality:n7 t:now a:state | n4 En D Bread given | n5 En D Ready | n6 En D Baker given | n7 En D Rest"
        ),
        "The bread is not ready because the baker is tired.",
    );
}

#[test]
fn three_kinds_of_if() {
    // The three kinds, with "you come" for the condition: the legend has no event for rain, so the
    // condition of the packet's sentences ("If it rains") is written with a verb it has.
    // The unlikely if takes "were" for "be" with every subject.
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op If.unlikely n1 n2 | n1 Ev Be theme:n3 quality:n4 t:now a:state | n2 Ev Stay agent:n5 t:fut | n3 En T1 | n4 En D Ready | n5 En speaker"
        ),
        "If it were ready, I would stay.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op If.unlikely n1 n2 | n1 Ev Be theme:n3 quality:n4 t:now a:state | n2 Ev Stay agent:n5 t:fut | n3 En speaker | n4 En D Ready | n5 En speaker"
        ),
        "If I were ready, I would stay.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op If.open n1 n2 | n1 Ev Come agent:n3 t:now | n2 Ev Stay agent:n4 t:fut | n3 En addressee | n4 En speaker"
        ),
        "If you come, I will stay.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op If.unlikely n1 n2 | n1 Ev Come agent:n3 t:past | n2 Ev Stay agent:n4 t:fut | n3 En addressee | n4 En speaker"
        ),
        "If you came, I would stay.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op If.counter n1 n2 | n1 Ev Come agent:n3 t:past | n2 Ev Stay agent:n4 t:past | n3 En addressee | n4 En speaker"
        ),
        "If you had come, I would have stayed.",
    );
    // The tense of the if clause and the main clause comes from the kind, not from the nodes.
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op If.unlikely n1 n2 | n1 Ev Come agent:n3 t:now | n2 Ev Stay agent:n4 t:now | n3 En addressee | n4 En speaker"
        ),
        "If you came, I would stay.",
    );
}

#[test]
fn reported_speech_and_backshift() {
    // Says, present: the reported clause keeps its tense.
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready"
        ),
        "She says that the shop is ready.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Knows n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready"
        ),
        "She knows that the shop is ready.",
    );
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Believes n1 n2 | n1 En speaker | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Bread given | n4 En D Ready"
        ),
        "I believe that the bread is ready.",
    );
    // Report, past: the reporting verb is past and the reported present goes back to the past.
    let report = "mcl1 Report sp:speaker ad:addressee c:Heard s:Told(P2)";
    check(
        &format!(
            "{report} | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Shop given | n4 En D Ready"
        ),
        "She said that the shop was ready.",
    );
    check(
        &format!("{report} | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Feel agent:n1 quality:n3 t:now a:state | n3 En D Rest"),
        "She said that she was tired.",
    );
    // A future goes back to "would".
    check(
        &format!(
            "{report} | n0 Op Says n1 n2 | n1 En P2 | n2 Ev Be theme:n3 quality:n4 t:fut a:state | n3 En D Shop given | n4 En D Ready"
        ),
        "She said that the shop would be ready.",
    );
    // A holder who is a record of unknown sex is "they", never "it" (a holder is a person).
    check(
        &format!(
            "{report} | n0 Op Says n1 n2 | n1 En #2 | n2 Ev Aid agent:n3 recipient:n4 t:fut m:can | n3 En addressee | n4 En speaker"
        ),
        "They said that you could help me.",
    );
    // A habit reported in the past is not written (its backshift would name one occasion).
    let habit = Message::parse(&format!(
        "{report} | n0 Op Says n1 n2 | n1 En unknown | n2 Ev Sell agent:n3 theme:n4 t:now a:hab | n3 En D Inn given | n4 En D Meal"
    ))
    .unwrap();
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
    assert!(say(&habit, &who, Style { contract: true }).is_err());
    // A negated report: the verb takes "do".
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Not n1 | n1 Op Says n2 n3 | n2 En P2 | n3 Ev Be theme:n4 quality:n5 t:now a:state | n4 En D Shop given | n5 En D Ready"
        ),
        "She doesn't say that the shop is ready.",
    );
}

#[test]
fn feel_bad_is_feel_not_be() {
    // "bad" is a quality felt: "I feel bad", not "I'm bad". A feeling state keeps "I'm hungry".
    check(
        &format!("mcl1 Assert {H} | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Bad"),
        "I feel bad.",
    );
    check(
        &format!("mcl1 Assert {H} | n0 Op And n1 n4 | n1 Ev Feel agent:n2 quality:n3 t:now a:state | n2 En speaker | n3 En D Bad | n4 Ev Feel agent:n2 quality:n5 t:now a:state | n5 En D Hunger"),
        "I feel bad and I'm hungry.",
    );
}

#[test]
fn wants_to_and_wants_you_to() {
    // The holder is the agent of the event: an infinitive with no object.
    check(
        &format!("mcl1 Assert {H} | n0 Op Wants n1 n2 | n1 En P2 | n2 Ev Go agent:n1 t:now"),
        "She wants to go.",
    );
    // Another is the agent: "you to go".
    check(
        &format!("mcl1 Assert {H} | n0 Op Wants n1 n2 | n1 En P2 | n2 Ev Go agent:n3 t:now | n3 En addressee"),
        "She wants you to go.",
    );
    // The speaker wants the addressee to help the speaker.
    check(
        &format!("mcl1 Assert {H} | n0 Op Wants n1 n2 | n1 En speaker | n2 Ev Aid agent:n3 recipient:n1 t:now | n3 En addressee"),
        "I want you to help me.",
    );
    // A report puts "wants" in the past; the infinitive does not change.
    check(
        "mcl1 Report sp:speaker ad:addressee c:Heard s:Told(P2) | n0 Op Wants n1 n2 | n1 En P2 | n2 Ev Go agent:n1 t:now",
        "She wanted to go.",
    );
    // A wanted state of a thing: the thing is the object of "want", and "to be" carries the quality.
    check(
        &format!("mcl1 Assert {H} | n0 Op Wants n1 n2 | n1 En speaker | n2 Ev Be theme:n3 quality:n4 t:now a:state | n3 En D Bread given | n4 En D Ready"),
        "I want the bread to be ready.",
    );
    // A negation of wanting: "do not want".
    check(
        &format!("mcl1 Assert {H} | n0 Op Not n1 | n1 Op Wants n2 n3 | n2 En P2 | n3 Ev Go agent:n2 t:now"),
        "She doesn't want to go.",
    );
}

/// Lines 241-270 of the baseline (group I), each with the act and the pred of every clause in the
/// order said, as `about_self` reads them. "*": the pred is not checked. `None`: the line is not read
/// by these constructions; the comment gives the reason. Written by reading the code, not run.
const ABOUT_SELF: &[(&str, Option<&[(&str, &str)]>)] = &[
    ("My name is Anna, I am a baker.", Some(&[("Assert", "Name"), ("Assert", "Be")])),
    ("My name is Pawel, I am a trader.", Some(&[("Assert", "Name"), ("Assert", "Be")])),
    ("I'm Anna and I'm a baker.", Some(&[("Assert", "Name"), ("Assert", "Be")])),
    ("I am Tomas, a carpenter from Varn.", Some(&[("Assert", "Name"), ("Assert", "Be"), ("Assert", "Come")])),
    ("Hello, I'm Mira, I'm new here.", Some(&[("Greet", "*"), ("Assert", "Name"), ("Assert", "*")])),
    ("Good morning, my name is Oren and I come from the north.", Some(&[("Greet", "*"), ("Assert", "Name"), ("Assert", "Come")])),
    ("Hi, I'm Kael. I just arrived.", Some(&[("Greet", "*"), ("Assert", "Name"), ("Assert", "*")])),
    ("My name is Ilka. I'm looking for work.", Some(&[("Assert", "Name"), ("Assert", "*")])),
    ("I'm Brann, the new smith.", Some(&[("Assert", "Name"), ("Assert", "Be")])),
    // "bake" is not a concept of the vocabulary.
    ("I am Anna, I come from Varn and I bake bread.", None),
    ("Hello! My name is Tomas. Nice to meet you.", Some(&[("Greet", "*"), ("Assert", "Name"), ("Greet", "*")])),
    ("I'm Mira, from the coast.", Some(&[("Assert", "Name"), ("Assert", "Come")])),
    // The reader reads this line only in part: "Oren" after a comma is unknown, the second clause is not read.
    ("My name is Oren, and I have only just arrived in town.", None),
    ("I'm Kael, a hunter. I'm hungry.", Some(&[("Assert", "Name"), ("Assert", "Be"), ("Assert", "Be")])),
    ("Hello, I am a trader and I sell salt.", Some(&[("Greet", "*"), ("Assert", "Be"), ("Offer", "Sell")])),
    ("I'm a baker from Varn.", Some(&[("Assert", "Be"), ("Assert", "Come")])),
    ("I'm new here and I need work.", Some(&[("Assert", "*"), ("Assert", "Need")])),
    ("I just arrived and I'm looking for a room.", Some(&[("Assert", "*"), ("Assert", "*")])),
    // "from the road" after a feeling is not a frame the reader has: not read whole.
    ("My name is Ilka, I'm tired from the road.", None),
    // "to sell" after "bread" is a construction the reader does not have: the line is not read whole.
    ("I'm Anna. I have bread to sell.", None),
    // A possessive ("Mira's brother") is not a clause this reader writes as a line.
    ("Hi, I'm Tomas, Mira's brother.", None),
    ("My name is Brann and I'm a friend of Mira.", Some(&[("Assert", "Name"), ("Assert", "*")])),
    ("I'm Oren, I'm thirty and I'm a farmer.", Some(&[("Assert", "Name"), ("Assert", "Be"), ("Assert", "Be")])),
    ("Good evening, I'm Kael, I'll stay one night.", Some(&[("Greet", "*"), ("Assert", "Name"), ("Promise", "Stay")])),
    ("Hello, I'm Mira, what's your name?", Some(&[("Greet", "*"), ("Assert", "Name"), ("AskWh(What)", "Name")])),
    // The sentence reader reads both sentences; this per-clause fallback does not read "What's yours?" whole.
    ("My name is Anna. What's yours?", None),
    // An elliptic question ("And you are?") opens with no word this reader writes.
    ("I am Tomas. And you are?", None),
    ("I'm a carpenter, my name is Brann.", Some(&[("Assert", "Be"), ("Assert", "Name")])),
    ("Pleased to meet you, I am Ilka.", Some(&[("Greet", "*"), ("Assert", "Name")])),
    ("Nice to meet you, I'm Oren.", Some(&[("Greet", "*"), ("Assert", "Name")])),
];

#[test]
fn a_line_about_oneself_is_cut_into_its_clauses() {
    let lines = |t: &str| super::joined::self_lines(t);
    assert_eq!(
        lines("I am Tomas, a carpenter from Varn."),
        Some(vec!["I am Tomas.".to_string(), "I am a carpenter.".to_string(), "I come from Varn.".to_string()])
    );
    assert_eq!(
        lines("Hello! My name is Tomas. Nice to meet you."),
        Some(vec!["Hello!".to_string(), "My name is Tomas.".to_string(), "Nice to meet you.".to_string()])
    );
    assert_eq!(lines("I am Tomas. And you are?"), None);
}

#[test]
fn lines_about_oneself_read_one_reading_per_clause() {
    let cx = crate::english::LanguageContext::everything();
    for (line, want) in ABOUT_SELF {
        let got = super::joined::about_self(line, &cx);
        let Some(want) = want else {
            assert!(got.is_none(), "{line}: read, but not expected to be");
            continue;
        };
        let got: Vec<(String, String)> = got
            .unwrap_or_else(|| panic!("{line}: no reading"))
            .iter()
            .map(|r| {
                let pred = r.utt.content.as_ref().map_or("-".to_string(), |c| format!("{:?}", c.pred));
                (format!("{:?}", r.utt.act), pred)
            })
            .collect();
        assert_eq!(got.len(), want.len(), "{line}: {got:?}");
        for ((act, pred), (wa, wp)) in got.iter().zip(want.iter()) {
            assert_eq!(act.as_str(), *wa, "{line}");
            if *wp != "*" {
                assert_eq!(pred.as_str(), *wp, "{line}");
            }
        }
    }
}
