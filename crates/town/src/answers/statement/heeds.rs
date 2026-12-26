//! What a resident says to a line that asks for a human word more than for a fact: a wrong done to the speaker, a want of
//! what it sells, help held out to it, a loss, a trouble, a doubt of its own word, a guest who comes in peace.
use lingua::marks::Quality;
use lingua::mcl::gist::Gist;
use lingua::acts::Act;
use lingua::mcl::{dict, legend, Act as MAct, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};
use lingua::say::Say;
use lingua::response::Response;
use lingua::speech_plan::SpeechPlan;
use world::About;

use super::{Reaction, Told};
use crate::answers::Said as _;
use crate::basis::Basis;

pub(super) fn asks(t: &Told, nodes: &str) -> Option<SpeechPlan> {
    let m = Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).ok()?;
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, t.reg)
}

fn fixed(t: &Told, words: Response) -> Reaction {
    Reaction { plans: vec![words.plan(t.reg)], basis: Basis::Formula, words: Some(words) }
}

fn plain(plans: Vec<SpeechPlan>) -> Reaction {
    Reaction { plans, basis: Basis::Formula, words: None }
}

/// A statement or a question of the one asked, about the one who told.
pub(super) fn put(t: &Told, act: &str, nodes: &str, name: Option<&str>) -> Option<SpeechPlan> {
    let names = if name.is_some() { " | names X" } else { "" };
    let mut m = Message::parse(&format!("mcl1 {act} sp:speaker ad:addressee c:Sure s:None | {nodes}{names}")).ok()?;
    if let Some(name) = name {
        *m.names.first_mut()? = name.to_string();
    }
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, t.reg)
}

/// Whether the trade is one the dictionary says eases the want of safety: a guard's.
pub(crate) fn guards(trade: &str) -> bool {
    crate::concepts::mcl_of_trade(trade).zip(legend::concept("Safety"))
        .is_some_and(|(trade, safety)| dict::related(trade, dict::Rel::Eases).contains(&safety))
}

/// All of a wrong told: what the one asked will do, by its trade, else who to go to.
pub(crate) fn taken_up(t: &Told) -> Option<SpeechPlan> {
    let people = &t.g.sim.world().people;
    if guards(&people.get(t.me.index())?.trade) {
        return put(t, "Promise", "n0 Ev Aid agent:n1 recipient:n2 t:fut | n1 En speaker | n2 En addressee", None);
    }
    let guard = people.iter().find(|p| p.id != t.asker && guards(&p.trade))?;
    put(t, "Assert", "n0 Ev Talk agent:n1 recipient:n2 t:now m:should | n1 En addressee | n2 En name:0", Some(&guard.name))
}

/// The first part of a deed told that is not told yet (who did it, what was taken, where, when), as the nodes of the
/// question of it; none when all are told. The reply to a wrong done and the resident's own move (`reply/own_move.rs`)
/// ask the same.
pub(crate) fn open_part(m: &Message) -> Option<&'static str> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let open = |r: Role| match roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0))) {
        Some(Node::En(e)) => *e == Ent::Unknown,
        Some(Node::Ev { .. } | Node::Nu { .. }) => false,
        _ => true,
    };
    if open(Role::Agent) {
        Some("n0 Ev Do agent:n1 theme:n2 t:past | n1 En asked | n2 En unknown")
    } else if legend::name_of(*concept) == "Steal" && open(Role::Theme) {
        Some("n0 Ev Take agent:n1 theme:n2 t:past | n1 En unknown | n2 En asked")
    } else if open(Role::Place) {
        Some("n0 Ev Happen place:n1 t:past | n1 En asked")
    } else if open(Role::Time) {
        Some("n0 Ev Happen time:n1 t:past | n1 En asked")
    } else {
        None
    }
}

/// Whether the one asked trades in the thing.
pub(super) fn sells(t: &Told, thing: Concept) -> bool {
    t.g.sim.world().people.get(t.me.index()).and_then(|p| crate::concepts::mcl_of_trade(&p.trade))
        .is_some_and(|trade| dict::related(thing, dict::Rel::SoldBy).contains(&trade))
}

/// Help held out: taken by one who wants it (no coins for coins, a want for the thing), else turned down.
pub(super) fn offered(t: &Told, thing: Option<Concept>) -> Reaction {
    let wanted = match thing {
        Some(c) if legend::name_of(c) == "Coin" => !crate::answers::exchange::can_pay(t.me, t.g),
        Some(c) => lingua::concepts::from_mcl(c)
            .is_some_and(|c| crate::answers::exchange::needs(t.me, t.g, t.now).iter().any(|n| n.concept == c)),
        None => false,
    };
    if wanted {
        plain(vec![Say::bare(Act::Accept).register(t.reg).said()])
    } else {
        fixed(t, Response::NoHelpNeeded)
    }
}

