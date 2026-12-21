//! The form of a dialogue line read from the typed message of its move (R3, lane S3). With the switch on, a line whose
//! single direct move carries a message of goods, place or work reaches the same handlers as the `Form` the English
//! constructions give (`goods_form`, `place_form`, `history_form`), by the roles of the message alone: the act, the
//! event, and what fills agent, theme, amount, quality and time. No word of the line is read here. A message that fits
//! none of the shapes lifts to nothing, and the older route reads the line as before; `Form` stays the named bridge for
//! every line that has no message.

use std::cell::Cell;

use lingua::concepts::{from_mcl, Concept};
use lingua::english::dialogue::{Form, Goods, Hours, Notice, Residence, Route, Work};
use lingua::mcl::{legend, select, Act, Ent, Message, Modality, Node, Op, Role, Tense};
use lingua::plan::turn::Scope;
use lingua::plan::TurnReadings;

thread_local! {
    static ROUTE: Cell<bool> = const { Cell::new(false) };
}

/// Switches on this thread the reading of the form from the move's message (off: the form comes from the English
/// construction of the line, as before).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn set_message_route(on: bool) {
    ROUTE.with(|r| r.set(on));
}

/// Whether [`set_message_route`] is on.
pub(crate) fn message_route() -> bool {
    ROUTE.with(Cell::get)
}

/// The label a lifted form carries in the trace, where a constructed one carries the name of its construction.
pub(super) const LABEL: &str = "message";

/// The form of the one direct move of the one best turn, when its message is one of the shapes below. A turn with a
/// tie, a gap, a cut search or more than one move lifts nothing: those lines are not this route's.
pub(super) fn form_of_turn(graph: &TurnReadings) -> Option<(String, Form)> {
    let turn = graph.only()?;
    let [mv] = turn.moves.as_slice() else { return None };
    if mv.scope != Scope::Direct || turn.confidence < 50 || mv.meaning.validate().is_err() {
        return None;
    }
    form_of(&mv.meaning).map(|form| (LABEL.to_owned(), form))
}

/// What a description names: the concept, its count, whether the hearer knows it and whose it is.
struct Named {
    concept: lingua::mcl::Concept,
    count: Option<u16>,
    owned_by_speaker: bool,
}

fn named(m: &Message, node: Option<&Node>) -> Option<Named> {
    let Node::En(Ent::Desc { concept, count, of, .. }) = node? else { return None };
    let owned_by_speaker = of.is_some_and(|id| m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)));
    Some(Named { concept: *concept, count: *count, owned_by_speaker })
}

