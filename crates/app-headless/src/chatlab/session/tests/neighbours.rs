//! Lines close to ones that are answered: what each must not get.
use crate::chatlab::session::{Scene, Session};
use super::Event;

fn said(cast: &str, line: &str) -> String {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/town small");
    s.apply(&format!("/cast {cast}"));
    s.apply(line).iter().filter_map(|e| match e { Event::Say { text, .. } => Some(text.clone()), _ => None }).collect::<Vec<_>>().join(" ")
}

fn without(cast: &str, line: &str, never: &str) {
    let r = said(cast, line);
    assert!(!r.is_empty() && !r.contains(never), "{line}: {r}");
}

// RV2-1
#[test]
fn who_works_in_town_does_not_name_the_mayor() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "Who works in town?", "mayor");
    })
}

// RV2-3
#[test]
fn nobody_hurt_claims_no_sight() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "Nobody was hurt.", "see something");
    })
}

// RV2-4
#[test]
fn the_size_of_the_forge_is_not_the_head_count() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "How big is the forge in this town?", "people");
    })
}

// RV2-5
#[test]
fn told_not_to_make_a_thing_is_not_refused_the_making() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "Don't make a sword.", "can't make");
    })
}

// RV2-12
#[test]
fn a_past_name_is_not_answered_in_the_present() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "What was the smith's name?", "is the smith");
    })
}

// RV2-8
#[test]
fn a_home_elsewhere_is_not_confirmed() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "Have you ever lived at the forge?", "I live there");
    })
}

// RV2-2
#[test]
fn the_host_knows_itself() {
    crate::kept_tests::on_kept(|| {
    without("host", "Why don't you like the host?", "I don't know the host");
    })
}

// RV2-10
#[test]
fn leave_to_come_in_is_not_a_thing_unknown() {
    crate::kept_tests::on_kept(|| {
    without("keeper", "May I come in?", "I don't know.");
    })
}

#[test]
fn the_parting_of_a_grudge_is_heard_before_the_next_line() {
    crate::kept_tests::on_kept(|| {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/town small");
    s.apply("/cast Malin");
    s.apply("Who is the mayor?");
    let heard: Vec<String> = s.apply("You are a liar.").iter().filter_map(|e| match e { Event::Say { text, .. } => Some(text.clone()), _ => None }).collect();
    assert!(heard.iter().any(|t| t == "I have nothing more to say to you."), "{heard:?}");
    })
}
