//! What the resident does as a habit: "Do you work at the farm every day?", "Do you go to the inn every day?", "Do you
//! make bread every day?", "Do you work every day?". Asked in `reply.rs` before the families of events, for the player's
//! lines with the intent and `peel` switches on, next to `plans.rs` (what they will do tomorrow).
//!
//! A habit is a line whose first event has the aspect `Habit` (the peel reader gives it to a line read as its core) or a
//! time of the legend's `Daily` or `Often` (the frame reader's). Two kinds of question, both about the one asked:
//! 1. being, going, staying, working, sleeping or eating, from the routine of the day (`world::Person::routine`, the same
//!    every day), over the whole day or the part of it the line names: "yes" when a slot of the routine is of that kind
//!    (and at that place when one is named), otherwise "no", and where they do it instead ("I do not go to the mill. I
//!    work at Woldley Farm.");
//! 2. making or selling, from the trade: with `worldgraph` on, the graph says which kind of person makes a thing (the
//!    frame `make` of the files), so a maker says yes and another says no and who does it (as `frames_q.rs` says it); a
//!    sale from what the one asked would sell now (`reply::would_sell`, `exchange::wares`).
//! 3. another deed (fighting, carrying, giving, seeing, arriving): neither source holds it, so no yes and no no is said,
//!    only what they do with their days: "I work at Woldley Farm."
//! What the first two do not hold is "I don't know.": a question about the resident's own habit is never left unanswered.
//! A habit of another person, or of the asker, is not this file's.
//!
//! The yes or the no is the line itself said back, as the one asked would say it: the same message with the addressee
//! made the speaker (and the speaker the addressee), asserted, and negated for a no. The realizer words it as it words any
//! message ("I work at Woldley Farm every day.", "I do not go to the mill."); no wording is made here. The sentence after
//! a no is left in `Answer::more`, for the part of the reply after the main one.
use kernel::PlaceId;
use lingua::say::Say;
use lingua::acts::Act;
use lingua::marks::{Certainty, Register};
use lingua::speech_plan::{Content, SpeechPlan};
use lingua::mcl::legend;
use lingua::mcl::{Act as MAct, Aspect, Attrs, Certainty as MCertainty, Ent, Message, Node, NodeId, Role, Source as MSource};
use world::{Activity, PlaceKind};
use worldgraph::{graph, Graph, Named, NodeId as GraphNode};

use super::plans;
use super::Said;
use crate::basis::Basis;
use crate::graph_view::trade_entry;
use crate::reply::Trade;
use crate::speech::Ground;

pub(crate) struct Ask<'a> {
    pub me: kernel::PersonId,
    pub asker: kernel::PersonId,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub tr: &'a Trade<'a>,
    /// The language the answer is worded and read in (read from B17 on).
    #[allow(dead_code)]
    pub tongue: &'a dyn lingua::bridge::Tongue,
}

/// What the answer is made of: the plan, what it rests on (none for "I don't know."), and the sentences after it.
pub(crate) struct Answer {
    pub plan: SpeechPlan,
    pub basis: Option<Basis>,
    pub more: Vec<SpeechPlan>,
}

/// Whether the first event of a message is a habit: the aspect `Habit`, or a time that is `Daily` or `Often`.
pub(crate) fn is_habit(m: &Message) -> bool {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return false };
    attrs.aspect == Some(Aspect::Habit)
        || roles.iter().any(|(r, id)| {
            *r == Role::Time
                && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, .. })) if matches!(legend::name_of(*concept), "Daily" | "Often"))
        })
}

/// Whether a clause the reader gave is a habit, with `peel` on (a thread switch of the language, as `worldgraph` is: with
/// it off no clause is, so nothing the town does with a habit happens). The frame carries the message of a clause read by
/// the frame reader, and the aspect of one read by the peel reader.
pub(crate) fn habit_of(c: &Content) -> bool {
    crate::speech::default_tongue().switches().peel == Some(true)
        && c.frame.as_ref().is_some_and(|f| f.aspect == Some(Aspect::Habit) || f.message.as_deref().is_some_and(is_habit))
}

