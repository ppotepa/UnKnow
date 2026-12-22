//! Packet OF (ladder, repair): what a resident says to the lines of `docs/dialogs/organic-of.txt`, with the
//! switches off (the same as before) and on.
use super::{run_suite, scenario};

const OFF: &str = "dev-talk+native-vocab";
const ON: &str = "dev-talk+native-vocab+ladder+repair";

/// What the resident of `role` says to each line, said two minutes apart.
fn said(profile: &str, role: &str, lines: &[&str]) -> Vec<String> {
    let mut s = format!("scenario t\nresident role {role}\n");
    for l in lines {
        s.push_str(&format!("say {l}\nwait 2m\n"));
    }
    let suite = scenario::parse_suite("of", &s).unwrap();
    let plays = run_suite(&suite, Some(profile), None).unwrap();
    plays[0].turns.iter().filter(|t| !t.answers.is_empty()).map(|t| t.answers[0].text.clone()).collect()
}

fn same_off(role: &str, lines: &[&str]) {
    // the switches off say what they said before: "I don't know." or a bare question, never a rung of the ladder
    let off = said(OFF, role, lines);
    assert!(off.iter().all(|t| !t.starts_with("Ask the") && !t.contains("you said")), "{off:?}");
}

#[test]
fn rung_two_names_who_would_know_and_off_says_i_dont_know() {
    let lines = ["Who sells iron?", "Who sells wood?"];
    assert_eq!(said(OFF, "host", &lines), ["I don't know.", "I don't know."]);
    assert_eq!(said(ON, "host", &lines), ["Ask the smith.", "Ask the builder."]);
    same_off("host", &lines);
}

#[test]
fn rung_three_asks_back_once_and_rung_four_says_i_dont_know() {
    let on = said(ON, "host", &["Who sells books?", "Who sells books?"]);
    assert_eq!(on, ["Do you want the book?", "I don't know."]);
    assert_eq!(said(OFF, "host", &["Who sells books?"]), ["I don't know."]);
}

#[test]
fn repair_names_the_unknown_word_and_the_reference() {
    assert_eq!(said(ON, "keeper", &["Do you have a pen?"]), ["What is a pen?"]);
    assert_eq!(said(ON, "host", &["Can I buy it?"]), ["Which one?"]);
    assert_eq!(said(OFF, "host", &["Can I buy it?"]), ["Which one do you mean?"]);
    assert!(said(OFF, "keeper", &["Do you have a pen?"])[0] != "What is a pen?");
}

#[test]
fn a_repeated_trouble_gets_a_short_line_that_names_it() {
    let on = said(ON, "farmer", &["zork blat quux.", "zork blat quux.", "blat zork quux."]);
    assert!(crate::dialogs::of_tests::NAMED.contains(&on[1].as_str()) && NAMED.contains(&on[2].as_str()), "{on:?}");
}

pub(super) const NAMED: [&str; 5] = ["Which part?", "I lost you there.", "Say it another way?", "Which word?", "What do you mean by that?"];

#[test]
fn line_1_where_is_the_smith_gives_the_place_or_says_the_town_has_none() {
    let on = said(ON, "host", &["Where is the smith?", "Where is the baker?"]);
    assert_eq!(said(OFF, "host", &["Where is the smith?"]), ["I don't know."]);
    assert!(on[0].starts_with("The smith is at "), "{on:?}");
    assert!(on[1].ends_with("I don't know where the baker is."), "{on:?}");
}

#[test]
fn line_2_a_ware_the_town_does_not_keep_is_not_held() {
    assert_eq!(said(OFF, "keeper", &["Do you sell cheese?"]), ["What is a cheese?"]);
    assert_eq!(said(ON, "keeper", &["Do you sell cheese?"]), ["I don't have cheese."]);
}

#[test]
fn line_3_a_place_called_by_its_kind_is_placed_from_the_asker() {
    assert_eq!(said(OFF, "host", &["Where is the well?"]), ["The well is The Well."]);
    assert_eq!(said(ON, "host", &["How do I get to the well?", "Where is the well?"]), ["The well is a short walk.", "The well is a short walk."]);
}

#[test]
fn line_4_really_stands_by_a_statement_and_what_do_you_mean_rewords_a_doubt() {
    let lines = ["Where is the inn?", "Really?", "How many people live here?", "Really?", "What do you mean?"];
    let on = said(ON, "host", &lines);
    assert!(on[1].contains("Yes") || on[1].contains("sure"), "{on:?}");
    assert!(on[1].contains("Yes") || !on[1].contains("not sure"), "{on:?}");
    assert!(on[3].contains("not sure"), "{on:?}");
    // the doubt put another way: "I am not sure." is "I don't know."
    assert_eq!(on[4], "I don't know.", "{on:?}");
    // with no line of its own to go back to, the resident asks what is meant
    assert_eq!(said(OFF, "host", &["Really?"]), ["I don't know."]);
    assert_eq!(said(ON, "host", &["Really?"]), ["Sorry, what do you mean?"]);
}

#[test]
fn line_5_who_needs_a_hand_is_no_one_when_nothing_is_held() {
    assert_eq!(said(OFF, "host", &["Who needs help?"]), ["I don't know."]);
    assert_eq!(said(ON, "host", &["Who needs help?"]), ["Nobody needs help."]);
}

#[test]
fn an_unmet_person_keeps_the_given_name_without_revealing_a_trade() {
    let off = said(OFF, "host", &["Who is Alta?"]);
    assert!(off[0].starts_with("I don't know"), "{off:?}");
    let on = said(ON, "host", &["Who is Alta?"]);
    // The host has neither met Alta nor learned where Alta is. The world
    // knows the occupation, but a referral to the smith would disclose it.
    assert_eq!(on, ["I don't know Alta."]);
    assert_eq!(said(ON, "smith", &["Who is Bedre Harlley?"]), ["I don't know Bedre Harlley."]);
    let known = said(ON, "smith", &["Who is Bedre Brantham?"]);
    assert!(known[0].contains("Bedre Brantham") && known[0].contains("builder"), "{known:?}");
}

#[test]
fn yes_and_no_answer_the_question_back() {
    let on = said(ON, "host", &["Who sells books?", "Yes."]);
    assert_eq!(on, ["Do you want the book?", "I don't have books."]);
    let closed = said(ON, "host", &["Who sells books?", "No."]);
    assert!(!closed[1].contains("want") && !closed[1].starts_with("I don't"), "{closed:?}");
    let off = said(OFF, "host", &["Who sells books?", "Yes."]);
    assert_eq!(off[1], "I see.");
}

#[test]
fn a_trade_the_town_lacks_sends_to_the_keeper_or_warden() {
    let on = said(ON, "smith", &["Who sells wheat?"]);
    assert!(on[0].to_lowercase().contains("ask the"), "{on:?}");
}
