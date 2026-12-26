//! What agreement means (docs/lingua.md 22.23): a record answers a question when it is the same event, or one the dictionary
//! calls a kind of the event asked, and every role the question gives is filled by something that agrees. A role the record
//! does not name by that name is found by the filler among the record's arguments the question does not use (the subject of
//! "to be" is the agent of one message and the theme of the other). A slot the question leaves open ("anything", "anyone",
//! "someone") agrees with any filler, and the record must fill it. A kind agrees with its own kinds by the world's files. No
//! rule here names a concept.
use lingua::mcl::dict;
use worldgraph::{graph, Named};

use super::*;

/// The roles that carry who or what an event is about, and so may stand for each other between two messages.
fn core(r: Role) -> bool {
    matches!(r, Role::Agent | Role::Patient | Role::Theme)
}

/// Whether a record's kind is the kind asked or one of its kinds by the world's files (the record is a boar, the question an animal).
pub(super) fn kind_under(record: MConcept, asked: MConcept) -> bool {
    let g = graph();
    let node = |c: MConcept| match g.named("legend", lingua::mcl::legend::name_of(c)) {
        Some(Named::Concept(n)) => Some(n),
        _ => None,
    };
    match (node(record), node(asked)) {
        (Some(r), Some(a)) => g.under(r, &g.node(a).id),
        _ => false,
    }
}

/// Whether a description names no kind in particular: "anything" and "anyone" read as the kind at the top of the files' chain.
fn open_kind(e: &Ent) -> bool {
    let Ent::Desc { concept, count: None, qualities, of: None, given: false } = e else { return false };
    let g = graph();
    qualities.is_empty() && matches!(g.named("legend", lingua::mcl::legend::name_of(*concept)), Some(Named::Concept(n)) if g.node(n).parent.is_none())
}

pub(super) fn open_slot(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Unknown)) || matches!(n, Node::En(e) if open_kind(e))
}

fn requested_kind(q: &Query, record: &Message, answer: Option<&Node>, wh: lingua::acts::Wh) -> bool {
    use lingua::acts::Wh;
    use lingua::mcl::legend::{self, Class};
    let class = |concept| legend::get(concept).filter(|entry| entry.name != "Person").map(|entry| entry.class);
    let known_name = |key| record.names.get(usize::from(key)).is_some_and(|name| {
        let world = q.g.sim.world();
        let same = |other: &str| other.eq_ignore_ascii_case(name);
        let people = world.people.iter().filter(|person| same(&person.name)).count();
        let places = world.places.iter().filter(|place| same(&place.name)).count();
        match wh {
            Wh::Who | Wh::Whose => people == 1 && places == 0,
            Wh::Where => places == 1 && people == 0,
            _ => false,
        }
    });
    let entity = match answer {
        Some(Node::En(e)) => Some(e),
        _ => None,
    };
    let category = match entity {
        Some(Ent::Desc { concept, .. } | Ent::Kind(concept)) => class(*concept),
        _ => None,
    };
    match wh {
        Wh::Who | Wh::Whose => matches!(entity, Some(Ent::Speaker | Ent::Addressee))
            || matches!(entity, Some(Ent::Person(id)) if *id == q.me.0 || *id == q.asker.0 || q.g.sim.world().people.get(*id as usize).is_some())
            || matches!(entity, Some(Ent::Name(key)) if known_name(*key))
            || matches!(category, Some(Class::Person | Class::Trade)),
        Wh::Where => matches!(entity, Some(Ent::Place(id)) if q.g.sim.world().places.get(*id as usize).is_some())
            || matches!(entity, Some(Ent::Name(key)) if known_name(*key))
            || category == Some(Class::Place),
        Wh::When | Wh::HowMuch | Wh::HowMany | Wh::What | Wh::Why => filled(q, record, answer),
    }
}

fn filled(q: &Query, record: &Message, r: Option<&Node>) -> bool {
    match r {
        Some(Node::En(e)) => who(q, record, e) != Who::Open,
        Some(Node::Nu { .. }) => true,
        _ => false,
    }
}

/// Whether the record's event answers the question's: the same, or a kind of it by the dictionary.
pub(super) fn event_agrees(asked: MConcept, held: MConcept) -> bool {
    // A kind of the event stands for it only when the question's event is a general one ("What did you do?").
    asked == held || (general(asked) && dict::is_a(held, asked) && !lingua::mcl::implied::is_state(held))
}

/// Kinds that agree: the same, a kind of it by the world's files, or an alias the files cannot say (the notice and its reward).
pub(super) fn same_kind(asked: MConcept, held: MConcept) -> bool {
    // The world's files give no kind relation between the three names of what the board posts, so they are one family here.
    const ALIASES: [&[&str]; 1] = [&["Notice", "Reward", "Job"]];
    let (a, b) = (lingua::mcl::legend::name_of(asked), lingua::mcl::legend::name_of(held));
    a == b || kind_under(held, asked) || ALIASES.iter().any(|f| f.contains(&a) && f.contains(&b))
}

