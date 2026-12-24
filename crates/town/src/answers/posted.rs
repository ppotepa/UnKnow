//! The notice board, which anyone may read: an empty board is said to be empty.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::own::Ask;
use super::Said as _;

pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let is = |r: Role, name: &str| matches!(at(r), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == name);
    let asked = |r: Role| at(r) == Some(&Node::En(Ent::Asked));
    let speaker = |r: Role| at(r) == Some(&Node::En(Ent::Speaker));
    let posted = super::notice::posted_for(a.g, a.asker);
    // the board is empty only with no job open at all: one kept from this asker is left to the request book's answers
    let open = a.g.requests.iter().find(|r| r.open() && !r.beast_gone(a.g.sim));
    let empty = || Say::new(Act::Assert, Concept::Have).agent(Np::The(Concept::NoticeBoard)).thing(Np::A(Concept::Notice)).no().register(a.reg).said();
    match (m.act, legend::name_of(*concept)) {
        (MAct::AskWh, "Post") if asked(Role::Agent) && (is(Role::Theme, "NoticeBoard") || is(Role::Theme, "Notice")) => match posted {
            None => open.is_none().then(empty),
            Some(r) => {
                let author = a.g.sim.world().people.get(r.author.index())?.name.clone();
                let who = if r.author == a.me { Np::Speaker } else { Np::Name(author) };
                Some(Say::new(Act::Assert, Concept::Post).agent(who).thing(Np::A(Concept::Notice))
                    .verb_group(Some(lingua::mcl::Tense::Past), None, Modality::None).register(a.reg).said())
            }
        },
        (MAct::AskWh, "Be") if asked(Role::Theme) && is(Role::Place, "NoticeBoard") => open.is_none().then(empty),
        (MAct::AskWh, "Say") if is(Role::Agent, "NoticeBoard") => Some(match posted {
            None => open.is_none().then(empty)?,
            Some(_) => super::notice::board_line(&super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] })?,
        }),
        (MAct::AskIf, "Be") if is(Role::Theme, "Reward") => match posted.or(open) {
            Some(r) => (r.reward() > 0).then(|| Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward())).register(a.reg).plan()),
            None => Some(empty()),
        },
        (MAct::AskIf | MAct::Request, "Post") if speaker(Role::Agent) && is(Role::Theme, "Notice") => {
            let pa = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            let known = super::place::known_places(&pa);
            let square = a.g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Square && known.contains(&p.id))?;
            Some(Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::NoticeBoard)).place(Np::Name(square.name.clone())).register(a.reg).plan())
        }
        // "Who should I talk to?": the one in town who needs a hand
        (MAct::AskWh, "Talk") if attrs.modality == Modality::Should && roles.len() == 2 && speaker(Role::Agent) && asked(Role::Recipient) => {
            match super::offers::hand_needed(a.me, a.asker, a.g) {
                Some((who, _)) if who != a.me => {
                    let name = a.g.sim.world().people.get(who.index())?.name.clone();
                    Some(Say::new(Act::Assert, Concept::Need).agent(Np::Name(name)).thing(Np::Bare(Concept::Help)).register(a.reg).plan())
                }
                _ => Some(super::fallback::nobody_needs(a.reg)),
            }
        }
        _ => None,
    }
}
