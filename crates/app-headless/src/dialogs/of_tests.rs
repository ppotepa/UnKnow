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

/// [`said`] for each case at once (decision 309): every case is a town of its own. The answers come in the order of the cases.
fn each_said(cases: &[(&str, &str, &str)]) -> Vec<Vec<String>> {
    golden::par(cases.to_vec(), |(profile, role, line)| said(profile, role, &[line]))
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
fn a_seller_nobody_here_knows_is_said_not_to_be_known() {
    // the ladder's question back is tested where it is made (`answers/fallback.rs`)
    let on = said(ON, "host", &["Who sells books?", "Yes."]);
    assert_eq!(on, ["I don't know who sells books.", "I see."]);
    assert_eq!(said(OFF, "host", &["Who sells books?"]), ["I don't know."]);
}

#[test]
fn repair_denies_a_thing_of_the_world_and_names_the_reference() {
    let (pen, buy) = ("Do you have a pen?", "Can I buy it?");
    let got = each_said(&[(ON, "keeper", pen), (ON, "host", buy), (OFF, "host", buy), (OFF, "keeper", pen)]);
    assert_eq!(got[0], ["I don't have pens."]);
    assert_eq!(got[1], ["Which one?"]);
    assert_eq!(got[2], ["Which one do you mean?"]);
    assert!(got[3][0] != "What is a pen?");
}

#[test]
fn a_repeated_trouble_gets_a_short_line_that_names_it() {
    let on = said(ON, "farmer", &["zork blat quux.", "zork blat quux.", "blat zork quux."]);
    assert!(crate::dialogs::of_tests::NAMED.contains(&on[1].as_str()) && NAMED.iter().any(|n| on[2].starts_with(n)), "{on:?}");
    // the third time the resident says so and names what it can speak of
    assert!(on[2].contains("I can tell you about"), "{on:?}");
}

pub(super) const NAMED: [&str; 5] = ["Sorry?", "I lost you there.", "How do you mean?", "I don't follow.", "What do you mean by that?"];

#[test]
fn line_1_where_is_the_smith_gives_the_place_or_says_the_town_has_none() {
    let on = said(ON, "host", &["Where is the smith?", "Where is the baker?"]);
    assert_eq!(said(OFF, "host", &["Where is the smith?"]), ["I don't know."]);
    assert!(on[0].starts_with("The smith is at "), "{on:?}");
    assert!(on[1].ends_with("I don't know where the baker is."), "{on:?}");
}

#[test]
fn line_2_a_ware_the_town_does_not_keep_is_not_held() {
    assert_eq!(said(OFF, "keeper", &["Do you sell cheese?"]), ["I don't have cheese."]);
    assert_eq!(said(ON, "keeper", &["Do you sell cheese?"]), ["I don't have cheese."]);
}

#[test]
fn line_3_a_place_called_by_its_kind_is_placed_from_the_asker() {
    assert_eq!(said(OFF, "host", &["Where is the well?"]), ["The well is The Well."]);
    assert_eq!(said(ON, "host", &["How do I get to the well?", "Where is the well?"]), ["The well isn't far.", "The well isn't far."]);
}

#[test]
fn line_4_really_stands_by_a_statement_and_what_do_you_mean_rewords_it() {
    let lines = ["Where is the inn?", "Really?", "How many people live here?", "Really?", "What do you mean?"];
    let on = said(ON, "host", &lines);
    assert!(on[1].contains("Yes") || on[1].contains("sure"), "{on:?}");
    assert!(on[1].contains("Yes") || !on[1].contains("not sure"), "{on:?}");
    // the people of the town are counted, so nobody doubts the number
    assert!(on[2].contains("30 people") && on[3].contains("Yes") && on[4].starts_with("Yes") && on[4] != on[3], "{on:?}");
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
    let got = each_said(&[(OFF, "host", "Who is Alta?"), (ON, "host", "Who is Alta?"), (ON, "smith", "Who is Bedre Harlley?"), (ON, "smith", "Who is Bedre Brantham?")]);
    let [off, on, harlley, brantham] = [0, 1, 2, 3].map(|i| &got[i]);
    assert!(off[0].starts_with("I don't know"), "{off:?}");
    // The host has neither met Alta nor learned where Alta is. The world
    // knows the occupation, but a referral to the smith would disclose it.
    assert_eq!(*on, ["I don't know Alta."]);
    assert_eq!(*harlley, ["I don't know Bedre Harlley."]);
    // without wide memory nothing is held of a neighbour's trade: the acquaintance alone is told
    assert_eq!(*brantham, ["I know Bedre Brantham."]);
}

#[test]
fn a_trade_the_town_lacks_sends_to_the_keeper_or_warden() {
    let on = said(ON, "smith", &["Who sells wheat?"]);
    assert!(on[0].to_lowercase().contains("ask the"), "{on:?}");
}
