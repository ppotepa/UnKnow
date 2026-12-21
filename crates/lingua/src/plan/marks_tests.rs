//! Tests of what a move carries beside its meaning (R3): the roles a wording dropped, and a focus. Written by reading the
//! source; not compiled or run.

use super::turn::{Focus, FocusKind, Marks, Move, Scope, Turn, TurnReadings};
use super::{Gap, LanguagePort, Link, Readings, TurnPart, Wording};
use crate::mcl::{Context, Manner, Message, NodeId, Role};

const SALE: &str = "mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 place:n5 | n1 En speaker | n2 En D Flour | n3 En addressee | n4 Nu 3c | n5 En D Inn";

fn sale() -> Message {
    Message::parse(SALE).unwrap()
}

fn read(moves: Vec<Move>) -> TurnReadings {
    TurnReadings { turns: vec![Turn { moves, links: Vec::new(), confidence: 80 }], gaps: Vec::<Gap>::new(), declined: false, truncated: false }
}

fn marked(lost: Vec<Role>) -> Move {
    Move { marks: Marks { lost, ..Marks::default() }, ..Move::plain(0..4, Scope::Direct, sale(), Vec::new()) }
}

/// A port whose wording says the same words and always drops these roles.
struct Drops(Vec<Role>);

impl LanguagePort for Drops {
    fn read(&self, _: &str, _: &Context) -> Readings {
        Readings::default()
    }
    fn word(&self, _: &Message, _: &Context, _: Manner) -> Option<Wording> {
        Some(Wording { text: "I sell flour.".to_string(), lost: self.0.clone() })
    }
}

fn said_by(port: &Drops) -> super::Said {
    let message = sale();
    let part = TurnPart { message: &message, link: Link::First };
    port.word_turn_said(&[part], &Context::default(), crate::english::manner::WHOLE).unwrap().remove(0)
}

#[test]
fn a_deal_that_lost_its_amount_carries_no_deed() {
    assert!(Move::plain(0..4, Scope::Direct, sale(), Vec::new()).can_act());
    for term in [Role::Amount, Role::Time, Role::Until] {
        let lossy = marked(vec![term]);
        assert!(!lossy.can_act(), "{term:?}");
        assert!(read(vec![lossy]).protects_deeds(), "{term:?}");
    }
}

#[test]
fn a_lost_role_that_is_no_term_of_the_deal_leaves_the_deed() {
    let move_ = marked(vec![Role::Place]);
    assert!(move_.can_act());
    assert!(!read(vec![move_]).protects_deeds());
}

#[test]
fn a_wording_that_loses_the_price_says_the_graph_without_it_and_carries_no_deed() {
    let said = said_by(&Drops(vec![Role::Amount]));
    assert!(!said.deed);
    assert_ne!(said.said, sale(), "what is remembered is not the planned graph");
    let text = said.said.spell();
    assert!(!text.contains("amount:"), "{text}");
    assert!(text.contains("place:"), "{text}");
}

#[test]
fn a_wording_that_loses_only_a_place_keeps_the_deed_and_remembers_the_shorter_graph() {
    let said = said_by(&Drops(vec![Role::Place]));
    assert!(said.deed);
    assert!(!said.said.spell().contains("place:"));
    assert!(said.said.spell().contains("amount:"));
}

#[test]
fn a_wording_that_loses_nothing_says_the_planned_graph() {
    let said = said_by(&Drops(Vec::new()));
    assert_eq!(said.said, sale());
    assert!(said.deed);
}

#[test]
fn a_said_part_is_a_move_that_protects_deeds_when_a_term_was_lost() {
    let lossy = said_by(&Drops(vec![Role::Amount])).as_move(0..15);
    assert_eq!(lossy.marks.lost, [Role::Amount]);
    assert!(read(vec![lossy]).protects_deeds());
    let whole = said_by(&Drops(Vec::new())).as_move(0..15);
    assert!(!read(vec![whole]).protects_deeds());
}

#[test]
fn a_focus_must_lie_on_a_node_of_the_message_and_stands_alone() {
    let mut m = Move::plain(0..4, Scope::Direct, sale(), Vec::new());
    let turn = |m: &Move| Turn { moves: vec![m.clone()], links: Vec::new(), confidence: 80 };
    m.marks.focus = Some(Focus { kind: FocusKind::Cleft, node: NodeId(1) });
    assert_eq!(turn(&m).validate(), Ok(()));
    m.marks.focus = Some(Focus { kind: FocusKind::Only, node: NodeId(40) });
    assert_eq!(turn(&m).validate(), Err("focus"));
    m.marks.focus = Some(Focus { kind: FocusKind::Even, node: NodeId(1) });
    m.marks.focus_lost = Some(FocusKind::Still);
    assert_eq!(turn(&m).validate(), Err("focus"), "a focus is placed or lost, not both");
    m.marks.focus = None;
    assert_eq!(turn(&m).validate(), Ok(()));
}
