//! Lines a new hook must answer, and lines near them it must leave alone.
use super::*;

fn said(line: &str) -> String {
    words(&replied(&[line]))
}

/// Lines that one run of the lab answered beside the point.
#[test]
fn everyday_lines_are_answered_from_what_is_held() {
    assert!(said("I'm thirsty.").contains("drink"));
    let money = said("How much money do you have?");
    assert!(money.contains("coin") && !money.contains(" for "), "{money}");
    assert_eq!(said("Do you pray every day?"), "I don't pray.");
    let avoid = said("Who should I avoid?");
    assert!(!avoid.contains("don't know you"), "{avoid}");
    let rich = said("Who is the richest person here?");
    assert!(!rich.contains("the person at"), "{rich}");
    let why = said("Why are you here?");
    assert!(why.contains("work") && !why.contains("the place"), "{why}");
    let mayor = said("Do you trust the mayor?");
    assert!(!mayor.contains("have trust"), "{mayor}");
}

#[test]
fn what_was_told_is_told_back_with_no_doubt() {
    let said = words(&replied(&["Kana owes me five coins.", "Who owes me money?"]));
    assert_eq!(said, "You told me that Kana owes you 5 coins.");
}

#[test]
fn a_count_offered_after_a_price_is_not_a_condition() {
    let said = words(&replied(&["How much is the bread?", "What if I take three?"]));
    assert!(!said.contains("don't know") && !said.contains("do not know"), "{said}");
}

#[test]
fn a_past_question_is_no_invitation_and_no_dare() {
    for line in ["Did you go to the inn?", "Have you been to the inn?", "Did you leave this town?"] {
        assert!(!said(line).contains("won't"), "{line}: {}", said(line));
    }
    assert!(!said("Did you kill a boar?").contains("can"));
}

#[test]
fn a_deed_done_somewhere_is_not_a_place_one_has_been() {
    let answer = said("Did you kill anyone at the inn?");
    assert!(!answer.contains("I killed"), "{answer}");
}

#[test]
fn where_the_priest_is_is_not_who_holds_the_role() {
    let answer = said("Where is the priest?");
    assert!(!answer.contains("is the healer") && !answer.contains("is the priest"), "{answer}");
}

#[test]
fn what_is_bad_about_another_is_not_ones_own_trouble() {
    let answer = said("What is bad about the mayor?");
    assert!(!answer.starts_with("I need") && !answer.contains("I am hungry"), "{answer}");
}

#[test]
fn whom_to_talk_to_about_a_matter_is_not_who_needs_help() {
    let answer = said("Who should I talk to about the theft?");
    assert!(!answer.contains("help"), "{answer}");
}

#[test]
fn missing_others_is_not_missing_ones_own_kin() {
    let answer = said("Do you miss them?");
    assert!(!answer.contains("miss my"), "{answer}");
}

#[test]
fn a_sight_of_another_day_is_not_todays() {
    let answer = said("Did you see the smith yesterday?");
    assert!(!answer.contains("today"), "{answer}");
}

#[test]
fn thirst_is_answered_with_a_drink() {
    assert!(said("I'm thirsty.").contains("drink"));
}

#[test]
fn why_one_is_sad_is_not_why_one_is_here() {
    let answer = said("Why are you sad?");
    assert!(!answer.contains("work at"), "{answer}");
}

#[test]
fn what_one_knows_is_not_the_news() {
    for line in ["What do you know?", "What can I ask you?"] {
        let answer = said(line);
        assert!(answer.contains("I know"), "{line}: {answer}");
    }
}

#[test]
fn will_you_pay_me_with_no_job_is_no_demand_for_one() {
    let answer = said("Will you pay me now?");
    assert!(!answer.contains("Which job"), "{answer}");
}

/// A town whose rooms are bare: the one asked is short of what its work takes.
fn short(who: u32, lines: &[&str]) -> String {
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    t.life.living.as_mut().expect("living").things = world::things::Things::new();
    let who = PersonId(who);
    t.stand_by(who);
    let mut out = Vec::new();
    for line in lines {
        out = t.say_to(who, line);
    }
    words(&out)
}

/// The first resident who says it needs something.
fn needy() -> u32 {
    (0..16).find(|&who| {
        !short(who, &["What do you need?"]).contains("don't need")
    }).expect("one is short of a good")
}

#[test]
fn the_need_is_the_work_and_its_price_follows() {
    let who = needy();
    let work = short(who, &["Is there any work?"]);
    assert!(work.starts_with("I need") && !work.contains("I buy"), "{work}");
    let start = short(who, &["Is there any work?", "When can I start?"]);
    assert!(start.contains("Come back when you have the goods"), "{start}");
}
