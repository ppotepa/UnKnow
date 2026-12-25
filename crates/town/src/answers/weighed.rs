//! Answers that are built as messages from the question: which of two weapons is better, a swap of goods
//! proposed, a doer nobody holds, and what a greeting was for.

use kernel::PersonId;
use lingua::acts::Act as SayAct;
use lingua::concepts::Concept as Word;
use lingua::marks::Register;
use lingua::mcl::{legend, Act, Attrs, Certainty, Ent, Message, Node, NodeId, Op, Role, Source, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use world::items::{Item, Kind};

use crate::reply::Turn;
use crate::speech::Ground;

fn worded(nodes: Vec<Node>, names: Vec<String>, reg: Register) -> Option<SpeechPlan> {
    let m = Message { act: Act::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names }.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

fn named(name: &str) -> Option<lingua::mcl::Concept> {
    legend::concept(name)
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

fn role<'a>(m: &'a Message, roles: &[(Role, NodeId)], r: Role) -> Option<&'a Node> {
    roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id))
}

fn item(n: Option<&Node>) -> Option<Item> {
    match n? {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => crate::concepts::item_of_mcl(*concept),
        _ => None,
    }
}

fn said(plan: SpeechPlan) -> Turn {
    crate::answers::canon::turn(vec![(plan, crate::basis::Basis::World("prices"))])
}

/// "Which is better, the spear or the knife?": the one that strikes harder, as cheaper is told by price.
pub(crate) fn better(m: &Message, reg: Register) -> Option<Turn> {
    let Some(Node::Op { op: Op::Or, args }) = m.nodes.first() else { return None };
    let mut best: Option<(u8, lingua::mcl::Concept)> = None;
    let mut quality = None;
    for &arg in args {
        let Some(Node::Ev { roles, .. }) = node(m, arg) else { return None };
        let asked = role(m, roles, Role::Quality)?;
        if !matches!(asked, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) if Some(*concept) == named("Better")) {
            return None;
        }
        quality = Some(asked.clone());
        let weapon = item(role(m, roles, Role::Theme)).filter(|i| i.kind() == Kind::Weapon)?;
        let hit = weapon.effect().attack;
        if best.is_none_or(|b| hit > b.0) {
            best = Some((hit, crate::concepts::mcl_of_item(weapon)));
        }
    }
    let theme = Node::En(Ent::Desc { concept: best?.1, count: None, qualities: Vec::new(), of: None, given: true });
    let root = Node::Ev { concept: named("Be")?, roles: vec![(Role::Theme, NodeId(1)), (Role::Quality, NodeId(2))], attrs: Attrs::NONE };
    worded(vec![root, theme, quality?], Vec::new(), reg).map(said)
}

/// "If I bring you wood, will you give me bread?": both prices, then yes or no by worth; only the lack when there is none.
pub(crate) fn deal(g: &Ground, me: PersonId, m: &Message, reg: Register) -> Option<Turn> {
    let Some(Node::Op { op: Op::If(_), args }) = m.nodes.first() else { return None };
    let [condition, deed] = args.as_slice() else { return None };
    let part = |id: NodeId, verbs: &[&str], agent: Ent| {
        let Some(Node::Ev { concept, roles, .. }) = node(m, id) else { return None };
        if !verbs.contains(&legend::name_of(*concept)) || role(m, roles, Role::Agent) != Some(&Node::En(agent)) {
            return None;
        }
        item(role(m, roles, Role::Theme))
    };
    let brought = part(*condition, &["Bring", "Give"], Ent::Speaker)?;
    let given = part(*deed, &["Give"], Ent::Addressee)?;
    let word = |i: Item| crate::concepts::mcl_of_item(i);
    // what is on the shelf where one works is at hand too, as "Do you have bread?" counts it
    let ware = lingua::concepts::from_mcl(word(given)).and_then(crate::reply::kind_of);
    let holds = match ware.filter(|_| g.living.is_some()) {
        Some(kind) => !crate::reply::own_things(g, me, kind).is_empty(),
        None => g.soc.goods.get(me.index()).is_some_and(|h| h.count(given) > 0),
    };
    let cost = |i: Item| {
        let thing = lingua::concepts::from_mcl(word(i))?;
        Some(Say::new(SayAct::Assert, Word::Cost).agent(Np::The(thing)).coins(i.base()).register(reg).plan())
    };
    let answer = if !holds {
        Say::new(SayAct::Assert, Word::Have).agent(Np::Speaker).thing(Np::Bare(lingua::concepts::from_mcl(word(given))?)).no().register(reg).plan()
    } else if brought.base() >= given.base() {
        Say::bare(SayAct::Accept).register(reg).plan()
    } else {
        Say::bare(SayAct::Refuse).register(reg).plan()
    };
    let basis = crate::basis::Basis::World("prices");
    // With none to give, the lack is the whole answer: no prices of a deal that cannot be.
    if !holds {
        return Some(crate::answers::canon::turn(vec![(answer, basis)]));
    }
    Some(crate::answers::canon::turn(vec![(cost(brought)?, basis), (cost(given)?, basis), (answer, basis)]))
}

/// "Who hurt Kana?" with nothing held of it: "I don't know who hurt Kana.".
pub(crate) fn unknown_doer(g: &Ground, me: PersonId, m: &Message, reg: Register) -> Option<Turn> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    if m.act != Act::AskWh || role(m, roles, Role::Agent) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    let who = roles.iter().filter(|(r, _)| *r != Role::Agent).find_map(|(_, id)| match node(m, *id) {
        Some(Node::En(Ent::Name(k))) => m.names.get(usize::from(*k)),
        _ => None,
    })?;
    let done_to = g.sim.world().people.iter().find(|p| p.name == *who || p.name.split_whitespace().next() == Some(who.as_str()))?.id;
    if crate::answers::hush::held_of(&g.soc.minds, me).any(|h| h.claim.done_to() == Some(done_to) && h.claim.is_deed()) {
        return None;
    }
    let plan = lingua::say::not_known_message(m.clone(), lingua::acts::Wh::Who, reg)?;
    Some(crate::answers::canon::turn(vec![(plan, crate::basis::Basis::Inferred("nothing-held"))]))
}

/// "I said hello." (the message of a greeting that was made).
pub(crate) fn greeted(reg: Register) -> Option<SpeechPlan> {
    let root = Node::Ev { concept: named("Greet")?, roles: vec![(Role::Agent, NodeId(1))], attrs: Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE } };
    worded(vec![root, Node::En(Ent::Speaker)], Vec::new(), reg)
}
