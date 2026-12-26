use lingua::mcl::{Message, Role};

use super::{cover, Cover};

fn msg(head: &str, nodes: &str) -> Message {
    let (act, certainty) = match head {
        "if" => ("AskIf", "DontKnow"),
        "wh" => ("AskWh", "DontKnow"),
        _ => ("Assert", "Sure"),
    };
    Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:{certainty} s:None | {nodes}")).unwrap_or_else(|e| panic!("{nodes}: {e:?}"))
}

#[test]
fn a_liking_of_something_else_drops_what_was_asked() {
    let q = msg("if", "n0 Ev Like agent:n1 topic:n2 t:now | n1 En addressee | n2 Ev Sew agent:n1");
    let a = msg("say", "n0 Ev Like agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Bread");
    assert_eq!(cover(&q, &a), Cover::DropsRole(Role::Topic));
}

#[test]
fn a_thing_of_the_town_is_no_answer_to_how_one_is() {
    let q = msg("if", "n0 Ev Feel agent:n1 quality:n2 t:now | n1 En addressee | n2 En D Happy");
    let a = msg("say", "n0 Ev Be theme:n1 place:n2 t:now | n1 En D Town | n2 En D Square");
    assert_eq!(cover(&q, &a), Cover::OffEvent);
}

#[test]
fn what_a_kind_is_does_not_answer_about_these() {
    let q = msg("if", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En D Apple given | n2 En D Fresh");
    let a = msg("say", "n0 Ev Be theme:n1 quality:n2 t:now neg | n1 En D Apple | n2 En D Fresh");
    assert_eq!(cover(&q, &a), Cover::DropsRole(Role::Theme));
}

#[test]
fn advice_and_how_one_knows_are_left_alone() {
    let q = msg("wh", "n0 Ev Do agent:n1 theme:n2 m:should | n1 En speaker | n2 En asked");
    let a = msg("say", "n0 Ev Kill agent:n1 patient:n2 m:should | n1 En unknown | n2 En D Boar");
    assert_eq!(cover(&q, &a), Cover::Unchecked);
    let q = msg("if", "n0 Ev Know agent:n1 topic:n2 t:now | n1 En addressee | n2 En unknown");
    let a = msg("say", "n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En addressee | n2 En speaker | n3 En unknown");
    assert_eq!(cover(&q, &a), Cover::Unchecked);
}

/// The pairs of the answer arms (`answers/own.rs`, `place.rs`, `people.rs`, the prices) whose answer has another event or
/// other words than the question by design: none of them may be replaced.
#[test]
fn answers_in_other_terms_stay() {
    let pairs = [
        // "What is your job?" / "I am a smith."
        ("wh", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En D Job of:n3 | n2 En asked | n3 En addressee", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En speaker | n2 En D Smith"),
        // "How old are you?" / "I am 47 years old."
        ("wh", "n0 Ev Have agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Year", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En speaker | n2 En D Old"),
        // "Are you hungry?" / "I want to eat."
        ("if", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En addressee | n2 En D Hungry", "n0 Ev Want agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Food"),
        // "Do you need food?" / "I don't need food."
        ("if", "n0 Ev Need agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Food", "n0 Ev Need agent:n1 theme:n2 t:now neg | n1 En speaker | n2 En D Food"),
        // "Do you have a family?" / "I have a child."
        ("if", "n0 Ev Have agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Family", "n0 Ev Have agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Child"),
        // "Where do you live?" / "I live at the inn."
        ("wh", "n0 Ev Live agent:n1 place:n2 t:now | n1 En addressee | n2 En asked", "n0 Ev Live agent:n1 place:n2 t:now | n1 En speaker | n2 En D Inn"),
        // "What are you doing?" / "I am going to work."
        ("wh", "n0 Ev Do agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked", "n0 Ev Go agent:n1 goal:n2 t:now | n1 En speaker | n2 En D Work"),
        // "What do you think of the smith?" / "The smith is friendly."
        ("wh", "n0 Ev Believe agent:n1 topic:n2 t:now | n1 En addressee | n2 En D Smith", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En D Smith | n2 En D Good"),
        // "Do you have bread?" / "The bread costs 2 coins."
        ("if", "n0 Ev Have agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread", "n0 Ev Cost theme:n1 amount:n2 t:now | n1 En D Bread | n2 Nu 2c"),
        // "Is the bread dear?" / "The bread costs 2 coins."
        ("if", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En D Bread given | n2 En D Good", "n0 Ev Cost theme:n1 amount:n2 t:now | n1 En D Bread given | n2 Nu 2c"),
        // "Do you sell bread?" / "The baker sells bread."
        ("if", "n0 Ev Sell agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread", "n0 Ev Sell agent:n1 theme:n2 t:now | n1 En D Baker given | n2 En D Bread"),
        // "Do you like fish?" / "I like bread."
        ("if", "n0 Ev Like agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Fish", "n0 Ev Like agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Bread"),
        // "Do you trust him with your tools?" / "He is good."
        ("if", "n0 Ev Rely agent:n1 patient:n2 topic:n3 t:now | n1 En addressee | n2 En P3 | n3 En D Tool of:n1", "n0 Ev Be theme:n1 quality:n2 t:now | n1 En P3 | n2 En D Good"),
        // "Is the smith at home?" / "The smith is at the inn."
        ("if", "n0 Ev Be theme:n1 place:n2 t:now | n1 En D Smith given | n2 En D Home", "n0 Ev Be theme:n1 place:n2 t:now | n1 En D Smith given | n2 En D Inn"),
    ];
    for (act, asked, said) in pairs {
        let got = cover(&msg(act, asked), &msg("say", said));
        assert!(matches!(got, Cover::Covers | Cover::Unchecked), "{asked} / {said}: {got:?}");
    }
}

#[test]
fn how_a_day_is_is_told_by_how_one_is() {
    let q = msg("if", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Day given | n2 En D Busy");
    let a = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Busy");
    assert_eq!(cover(&q, &a), Cover::Covers);
}

#[test]
fn a_kind_one_does_not_have_denies_the_one_asked_after() {
    let q = msg("if", "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Horse given");
    let a = msg("say", "n0 Ev Have agent:n1 theme:n2 neg | n1 En speaker | n2 En D Horse q:Plural");
    assert_eq!(cover(&q, &a), Cover::Covers);
}

#[test]
fn a_named_one_a_day_and_a_quarrel_are_answers() {
    let q = msg("if", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Well | n2 En D Near");
    let a = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 | n1 En name:0 | n2 En D Well | names The Well").unwrap();
    assert_eq!(cover(&q, &a), Cover::Unchecked);
    let q = msg("wh", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Week given | n2 En asked");
    let a = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 | n1 En D Thing x1 given | n2 En name:0 | names Friday").unwrap();
    assert_eq!(cover(&q, &a), Cover::Unchecked);
    let q = msg("wh", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D News given | n2 En asked");
    let a = msg("say", "n0 Ev Aid agent:n1 recipient:n2 t:past | n1 En D Baker | n2 En D Smith");
    assert_eq!(cover(&q, &a), Cover::Unchecked);
    let q = msg("if", "n0 Ev Feel agent:n1 quality:n2 t:now | n1 En addressee | n2 En D Well");
    let a = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Good");
    assert!(matches!(cover(&q, &a), Cover::Covers | Cover::Unchecked));
    let q = msg("wh", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En asked | n2 En D Trouble given");
    let a = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Angry");
    assert_eq!(cover(&q, &a), Cover::Unchecked);
}

#[test]
fn answer_covers_property() {
    let asked = msg("if", "n0 Ev Be theme:n1 quality:n2 | n1 En addressee | n2 En D Alone");
    let location = msg("say", "n0 Ev Live agent:n1 place:n2 | n1 En speaker | n2 En name:0 | names The Old Inn");
    let elsewhere = msg("say", "n0 Ev Go agent:n1 place:n2 | n1 En speaker | n2 En name:0 | names The Old Inn");
    let neighbor = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En P2 | n2 En D Alone");
    let busy = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Busy");
    let alone = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En speaker | n2 En D Alone");
    let answered = msg("say", "n0 Ev Be theme:n1 quality:n2 neg | n1 En speaker | n2 En D Alone");
    let with_kin = msg("say", "n0 Ev Live agent:n1 place:n2 side:n3 | n1 En speaker | n2 En unknown | n3 En D Spouse of:n4 given | n4 En speaker");
    assert_eq!(cover(&asked, &location), Cover::DropsRole(Role::Quality));
    assert_eq!(cover(&asked, &elsewhere), Cover::DropsRole(Role::Quality));
    assert_eq!(cover(&asked, &neighbor), Cover::OffEvent);
    assert_eq!(cover(&asked, &busy), Cover::DropsRole(Role::Quality));
    assert_eq!(cover(&asked, &alone), Cover::Covers);
    assert_eq!(cover(&asked, &answered), Cover::Covers);
    // A stated companion is not a place-only answer. Other coverage rules still apply.
    assert_eq!(super::property_gap(&asked, &with_kin), None);
    let other = msg("if", "n0 Ev Be theme:n1 quality:n2 | n1 En P2 | n2 En D Alone");
    assert_eq!(cover(&other, &neighbor), Cover::Covers);
    assert_eq!(cover(&other, &answered), Cover::OffEvent);
    let other_quality = msg("if", "n0 Ev Be theme:n1 quality:n2 | n1 En addressee | n2 En D Busy");
    assert_eq!(cover(&other_quality, &busy), Cover::Covers);
    assert_eq!(cover(&other_quality, &answered), Cover::DropsRole(Role::Quality));
}

#[test]
fn answer_covers_property_requires_a_subject_and_leaves_other_evidence_alone() {
    let asked = msg("if", "n0 Ev Be theme:n1 quality:n2 | n1 En addressee | n2 En D Alone");
    let unknown = msg("say", "n0 Ev Be theme:n1 quality:n2 | n1 En unknown | n2 En D Alone");
    let ability = msg("say", "n0 Ev Be theme:n1 quality:n2 m:can | n1 En speaker | n2 En D Alone");
    let felt = msg("say", "n0 Ev Feel agent:n1 quality:n2 | n1 En speaker | n2 En D Alone");
    assert_eq!(cover(&asked, &unknown), Cover::DropsRole(Role::Theme));
    assert_eq!(cover(&asked, &ability), Cover::Unchecked);
    assert_eq!(cover(&asked, &felt), Cover::Covers);
    let ill = msg("if", "n0 Ev Be theme:n1 quality:n2 | n1 En addressee | n2 En D Ill");
    let rest = msg("say", "n0 Ev Need agent:n1 theme:n2 | n1 En speaker | n2 En D Rest");
    let reason = msg("say", "n0 Op Because n1 n2 | n1 Ev Be theme:n3 quality:n4 | n2 Ev Be theme:n3 quality:n5 | n3 En speaker | n4 En D Ill | n5 En D Tired");
    assert_eq!(cover(&ill, &rest), Cover::Unchecked);
    assert_eq!(cover(&ill, &reason), Cover::Unchecked);
}