/// Whether what the question gives for a slot agrees with the record's.
pub(super) fn agrees(q: &Query, asked: &Who, held: &Who) -> bool {
    let world = q.g.sim.world();
    match (asked, held) {
        (Who::Open, _) => true,
        (_, Who::Open) => false,
        (Who::Kind(a), Who::Kind(b)) => same_kind(*a, *b),
        // A description or a kind of the canon, and the entry itself: the entry is of that concept.
        (Who::Kind(k), Who::Canon(id)) | (Who::Canon(id), Who::Kind(k)) => {
            world.canon.entry(world::canon::CanonId(*id)).is_some_and(|e| e.concept == lingua::mcl::legend::name_of(*k))
        }
        (Who::Name(n), Who::Person(p)) | (Who::Person(p), Who::Name(n)) => super::held::is_named(q, *p, n),
        (Who::Name(n), Who::Place(p)) | (Who::Place(p), Who::Name(n)) => world.places.iter().any(|x| x.id.0 == *p && &x.name == n),
        // Two names of a person: the same, or the first name of one full name when no other person has it.
        (Who::Name(a), Who::Name(b)) => {
            let first = |n: &str| n.split_whitespace().next().unwrap_or("").to_string();
            a == b || (first(b) == *a && world.people.iter().filter(|p| first(&p.name) == *a).count() == 1)
        }
        (a, b) => a == b,
    }
}

/// Whether a record says of its subject every quality an open question asks for ("the richest person").
fn qualified(asked: &Ent, held: &Ent) -> bool {
    match asked {
        Ent::Desc { qualities, .. } if !qualities.is_empty() => matches!(held, Ent::Desc { qualities: q, .. } if qualities.iter().all(|x| q.contains(x))),
        _ => true,
    }
}

/// The roles that say where an event is, comes from or goes to: the legend's signature of the event orders them.
fn place_class(r: Role) -> bool {
    matches!(r, Role::Place | Role::Source | Role::Goal)
}

/// The role of the record that a role of the question stands for when the record has none of that name: a core role for a core
/// role (the first the question does not use), a role of place for a role of place, in the order the legend's signature of the
/// record's event gives (`agent goal [source]`). The one function that says which roles are the same slot.
fn other_name(role: Role, event: MConcept, roles: &[(Role, NodeId)], used: &dyn Fn(Role) -> bool) -> Option<(Role, NodeId)> {
    if core(role) {
        return roles.iter().find(|(r, _)| core(*r) && !used(*r)).copied();
    }
    if !place_class(role) {
        return None;
    }
    let sig = lingua::mcl::legend::signature(event);
    let order: Vec<Role> = sig.needs.iter().flatten().chain(sig.may.iter()).copied().filter(|r| place_class(*r)).collect();
    let rank = |r: Role| order.iter().position(|x| *x == r).unwrap_or(order.len());
    roles.iter().filter(|(r, _)| place_class(*r) && !used(*r)).min_by_key(|(r, _)| rank(*r)).copied()
}

/// How much of a question a record covers. A record that contradicts the question covers nothing: it is no candidate.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Coverage {
    /// The roles the question gives that the record agrees with, the asked one among them when it is filled.
    pub met: usize,
    /// Whether the record fills the role asked for; true of a yes-or-no question, which asks for none.
    pub asked: bool,
    /// The restrictions of the question the record says nothing of.
    pub dropped: Vec<Role>,
}

impl Coverage {
    pub(super) fn whole() -> Coverage {
        Coverage { met: 0, asked: true, dropped: Vec::new() }
    }

    /// Whether the record answers the question as it was asked.
    pub(crate) fn is_whole(&self) -> bool {
        self.asked && self.dropped.is_empty()
    }

    /// The order of candidates: the asked role filled first, then the fewest restrictions left out, then the most said of the rest.
    pub(super) fn order(&self) -> (bool, usize, std::cmp::Reverse<usize>) {
        if self.is_whole() {
            return (false, 0, std::cmp::Reverse(0));
        }
        (!self.asked, self.dropped.len(), std::cmp::Reverse(self.met))
    }
}

/// Whether a role only narrows a deed that is whole without it ("for farmers", "today", "here"): a role any deed may carry, or a
/// place and a time that the event's own signature does not name.
fn restricts(event: MConcept, role: Role) -> bool {
    match role {
        Role::Beneficiary | Role::Purpose | Role::Side => true,
        Role::Place | Role::Time => {
            let own = lingua::mcl::legend::signature(event);
            !own.needs.iter().flatten().chain(&own.may).any(|r| *r == role)
        }
        _ => false,
    }
}

