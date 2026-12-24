//! Read-only projections of a message for the town (docs/lingua.md 22.22, contract C7): what a line asks, read from
//! the roles of its typed meaning and nothing else, so that every route that needs the same fact reads it from here.
//! `purchase` is the one core behind `buying::asked`; `issuer` names which question about an order or a wage a row
//! of `common.rs` is asked. Neither moves a coin, quotes a price or looks at words.
use std::cell::Cell;

use lingua::mcl::select;
use lingua::mcl::{legend, Act, Concept, Ent, Message, Node, NodeId, Op, Role};

use super::families::{who_ent, Ask, Event, Who};

thread_local! {
    static NATIVE: Cell<bool> = const { Cell::new(false) };
}

/// Switches the new route of the purchase intent on this thread (off: the older route decides through the plan of
/// the message, `speech/interpret.rs`). The projection itself is the same either way.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn set_native(on: bool) {
    NATIVE.with(|n| n.set(on));
}

/// Whether [`set_native`] is on.
pub(crate) fn native() -> bool {
    NATIVE.with(Cell::get)
}

/// What the buyer is offered to buy: any goods ("something", nothing named, "What do you want to buy?") or a kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Theme {
    Open,
    Named(Concept),
}

/// The question "Would you buy from me?" as the message holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Purchase {
    /// The one who would buy is the one asked (a wish of the addressee, or the addressee as the buyer).
    pub buyer_is_listener: bool,
    /// The goods come from the speaker or from nobody named.
    pub source_is_speaker_or_open: bool,
    pub theme: Theme,
    pub act: Act,
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// Whether the message asks the one spoken to if they would buy from the one who speaks, and for what. `unread`:
/// some word of the line is not known, so goods nobody can name are a word to ask about, not goods left open.
/// `None` for any other line: another buyer, goods from somebody else, a past, dated, negated or habitual purchase,
/// a report of a wish, a statement.
pub(crate) fn purchase(m: &Message, unread: bool) -> Option<Purchase> {
    // "What do you want to buy?" asks for the same thing as "Do you want to buy something?".
    let which = match m.act {
        Act::AskIf => false,
        Act::AskWh => true,
        _ => return None,
    };
    let you = Node::En(Ent::Addressee);
    // "Do you want to buy ...?" is the wish of the one asked over the event; "Do you buy ...?" the event.
    let (event, wish) = match select::root_event(m)? {
        (event, None) => (event, false),
        (event, Some(Op::Wants)) => {
            let (holder, wanted) = select::wants_over(m)?;
            if wanted != event || *node(m, holder)? != you {
                return None;
            }
            (event, true)
        }
        _ => return None,
    };
    let Node::Ev { .. } = node(m, event)? else { return None };
    // The bid policy only answers an unqualified inquiry. Plans, habits and questions
    // about a dated or ongoing purchase retain their own projection in the caller.
    let concept = select::event_concept(m, event)?;
    // What is wished for is to come by its nature: the future the reader implies there is no plan of its own.
    let mut asked_event = node(m, event)?.clone();
    if let (true, Node::Ev { attrs, .. }) = (wish, &mut asked_event) {
        if matches!(attrs.tense, Some((lingua::mcl::Tense::Future, _))) {
            attrs.tense = None;
        }
    }
    // "Do you take hides?": one who takes a ware in buys it. Coins taken are a way of paying, not a ware.
    let takes = legend::name_of(concept) == "Take"
        && matches!(&asked_event, Node::Ev { attrs, .. } if !attrs.negative && attrs.aspect != Some(lingua::mcl::Aspect::Done) && !matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))))
        && matches!(select::role(m, event, Role::Theme), Some(Node::En(Ent::Desc { concept: c, .. }))
            if *c != lingua::concepts::Concept::Coin.mcl() && lingua::concepts::from_mcl(*c).is_some_and(crate::answers::fallback::can_be_had))
        && [Role::Place, Role::Goal, Role::Recipient].into_iter().all(|r| select::role(m, event, r).is_none());
    if takes {
        if let Node::Ev { concept, .. } = &mut asked_event {
            *concept = legend::concept("Buy")?;
        }
    }
    if !(takes || legend::name_of(concept) == "Buy") || !crate::speech::default_tongue().immediate_transaction(&asked_event) {
        return None;
    }
    let role = |r: Role| select::role(m, event, r);
    // "Do you want me to buy ...?" has another buyer.
    match role(Role::Agent) {
        Some(buyer) if *buyer != you => return None,
        None if !wish => return None,
        _ => {}
    }
    // Goods from somebody else ("from the inn") are not offered by the one who asks.
    if !matches!(role(Role::Source), None | Some(Node::En(Ent::Speaker | Ent::Unknown))) {
        return None;
    }
    let theme = match role(Role::Theme) {
        Some(Node::En(Ent::Asked)) => which.then_some(Theme::Open),
        _ if which => None,
        None => Some(Theme::Open),
        Some(Node::En(Ent::Unknown)) => (!unread).then_some(Theme::Open),
        // "something"; "the thing" points at one thing and is not this question
        Some(Node::En(Ent::Desc { concept, given, .. })) if legend::name_of(*concept) == "Thing" => (!given).then_some(Theme::Open),
        Some(Node::En(Ent::Desc { concept, .. })) => Some(Theme::Named(*concept)),
        _ => None,
    }?;
    Some(Purchase { buyer_is_listener: true, source_is_speaker_or_open: true, theme, act: m.act })
}