/// What a question asks of the one asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    /// Going, coming, staying or being somewhere: any slot of the routine, at a place.
    Move,
    Work,
    Sleep,
    Eat,
    Make,
    Sell,
    /// Another deed ("Do you fight the boar every day?"): neither source holds whether they do it.
    Other,
}

/// A question about a habit of the addressee: what it asks, the nodes it names and the part of the day.
struct Shape {
    kind: Kind,
    place: Option<NodeId>,
    theme: Option<NodeId>,
    part: Option<(u16, u16)>,
}

fn shape(m: &Message) -> Option<Shape> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskIf || attrs.negative || !is_habit(m) {
        return None;
    }
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).map(|(_, id)| *id);
    let node = |id: Option<NodeId>| id.and_then(|id| m.nodes.get(usize::from(id.0)));
    // The time of the line is a frequency or a part of the day; another time makes it a question of a day, not of a habit.
    let mut part = None;
    if let Some(time) = role(Role::Time) {
        let Some(Node::En(Ent::Desc { concept: word, .. })) = node(Some(time)) else { return None };
        match legend::name_of(*word) {
            "Daily" | "Often" => {}
            name => match plans::part_range(name) {
                Some(range) => part = Some(range),
                None if name == "Noon" => {}
                None => return None,
            },
        }
    }
    let (kind, who, place) = match legend::name_of(*concept) {
        "Go" | "Come" => (Kind::Move, role(Role::Agent), role(Role::Goal)),
        "Stay" => (Kind::Move, role(Role::Agent), role(Role::Place)),
        "Be" if role(Role::Quality).is_none() => (Kind::Move, role(Role::Theme), role(Role::Place)),
        "Labour" => (Kind::Work, role(Role::Agent), role(Role::Place)),
        "Sleep" => (Kind::Sleep, role(Role::Agent), role(Role::Place)),
        "Eat" => (Kind::Eat, role(Role::Agent), role(Role::Place)),
        "Make" | "Build" => (Kind::Make, role(Role::Agent), None),
        "Sell" => (Kind::Sell, role(Role::Agent), None),
        "Attack" | "Hunt" | "Kill" | "Give" | "Take" | "Bring" | "Arrive" | "See" | "Cut" | "Use" | "Wash" => (Kind::Other, role(Role::Agent), None),
        _ => return None,
    };
    matches!(node(who), Some(Node::En(Ent::Addressee))).then_some(Shape { kind, place, theme: role(Role::Theme), part })
}

/// Whether a line is a question of this file's: a yes-or-no question about a habit of the one asked.
pub(crate) fn asks(m: &Message) -> bool {
    shape(m).is_some()
}

/// The kind of place the legend's word for a place names in the world.
fn kind_of(word: &str) -> Option<PlaceKind> {
    Some(match word {
        "Farm" => PlaceKind::Farm,
        "Workshop" => PlaceKind::Workshop,
        "Shop" => PlaceKind::Store,
        "Inn" => PlaceKind::Tavern,
        "Shrine" => PlaceKind::Shrine,
        "Square" | "Market" => PlaceKind::Square,
        "Well" => PlaceKind::Well,
        _ => return None,
    })
}

