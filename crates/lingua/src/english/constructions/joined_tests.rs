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
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity };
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
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity };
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
    // A negated main clause under a because: the negation stays in the main clause.
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Not n1 | n1 Op Because n2 n3 | n2 Ev Feel agent:n4 quality:n5 t:now a:state | n3 Ev Eat agent:n4 theme:n6 t:past | n4 En speaker | n5 En D Rest | n6 En D Bread"
        ),
        "I am not tired because I ate bread.",
    );
}

#[test]
fn three_kinds_of_if() {
    // The three kinds, with "you come" for the condition: the legend has no event for rain, so the
    // condition of the packet's sentences ("If it rains") is written with a verb it has.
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
    // A negated report: the verb takes "do".
    check(
        &format!(
            "mcl1 Assert {H} | n0 Op Not n1 | n1 Op Says n2 n3 | n2 En P2 | n3 Ev Be theme:n4 quality:n5 t:now a:state | n4 En D Shop given | n5 En D Ready"
        ),
        "She doesn't say that the shop is ready.",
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
    // A negation of wanting: "do not want".
    check(
        &format!("mcl1 Assert {H} | n0 Op Not n1 | n1 Op Wants n2 n3 | n2 En P2 | n3 Ev Go agent:n2 t:now"),
        "She doesn't want to go.",
    );
}
