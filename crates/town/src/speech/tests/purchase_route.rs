//! The purchase inquiry binds from the one projection (`answers::projection::purchase`) on both routes: the entry
//! gate of the turn reader (`interpret::purchase_inquiry`) keeps its own checks, and the switch decides only whether the
//! analysis is made from the move's message or from its worded plan. No Town code reads words here.
use crate::test_tongue::tongue;
use super::*;
use lingua::mcl::profile::{Level, Profile};
use lingua::mcl::Message;
use lingua::plan::turn::{Move, Open, Scope, Slot, Turn};
use lingua::plan::TurnReadings;
use lingua::mcl::{NodeId, Role};

fn readings(text: &str, nodes: &str, act: &str, indefinite: bool) -> TurnReadings {
    // the canonical message of a question, as reading a line gives it: not known, and what is wished for to come
    let certainty = if act.starts_with("Ask") { "DontKnow" } else { "Sure" };
    let m = Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:{certainty} s:None | {nodes}")).expect("a message");
    let slots = if indefinite {
        vec![Slot { event: NodeId(2), role: Role::Theme, open: Open::Indefinite, source: 0..text.len() }]
    } else {
        Vec::new()
    };
    let turn = Turn { moves: vec![Move::plain(0..text.len(), Scope::Direct, m, slots)], links: Vec::new(), confidence: 80 };
    TurnReadings { turns: vec![turn], ..TurnReadings::default() }
}

const SOMETHING: &str = "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 t:fut | n3 En D Thing";
const OTHER_BUYER: &str = "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 t:fut | n3 En speaker | n4 En D Thing";
const PAST: &str = "n0 Ev Buy agent:n1 theme:n2 t:past | n1 En addressee | n2 En D Thing";

fn dialogue(read: &TurnReadings, text: &str) -> Option<reply::Dialogue> {
    interpret::purchase_inquiry(read, text, Profile::at(Level::C2)).map(|c| c.reading.dialogue)
}

#[test]
fn a_purchase_inquiry_binds_on_the_old_and_on_the_native_route_alike() {
    let text = "Do you want to buy something?";
    let read = readings(text, SOMETHING, "AskIf", true);
    for native in [false, true] {
        crate::answers::projection::set_native(native);
        assert_eq!(dialogue(&read, text), Some(reply::Dialogue::AskedToBuy), "native {native}");
    }
    crate::answers::projection::set_native(false);
}

#[test]
fn the_native_route_keeps_the_message_it_was_given_without_wording_it() {
    let text = "Do you want to buy something?";
    let read = readings(text, SOMETHING, "AskIf", true);
    crate::answers::projection::set_native(true);
    let choice = interpret::purchase_inquiry(&read, text, Profile::at(Level::C2)).expect("bound");
    crate::answers::projection::set_native(false);
    let kept = tongue().heard(choice.analysis.readings.first().expect("a reading")).0;
    assert_eq!(kept, read.turns[0].moves[0].meaning, "the choice carries the move's own message");
    assert!(choice.reading.before.information_only, "the entry gate's information_only stays");
}

#[test]
fn another_buyer_or_a_past_purchase_binds_nothing_on_either_route() {
    for (nodes, text) in [(OTHER_BUYER, "Do you want me to buy bread?"), (PAST, "Did you buy bread?")] {
        let read = readings(text, nodes, "AskIf", true);
        for native in [false, true] {
            crate::answers::projection::set_native(native);
            assert_eq!(dialogue(&read, text), None, "{text} native {native}");
        }
    }
    crate::answers::projection::set_native(false);
}

#[test]
fn the_entry_gate_still_wants_the_whole_line_and_an_open_theme() {
    let text = "Do you want to buy something?";
    // A line said in a longer input is not the whole span: the gate refuses it before the projection is asked.
    let mut read = readings(text, SOMETHING, "AskIf", true);
    read.turns[0].moves[0].source = 3..text.len();
    // A purchase with no open slot is no indefinite inquiry for the gate.
    let closed = readings(text, SOMETHING, "AskIf", false);
    for native in [false, true] {
        crate::answers::projection::set_native(native);
        assert_eq!(dialogue(&read, text), None, "native {native}");
        assert_eq!(dialogue(&closed, text), Some(reply::Dialogue::AskedToBuy), "no slot at all passes the slot check, as before (native {native})");
    }
    crate::answers::projection::set_native(false);
}
