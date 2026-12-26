//! What the one who answers wants and needs now: the goods its work is short of, its hunger, the request of the board
//! it backs. The need is the one "What do you need?" tells (`needed`), so the want and the need of one thing are said
//! the same.
use kernel::{GameTime, PersonId};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Op, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use world::things::Kind;

use super::{keep, Cx};
use crate::answers::me::Me;
use crate::answers::own::Ask;
use crate::answers::Said as _;
use crate::reply::{concept_of, kind_of, GOODS};
use crate::speech::Ground;

/// Whether a pledged worker of an open project needs the tool, or the one who holds the town's axe does.
fn needs_tool(me: PersonId, kind: Kind, g: &Ground) -> bool {
    if kind == Kind::Axe && crate::living::axe_holder(g.sim.world()) == Some(me) {
        return true;
    }
    g.living.is_some_and(|l| g.projects.requires_tool(me, kind, l))
}

/// Whether `me` is short of the good now: its workplace lacks it (`motive::needed_kind`), it stands hungry in an inn with
/// no food, or a project it works for asks the tool.
pub(crate) fn needs(me: PersonId, item: Concept, g: &Ground, now: GameTime) -> bool {
    crate::motive::needed_kind(me, item, g, now).is_some()
        || crate::motive::hungry_for(me, item, g).is_some()
        || kind_of(item).is_some_and(|kind| needs_tool(me, kind, g))
}

/// The good `me` needs first, in the order of the town's goods; the one told to "What do you need?".
pub(crate) fn needed(me: PersonId, g: &Ground, now: GameTime) -> Option<Concept> {
    GOODS.into_iter().filter_map(concept_of).find(|&item| needs(me, item, g, now))
}

/// "Do you want me to bring you X?": the good needed, "No." when none of what is offered is needed.
fn bring_wanted(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Op { op: Op::Wants, args }) = m.nodes.first() else { return None };
    let [who, what] = args.as_slice() else { return None };
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    if !matches!(node(*who), Some(Node::En(Ent::Addressee))) {
        return None;
    }
    let Some(Node::Ev { concept, roles, attrs }) = node(*what) else { return None };
    if legend::name_of(*concept) != "Bring" || attrs.negative {
        return None;
    }
    let offered = match roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| node(*id)) {
        Some(Node::En(Ent::Desc { concept, .. })) => lingua::concepts::from_mcl(*concept),
        _ => None,
    };
    let item = match offered {
        None | Some(Concept::Thing) => needed(a.me, a.g, a.now),
        Some(c) => needs(a.me, c, a.g, a.now).then_some(c),
    };
    let ask = crate::answers::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    Some(match item {
        // the need and what it would pay, to one who offers to bring it
        Some(item) => crate::answers::news::own_need(&ask)
            .unwrap_or_else(|| Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(item)).register(a.reg).said()),
        None => Say::bare(Act::Refuse).register(a.reg).said(),
    })
}

/// "How much timber do you need?": its own need has an amount, what it lacks.
fn amount_wanted(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if legend::name_of(*concept) != "Need" || attrs.negative || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) || at(Role::Agent) != Some(&Node::En(Ent::Addressee)) || at(Role::Amount) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept: thing, .. })) = at(Role::Theme) else { return None };
    let item = lingua::concepts::from_mcl(*thing)?;
    if !needs(a.me, item, a.g, a.now) {
        return None;
    }
    // a tool a project asks for is one; of a good its workplace lacks, what is missing
    let lacks = crate::motive::needed_kind(a.me, item, a.g, a.now).map_or(1, |(_, n)| n);
    Some(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(item)).qty(lacks).register(a.reg).said())
}

/// "Do you need any help in the shop?": help asked of where the listener works or stands is help asked of them.
fn help_wanted(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let help = matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Help");
    if legend::name_of(*concept) != "Need" || attrs.negative || !help || !matches!(at(Role::Agent), Some(Node::En(Ent::Addressee))) {
        return None;
    }
    let named = match at(Role::Place) {
        None => None,
        Some(Node::En(Ent::Place(p))) => Some(kernel::PlaceId(*p)),
        Some(Node::En(Ent::Desc { concept, .. })) => {
            let pa = crate::answers::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            let arg = lingua::say::Arg::Thing { concept: lingua::concepts::from_mcl(*concept)?, det: lingua::marks::Det::The, referent: None };
            Some(crate::answers::place::meant(&pa, &arg)?)
        }
        _ => return None,
    };
    let work = a.g.sim.world().people.get(a.me.index())?.work;
    let stands = a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place);
    if named.is_some_and(|p| p != work && Some(p) != stands) {
        return None;
    }
    if let Some(item) = needed(a.me, a.g, a.now) {
        return Some(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(item)).register(a.reg).said());
    }
    let ask = crate::answers::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    crate::answers::news::request_work(&ask)
        .or_else(|| Some(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Help)).negated(true).register(a.reg).said()))
}

/// "What do you want to eat?": food when hungry, else that none is wanted.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if m.act == MAct::AskIf {
        return bring_wanted(a, m).or_else(|| help_wanted(a, m));
    }
    if m.act != MAct::AskWh {
        return None;
    }
    if let Some(said) = amount_wanted(a, m) {
        return Some(said);
    }
    let Some(Node::Op { op: Op::Wants, args }) = m.nodes.first() else { return None };
    let [who, what] = args.as_slice() else { return None };
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    if !matches!(node(*who), Some(Node::En(Ent::Addressee))) {
        return None;
    }
    let Some(Node::Ev { concept, roles, attrs }) = node(*what) else { return None };
    let asked = roles.iter().any(|(r, id)| *r == Role::Theme && matches!(node(*id), Some(Node::En(Ent::Asked))));
    if legend::name_of(*concept) != "Eat" || attrs.negative || !asked {
        return None;
    }
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let want = |thing: Concept| Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(thing));
    if me.food == crate::answers::wellbeing::Level::Unknown {
        return Some(crate::answers::nonanswer::not_known(None, a.reg));
    }
    let say = if me.wants_meal() {
        let food = GOODS.into_iter().filter_map(concept_of).find(|&i| crate::motive::hungry_for(a.me, i, a.g).is_some());
        want(food.unwrap_or(Concept::Food))
    } else {
        want(Concept::Food).negated(true)
    };
    Some(say.register(a.reg).said())
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let (me, asker) = (cx.me, cx.asker);
    let say = |pred: Concept, thing: Concept| Say::new(Act::Assert, pred).agent(Np::Speaker).thing(Np::Bare(thing));
    if let Some(item) = needed(me, cx.g, cx.now) {
        keep(out, say(Concept::Need, item), me, asker);
        keep(out, say(Concept::Want, item), me, asker);
    }
    // A meal can be due before hunger becomes pressing.
    if cx.state.wants_meal() {
        keep(out, say(Concept::Want, Concept::Food), me, asker);
    }
    if cx.state.hungry() {
        keep(out, say(Concept::Need, Concept::Food), me, asker);
    }
    // A request of the board it backs (`news::work_request`) is a wish for hands.
    let ask = crate::answers::news::Ask { me, asker, now: cx.now, reg: Register::Plain, g: cx.g, mentioned: &[] };
    if crate::answers::news::work_request(&ask).is_some() {
        keep(out, say(Concept::Want, Concept::Help), me, asker);
    }
}