/// The form a message is, or `None`.
pub(super) fn form_of(m: &Message) -> Option<Form> {
    // "Is the inn open?" is the negation of "shut": the only shape that may stand under a `Not`.
    let (ev, wrapped) = select::root_event(m)?;
    let negated = match wrapped {
        None => false,
        Some(Op::Not) => true,
        Some(_) => return None,
    };
    let concept = select::event_concept(m, ev)?;
    let event = legend::name_of(concept);
    let Node::Ev { attrs, .. } = m.nodes.get(usize::from(ev.0))? else { return None };
    let neg = negated || attrs.negative;
    // A question about the present, without a modal: "Did you sell bread?", "How much did it cost?", "Could you sell
    // bread?" and a habit or plan are other questions and are no form here. A promise looks ahead by its nature.
    let present = attrs.tense.is_none_or(|(tense, _)| tense == Tense::Now) && attrs.modality == Modality::None;
    if !present && m.act != Act::Promise {
        return None;
    }
    let role = |r: Role| select::role(m, ev, r);
    let asked = |r: Role| matches!(role(r), Some(Node::En(Ent::Asked)));
    let is = |r: Role, who: Ent| role(r) == Some(&Node::En(who));
    let thing = |r: Role| named(m, role(r));
    let kind = |n: &Named| legend::name_of(n.concept);
    // The English concept of a named thing: none when the language has no word for it, and then nothing is lifted.
    let item = |n: Option<Named>| -> Option<Option<Concept>> {
        match n {
            None => Some(None),
            Some(n) => from_mcl(n.concept).map(Some),
        }
    };
    let shut = role(Role::Quality).and_then(|q| quality_is(q, "Shut")) == Some(true);
    if neg && !shut {
        return None;
    }
    let count = |n: &Option<Named>| n.as_ref().and_then(|n| n.count).map(u32::from);
    let goods = |action: Goods| {
        let n = thing(Role::Theme);
        let counted = count(&n);
        Some(Form::Goods { action, item: item(n)?, count: counted })
    };
    match (m.act, event) {
        // Goods: what a thing costs, how many there are, whether they are had, sold or asked to be bought.
        (Act::AskWh, "Cost") if asked(Role::Amount) && !neg => goods(Goods::Price),
        (Act::AskIf, "Cost") if !neg && role(Role::Theme).is_some() => goods(Goods::CheckQuantity),
        (Act::AskWh, "Have") if asked(Role::Amount) && is(Role::Agent, Ent::Addressee) => goods(Goods::Stock),
        (Act::AskIf, "Have") if is(Role::Agent, Ent::Addressee) && thing(Role::Theme).is_some_and(|n| kind(&n) != "Job") =>
            goods(Goods::Available),
        (Act::AskIf, "Sell") if is(Role::Agent, Ent::Addressee) && !neg => goods(Goods::ForSale),
        (Act::AskIf, "Buy") if is(Role::Agent, Ent::Addressee) && !neg => {
            let owned = thing(Role::Theme).is_some_and(|n| n.owned_by_speaker);
            goods(if owned { Goods::BidOwned } else { Goods::Bid })
        }
        (Act::Promise, "Take") if is(Role::Agent, Ent::Speaker) && !neg => goods(Goods::Take { pair: false }),
        // Work: whether there are jobs, whether the place hires, the speaker's own need of a job.
        (Act::AskIf, "Know") if is(Role::Agent, Ent::Addressee) && thing(Role::Topic).is_some_and(|n| kind(&n) == "Job") =>
            Some(Form::Notice(Notice::Jobs)),
        (Act::AskIf, "Have") if is(Role::Agent, Ent::Addressee) && thing(Role::Theme).is_some_and(|n| kind(&n) == "Job") =>
            Some(Form::Notice(Notice::HiringHere)),
        (Act::Assert, "Need") if is(Role::Agent, Ent::Speaker) && thing(Role::Theme).is_some_and(|n| kind(&n) == "Job") =>
            Some(Form::Notice(Notice::NeedWork)),
        (Act::Request, "Open") => {
            let place = thing(Role::Theme).and_then(|n| from_mcl(n.concept)).filter(|c| *c != Concept::Place);
            Some(Form::Work(Work::Open(place)))
        }
        // Place: who owns it, when it is open, where it is, where the one asked lives.
        (Act::AskWh, "Own") if asked(Role::Agent) => Some(match thing(Role::Theme).filter(|n| kind(n) != "Place") {
            Some(n) => Form::Work(Work::Owner(from_mcl(n.concept)?)),
            None => Form::SiteOwner,
        }),
        (Act::AskIf | Act::AskWh, "Be") if neg && shut => {
            let when = match role(Role::Time) {
                Some(Node::En(Ent::Asked)) => Hours::Opening,
                Some(t) if quality_is(t, "Night") == Some(true) => Hours::Night,
                _ => Hours::Now,
            };
            Some(match thing(Role::Theme).filter(|n| kind(n) != "Place") {
                Some(n) => Form::Work(Work::Hours { place: Some(from_mcl(n.concept)?), when }),
                None => Form::SiteHours(when),
            })
        }
        (Act::AskWh, "Be") if asked(Role::Place) => {
            let place = thing(Role::Theme).and_then(|n| from_mcl(n.concept)).filter(|c| *c != Concept::Place);
            Some(Form::Route { query: Route::Location, destination: place })
        }
        (Act::AskIf, "Be") if !neg && role(Role::Quality).and_then(|q| quality_is(q, "Near")) == Some(true) => {
            let place = thing(Role::Theme).and_then(|n| from_mcl(n.concept)).filter(|c| *c != Concept::Place);
            Some(Form::Route { query: Route::Near, destination: place })
        }
        (Act::AskWh, "Live") if is(Role::Agent, Ent::Addressee) && asked(Role::Place) => Some(Form::Residence(Residence::Where)),
        _ => None,
    }
}

/// Whether a quality or time node is the legend concept of the given name.
fn quality_is(node: &Node, name: &str) -> Option<bool> {
    match node {
        Node::En(Ent::Desc { concept, .. }) => Some(legend::name_of(*concept) == name),
        _ => None,
    }
}

#[cfg(test)]
#[path = "lift_tests.rs"]
mod lift_tests;
