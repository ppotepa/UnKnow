//! What the visitor told asked back, the resident's own life, and two things compared.
use super::*;
use crate::chatlab::session::{Scene, Session};

fn keeper() -> Session {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/town small");
    s.apply("/cast keeper");
    s
}

fn said(s: &mut Session, line: &str) -> String {
    s.apply(line).iter().filter_map(|e| match e { Event::Say { text, .. } => Some(text.clone()), _ => None }).collect::<Vec<_>>().join(" ")
}

// B1
#[test]
fn a_friend_told_is_asked_back() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    said(&mut s, "The smith is my friend.");
    let r = said(&mut s, "Who is my friend?");
    assert!(r.contains("smith") && r.contains("your friend"), "{r}");
    })
}

// B2
#[test]
fn a_debt_told_is_asked_back() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    said(&mut s, "Kana owes me five coins.");
    let r = said(&mut s, "Who owes me money?");
    assert!(r.contains("Kana") && r.contains("coins"), "{r}");
    })
}

// B3
#[test]
fn a_home_told_is_not_an_origin() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    said(&mut s, "I live at the inn.");
    let r = said(&mut s, "Where do I live?");
    assert!(r.to_lowercase().contains("inn") && !r.contains("come from"), "{r}");
    })
}

// B4
#[test]
fn how_many_children_is_answered_as_whether_there_are_any() {
    crate::kept_tests::on_kept(|| {
    let yes = said(&mut keeper(), "Do you have children?");
    // the one is a yes or a no, the other says what there is none of
    assert_eq!(yes, "No.");
    assert_eq!(said(&mut keeper(), "How many children do you have?"), "I don't have kids.");
    })
}

// B5, B6
#[test]
fn questions_on_its_own_life_are_answered() {
    crate::kept_tests::on_kept(|| {
    for (q, want) in [("How often do you go to the inn?", "inn"), ("How much money do you have?", "coins"), ("Where were you last night?", "At "), ("Have you ever been to the capital?", "No"), ("When did you come here?", "years"), ("Why do you work here?", "I'm a")] {
        let r = said(&mut keeper(), q);
        assert!(r.contains(want) && !r.contains("don't know") && !r.contains("can't say"), "{q}: {r}");
    }
    // an own view kept back from a stranger is a refusal
    let r = said(&mut keeper(), "Why don't you like the host?");
    assert!(r.contains("won't say"), "{r}");
    })
}

// B7
#[test]
fn yesterday_and_this_morning_reach_the_account_of_the_day() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("/wait 1d");
    for q in ["What happened yesterday?", "What did you do this morning?"] {
        let r = said(&mut s, q);
        assert!(!r.contains("don't know"), "{q}: {r}");
    }
    })
}

// B8
#[test]
fn two_known_things_are_compared() {
    crate::kept_tests::on_kept(|| {
    let r = said(&mut keeper(), "Which is cheaper, a cup or a candle?");
    assert!(r.contains("cup") && r.contains("candle"), "{r}");
    let r = said(&mut keeper(), "Which is closer, the well or the inn?");
    assert!(r.contains("near"), "{r}");
    })
}

// B9
#[test]
fn the_town_they_stand_in_is_not_a_tale() {
    crate::kept_tests::on_kept(|| {
    let r = said(&mut keeper(), "Tell me about this town.");
    assert!(!r.contains("There is a town") && r.contains("people"), "{r}");
    })
}

// B10
#[test]
fn a_why_question_is_not_answered_by_any_belief() {
    crate::kept_tests::on_kept(|| {
    let r = said(&mut keeper(), "Why did you come to this town?");
    assert!(!r.contains("There is a town"), "{r}");
    })
}

// B11
#[test]
fn a_fright_is_asked_about() {
    crate::kept_tests::on_kept(|| {
    let r = said(&mut keeper(), "I'm scared.");
    assert!(r.contains('?') && r.contains("frighten"), "{r}");
    })
}

// B12
#[test]
fn a_place_not_found_is_told() {
    crate::kept_tests::on_kept(|| {
    let r = said(&mut keeper(), "I can't find the inn.");
    assert!(r.contains("west") || r.contains("Ember Plow"), "{r}");
    })
}

// B13
#[test]
fn a_busy_day_is_a_question_of_the_work() {
    crate::kept_tests::on_kept(|| {
    // of business the keeper may add a need of its own (`town::reply::own_move`)
    let (day, business) = (said(&mut keeper(), "Busy day?"), said(&mut keeper(), "How's business?"));
    assert!(day.contains("busy") && business.starts_with(&day), "{day} / {business}");
    })
}

// B14
#[test]
fn thanks_for_the_asking_are_not_welcomed() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("How are you?");
    let r = said(&mut s, "I'm fine, thanks. And you?");
    assert!(!r.contains("welcome") && r.contains("well"), "{r}");
    })
}

// B15
#[test]
fn a_need_with_its_reason_is_still_a_purchase() {
    crate::kept_tests::on_kept(|| {
    let r = said(&mut keeper(), "I need a cup because I am hungry.");
    assert!(r.contains("cup costs"), "{r}");
    })
}
