//! What the one asked makes by its trade, and what it cannot do for anyone: from the pack's files and the town's deeds.
use kernel::PersonId;
use lingua::mcl::{dict, legend, Act as MAct, Certainty as MCertainty, Concept as MConcept, Ent, Message, Modality, Node, Role, Source as MSource, Tense};
use lingua::speech_plan::SpeechPlan;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::say::{Np, Say};
use worldgraph::graph;

use crate::answers::habit;
use crate::answers::own::Ask;
use crate::answers::Said as _;
use crate::speech::Ground;

/// The things the pack says `who`'s trade makes and the dictionary holds it sells (what the town believes of it), in the
/// pack's order.
pub(crate) fn wares_made(g: &Ground, who: PersonId) -> Vec<MConcept> {
    wares(g, who, false)
}

/// The wares of `who`'s trade. With `worldgraph` on all that the files say it makes, what its own activities make first:
/// the dictionary's table of who sells what has no row for many of them, and a trade does not lose a ware by that. With it
/// off only those the dictionary also holds it sells.
pub(crate) fn wares(g: &Ground, who: PersonId, graph_on: bool) -> Vec<MConcept> {
    let Some(p) = g.sim.world().people.get(who.index()) else { return Vec::new() };
    let (Some(entry), Some(trade)) = (crate::graph_view::trade_entry(&p.trade), crate::concepts::mcl_of_trade(&p.trade)) else { return Vec::new() };
    let files = graph();
    let mut made: Vec<_> = files.rels.iter().filter(|r| r.r == "makes" && r.a == entry).map(|r| r.b).collect();
    if graph_on {
        let own: Vec<_> = files.work_of(entry).into_iter().filter_map(|a| files.fixed(a, "result")).collect();
        made.sort_by_key(|n| !own.contains(n));
    }
    made.into_iter()
        .filter_map(|n| files.names_of("legend", n).find_map(legend::concept))
        .filter(|&c| graph_on || dict::related(c, dict::Rel::SoldBy).contains(&trade))
        .collect()
}

/// Whether the files have this trade make the thing, or a wider kind of it.
pub(crate) fn made_by_trade(g: &worldgraph::Graph, trade: worldgraph::NodeId, thing: worldgraph::NodeId) -> bool {
    g.rels.iter().any(|r| r.r == "makes" && r.a == trade && g.under(thing, &g.node(r.b).id))
}