pub(crate) fn react(t: &Told, m: &Message) -> Option<Reaction> {
    if let Some(said) = super::mine::react(t, m).or_else(|| super::confided::react(t, m)) {
        return Some(said);
    }
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let is = |id: NodeId, e: &Ent| matches!(node(id), Some(Node::En(x)) if x == e);
    let sorry = || crate::reply::reaction::acknowledge(Quality::Bad, t.reg);
    // "I don't believe you.", "I don't know what to do."
    if let Some(Node::Op { op: Op::Not, args }) = m.nodes.first() {
        return match node(*args.first()?)? {
            Node::Ev { concept, roles, .. } if legend::name_of(*concept) == "Believe" && roles.iter().any(|(r, id)| *r == Role::Agent && is(*id, &Ent::Speaker)) =>
                Some(fixed(t, Response::Deny { why: false, about: None })),
            Node::Op { op: Op::Knows, args } if is(*args.first()?, &Ent::Speaker)
                && matches!(node(*args.get(1)?), Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "Do" && roles.iter().any(|(r, id)| *r == Role::Agent && is(*id, &Ent::Speaker))) =>
                Some(plain(vec![asks(t, "n0 Ev Happen topic:n1 t:past | n1 En asked")?])),
            _ => None,
        };
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| match node(*id) {
        Some(Node::En(e)) => Some(e),
        _ => None,
    });
    let kind = |r: Role| match at(r) {
        Some(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(legend::name_of(*concept)),
        _ => None,
    };
    let i = at(Role::Agent) == Some(&Ent::Speaker);
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    let name = legend::name_of(*concept);
    if attrs.negative || m.act != MAct::Assert && m.act != MAct::Offer {
        return None;
    }
    let thing = |r: Role| match at(r) {
        Some(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    };
    let proposed = m.act == MAct::Offer || matches!(attrs.modality, Modality::Can | Modality::May | Modality::Intend);
    // of the speaker, or theirs: "me", "my bag"
    let mine = |r: Role| match at(r) {
        Some(Ent::Speaker) => true,
        Some(Ent::Desc { of: Some(o), .. }) => is(*o, &Ent::Speaker),
        _ => false,
    };
    let wrong = {
        let mut deed = Gist::new(name);
        deed.patient = world::Who::Someone;
        deed.wrong()
    };
    match name {
        // A wrong told: a word for it, then the first part not told yet; with all told, what is done about it.
        _ if past && wrong && !i && at(Role::Agent) != Some(&Ent::Addressee) && [Role::Patient, Role::Theme, Role::Recipient].into_iter().any(mine) => {
            let next = match open_part(m) {
                Some(nodes) => asks(t, nodes),
                None => taken_up(t),
            };
            Some(plain(std::iter::once(sorry()).chain(next).collect()))
        }
        // "I need a good knife.", said to one who sells knives; what the town keeps by the piece is answered from the stock, with its price
        "Need" if i && !past => {
            let counted = |c: Concept| lingua::concepts::from_mcl(c).and_then(|w| crate::reply::kind_for(w, t.me, t.g, true)).is_some() && t.g.living.is_some();
            let wanted = thing(Role::Theme).filter(|c| sells(t, *c) && !counted(*c))?;
            let offer = put(t, "Offer", &format!("n0 Ev Sell agent:n1 recipient:n2 theme:n3 t:now m:can | n1 En speaker | n2 En addressee | n3 En D {}", legend::name_of(wanted)), None)?;
            Some(plain(vec![offer]))
        }
        // "I can lend you five coins."
        "Lend" | "Give" if i && !past && proposed && at(Role::Recipient) == Some(&Ent::Addressee) => Some(offered(t, thing(Role::Theme))),
        // "My father died.", "I lost my brother."
        "Die" if [Role::Agent, Role::Theme, Role::Patient].into_iter().any(mine) && !i => Some(plain(vec![sorry()])),
        "Lose" if i && mine(Role::Theme) && super::lost_someone(m) => Some(plain(vec![sorry()])),
        // "I have a problem with my neighbour."
        "Have" if i && kind(Role::Theme) == Some("Trouble") => Some(plain(vec![asks(t, "n0 Ev Happen topic:n1 t:past | n1 En asked")?])),
        // "I have a letter for you."
        "Have" if i && kind(Role::Theme) == Some("Letter") => Some(fixed(t, Response::Appreciate)),
        "Miss" if i && !past => Some(plain(vec![sorry()])),
        // "It smells great in here."
        "Smell" if matches!(kind(Role::Quality), Some("Good" | "Great" | "Better")) => Some(fixed(t, Response::Appreciate)),
        // "That sounds fair."
        "Seem" if matches!(at(Role::Theme), None | Some(Ent::Unknown)) && matches!(kind(Role::Quality), Some("Good" | "Great" | "Honest" | "Right" | "Fair")) => Some(fixed(t, Response::Agreed)),
        // "I come in peace.": neither where from nor where to
        "Come" if i && matches!(attrs.tense, None | Some((Tense::Now, _))) && at(Role::Source).is_none() && at(Role::Goal).is_none() => Some(fixed(t, Response::Welcome)),
        _ => None,
    }
}