/// Whether the place the line names (the node) is this place: its id, its name, the kind of it ("the inn"), or the last
/// word of its name ("the forge", "the mill": none of the world's places is a mill). `None` for what the line does not
/// say in a way the town reads (an unknown place, a name that is no place's).
fn place_fit(a: &Ask, m: &Message, node: Option<NodeId>, place: PlaceId) -> Option<bool> {
    let world = a.g.sim.world();
    let here = world.place(place);
    match m.nodes.get(usize::from(node?.0))? {
        Node::En(Ent::Place(id)) => Some(*id == place.0),
        Node::En(Ent::Name(k)) => {
            let name = m.names.get(usize::from(*k))?;
            world.places.iter().any(|p| p.name.eq_ignore_ascii_case(name)).then(|| here.name.eq_ignore_ascii_case(name))
        }
        Node::En(Ent::Desc { concept, of, .. }) => {
            let word = legend::name_of(*concept);
            match word {
                "Home" => {
                    let own = of.is_none_or(|o| matches!(m.nodes.get(usize::from(o.0)), Some(Node::En(Ent::Addressee))));
                    own.then(|| world.people.get(a.me.index()).map(|p| p.home == place))?
                }
                "Town" | "Place" => Some(true),
                _ => match kind_of(word) {
                    Some(kind) => Some(here.kind == kind),
                    None => Some(here.name.rsplit(' ').next().is_some_and(|last| last.eq_ignore_ascii_case(word))),
                },
            }
        }
        _ => None,
    }
}

/// The slots of the routine in a range of minutes, each kind of activity at each place once, in the order they come.
fn slots_in(p: &world::Person, (from, to): (u16, u16)) -> Vec<(Activity, PlaceId)> {
    let mut out: Vec<(Activity, PlaceId)> = Vec::new();
    for minute in from..to {
        let s = p.slot_at(minute);
        if !out.contains(&(s.activity, s.place)) {
            out.push((s.activity, s.place));
        }
    }
    out
}

/// Whether an activity of the routine is what the question is about.
fn fits(kind: Kind, activity: Activity) -> bool {
    match kind {
        Kind::Move => true,
        Kind::Work => activity == Activity::Work,
        Kind::Sleep => activity == Activity::Sleep,
        Kind::Eat => activity == Activity::Meal,
        Kind::Make | Kind::Sell | Kind::Other => false,
    }
}

/// "Do you eat every day?": what is eaten is no thing, or a meal. "Do you eat bread?" asks for more than the routine holds.
fn a_meal(m: &Message, theme: Option<NodeId>) -> bool {
    match theme.and_then(|id| m.nodes.get(usize::from(id.0))) {
        None | Some(Node::En(Ent::Unknown)) => true,
        Some(Node::En(Ent::Desc { concept, .. })) => matches!(legend::name_of(*concept), "Meal" | "Food"),
        _ => false,
    }
}

/// The line said back by the one asked: asserted, the speaker and the addressee changed over, and not when it is a no. A
/// place the line holds by its number is put by its name (the writer words a place it holds only by a number as "there"),
/// when the name is one a message can carry.
fn mirror(a: &Ask, m: &Message, no: bool) -> Option<SpeechPlan> {
    said_back(a.g, a.reg, a.tongue, m, no)
}

