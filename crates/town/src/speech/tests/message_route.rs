//! The message route through the real path of the town (R3, lane S3): with the switch on, a line of goods or place whose
//! move carries a typed message reaches the same handler as the form of the English construction, and the same answer
//! comes of it; with the switch off, or for a message that fits no shape, the older route reads the line as before.
//! The adapter is `language_adapter::Scripted`, which gives the message as the move of the one turn.

use super::language_adapter::{run, Run, Script, ENGLISH_LINE, PRICE};
use super::*;
use lingua::mcl::Message;

const WHERE_INN: &str =
    "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Inn given | n2 En asked";
const LIKE_BREAD: &str =
    "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 | n1 En addressee | n2 En D Bread";

fn through(route: bool, line: &str, graph: &str) -> Run {
    interpret::set_message_route(route);
    let out = run(Script::Graph(Message::parse(graph).expect("the fixture parses")), line);
    interpret::set_message_route(false);
    out
}

fn by_message(run: &Run) -> bool {
    run.host.iter().any(|(_, _, graph)| graph.as_deref() == Some("message"))
}

/// The price question reaches the goods handler by its message with the switch on, and the host answers as it does with
/// the switch off.
#[test]
fn a_price_question_read_from_its_message_gets_the_answer_of_the_english_form() {
    let off = through(false, ENGLISH_LINE, PRICE);
    let on = through(true, ENGLISH_LINE, PRICE);
    assert!(!by_message(&off), "the switch off keeps the older route: {:?}", off.host);
    assert!(by_message(&on), "the switch on reads the form from the message: {:?}", on.host);
    assert!(!off.spoken.is_empty());
    assert_eq!(on.spoken, off.spoken, "the same answer kind either way");
    assert_eq!(on.deeds, off.deeds);
    assert_eq!(on.held_before, on.held_after);
}

/// A question of place does the same through the place handler.
#[test]
fn a_question_of_place_read_from_its_message_gets_the_answer_of_the_english_form() {
    let off = through(false, "Where is the inn?", WHERE_INN);
    let on = through(true, "Where is the inn?", WHERE_INN);
    assert!(by_message(&on), "{:?}", on.host);
    assert!(!by_message(&off));
    assert_eq!(on.spoken, off.spoken);
}

/// A message that fits none of the shapes is no form: the switch changes nothing for it.
#[test]
fn a_message_that_fits_no_shape_is_left_to_the_older_route() {
    let on = through(true, "Do you like bread?", LIKE_BREAD);
    let off = through(false, "Do you like bread?", LIKE_BREAD);
    assert!(!by_message(&on), "{:?}", on.host);
    assert_eq!(on.spoken, off.spoken);
}
