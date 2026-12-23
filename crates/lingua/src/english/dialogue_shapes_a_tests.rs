//! The shapes of packet A2, worker a (`languages/en/constructions/chart-0a.ron`, `chart-0a2.ron`): the work and the pay of a job,
//! the questions the town's facts answer, the follow-ups of packet F and the questions about a task. Each line reads as the message
//! the town's own fact has, with one role asked.

use super::dialogue_shapes_tests::{node_of, read_as, reads};

#[test]
fn how_to_get_the_job_asks_whom_to_ask() {
    reads(&["How do I get the job?", "How can I get that work?", "What must I do to get the job?"], "AskWh", "Ask", &["Agent", "Recipient"]);
    assert!(node_of("How do I get the job?", "Recipient").is_some_and(|n| n.contains("Asked")));
    // "it" is not the job: with no job named the line keeps the older reading
    assert_ne!(read_as("How do I get it?").map(|r| r.1).as_deref(), Some("Ask"));
    assert_ne!(read_as("What must I do to get it?").map(|r| r.1).as_deref(), Some("Ask"));
}

#[test]
fn the_pay_of_the_job_is_asked_as_the_fact_says_it() {
    reads(&["What does the job pay?", "How much does the job pay?"], "AskWh", "Be", &["Theme", "Quality"]);
    reads(&["Does the job pay?"], "AskIf", "Pay", &["Agent"]);
    reads(&["Who pays well?"], "AskWh", "Pay", &["Agent"]);
    reads(&["Will she pay me?"], "AskIf", "Pay", &["Agent", "Recipient"]);
}

#[test]
fn a_request_for_work_in_any_form_asks_who_needs_help() {
    reads(&["Does anyone need a hand?", "Do you know anyone who needs help?"], "AskWh", "Need", &["Agent"]);
}

#[test]
fn a_count_after_a_price_is_a_request_to_have_that_many() {
    reads(&["Just one."], "Request", "Have", &["Agent", "Theme"]);
}

#[test]
fn an_offer_to_sell_and_the_wish_for_the_job() {
    reads(&["I can do that."], "Offer", "Do", &["Agent"]);
}

#[test]
fn fear_and_trust_and_likes_meet_the_facts_of_the_resident() {
    reads(&["What are you afraid of?", "What do you fear?", "Who do you fear?", "What scares you?"], "AskWh", "Frighten", &["Agent", "Patient"]);
    reads(&["Are you afraid of wolves?"], "AskIf", "Frighten", &["Agent", "Patient"]);
    reads(&["Do you trust Fana?"], "AskIf", "Have", &["Agent", "Theme"]);
    reads(&["Who do you trust?"], "AskWh", "Have", &["Agent", "Theme"]);
    reads(&["Who do you not like?", "What do you like to eat?"], "AskWh", "Like", &["Agent", "Patient"]);
}

#[test]
fn the_town_and_the_one_asked_are_asked_about() {
    reads(&["Is it safe here?"], "AskIf", "Be", &["Theme", "Quality"]);
    reads(&["What do you know about Yora?", "What can you tell me about the inn?"], "AskWh", "Know", &["Agent", "Topic"]);
    reads(&["How do you feel?"], "AskWh", "Feel", &["Agent", "Quality"]);
    assert_eq!(read_as("Who leads the town?"), read_as("Who is the mayor?"));
    assert_eq!(read_as("What places are there?"), read_as("Tell me about the town."));
}

#[test]
fn a_debt_has_two_sides() {
    reads(&["Do you owe Fana?", "Does Kas owe you?"], "AskIf", "Owe", &["Agent", "Recipient"]);
    reads(&["Who do you owe?", "Who owes you money?"], "AskWh", "Owe", &["Agent", "Recipient"]);
}

#[test]
fn a_task_someone_gave_asks_who_asked() {
    reads(&["Who asked you?", "Who sent you?"], "AskWh", "Ask", &["Agent", "Recipient"]);
    reads(&["What is your task?"], "AskWh", "Ask", &["Recipient", "Topic"]);
}

#[test]
fn how_to_get_to_it_asks_the_way_to_the_place_last_talked_of() {
    reads(&["How do I get to it?"], "AskWh", "Be", &["Theme", "Place"]);
}