/// The line said back by the one asked, as `mirror` says it, for a caller with no habit asked.
pub(crate) fn said_back(g: &crate::speech::Ground, reg: lingua::marks::Register, tongue: &dyn lingua::bridge::Tongue, m: &Message, no: bool) -> Option<SpeechPlan> {
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = MCertainty::Sure;
    said.source = MSource::None;
    for n in &mut said.nodes {
        if let Node::En(e) = n {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    if let Some(Node::Ev { attrs, .. }) = said.nodes.first_mut() {
        attrs.negative = no;
    }
    let world = g.sim.world();
    for i in 0..said.nodes.len() {
        let Node::En(Ent::Place(id)) = &said.nodes[i] else { continue };
        let Some(place) = world.places.get(*id as usize) else { continue };
        let mut named = said.clone();
        let k = match named.names.iter().position(|n| *n == place.name) {
            Some(k) => k,
            None => {
                named.names.push(place.name.clone());
                named.names.len() - 1
            }
        };
        named.nodes[i] = Node::En(Ent::Name(k as u8));
        if named.validate().is_ok() {
            said = named;
        }
    }
    let said = said.canonical();
    said.validate().ok()?;
    tongue.plan_of(&said, reg)
}

/// 1. The routine: the answer to a question about being, going, working, sleeping or eating.
fn routine(a: &Ask, m: &Message, s: &Shape) -> Option<Answer> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index()).filter(|p| !p.routine.is_empty())?;
    if s.kind == Kind::Eat && !a_meal(m, s.theme) {
        return None;
    }
    let range = s.part.unwrap_or((0, 1440));
    let wanted: Vec<(Activity, PlaceId)> = slots_in(p, range).into_iter().filter(|(activity, _)| fits(s.kind, *activity)).collect();
    let yes = match (s.kind, s.place) {
        (Kind::Move, None) => return None,
        (_, None) => !wanted.is_empty(),
        (_, Some(_)) => {
            let fit: Vec<Option<bool>> = wanted.iter().map(|(_, place)| place_fit(a, m, s.place, *place)).collect();
            if fit.contains(&Some(true)) {
                true
            } else if fit.contains(&None) {
                return None;
            } else {
                false
            }
        }
    };
    // After a no, where they are or do it instead.
    let instead = if yes {
        None
    } else {
        let slot = if s.kind == Kind::Move { plans::longest(p, range) } else { wanted.first().copied() };
        slot.map(|(activity, place)| plans::at_slot(activity, world.place(place), true).register(a.reg).said())
    };
    Some(Answer { plan: mirror(a, m, !yes)?, basis: Some(Basis::SelfModel), more: instead.into_iter().collect() })
}

/// How an entry of the graph is said: as the legend's concept when it has a name there, else as itself (as `frames_q.rs`).
fn ent(g: &Graph, n: GraphNode, given: bool) -> Option<Ent> {
    if let Some(c) = g.names_of("legend", n).find_map(legend::concept) {
        let ok = legend::get(c).is_some_and(|e| e.class != legend::Class::Event);
        return ok.then_some(Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given });
    }
    Some(Ent::Entry(g.key_of(n)))
}

/// "The baker makes bread.", or "Ilka makes bread." when the town has one of that kind: who does the work the one asked
/// does not.
pub(crate) fn who_makes(a: &Ask, g: &Graph, kind: GraphNode, thing: GraphNode) -> Option<SpeechPlan> {
    let agent = match a.g.sim.world().people.iter().find(|p| trade_entry(&p.trade) == Some(kind)) {
        Some(p) => Ent::Person(p.id.0),
        None => ent(g, kind, true)?,
    };
    let mut nodes = vec![Node::Ev { concept: legend::concept("Make")?, roles: Vec::new(), attrs: Attrs::NONE }];
    nodes.push(Node::En(agent));
    nodes.push(Node::En(ent(g, thing, false)?));
    if let Node::Ev { roles, .. } = &mut nodes[0] {
        *roles = vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))];
    }
    let said = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: MCertainty::Sure, source: MSource::None, nodes, names: Vec::new() }.canonical();
    said.validate().ok()?;
    worded(a.tongue.plan_of(&said, a.reg)?, said)
}

/// "The smith makes horseshoes.": the trade that makes a ware, named as a trade whoever holds it, and the ware as a
/// habit makes it, so one that is counted is said in the plural. The line is worded from its message.
pub(crate) fn trade_makes(a: &Ask, g: &Graph, kind: GraphNode, thing: GraphNode) -> Option<SpeechPlan> {
    let attrs = Attrs { tense: Some((lingua::mcl::Tense::Now, None)), aspect: Some(lingua::mcl::Aspect::Habit), ..Attrs::NONE };
    let nodes = vec![
        Node::Ev { concept: legend::concept("Make")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))], attrs },
        Node::En(ent(g, kind, true)?),
        Node::En(ent(g, thing, false)?),
    ];
    let said = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: MCertainty::Sure, source: MSource::None, nodes, names: Vec::new() }.canonical();
    said.validate().ok()?;
    let mut plan = a.tongue.plan_of(&said, a.reg)?;
    carry(&mut plan, said)?;
    Some(plan)
}

