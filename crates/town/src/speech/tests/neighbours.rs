//! One hook takes only its own line (decision 408): for each answer written for one kind of line, a neighbouring line it
//! must leave alone.
use super::*;

fn talk(lines: &[&str]) -> Vec<String> {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    lines.iter().map(|l| tell_host(&mut f, l).into_iter().map(|s| s.utter.text).collect::<Vec<_>>().join(" / ")).collect()
}

fn last(lines: &[&str]) -> String {
    talk(lines).pop().unwrap_or_default()
}

#[test]
fn a_thing_named_with_no_question_before_asks_none_again() {
    let reply = last(&["Hello.", "And the smith?"]);
    assert!(!reply.contains("Forge"), "{reply}");
}

#[test]
fn the_name_of_a_place_asked_is_not_the_way_to_it() {
    let reply = last(&["What is the inn called?"]);
    assert!(!reply.contains("of here"), "{reply}");
}

#[test]
fn a_bare_where_with_no_ware_refused_names_no_seller() {
    let reply = last(&["Hello.", "Where?"]);
    assert!(!reply.contains("sell"), "{reply}");
}

#[test]
fn a_word_on_a_price_that_was_given_is_still_bargaining() {
    let reply = last(&["How much is the bread?", "Too much."]);
    assert_ne!(reply, "All right.");
}

#[test]
fn a_tie_and_a_question_back_need_the_line_as_said() {
    for line in ["The smith is not my friend.", "I don't have a brother."] {
        let reply = last(&[line]);
        assert!(!reply.starts_with("Where") && !reply.starts_with("I like") && !reply.starts_with("I know Alta"), "{line}: {reply}");
    }
}

#[test]
fn who_one_person_is_is_still_said_of_the_person() {
    let reply = last(&["Who is the smith?"]);
    assert_ne!(reply, "I don't know.");
}

#[test]
fn a_thing_asked_of_the_listener_is_no_permission_of_the_speakers() {
    let reply = last(&["Can you make me a knife?"]);
    assert_ne!(reply, "I don't know.");
}

#[test]
fn a_present_hurt_asked_is_not_answered_of_the_past() {
    let reply = last(&["Are you hurt?"]);
    assert!(!reply.contains("was"), "{reply}");
}

#[test]
fn a_ware_kept_is_not_denied_as_one_not_had() {
    let reply = last(&["Do you have bread?"]);
    assert!(!reply.starts_with("I don't have"), "{reply}");
}

#[test]
fn a_hurt_told_is_not_met_with_a_referral_to_one_who_cannot_heal() {
    let reply = last(&["I am hurt."]);
    assert_eq!(reply, "I am sorry to hear that.");
}

#[test]
fn an_order_not_to_make_a_thing_says_nothing_of_making_it() {
    let reply = last(&["Don't make a sword."]);
    assert_eq!(reply, "All right.");
}

#[test]
fn leave_asked_is_given_and_a_deed_in_the_world_is_still_not_known() {
    // granted or declined by the listener's bearing
    let asked = last(&["May I ask you about the boar?"]);
    assert!(asked == "Go on. I'm listening." || asked == "No.", "{asked}");
    let come = last(&["May I come in?"]);
    assert!(come == "All right." || come == "No.", "{come}");
    let reply = last(&["Can I trust you?"]);
    // one who is not sure of it says so, in one of the wordings of not knowing
    assert!(["Yes.", "I don't know.", "I could not say.", "I have no idea."].contains(&reply.as_str()), "{reply}");
}

#[test]
fn a_question_not_known_is_said_back_with_its_own_open_role() {
    for (line, want) in [
        ("Who is the miller?", "I don't know who the miller is."),
        ("Where is the miller?", "I don't know where the miller is."),
        ("When does the miller open?", "I don't know when the miller opens."),
    ] {
        let analysis = crate::speech::default_tongue().analyze(line, &lingua::speech_plan::LanguageContext::everything());
        let r = analysis.readings.first().expect(line);
        let plan = crate::answers::nonanswer::not_known(r.utt.content.as_ref().map(|c| crate::answers::nonanswer::asked_back_as_it_stands(r.utt.act, c)), lingua::marks::Register::Plain);
        assert_eq!(crate::speech::default_tongue().realize(&plan, &lingua::speech_plan::LanguageContext::everything()).text, want, "{line}");
    }
}
