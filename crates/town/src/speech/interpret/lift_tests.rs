use super::*;
use lingua::english::dialogue::{Form, Goods, Hours, Notice, Residence, Route, Work};
use lingua::mcl::Message;
use lingua::plan::{Candidate, Gap, Readings, TurnReadings};

const HEAD: &str = "mcl1 {act} sp:speaker ad:addressee c:DontKnow s:None | ";

fn msg(act: &str, body: &str) -> Message {
    Message::parse(&format!("{}{body}", HEAD.replace("{act}", act))).expect("the fixture parses")
}

fn concept(name: &str) -> Concept {
    from_mcl(legend::concept(name).expect("a legend concept")).expect("the language has a word")
}

fn goods(action: Goods, item: Option<Concept>) -> Form {
    Form::Goods { action, item, count: None }
}

#[test]
fn price_stock_available_sale_and_bid_are_read_from_the_roles() {
    let bread = Some(Concept::Bread);
    let price = msg("AskWh", "n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En D Bread given | n2 En asked");
    assert_eq!(form_of(&price), Some(goods(Goods::Price, bread)));
    let stock = msg("AskWh", "n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Bread | n3 En asked");
    assert_eq!(form_of(&stock), Some(goods(Goods::Stock, bread)));
    let have = msg("AskIf", "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread");
    assert_eq!(form_of(&have), Some(goods(Goods::Available, bread)));
    let sell = msg("AskIf", "n0 Ev Sell agent:n1 theme:n2 | n1 En addressee | n2 En D Bread");
    assert_eq!(form_of(&sell), Some(goods(Goods::ForSale, bread)));
    let bid = msg("AskIf", "n0 Ev Buy agent:n1 theme:n2 | n1 En addressee | n2 En D Bread");
    assert_eq!(form_of(&bid), Some(goods(Goods::Bid, bread)));
}

#[test]
fn a_price_without_the_thing_named_is_a_form_without_an_item() {
    let price = msg("AskWh", "n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En unknown | n2 En asked");
    assert_eq!(form_of(&price), Some(goods(Goods::Price, None)));
}

#[test]
fn taking_is_the_speakers_promise_of_the_thing() {
    let take = Message::parse("mcl1 Promise sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 | n1 En speaker | n2 En D Bread").unwrap();
    assert_eq!(form_of(&take), Some(goods(Goods::Take { pair: false }, Some(Concept::Bread))));
    let other = Message::parse("mcl1 Promise sp:speaker ad:addressee c:Sure s:None | n0 Ev Take agent:n1 theme:n2 | n1 En addressee | n2 En D Bread").unwrap();
    assert_eq!(form_of(&other), None, "the addressee's taking is not the speaker's promise");
}

#[test]
fn place_questions_are_read_from_the_roles() {
    let inn = concept("Inn");
    let at = msg("AskWh", "n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Inn given | n2 En asked");
    assert_eq!(form_of(&at), Some(Form::Route { query: Route::Location, destination: Some(inn) }));
    let owner = msg("AskWh", "n0 Ev Own agent:n1 theme:n2 | n1 En asked | n2 En D Inn given");
    assert_eq!(form_of(&owner), Some(Form::Work(Work::Owner(inn))));
    let hours = msg("AskIf", "n0 Op Not n1 | n1 Ev Be theme:n2 quality:n3 t:now a:state | n2 En D Inn given | n3 En D Shut");
    assert_eq!(form_of(&hours), Some(Form::Work(Work::Hours { place: Some(inn), when: Hours::Now })));
    let live = msg("AskWh", "n0 Ev Live agent:n1 place:n2 | n1 En addressee | n2 En asked");
    assert_eq!(form_of(&live), Some(Form::Residence(Residence::Where)));
}

#[test]
fn work_questions_are_read_from_the_roles() {
    let jobs = msg("AskIf", "n0 Ev Know agent:n1 topic:n2 | n1 En addressee | n2 En D Job");
    assert_eq!(form_of(&jobs), Some(Form::Notice(Notice::Jobs)));
    let hiring = msg("AskIf", "n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Job");
    assert_eq!(form_of(&hiring), Some(Form::Notice(Notice::HiringHere)));
    let need = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Need agent:n1 theme:n2 | n1 En speaker | n2 En D Job").unwrap();
    assert_eq!(form_of(&need), Some(Form::Notice(Notice::NeedWork)));
}

#[test]
fn a_negated_message_that_is_not_the_shut_question_lifts_nothing() {
    let not_have = msg("AskIf", "n0 Op Not n1 | n1 Ev Have agent:n2 theme:n3 | n2 En addressee | n3 En D Bread");
    assert_eq!(form_of(&not_have), None);
}

fn turn_of(m: Message, gaps: Vec<Gap>) -> TurnReadings {
    TurnReadings::of(Readings { candidates: vec![Candidate { source: 0..4, meaning: m, confidence: 90 }], gaps })
}

#[test]
fn only_a_complete_best_turn_of_one_direct_move_lifts() {
    let price = msg("AskWh", "n0 Ev Cost theme:n1 amount:n2 t:now a:state | n1 En D Bread given | n2 En asked");
    let (name, form) = form_of_turn(&turn_of(price.clone(), Vec::new())).expect("a lifted form");
    assert_eq!((name.as_str(), form), (LABEL, goods(Goods::Price, Some(Concept::Bread))));
    assert!(form_of_turn(&turn_of(price, vec![Gap::Unknown(0..2)])).is_none(), "a gap is an answer, not a form");
    assert!(form_of_turn(&TurnReadings::declined()).is_none());
}

#[test]
fn the_switch_is_per_thread_and_off_by_default() {
    assert!(!message_route());
    set_message_route(true);
    assert!(message_route());
    set_message_route(false);
}

#[test]
fn a_question_about_a_past_event_or_with_a_modal_is_no_form() {
    let sold = msg("AskIf", "n0 Ev Sell agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Bread");
    assert_eq!(form_of(&sold), None, "Did you sell bread?");
    let cost = msg("AskWh", "n0 Ev Cost theme:n1 amount:n2 t:past | n1 En D Bread given | n2 En asked");
    assert_eq!(form_of(&cost), None, "How much did the bread cost?");
    let now = msg("AskIf", "n0 Ev Sell agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread");
    assert_eq!(form_of(&now), Some(goods(Goods::ForSale, Some(Concept::Bread))), "Do you sell bread?");
}