pub(crate) fn answer(a: &Ask, m: &Message, graph_on: bool) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if graph_on && m.act == MAct::AskWh && !attrs.negative {
        if let Some(said) = taught_by(a, m, legend::name_of(*concept), roles) {
            return Some(said);
        }
    }
    if attrs.negative || attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let Some(person) = a.g.sim.world().people.get(a.me.index()) else { return None };
    // "What are you good at?": its trade is what it is good at
    if m.act == MAct::AskWh && legend::name_of(*concept) == "Be" && crate::answers::extra::core(m, roles) == 3 && at(Role::Theme) == Some(&Node::En(Ent::Addressee))
        && at(Role::Place) == Some(&Node::En(Ent::Asked))
        && matches!(at(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Good") {
        return Some(crate::answers::own::trade(a));
    }
    // "What is your best work?": no work of its own is held above another
    if m.act == MAct::AskWh && attrs.aspect == Some(lingua::mcl::Aspect::State) && legend::name_of(*concept) == "Be" && crate::answers::extra::core(m, roles) == 2
        && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, qualities, of: Some(of), .. }))
            if legend::name_of(*concept) == "Work" && qualities.iter().any(|q| legend::name_of(*q) == "Best") && m.nodes.get(usize::from(of.0)) == Some(&Node::En(Ent::Addressee))) {
        return Some(crate::answers::nonanswer::not_known(None, a.reg));
    }
    // "What's for dinner?": a kind of food asked of one who sells food, never the meaning of the word
    if attrs.aspect.is_none_or(|x| x == lingua::mcl::Aspect::State) && m.act == MAct::AskWh && legend::name_of(*concept) == "Be" && crate::answers::extra::core(m, roles) == 2 && at(Role::Theme) == Some(&Node::En(Ent::Asked))
        && matches!(at(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Meal") {
        let trade = crate::concepts::mcl_of_trade(&person.trade)?;
        let food = legend::concept("Food")?;
        let ware = dict::inverse(trade, dict::Rel::SoldBy).into_iter().find(|&c| dict::is_a(c, food) && c != food)?;
        return Some(Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(Np::Bare(lingua::concepts::from_mcl(ware)?)).register(a.reg).said());
    }
    if at(Role::Agent) != Some(&Node::En(Ent::Addressee)) {
        return None;
    }
    // "What are you making?": nothing is made off its hours of work, and at work it works
    if m.act == MAct::AskWh && legend::name_of(*concept) == "Make" && attrs.aspect == Some(lingua::mcl::Aspect::Ongoing) && at(Role::Theme) == Some(&Node::En(Ent::Asked)) {
        let working = person.slot_at((a.now.hour() * 60 + a.now.minute()) as u16).activity == world::Activity::Work;
        let say = if working {
            Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).ongoing()
        } else {
            Say::new(Act::Assert, Concept::Make).agent(Np::Speaker).thing(Np::Bare(Concept::Thing)).ongoing().no()
        };
        return Some(say.register(a.reg).said());
    }
    if attrs.aspect.is_some() {
        return None;
    }
    // "What do you do at the shrine?": what its trade does there
    if m.act == MAct::AskWh && legend::name_of(*concept) == "Do" && at(Role::Theme) == Some(&Node::En(Ent::Asked))
        && matches!(at(Role::Place), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Shrine")
        && a.g.sim.world().places.get(person.work.index()).is_some_and(|p| p.kind == world::PlaceKind::Shrine) {
        return super::ties::said(a, "Pray", vec![(Role::Agent, Ent::Speaker), (Role::Place, Ent::Place(person.work.0))], None, Vec::new(), false, false);
    }
    let tongue = crate::speech::default_tongue();
    match (m.act, legend::name_of(*concept)) {
        // The town has no deed of mending or healing: said back as what one cannot do.
        (MAct::Request | MAct::AskIf, "Repair" | "Heal") => {
            let mut asked = m.clone();
            if let Some(Node::Ev { attrs, .. }) = asked.nodes.first_mut() {
                attrs.modality = Modality::Can;
            }
            habit::said_back(a.g, a.reg, tongue, &asked, true)
        }
        // "What do you make?": at most three of its wares, as one sentence.
        (MAct::AskWh, "Make") if crate::answers::extra::core(m, roles) == 2 && at(Role::Theme) == Some(&Node::En(Ent::Asked)) => {
            let theme = roles.iter().position(|(r, _)| *r == Role::Theme)?;
            let said: Vec<Message> = wares(a.g, a.me, graph_on).into_iter().take(3).map(|ware| {
                let mut one = m.clone();
                one.act = MAct::Assert;
                one.certainty = MCertainty::Sure;
                one.source = MSource::None;
                let id = usize::from(roles[theme].1.0);
                one.nodes[id] = Node::En(Ent::Kind(ware));
                if let Some(Node::Ev { attrs, .. }) = one.nodes.first_mut() {
                    attrs.aspect = Some(lingua::mcl::Aspect::Habit);
                }
                for n in &mut one.nodes {
                    if *n == Node::En(Ent::Addressee) {
                        *n = Node::En(Ent::Speaker);
                    }
                }
                one
            }).collect();
            let joined = tongue.joined_values(&said).and_then(|j| tongue.plan_of(&j, a.reg).filter(|p| tongue.preserves_plan(&j, p)));
            joined.or_else(|| tongue.plan_of(said.first()?, a.reg))
        }
        _ => None,
    }
}

/// "Who taught you?", "Who did you learn from?": the question said back with the kin the trade was learnt from
/// (`world::Bio::learnt_from`). With no kin recorded nothing is said here.
fn taught_by(a: &Ask, m: &Message, event: &str, roles: &[(Role, lingua::mcl::NodeId)]) -> Option<SpeechPlan> {
    let node = |id: lingua::mcl::NodeId| m.nodes.get(usize::from(id.0));
    let is = |role: Role, ent: Ent| roles.iter().any(|(r, id)| *r == role && node(*id) == Some(&Node::En(ent.clone())));
    let (whom, learner) = match event {
        "Teach" if is(Role::Agent, Ent::Asked) => (Role::Agent, [Role::Recipient, Role::Patient, Role::Theme].into_iter().any(|r| is(r, Ent::Addressee))),
        "Learn" if is(Role::Source, Ent::Asked) => (Role::Source, is(Role::Agent, Ent::Addressee)),
        _ => return None,
    };
    if !learner {
        return None;
    }
    let kin = match a.g.sim.world().bio(a.me)?.learnt_from? {
        world::Kin::Spouse => Concept::Spouse,
        world::Kin::Child => Concept::Child,
        world::Kin::Parent => Concept::Parent,
        world::Kin::Sibling => Concept::Sibling,
    };
    let asked = usize::from(roles.iter().find(|(r, _)| *r == whom)?.1.0);
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = MCertainty::Sure;
    said.source = MSource::None;
    for n in &mut said.nodes {
        if let Node::En(e @ Ent::Addressee) = n {
            *e = Ent::Speaker;
        }
    }
    let me = lingua::mcl::NodeId(u8::try_from(said.nodes.len()).ok()?);
    said.nodes.push(Node::En(Ent::Speaker));
    *said.nodes.get_mut(asked)? = Node::En(Ent::Desc { concept: kin.mcl(), count: None, qualities: Vec::new(), of: Some(me), given: true });
    let said = said.canonical();
    said.validate().ok()?;
    crate::speech::default_tongue().plan_of(&said, a.reg)
}
