//! "Do you sing?", "Can you read?", "Do you sleep?": a yes-or-no question about a doing of the one who answers, always
//! answered. The simulation knows everything a resident does, so what it does not hold of the doing is a true no.
//!
//! A doing is held in one of three ways, each read from data:
//! 1. the routine of the day: a slot of the activity (`world::Person::routine`);
//! 2. a skill of the sheet above the bar (`world::Sheet::skill`);
//! 3. the trade: the world's files give an activity its doer (`worldgraph::Graph::doer_of`), and the resident does it
//!    when its trade is of that kind.
//! An event the legend names but nothing holds (singing, dreaming) is not done: "I don't sing.". The yes is the line said
//! back, with the place when the routine has one ("I sleep at Drayley house.").
use kernel::PlaceId;
use lingua::mcl::{legend, Act as MAct, Certainty as MCertainty, Concept as MConcept, Ent, Message, Modality, Node, NodeId, Role, Source as MSource, Tense};
use lingua::speech_plan::SpeechPlan;
use world::{Activity, Skill};
use worldgraph::{graph, Named};

use crate::answers::own::Ask;
use crate::answers::plans::at_slot;
use crate::answers::Said;
use crate::graph_view::trade_entry;

/// The skill of the sheet from which a resident does what the skill is for.
const SKILL_BAR: u8 = 40;

/// The events a slot of the routine is, by the legend's name of the event. No relation of the dictionary joins an event
/// to a world activity, so the table is here. The flag is whether every resident does it, with its home as the place when
/// the routine names none.
pub(super) const ROUTINE: [(&str, Activity, bool); 4] = [
    ("Sleep", Activity::Sleep, true),
    ("Eat", Activity::Meal, true),
    ("Pray", Activity::Worship, false),
    ("Labour", Activity::Work, false),
];

/// The events a skill of the sheet is for. No relation of the dictionary joins them, so the table is here.
const SKILLS: [(&str, Skill); 5] = [
    ("Read", Skill::Read),
    ("Talk", Skill::Speak),
    ("Teach", Skill::Lore),
    ("Fight", Skill::Grit),
    ("Lie", Skill::Guile),
];

/// What the question is: the event, and whether it is "can".
struct Doing {
    name: &'static str,
}

/// Whether the line is a yes-or-no question about an event of the addressee alone, in the present.
fn doing(m: &Message) -> Option<Doing> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.negative || attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    // "Do you V?" and "Can you V?" ask the same of what the resident does.
    if !matches!(attrs.modality, Modality::None | Modality::Can) {
        return None;
    }
    let at = |id: NodeId| m.nodes.get(usize::from(id.0));
    let plain = roles.iter().all(|(r, id)| match (r, at(*id)) {
        (Role::Agent, Some(Node::En(Ent::Addressee))) => true,
        (_, Some(Node::En(Ent::Unknown))) => true,
        _ => false,
    });
    let alone = roles.iter().any(|(r, _)| *r == Role::Agent);
    let name = legend::name_of(*concept);
    // "Do you work?" is the older answer's, which says the place of the work.
    let known = name != "Labour" && ROUTINE.iter().any(|(n, ..)| *n == name) || SKILLS.iter().any(|(n, _)| *n == name) || needs_only_agent(*concept) || activity_of(name).is_some();
    (plain && alone && known).then_some(Doing { name })
}

/// Whether the legend asks of the event the agent alone ("Sing agent [theme recipient place time]").
fn needs_only_agent(c: MConcept) -> bool {
    legend::get(c).is_some_and(|e| e.class == legend::Class::Event && e.signature.split('[').next().is_some_and(|need| need.trim() == "agent"))
}

/// The activity the world's files name for an event: the entry the files give the legend's name, else the entry of the
/// same name (both are data of the two vocabularies), when it is an activity with a frame.
fn activity_of(name: &str) -> Option<worldgraph::NodeId> {
    let g = graph();
    let node = match g.named("legend", name) {
        Some(Named::Concept(n)) => n,
        _ => g.by_name(&name.to_ascii_lowercase())?,
    };
    (g.node(node).dom == "activity" && g.act_spec(node).is_some()).then_some(node)
}

/// Whether the resident does it, and where when the routine says: `None` when nothing here can tell.
fn holds(a: &Ask, d: &Doing, graph_on: bool) -> Option<(bool, Option<(Activity, PlaceId)>)> {
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    if crate::answers::own::pastime_of(a) == Some(d.name) {
        return Some((true, None));
    }
    if let Some((_, activity, everyone)) = ROUTINE.iter().find(|(n, ..)| *n == d.name) {
        let place = person.routine.iter().find(|s| s.activity == *activity).map(|s| s.place);
        return Some(match (place, everyone) {
            (Some(p), _) => (true, Some((*activity, p))),
            (None, true) => (true, Some((*activity, person.home))),
            (None, false) => (false, None),
        });
    }
    if let Some((_, skill)) = SKILLS.iter().find(|(n, _)| *n == d.name) {
        let sheet = a.g.soc.people.get(a.me.index())?.sheet;
        return Some((sheet.skill(*skill) >= SKILL_BAR, None));
    }
    let g = graph();
    let Some(node) = activity_of(d.name) else {
        // Nothing in the files is the doing of anyone: nothing here can tell.
        return None;
    };
    if !graph_on {
        return None;
    }
    let doer = g.doer_of(&g.resolve(node))?;
    let mine = trade_entry(&person.trade)?;
    Some((g.under(mine, &g.node(doer).id), None))
}

/// The line said back by the one asked: asserted, the two who talk changed over, and a no when it is one. An unsaid role
/// ("Do you eat?") is left out when the event stands without it, else said as "anything".
fn said(a: &Ask, m: &Message, no: bool) -> Option<SpeechPlan> {
    let mut base = m.clone();
    base.act = MAct::Assert;
    base.certainty = MCertainty::Sure;
    base.source = MSource::None;
    for n in &mut base.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    if let Some(Node::Ev { attrs, .. }) = base.nodes.first_mut() {
        attrs.negative = no;
        attrs.tense = None;
        attrs.aspect = None;
    }
    let unknown: Vec<NodeId> = base.nodes.iter().enumerate().filter(|(_, n)| matches!(n, Node::En(Ent::Unknown))).map(|(i, _)| NodeId(i as u8)).collect();
    let mut bare = base.clone();
    if let Some(Node::Ev { roles, .. }) = bare.nodes.first_mut() {
        roles.retain(|(_, id)| !unknown.contains(id));
    }
    [bare, base].into_iter().find_map(|m| {
        let m = m.canonical();
        m.validate().ok()?;
        crate::speech::default_tongue().plan_of(&m, a.reg)
    })
}

/// The answer to a question of this file's, or none when the line is not one or nothing here can tell.
pub(crate) fn answer(a: &Ask, m: &Message, graph_on: bool) -> Option<SpeechPlan> {
    let d = doing(m)?;
    let (yes, held) = holds(a, &d, graph_on)?;
    // A doing of the day is said with its place: "I sleep at Drayley house."
    if let (true, Some((activity, place))) = (yes, held) {
        return Some(at_slot(activity, a.g.sim.world().place(place), true).register(a.reg).said());
    }
    said(a, m, !yes)
}

