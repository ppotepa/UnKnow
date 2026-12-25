//! How the one asked stands with the one who asks, or with a person named: trust, liking and friendship, from the bond the
//! town keeps.
use kernel::PersonId;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use crate::answers::own::Ask;
use crate::answers::people::{tells, Tells, LIKED_AT};
use crate::answers::Said as _;

/// Below this familiarity the other is hardly known.
const HARDLY: u8 = 10;

/// The latest deed held between the two that speaks the way the bond does: a wrong for an ill one, another for a good one.
fn deed(a: &Ask, other: PersonId, ill: bool) -> Option<Say> {
    let held = crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| h.claim.asserts() && !h.claim.beyond() && h.claim.is_deed() && world::About::wrong(h.claim.gist()) == ill)
        .filter(|h| {
            let (doer, done_to) = (h.claim.doer(), h.claim.done_to());
            doer == Some(other) && done_to == Some(a.me) || doer == Some(a.me) && done_to == Some(other)
        })
        .max_by_key(|h| h.claim.day())?;
    let news = crate::answers::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    crate::answers::news::event(&news, held.claim.gist())
}

/// One at odds with another, by the concept or the world's entry that says so.
fn enemy(n: &Node) -> bool {
    match n {
        Node::En(Ent::Desc { concept, .. }) => legend::name_of(*concept) == "Enemy",
        Node::En(Ent::Entry(key)) => {
            let files = worldgraph::graph();
            files.by_key(*key).is_some() && files.by_key(*key) == files.by_name("enemy")
        }
        _ => false,
    }
}

/// What of the bond is asked.
#[derive(Clone, Copy)]
enum Bond {
    Trust,
    Like,
    Friend,
    Enemy,
}

/// The person a node is: the one who asks, or one of the town.
fn person(a: &Ask, m: &Message, n: Option<&Node>) -> Option<PersonId> {
    match n? {
        Node::En(Ent::Speaker) => Some(a.asker),
        Node::En(Ent::Person(p)) => Some(PersonId(*p)),
        Node::En(Ent::Name(k)) => {
            let name = m.names.get(usize::from(*k))?;
            a.g.sim.world().people.iter().find(|p| p.name == *name || p.name.split_whitespace().next() == Some(name.as_str())).map(|p| p.id)
        }
        _ => None,
    }
}

/// "Do you still trust me?", "Do you like me?", "Are you two friends?", "Is Vad your friend?".
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.negative {
        return None;
    }
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(*id));
    let me = Node::En(Ent::Addressee);
    let asker = Node::En(Ent::Speaker);
    let (bond, other) = match legend::name_of(*concept) {
        "Have" if at(Role::Agent) == Some(&me) => match at(Role::Theme)? {
            Node::En(Ent::Desc { concept, of: Some(of), .. }) if legend::name_of(*concept) == "Trust" => (Bond::Trust, person(a, m, node(*of))?),
            _ => return None,
        },
        // a liking of a person named has its own answer (`people::likes`)
        "Like" if at(Role::Agent) == Some(&me) && at(Role::Patient).or(at(Role::Theme)) == Some(&asker) => (Bond::Like, a.asker),
        "Be" => {
            let quality = at(Role::Quality)?;
            let (bond, of) = match quality {
                Node::En(Ent::Desc { concept, of, .. }) if legend::name_of(*concept) == "Friend" => (Bond::Friend, *of),
                Node::En(Ent::Desc { of, .. }) if enemy(quality) => (Bond::Enemy, *of),
                _ if enemy(quality) => (Bond::Enemy, None),
                _ => return None,
            };
            let theme = at(Role::Theme);
            if theme == Some(&me) {
                (bond, of.map_or(Some(a.asker), |of| person(a, m, node(of)))?)
            } else if of.is_none_or(|of| node(of) == Some(&me)) {
                (bond, person(a, m, theme)?)
            } else {
                return None;
            }
        }
        _ => return None,
    };
    if other == a.me || other != a.asker && tells(a.g.soc.minds.relation(a.me, a.asker).trust) == Tells::Not {
        return None;
    }
    let rel = a.g.soc.minds.relation(a.me, other);
    let asks_me = other == a.asker;
    let stranger = || Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Addressee).no();
    let name = || a.g.sim.world().people.get(other.index()).map(|p| Np::Name(p.name.clone()));
    let say = match bond {
        _ if asks_me && rel.familiarity < HARDLY && rel.liking.unsigned_abs() < LIKED_AT.unsigned_abs() => stranger(),
        Bond::Trust => {
            let whom = if asks_me { Np::Addressee } else { name()? };
            let say = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Trust)).owner(whom).negated(rel.trust < LIKED_AT);
            if rel.trust >= 0 && rel.trust < LIKED_AT { say.certainty(Certainty::Think) } else { say }
        }
        Bond::Like => {
            let say = Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Addressee).negated(rel.liking < 0);
            if rel.liking.unsigned_abs() < LIKED_AT.unsigned_abs() { say.certainty(Certainty::Think) } else { say }
        }
        Bond::Friend => {
            let friend = rel.familiarity > 0 && rel.liking >= LIKED_AT;
            let say = Say::new(Act::Assert, Concept::Be).thing(Np::A(Concept::Friend));
            let say = if asks_me { say.agent(Np::Speaker).owner(Np::Addressee) } else { say.agent(name()?).owner(Np::Speaker) };
            say.negated(!friend)
        }
        // one at odds is told as one not liked
        Bond::Enemy => Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(if asks_me { Np::Addressee } else { name()? }).negated(rel.liking < 0),
    };
    // the deed behind the feeling, where one is held
    let ill = match bond {
        Bond::Trust => rel.trust < LIKED_AT,
        Bond::Like | Bond::Friend | Bond::Enemy => rel.liking < 0,
    };
    let felt = match bond {
        Bond::Trust => rel.trust < 0 || rel.trust >= LIKED_AT,
        Bond::Enemy => rel.liking < 0,
        Bond::Like | Bond::Friend => rel.liking.unsigned_abs() >= LIKED_AT.unsigned_abs(),
    };
    let say = match deed(a, other, ill).filter(|_| felt) {
        Some(why) => say.because(why),
        None => say,
    };
    Some(say.register(a.reg).said())
}