/// Sets the message a plan is worded from.
fn carry(plan: &mut SpeechPlan, said: Message) -> Option<()> {
    let c = plan.utt.content.as_mut()?;
    c.frame = Some(lingua::speech_plan::Frame { tense: None, aspect: None, modality: lingua::mcl::Modality::None, act: None, message: Some(Box::new(said)) });
    Some(())
}

/// A plan whose thing the older content cannot hold (a noun only an entry of the files has) carries its message,
/// from which the line is worded.
pub(crate) fn worded(mut plan: SpeechPlan, said: Message) -> Option<SpeechPlan> {
    if plan.utt.content.as_ref()?.thing == lingua::say::Arg::Unknown {
        carry(&mut plan, said)?;
    }
    Some(plan)
}

/// 2. The trade: the answer to a question about making or selling a thing.
fn trade(a: &Ask, m: &Message, s: &Shape) -> Option<Answer> {
    let world = a.g.sim.world();
    let Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) = m.nodes.get(usize::from(s.theme?.0))? else { return None };
    match s.kind {
        // With the graph: the kind of person the frame `make` names for the thing is the one who makes it.
        Kind::Make if a.tr.worldgraph => {
            let gr = graph();
            let Some(Named::Concept(thing)) = gr.named("legend", legend::name_of(*concept)) else { return None };
            let act = gr.makers(thing).into_iter().find(|&x| gr.act_spec(x).is_some_and(|y| y.0 == "make") && gr.doer_of(&gr.resolve(x)).is_some())?;
            let kind = gr.doer_of(&gr.resolve(act))?;
            let mine = trade_entry(&world.people.get(a.me.index())?.trade);
            let yes = mine.is_some_and(|k| gr.under(k, &gr.node(kind).id));
            let more = if yes { Vec::new() } else { who_makes(a, gr, kind, thing).into_iter().collect() };
            Some(Answer { plan: mirror(a, m, !yes)?, basis: Some(Basis::World("trade")), more })
        }
        // A sale: what the one asked would sell now; one who sells nothing says no, one whose stock is out knows not.
        Kind::Sell => {
            let kind = crate::reply::kind_of(lingua::concepts::from_mcl(*concept)?)?;
            let yes = crate::reply::would_sell(kind, a.me, a.asker, a.g, a.tr);
            if !yes && !matches!(super::exchange::wares(a.me, a.asker, None, a.g, a.tr), super::exchange::Wares::NotASeller) {
                return None;
            }
            Some(Answer { plan: mirror(a, m, !yes)?, basis: Some(Basis::World("trade")), more: Vec::new() })
        }
        _ => None,
    }
}

/// 3. Another deed: where they work, which says what their days are without a yes or a no nothing holds.
fn works(a: &Ask) -> Option<Answer> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    let plan = plans::at_slot(Activity::Work, world.place(p.work), true).register(a.reg).said();
    Some(Answer { plan, basis: Some(Basis::SelfModel), more: Vec::new() })
}

