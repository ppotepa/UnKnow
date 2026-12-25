//! What the one asked holds of another person: their home, trade and workplace, from its beliefs and never from the world.
use kernel::PersonId;
use lingua::concepts::Concept;
use lingua::acts::{Act, Wh};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use lingua::mcl::{Ent, Node, Role};

use super::Ask;
use crate::answers::Said as _;
use crate::speech::Ground;

/// Days within which a held deed still counts as recent.
const RECENT_DAYS: u32 = 30;

/// "What do you know about Fana?" goes on with the weightiest recent deed held of them, of equals the latest, when the one
/// asked does not distrust the asker and the language can word it.
pub(crate) fn also_held(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    if act != Act::AskWh(Wh::What) || c.pred != Concept::Know || c.agent != Arg::Addressee {
        return None;
    }
    let name = [&c.patient, &c.thing, &c.owner, &c.place].into_iter().find_map(|x| match x {
        Arg::Name(n) => Some(n),
        _ => None,
    })?;
    let who = super::met(a, name)?;
    if super::tells(a.g.soc.minds.relation(a.me, a.asker).trust) == super::Tells::Not {
        return None;
    }
    let news = crate::answers::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    let today = a.now.day() as u32;
    let mut held: Vec<(u8, u32, &know::Held)> = crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| h.claim.doer() == Some(who) && h.claim.is_deed() && h.claim.asserts()
            && u32::from(h.confidence.0) * 100 / 65_535 >= super::HELD_AT)
        .filter_map(|h| {
            let day = h.claim.day()?;
            (today.saturating_sub(day) <= RECENT_DAYS).then(|| (know::lore::claim_weight(&h.claim), day, h))
        })
        .collect();
    held.sort_by_key(|&(weight, day, _)| std::cmp::Reverse((weight, day)));
    held.into_iter().find_map(|(_, _, h)| crate::answers::news::event(&news, h.claim.gist())).map(|say| say.register(a.reg).said())
}

/// The home of a person as the one asked believes it, the surest such belief.
pub(crate) fn home_held<'a>(a: &Ask<'a>, who: PersonId) -> Option<&'a know::Held> {
    let g = a.g;
    crate::answers::hush::held_of(&g.soc.minds, a.me)
        .filter(|h| h.claim.asserts() && !h.claim.beyond() && h.claim.gist().verb == "Live"
            && h.claim.gist().agent == lingua::mcl::gist::Who::Person(who)
            && matches!(h.claim.gist().place, lingua::mcl::gist::Site::At(_)))
        .max_by_key(|h| h.confidence.0)
}

/// What fills `role` in the surest belief of `event` about `who`, with that belief.
pub(crate) fn held_node<'a>(g: &'a Ground<'a>, me: PersonId, who: PersonId, event: &str, role: Role) -> Option<(&'a know::Held, &'a Node)> {
    crate::answers::hush::held_of(&g.soc.minds, me)
        .filter(|h| h.claim.asserts() && !h.claim.beyond())
        .filter_map(|h| {
            let m = h.claim.message();
            let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
            let node = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
            if lingua::mcl::legend::name_of(*concept) != event {
                return None;
            }
            let about = [Role::Agent, Role::Theme].into_iter().any(|r| matches!(node(r), Some(Node::En(Ent::Person(p))) if *p == who.0));
            // "X is Y's child" is a relation and no quality of X, such as a trade
            node(role).filter(|n| about && !matches!(n, Node::En(Ent::Desc { of: Some(_), .. }))).map(|n| (h, n))
        })
        .max_by_key(|(h, _)| h.confidence.0)
}

/// Whether it is held that somebody is `who`'s spouse, child, parent or sibling.
fn kin_held(a: &Ask, who: PersonId, kin: lingua::concepts::Concept) -> bool {
    crate::answers::hush::held_of(&a.g.soc.minds, a.me).filter(|h| h.claim.asserts() && !h.claim.beyond()).any(|h| {
        let m = h.claim.message();
        let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
        roles.iter().any(|(r, id)| {
            let Some(Node::En(Ent::Desc { concept, of: Some(of), .. })) = m.nodes.get(usize::from(id.0)) else { return false };
            *r == Role::Quality && *concept == kin.mcl() && m.nodes.get(usize::from(of.0)) == Some(&Node::En(Ent::Person(who.0)))
        })
    })
}

/// What is held of the family of a person: the kin it is held to have; with their home known, that they have no spouse or
/// child; who else is held to live in their home (of the family as a whole only, as a shared home names no kind of kin),
/// else that their family is not known.
pub(crate) fn family(a: &Ask, name: &str, kin: lingua::concepts::Concept) -> lingua::speech_plan::SpeechPlan {
    use crate::answers::Said as _;
    use lingua::acts::Act;
    use lingua::concepts::Concept;
    use lingua::say::{Np, Say};
    let Some(who) = super::met(a, name) else { return super::strange(a, name) };
    let world = a.g.sim.world();
    let held_home = |p: PersonId| home_held(a, p).and_then(|h| match h.claim.gist().place {
        lingua::mcl::gist::Site::At(pl) => Some(pl),
        _ => None,
    });
    let subject = world.people[who.index()].name.clone();
    let have = || Say::new(Act::Assert, Concept::Have).agent(Np::Name(subject.clone())).register(a.reg);
    let asked = if kin == Concept::Family { vec![Concept::Spouse, Concept::Child, Concept::Parent, Concept::Sibling] } else { vec![kin] };
    if let Some(k) = asked.into_iter().find(|&k| kin_held(a, who, k)) {
        return have().thing(Np::A(k)).said();
    }
    // a household is known with the home, so no wife, husband or child held there means none
    if held_home(who).is_some() {
        match kin {
            Concept::Spouse => return have().thing(Np::A(kin)).negated(true).said(),
            Concept::Child => return have().thing(Np::Bare(kin)).no().said(),
            _ => {}
        }
    }
    if let Some(home) = held_home(who).filter(|_| kin == Concept::Family) {
        let other = world.people.iter().find(|p| p.id != who && p.id != a.asker
            && if p.id == a.me { p.home == home } else { held_home(p.id) == Some(home) });
        if let Some(p) = other {
            let agent = if p.id == a.me { Np::Speaker } else { Np::Name(p.name.clone()) };
            return Say::new(Act::Assert, Concept::Live).agent(agent).place(Np::Name(world.place(home).name.clone()))
                .certainty(lingua::marks::Certainty::Think).register(a.reg).said();
        }
    }
    if held_home(who).is_some() && kin == Concept::Family {
        return have().thing(Np::A(kin)).negated(true).said();
    }
    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::The(kin)).owner(Np::Name(subject)).no().register(a.reg).said()
}
