//! Everyday lines about things, trade, work, time and places, end to end.
use super::*;
use crate::chatlab::session::{Scene, Session};

fn talk(lines: &[&str]) -> String {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/town small");
    s.apply("/cast keeper");
    let mut last = String::new();
    for line in lines {
        last = s.apply(line).iter().filter_map(|e| match e { Event::Say { text, .. } => Some(text.clone()), _ => None }).collect::<Vec<_>>().join(" ");
    }
    last
}

// B1
#[test]
fn a_search_for_a_trade_is_answered_with_the_place() {
    assert!(talk(&["I'm looking for the smith."]).contains("Forge"));
}

// B2
#[test]
fn what_is_beside_the_well_is_named() {
    let said = talk(&["What is near the well?"]);
    assert!(said.contains("near") && !said.contains("don't know"), "{said}");
}

// B3
#[test]
fn there_with_nothing_bound_is_asked_back() {
    assert!(talk(&["Who lives over there?"]).contains("Which place"));
}

// B4
#[test]
fn a_cheaper_ware_is_priced_or_refused() {
    let said = talk(&["How much for a basket?", "Do you have anything cheaper?"]);
    assert!(!said.contains("things") && (said.contains("coin") || said.starts_with("No")), "{said}");
}

// B5
#[test]
fn pay_is_asked_without_a_trade_begun() {
    let hide = talk(&["Would you buy a hide?", "How much will you pay for it?"]);
    assert!(hide.contains("hide") && !hide.contains("Which item"), "{hide}");
    assert!(!talk(&["What do you pay?"]).contains("Which item"));
}

// B6
#[test]
fn a_sum_put_as_making_it_is_a_counter() {
    assert!(!talk(&["How much for a basket?", "Could you make it five coins?"]).contains("make"));
    assert!(talk(&["Could you make it five coins?"]).contains("Which item"));
}

// B8
#[test]
fn help_in_the_shop_is_help_asked_of_the_keeper() {
    // A lead-in such as "Hm," is manner, not the answer.
    let bare = |s: String| s.strip_prefix("Hm, ").or_else(|| s.strip_prefix("Well, ")).map(str::to_string).unwrap_or(s);
    assert_eq!(bare(talk(&["Do you need any help in the shop?"])), bare(talk(&["Do you need help?"])));
}

// B9
#[test]
fn a_start_asked_with_no_job_told_names_the_work_at_hand() {
    let said = talk(&["When can I start?"]);
    assert!(!said.contains("Which job") && !said.contains("don't know"), "{said}");
}

// B10
#[test]
fn the_closing_hour_is_told() {
    let said = talk(&["When do you close?"]);
    assert!(said.contains("close") && said.contains(":00"), "{said}");
}

// B11
#[test]
fn the_evening_is_told_from_the_routine() {
    assert!(talk(&["Will you be here in the evening?"]).contains("tonight"));
}

// B12
#[test]
fn where_to_look_is_said_of_the_one_sought() {
    let said = talk(&["I'm looking for my sister.", "Where should I look?"]);
    assert!(said.contains("your") && !said.contains("the place"), "{said}");
}

// B14
#[test]
fn a_bed_asked_is_answered_with_the_inn() {
    assert!(talk(&["Is the food good at the inn?", "Can I sleep there too?"]).contains("You can sleep at"));
}
