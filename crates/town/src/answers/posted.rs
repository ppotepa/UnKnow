//! The notice board, which anyone may read: an empty board is said to be empty.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Op, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::own::Ask;
use super::Said as _;

/// The open request for the boar: what "the boar" names in a question of who posted, wants or pays.
fn boar_job<'a>(a: &Ask<'a>) -> Option<&'a crate::request::Request> {
    a.g.requests.iter().find(|r| r.open() && !r.beast_gone(a.g.sim) && super::takeup::kills_beast(r))
}

/// "Who wants the boar dead?", "Who pays for it?": from the notice, its author and then its backers, a part each.
fn who_backs(a: &Ask, m: &Message) -> Option<Vec<SpeechPlan>> {
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let named = |roles: &[(Role, NodeId)], r: Role, name: &str| roles.iter().find(|(x, _)| *x == r)
        .is_some_and(|(_, id)| matches!(node(*id), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == name));
    let value = |roles: &[(Role, NodeId)], r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(*id));
    if m.act != MAct::AskWh {
        return None;
    }
    let wants = match m.nodes.first()? {
        Node::Op { op: Op::Wants, args } if args.len() == 2 && node(args[0]) == Some(&Node::En(Ent::Asked)) => {
            let Some(Node::Ev { concept, roles, attrs }) = node(args[1]) else { return None };
            let beast = named(roles, Role::Theme, "Boar") || value(roles, Role::Theme) == Some(&Node::En(Ent::Unknown));
            if attrs.negative || legend::name_of(*concept) != "Be" || !beast || !named(roles, Role::Quality, "Dead") {
                return None;
            }
            true
        }
        Node::Ev { concept, roles, attrs } if !attrs.negative && legend::name_of(*concept) == "Pay"
            && value(roles, Role::Agent) == Some(&Node::En(Ent::Asked))
            && (named(roles, Role::Purpose, "Boar") || named(roles, Role::Purpose, "Job")) => false,
        _ => return None,
    };
    let r = boar_job(a)?;
    let people = &a.g.sim.world().people;
    let who = |p: kernel::PersonId| {
        if p == a.me { Some(Np::Speaker) } else if p == a.asker { Some(Np::Addressee) } else { people.get(p.index()).map(|x| Np::Name(x.name.clone())) }
    };
    // payers are one clause with a joined agent
    if !wants && r.backers.len() > 1 {
        let said: Vec<Message> = r.backers.iter().filter_map(|&(p, _)| Some(Say::new(Act::Assert, Concept::Pay).agent(who(p)?).message())).collect();
        let tongue = crate::speech::default_tongue();
        if let Some(plan) = tongue.joined_values(&said).and_then(|j| tongue.plan_of(&j, a.reg).filter(|p| tongue.preserves_plan(&j, p))) {
            return Some(vec![plan]);
        }
    }
    let mut out = Vec::new();
    for &(p, _) in &r.backers {
        let say = if wants && p == r.author {
            Say::new(Act::Assert, Concept::Post).agent(who(p)?).thing(Np::A(Concept::Notice)).verb_group(Some(lingua::mcl::Tense::Past), None, Modality::None)
        } else {
            Say::new(Act::Assert, Concept::Pay).agent(who(p)?)
        };
        out.push(say.register(a.reg).said());
    }
    (!out.is_empty()).then_some(out)
}

/// The parts of a `who_backs` answer after the first.
pub(crate) fn more(a: &Ask, m: &Message) -> Vec<SpeechPlan> {
    who_backs(a, m).map(|v| v.into_iter().skip(1).collect()).unwrap_or_default()
}

pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if let Some(said) = who_backs(a, m).and_then(|v| v.into_iter().next()) {
        return Some(said);
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let is = |r: Role, name: &str| matches!(at(r), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == name);
    let asked = |r: Role| at(r) == Some(&Node::En(Ent::Asked));
    let speaker = |r: Role| at(r) == Some(&Node::En(Ent::Speaker));
    let posted = if is(Role::Theme, "Boar") { boar_job(a) } else { super::notice::posted_for(a.g, a.asker) };
    // the board is empty only with no job open at all: one kept from this asker is left to the request book's answers
    let open = a.g.requests.iter().find(|r| r.open() && !r.beast_gone(a.g.sim));
    let empty = || Say::new(Act::Assert, Concept::Have).agent(Np::The(Concept::NoticeBoard)).thing(Np::A(Concept::Notice)).no().register(a.reg).said();
    match (m.act, legend::name_of(*concept)) {
        (MAct::AskWh, "Post") if asked(Role::Agent) && (is(Role::Theme, "NoticeBoard") || is(Role::Theme, "Notice") || is(Role::Theme, "Boar")) => match posted {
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
        (MAct::AskWh, "Talk") if attrs.modality == Modality::Should && crate::answers::extra::core(m, roles) == 2 && speaker(Role::Agent) && asked(Role::Recipient) => {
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
