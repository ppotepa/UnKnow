use super::*;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

fn thing(concept: Concept) -> Arg {
    Arg::Thing { concept, det: Det::The, referent: None }
}

#[test]
fn a_lead_in_about_the_question_you_asked_points_back_and_leaves_the_rest_to_be_read() {
    let b = back_reference("About the bread you asked, it costs two coins.", &cx()).expect("a pointer back");
    assert_eq!((b.topic, b.asker), (thing(Concept::Bread), Asker::Listener));
    assert_eq!(b.rest.as_deref(), Some("it costs two coins."));
    let mine = back_reference("About the price I asked.", &cx()).expect("a pointer back");
    assert_eq!((mine.topic, mine.asker, mine.rest), (thing(Concept::Price), Asker::Speaker, None));
}

#[test]
fn back_to_a_topic_points_back_with_no_asker_and_a_dash_with_nothing_after_it_leaves_no_rest() {
    let b = back_reference("Back to the price \u{2014}", &cx()).expect("a pointer back");
    assert_eq!((b.topic, b.asker, b.rest), (thing(Concept::Price), Asker::Unsaid, None));
    let b = back_reference("Back to the bread - it is two coins.", &cx()).expect("a pointer back");
    assert_eq!((b.topic, b.asker), (thing(Concept::Bread), Asker::Unsaid));
    assert_eq!(b.rest.as_deref(), Some("it is two coins."));
    let named = back_reference("Back to Mara.", &cx()).expect("a pointer back to a name");
    assert_eq!(named.topic, Arg::Name("Mara".to_string()));
}

#[test]
fn a_line_that_is_no_such_lead_in_is_no_pointer() {
    for line in [
        "About the bread.",
        "About the bread he asked.",
        "You asked about the bread.",
        "Back to the zorb.",
        "Back to it.",
        "I want the bread.",
        "Bread, please.",
    ] {
        assert!(back_reference(line, &cx()).is_none(), "{line}");
    }
}

#[test]
fn a_pointer_picks_the_open_questions_about_its_topic_by_their_typed_parts() {
    let have = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread").expect("a question");
    let price = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En D Bread given | n2 En asked").expect("a question");
    let baker = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Baker given | n2 En asked").expect("a question");
    let bread = back_reference("About the bread you asked.", &cx()).expect("a pointer back");
    let cost = back_reference("Back to the price.", &cx()).expect("a pointer back");
    // the bread is in both bread questions and in no other; the price is an amount only the price question asks for
    assert_eq!([&have, &price, &baker].map(|m| bread.points_to(m)), [true, true, false]);
    assert_eq!([&have, &price, &baker].map(|m| cost.points_to(m)), [false, true, false]);
    // two questions about one topic are two to the town: the pointer alone does not choose between them
    assert_eq!([&have, &price].iter().filter(|m| bread.points_to(m)).count(), 2);
}

#[test]
fn a_pointer_to_a_name_finds_the_questions_that_carry_that_name() {
    let said = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Bread given | n2 En D Ready | names Mara").expect("a message");
    let other = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread").expect("a question");
    let b = back_reference("Back to Mara.", &cx()).expect("a pointer back to a name");
    assert!(b.points_to(&said) && !b.points_to(&other));
}