/// The answer to a question of this file's (`asks`), or none when it is not one. What neither the routine nor the trade
/// holds is "I don't know.".
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<Answer> {
    let s = shape(m)?;
    let found = match s.kind {
        Kind::Make | Kind::Sell => trade(a, m, &s),
        Kind::Other => works(a),
        _ => routine(a, m, &s),
    };
    Some(found.unwrap_or_else(|| Answer {
        plan: Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg).said(),
        basis: None,
        more: Vec::new(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::{PersonId, Unit};
    use lingua::speech_plan::LanguageContext;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Slot, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
    }

    fn town_of(world: world::World) -> Town {
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
        Town { sim, soc, projects: Projects::new(), stands }
    }

    fn msg(text: &str) -> Message {
        Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
    }

    fn say(p: &SpeechPlan) -> String {
        crate::answer::old_composer();
        let mut every = lingua::concepts::Concept::every();
        every.sort();
        every.dedup();
        let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
        crate::test_tongue::tongue().realize(p, &cx).text
    }

    impl Town {
        /// What resident 0 answers to the message, with the sentences after it, and what it rests on.
        fn ask(&self, text: &str, worldgraph: bool) -> Option<(String, Vec<String>, Option<Basis>)> {
            let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
            let tr = Trade { worldgraph, ..Trade::OLD };
            let a = Ask { me: PersonId(0), asker: PersonId(self.sim.world().people.len() as u32), reg: Register::Plain, g: &g, tr: &tr, tongue: crate::test_tongue::tongue() };
            let ans = answer(&a, &msg(text))?;
            Some((say(&ans.plan), ans.more.iter().map(say).collect(), ans.basis))
        }
    }

    /// Resident 0: sleeps at home, works at the workplace from 06:00 to 18:00, is at home after. Gives the town, the place
    /// of the work, the name of it and the id of a place that is neither home nor work.
    fn routine_town() -> (Town, String, u32, u32) {
        let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let (home, work) = (world.people[0].home, world.people[0].work);
        world.people[0].routine = vec![
            Slot { minute: 0, activity: Activity::Sleep, place: home },
            Slot { minute: 360, activity: Activity::Work, place: work },
            Slot { minute: 1080, activity: Activity::Home, place: home },
        ];
        let other = world.places.iter().find(|p| p.id != home && p.id != work).expect("another place").id;
        let name = world.place(work).name.clone();
        (town_of(world), name, work.0, other.0)
    }

    const HEAD: &str = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None";

    #[test]
    fn a_yes_or_no_question_about_a_habit_of_the_addressee_is_this_files_and_no_other_is() {
        let work = format!("{HEAD} | n0 Ev Labour agent:n1 place:n2 a:hab | n1 En addressee | n2 En L3");
        let daily = format!("{HEAD} | n0 Ev Labour agent:n1 place:n2 time:n3 | n1 En addressee | n2 En L3 | n3 En D Daily");
        let go = format!("{HEAD} | n0 Ev Go agent:n1 goal:n2 a:hab | n1 En addressee | n2 En L3");
        let make = format!("{HEAD} | n0 Ev Make agent:n1 theme:n2 a:hab | n1 En addressee | n2 En D Bread");
        for text in [&work, &daily, &go, &make] {
            assert!(asks(&msg(text)), "{text}");
        }
        // not a habit, another person's habit, a statement, a question of a day or of the part of speech asked for
        let plain = format!("{HEAD} | n0 Ev Labour agent:n1 place:n2 | n1 En addressee | n2 En L3");
        let other = format!("{HEAD} | n0 Ev Labour agent:n1 place:n2 a:hab | n1 En speaker | n2 En L3");
        let said = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Labour agent:n1 place:n2 a:hab | n1 En addressee | n2 En L3";
        let tomorrow = format!("{HEAD} | n0 Ev Labour agent:n1 time:n2 a:hab | n1 En addressee | n2 En D Tomorrow");
        let asked = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 a:hab | n1 En addressee | n2 En asked";
        for text in [plain.as_str(), other.as_str(), said, tomorrow.as_str(), asked] {
            assert!(!asks(&msg(text)), "{text}");
        }
    }

    #[test]
    fn a_habit_of_the_routine_is_yes_at_its_place_and_no_elsewhere_with_where_they_are() {
        let (t, name, work, other) = routine_town();
        let at = |id: u32| format!("{HEAD} | n0 Ev Labour agent:n1 place:n2 a:hab | n1 En addressee | n2 En L{id}");
        let (yes, more, basis) = t.ask(&at(work), false).expect("an answer");
        assert!(yes.starts_with("I work at ") && yes.contains(&name) && !yes.contains("not") && !yes.contains("n't"), "{yes}");
        assert!(more.is_empty());
        assert_eq!(basis, Some(Basis::SelfModel));
        // elsewhere: a no, and where they do work
        let (no, more, _) = t.ask(&at(other), false).expect("an answer");
        assert!(no.contains("not") || no.contains("n't"), "{no}");
        assert_eq!(more, vec![format!("I work at {name}.")]);
        // with no place: yes when the routine has that activity, no when it has not
        let any = format!("{HEAD} | n0 Ev Labour agent:n1 time:n2 | n1 En addressee | n2 En D Daily");
        let said = t.ask(&any, false).expect("an answer").0;
        assert!(said.starts_with("I work") && !said.contains("not") && !said.contains("n't"), "{said}");
        let eat = format!("{HEAD} | n0 Ev Eat agent:n1 theme:n2 time:n3 | n1 En addressee | n2 En unknown | n3 En D Daily");
        let (said, more, _) = t.ask(&eat, false).expect("an answer");
        assert!(said.contains("not") || said.contains("n't"), "{said}");
        assert!(more.is_empty(), "no meal in the routine, so nothing instead");
    }

    #[test]
    fn a_part_of_the_day_is_the_routine_of_that_part() {
        let (t, name, work, other) = routine_town();
        // work from 06:00 to 18:00: the morning has it, the evening (17:00 to 21:00) has the work only until 18:00, and the
        // night has none
        let in_part = |part: &str, id: u32| format!("{HEAD} | n0 Ev Labour agent:n1 place:n2 time:n3 a:hab | n1 En addressee | n2 En L{id} | n3 En D {part}");
        let (yes, _, _) = t.ask(&in_part("Morning", work), false).expect("an answer");
        assert!(!yes.contains("not") && !yes.contains("n't") && yes.contains(&name), "{yes}");
        let (no, _, _) = t.ask(&in_part("Night", work), false).expect("an answer");
        assert!(no.contains("not") || no.contains("n't"), "{no}");
        let _ = other;
    }

    #[test]
    fn what_the_town_holds_nothing_of_is_i_dont_know_and_never_no_answer() {
        let (t, _, _, _) = routine_town();
        // a thing no graph and no stock speaks of, and a place the line leaves unsaid
        let make = format!("{HEAD} | n0 Ev Make agent:n1 theme:n2 a:hab | n1 En addressee | n2 En D Bowl");
        let (said, more, basis) = t.ask(&make, false).expect("an answer, never none");
        assert_eq!(said, "I don't know.");
        assert!(more.is_empty());
        assert_eq!(basis, None);
        let go = format!("{HEAD} | n0 Ev Go agent:n1 goal:n2 a:hab | n1 En addressee | n2 En unknown");
        assert_eq!(t.ask(&go, false).expect("an answer, never none").0, "I don't know.");
    }

    #[test]
    fn another_deed_is_answered_with_the_work_and_neither_yes_nor_no() {
        let (t, name, _, _) = routine_town();
        for (deed, role) in [("Attack", "patient"), ("Give", "theme"), ("Bring", "theme"), ("See", "theme")] {
            let line = format!("{HEAD} | n0 Ev {deed} agent:n1 {role}:n2 a:hab | n1 En addressee | n2 En unknown");
            let (said, more, basis) = t.ask(&line, false).expect("an answer");
            assert_eq!((said, more.len(), basis), (format!("I work at {name}."), 0, Some(Basis::SelfModel)), "{deed}");
        }
    }

    #[test]
    fn with_the_graph_a_thing_made_is_answered_from_the_trade() {
        let (t, _, _, _) = routine_town();
        let make = format!("{HEAD} | n0 Ev Make agent:n1 theme:n2 a:hab | n1 En addressee | n2 En D Bread");
        let (said, _, basis) = t.ask(&make, true).expect("an answer");
        assert_ne!(said, "I don't know.", "the graph names who makes bread");
        assert_eq!(basis, Some(Basis::World("trade")));
        // without the graph the same question is not known
        assert_eq!(t.ask(&make, false).expect("an answer").0, "I don't know.");
    }
}