/// Whether the record is of the same event and every role of `used` the question gives agrees and the asked role is filled.
pub(super) fn roles_agree(q: &Query, question: &Message, record: &Message, used: &dyn Fn(Role) -> bool) -> bool {
    coverage(q, question, record, used).is_some_and(|c| c.is_whole())
}

/// What the record covers of the question, none when it is of another event or contradicts a role the question gives. A restriction
/// is left out only when the record is silent of it, two other roles are met and neither is hedged or denied.
/// A yes-or-no question takes the record's own sign; the tense is left to the caller.
pub(super) fn coverage(q: &Query, question: &Message, record: &Message, used: &dyn Fn(Role) -> bool) -> Option<Coverage> {
    let (Some((qc, qroles, qattrs)), Some((rc, rroles, rattrs))) = (event(question), event(record)) else { return None };
    if !event_agrees(qc, rc) || (question.act != MAct::AskIf && qattrs.negative != rattrs.negative) {
        return None;
    }
    let general = qc != rc;
    let mut cover = Coverage::whole();
    // The day of a deed done is no side matter: a record that keeps none does not answer for that day.
    let past = tense(qattrs) == Tense::Past;
    let mut taken: Vec<Role> = Vec::new();
    for (role, id) in qroles.iter().filter(|(r, _)| used(*r)) {
        let Some(asked) = node(question, *id) else { continue };
        let exact = rroles.iter().find(|(r, _)| r == role).map(|(r, id)| (*r, node(record, *id)));
        // The same role by another name: a core role of the record that the question does not use itself, or the place of a coming
        // or going that the record gives as its source or goal.
        let found = exact.or_else(|| {
            (!general).then_some(()).and_then(|_| other_name(*role, rc, rroles, &|r| taken.contains(&r) || qroles.iter().any(|(x, _)| *x == r)))
                .map(|(r, id)| (r, node(record, id)))
        });
        if let Some((r, _)) = found {
            taken.push(r);
        }
        let held = found.and_then(|(_, n)| n);
        let ok = match (asked, held) {
            // What was done is the answer to "what did you do?": a record of a kind of the event stands for it.
            // ... but only when the record has no object of its own that the asked role would stand for ("I like milk" is no deed asked by "What do you want?")
            (Node::En(Ent::Asked), None) if general => !rroles.iter().any(|(r, _)| core(*r) && !taken.contains(r) && !qroles.iter().any(|(x, _)| x == r) && *r != Role::Agent),
            // An open slot of a yes-or-no question must be filled by the record; in a question word it only leaves the role unsaid.
            (Node::En(Ent::Asked), held) if question.act == MAct::AskWh && q.tr.expected_wh.is_some() => {
                q.tr.expected_wh.is_some_and(|wh| requested_kind(q, record, held, wh))
            }
            (asked, held) if (open_slot(asked) && question.act == MAct::AskIf) || matches!(asked, Node::En(Ent::Asked)) => filled(q, record, held),
            (Node::En(Ent::Unknown), _) => true,
            (_, None) => false,
            (Node::En(a), Some(Node::En(b))) => (question.act != MAct::AskWh || qualified(a, b)) && agrees(q, &who(q, question, a), &who(q, record, b)),
            (Node::Nu { n, coins }, Some(Node::Nu { n: m, coins: c })) => n == m && coins == c,
            // money asked for is any sum of coins
            (Node::En(Ent::Desc { concept, .. }), Some(Node::Nu { coins: true, .. })) => *concept == lingua::concepts::Concept::Coin.mcl(),
            // any other node (an empty proposition, an operator) agrees when it is the same
            (a, Some(b)) => a == b,
        };
        if ok {
            cover.met += 1;
        } else if held.is_none() && *asked != Node::En(Ent::Asked) && restricts(qc, *role) && !(past && *role == Role::Time) {
            cover.dropped.push(*role);
        } else if held.is_none() && !general && *asked == Node::En(Ent::Asked) {
            cover.asked = false;
        } else {
            return None;
        }
    }
    let plain = qattrs.modality == rattrs.modality && !qattrs.negative && !rattrs.negative;
    (cover.is_whole() || cover.met >= 2 && plain).then_some(cover)
}

/// The events that stand over others in the dictionary: no kind of anything above them, and kinds of them below ("do" over every
/// deed). A question of such an event with nothing else asked takes what is held of whom it asks after, and a record of a
/// kind of it stands for it; any other event has to find its own record.
pub(crate) fn general(event: MConcept) -> bool {
    // what a "say" or a "promise" says is its content, which a kind of it does not give
    dict::related(event, dict::Rel::KindOf).is_empty()
        && !dict::inverse(event, dict::Rel::KindOf).is_empty()
        && lingua::mcl::legend::signature(event).proposition.is_empty()
}
