//! "Do you want to buy something?": whether the one asked would buy, decided from what this resident
//! believes it lacks and whether it can pay (packet P15, docs/lingua.md section 22).
//!
//! The question is read from its message, so every wording with the same buyer and the same open goods
//! is one question. It is a question only: nothing here quotes a price, opens an offer or moves a coin.
//! What was spoken of before never fills goods the speaker left open.
use kernel::{GameTime, PersonId};
use lingua::english::{Concept, Register, SpeechPlan};
use lingua::english::lead::Response;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Content};
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};

use super::exchange;
use crate::speech::Ground;

/// What the question offers the one asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Offered {
    /// "something", "anything", or nothing named.
    Unsaid,
    /// A kind that was named, as the plan of the line holds it.
    Named,
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// Whether the line asks the one spoken to if they would buy from the one who speaks. `unread`: some
/// word of the line is not known, so goods nobody can name are a word to ask about, not goods left open.
pub(crate) fn asked(m: &Message, unread: bool) -> Option<Offered> {
    // "What do you want to buy?" asks for the same thing as "Do you want to buy something?".
    let which = match m.act {
        MAct::AskIf => false,
        MAct::AskWh => true,
        _ => return None,
    };
    // "Do you want to buy ...?" is the wish of the one asked over the event; "Do you buy ...?" the event.
    let (holder, event) = match m.nodes.first()? {
        Node::Op { op: Op::Wants, args } => {
            let [holder, event] = args.as_slice() else { return None };
            (Some(node(m, *holder)?), node(m, *event)?)
        }
        event => (None, event),
    };
    let you = Node::En(Ent::Addressee);
    if holder.is_some_and(|h| *h != you) {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = event else { return None };
    // The bid policy only answers an unqualified inquiry. Plans, habits and questions
    // about a dated or ongoing purchase retain their own projection in the caller.
    if legend::name_of(*concept) != "Buy"
        || attrs.negative
        || !matches!(attrs.tense, None | Some((Tense::Now, None | Some(0))))
        || attrs.aspect.is_some()
        || attrs.modality != Modality::None
        || roles.iter().any(|(r, _)| matches!(r, Role::Time | Role::Until))
    {
        return None;
    }
    let role = |want: Role| roles.iter().find(|(r, _)| *r == want).and_then(|(_, id)| node(m, *id));
    // "Do you want me to buy ...?" has another buyer.
    match role(Role::Agent) {
        Some(buyer) if *buyer != you => return None,
        None if holder.is_none() => return None,
        _ => {}
    }
    // Goods from somebody else ("from the inn") are not offered by the one who asks.
    if !matches!(role(Role::Source), None | Some(Node::En(Ent::Speaker | Ent::Unknown))) {
        return None;
    }
    match role(Role::Theme) {
        Some(Node::En(Ent::Asked)) => which.then_some(Offered::Unsaid),
        _ if which => None,
        None => Some(Offered::Unsaid),
        Some(Node::En(Ent::Unknown)) => (!unread).then_some(Offered::Unsaid),
        // "something"; "the thing" points at one thing and is not this question
        Some(Node::En(Ent::Desc { concept, given, .. })) if legend::name_of(*concept) == "Thing" => (!given).then_some(Offered::Unsaid),
        Some(Node::En(Ent::Desc { .. })) => Some(Offered::Named),
        _ => None,
    }
}

/// The named goods as a question for a bid, with the owner and the number that were said.
pub(crate) fn for_bid(c: &Content) -> Option<Content> {
    let what = if c.pred == Concept::Want { &c.patient } else { &c.thing };
    let Arg::Thing { concept, .. } = what else { return None };
    crate::reply::kind_of(*concept)?;
    let mut k = Content::new(Concept::Buy);
    k.agent = Arg::Addressee;
    k.patient = Arg::Speaker;
    k.thing = what.clone();
    k.owner = c.owner.clone();
    k.qty = c.qty;
    Some(k)
}

/// The answer when no goods were named. A resident that believes it lacks something and can pay names
/// the thing; one that lacks nothing it knows of asks what is offered; one that cannot pay or does not
/// care to deal declines with the same words, so that the words never tell which of the two it was.
pub(crate) fn answer(me: PersonId, g: &Ground, now: GameTime, reg: Register, willing: bool) -> SpeechPlan {
    if !willing || !exchange::can_pay(me, g) {
        return Response::NotBuying.plan(reg);
    }
    match exchange::needs(me, g, now).first() {
        Some(need) => Say::new(Act::Assert, Concept::Want).agent(Np::Speaker)
            .thing(Np::Bare(Concept::Buy)).patient(Np::Bare(need.concept)).register(reg).plan(),
        None => Response::AskGoods.plan(reg),
    }
}