/// Which question about an order or a wage a line asks of the one spoken to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IssuerQuery {
    /// "Who told you to do the job?": the author of the order the asked holds.
    Told,
    /// "Who asked you?": the same order, asked as a request. Only a resident that holds an order answers.
    Asked,
    /// "Who paid you?": whom the wage came from.
    Paid,
}

/// The issuer question the event is, from its roles and tense alone. Whether the one asked holds an order
/// (`last_order`) is a precondition of the domain and is kept by the caller.
pub(crate) fn issuer(a: &Ask, e: &Event) -> Option<IssuerQuery> {
    let agent = who(a, e, Role::Agent);
    let me = |r| who(a, e, r) == Who::Me;
    // "Who told you that?" has a person or a record as topic, not a job.
    if e.is("Tell") && e.past() && agent == Who::Asked && matches!(who(a, e, Role::Topic), Who::Kind(c) if legend::name_of(c) == "Job") {
        return Some(IssuerQuery::Told);
    }
    if e.is("Ask") && e.past() && agent == Who::Asked && (me(Role::Patient) || me(Role::Recipient)) {
        return Some(IssuerQuery::Asked);
    }
    // "Did you pay me?" has the one asked as the payer.
    if e.is("Pay") && e.past() && m_asks_if(e) && agent != Who::Me && (me(Role::Recipient) || me(Role::Patient)) {
        return Some(IssuerQuery::Paid);
    }
    None
}

fn m_asks_if(e: &Event) -> bool {
    matches!(e.m.act, Act::AskIf)
}

/// The node that fills a role of the event, by `select::role` on the event the message holds at its root (under a `Not`
/// or alone, as `Event::of` takes it). An event taken at another node (`Event::at`) is read from its own roles.
pub(crate) fn filler<'m>(e: &Event<'m>, r: Role) -> Option<&'m Node> {
    match select::root_event(e.m) {
        Some((ev, None | Some(Op::Not))) if select::event_concept(e.m, ev) == Some(e.concept) => select::role(e.m, ev, r),
        _ => e.node(r),
    }
}

/// The slot as `Who`; `Other` when the role is empty.
pub(crate) fn who(a: &Ask, e: &Event, r: Role) -> Who {
    match filler(e, r) {
        Some(Node::En(ent)) => who_ent(a, e.m, ent),
        _ => Who::Other,
    }
}

/// Whether the role is filled.
pub(crate) fn has(e: &Event, r: Role) -> bool {
    filler(e, r).is_some()
}

/// Whether the role is what the question asks for.
pub(crate) fn asks(e: &Event, r: Role) -> bool {
    matches!(filler(e, r), Some(Node::En(Ent::Asked)))
}

/// Whether the role holds the one asked, as the message says it (`addressee`).
pub(crate) fn is_me(e: &Event, r: Role) -> bool {
    matches!(filler(e, r), Some(Node::En(Ent::Addressee)))
}
