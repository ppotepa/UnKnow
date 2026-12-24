//! "Is she married?" of a neighbour, and "Is there anyone who could help me?": the first from what is held of their
//! household, the second asked back, as nobody can name a helper before knowing what is needed.
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use crate::answers::own::Ask;
use crate::answers::people;
use crate::answers::Said as _;

pub(super) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    match (m.act, legend::name_of(*concept)) {
        (MAct::AskIf, "Have") => {
            let kin = match at(Role::Theme) {
                Some(Node::En(Ent::Desc { concept, of: None, .. })) => match legend::name_of(*concept) {
                    "Family" => Concept::Family,
                    "Spouse" => Concept::Spouse,
                    "Child" => Concept::Child,
                    _ => return None,
                },
                _ => return None,
            };
            let world = a.g.sim.world();
            let name = match at(Role::Agent)? {
                Node::En(Ent::Person(p)) => world.people.get(*p as usize)?.name.clone(),
                Node::En(Ent::Name(k)) => m.names.get(usize::from(*k))?.clone(),
                _ => return None,
            };
            let asked = people::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            Some(people::family(&asked, &name, kin))
        }
        (MAct::AskWh, "Aid")
            if attrs.modality == Modality::Can && at(Role::Agent) == Some(&Node::En(Ent::Asked)) && at(Role::Recipient) == Some(&Node::En(Ent::Speaker)) =>
        {
            Some(Say::new(Act::AskWh(Wh::What), Concept::Need).agent(Np::Addressee).thing(Np::Asked).register(a.reg).said())
        }
        _ => None,
    }
}
