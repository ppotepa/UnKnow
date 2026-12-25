//! What a line means to the one who hears it (switch `appraise`): the wrong it tells of, whose it is, how grave, whether it is news.
//! The reply (`reply/compose.rs`), the bond and what is kept in memory read one appraisal and not the verb of the line.
use kernel::{GameTime, PersonId};
use know::claim::Claim;
use lingua::mcl::gist::Gist;
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{Act, Ent, Message, Node, NodeId, Role, Tense};
use world::About;

use crate::speech::Ground;

/// Who has a part in a wrong, seen from the talk it is told in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Party {
    Speaker,
    Hearer,
    Named(PersonId),
    Someone,
    Unknown,
}

/// A wrong a line tells of. `deed` is a name of the legend.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wrong {
    pub by: Party,
    pub to: Party,
    pub deed: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Novelty {
    New,
    Held,
    Contradicts,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Appraisal {
    /// What the line does to the hearer (`slight::classify`).
    pub slight: Option<crate::slight::Kind>,
    /// The wrong it tells of, after `wrongdoing::normalise`.
    pub wrong: Option<Wrong>,
    /// `world::About::gravity` of the deed as normalised, 0 to 4.
    pub gravity: u8,
    /// The trade of the hearer answers for such a wrong (`answers::statement::heeds::guards`).
    pub duty: bool,
    pub novelty: Novelty,
    /// `interest::interest_in_message`, 0 to 100.
    pub interest: u8,
}

/// Who a role of the message is.
fn party(m: &Message, id: NodeId, g: &Ground) -> Party {
    let Some(Node::En(e)) = m.nodes.get(usize::from(id.0)) else { return Party::Unknown };
    match e {
        Ent::Speaker => Party::Speaker,
        Ent::Addressee => Party::Hearer,
        Ent::Person(p) => Party::Named(PersonId(*p)),
        Ent::Name(k) => m.names.get(usize::from(*k)).and_then(|n| g.sim.world().people.iter().find(|p| p.name == *n))
            .map_or(Party::Someone, |p| Party::Named(p.id)),
        // "my purse": the wrong is done to whose it is
        Ent::Desc { of: Some(h), .. } => party(m, *h, g),
        Ent::Desc { concept, .. } if legend::get(*concept).is_some_and(|c| matches!(c.class, Class::Person | Class::Trade)) => Party::Someone,
        _ => Party::Unknown,
    }
}

/// The wrong a message tells as done, with its gravity.
fn told(m: &Message, g: &Ground) -> Option<(Wrong, u8)> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if m.act != Act::Assert || attrs.negative || !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let beast = roles.iter().filter(|(r, _)| matches!(r, Role::Theme | Role::Patient)).any(|(_, id)| matches!(m.nodes.get(usize::from(id.0)),
        Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) if legend::get(*concept).is_some_and(|c| c.class == Class::Animal)));
    let name = legend::name_of(*concept);
    let mut deed = Gist::new(name);
    deed.patient = world::Who::Someone;
    if !deed.wrong() || (beast && matches!(name, "Kill" | "Attack")) {
        return None;
    }
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).map(|(_, id)| *id);
    let by = match role(Role::Agent) {
        Some(id) => match party(m, id, g) {
            Party::Unknown => Party::Someone,
            by => by,
        },
        None => Party::Unknown,
    };
    let to = [Role::Patient, Role::Recipient, Role::Theme, Role::Source].into_iter()
        .filter_map(|r| role(r).map(|id| party(m, id, g)))
        .find(|p| !matches!(p, Party::Unknown) && *p != by)
        .unwrap_or(Party::Unknown);
    Some((Wrong { by, to, deed: name }, deed.gravity()))
}

/// Whether the hearer held the thing told, or holds what speaks against it.
fn novelty(m: &Message, by: PersonId, to: PersonId, g: &Ground) -> Novelty {
    let mut named = m.clone();
    for node in &mut named.nodes {
        match node {
            Node::En(e @ Ent::Speaker) => *e = Ent::Person(by.0),
            Node::En(e @ Ent::Addressee) => *e = Ent::Person(to.0),
            _ => {}
        }
    }
    match Claim::try_from_message_wide(&named) {
        Ok(claim) if g.soc.minds.held(to, &claim).is_some() => Novelty::Held,
        Ok(claim) if g.soc.minds.contradicting_held(to, &claim).is_some() => Novelty::Contradicts,
        _ => Novelty::New,
    }
}

/// The appraisal of `m`, said by `by` to `to`.
pub(crate) fn appraise(m: &Message, by: PersonId, to: PersonId, g: &Ground, _now: GameTime) -> Appraisal {
    let m = &crate::wrongdoing::normalise(m, by, to, g);
    let (wrong, gravity) = told(m, g).map_or((None, 0), |(w, gravity)| (Some(w), gravity));
    Appraisal {
        slight: crate::slight::classify_with(m, by, to, true),
        wrong,
        gravity,
        duty: wrong.is_some() && g.sim.world().people.get(to.index()).is_some_and(|p| crate::answers::statement::heeds::guards(&p.trade)),
        novelty: novelty(m, by, to, g),
        interest: crate::interest::interest_in_message(to, m, g),
    }
}
