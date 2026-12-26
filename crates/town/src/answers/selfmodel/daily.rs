//! The day of the one who answers, asked in words: "What do you do in the evening?", "When do you work?", "Where do you
//! eat?", "What do you eat?" (the last meal of the books, else a plain don't-know). Told from the plan of the day (`world::Person::routine`); a part of the day the plan leaves
//! empty is spent at home.
use lingua::acts::Act;
use crate::answers::Said;
use lingua::concepts::Concept;
use lingua::marks::Quality;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, Role, Tense};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use world::Activity;

use super::habits::ROUTINE;
use crate::answers::me::Me;
use crate::answers::own::{in_part, routine_sentence, Ask};
use crate::answers::plans::{at_slot, longest, part_range};

/// The parts of the day that have a word in the legend, each with the parts of the plan it tells of: the afternoon has no word,
/// so it is told with the morning, the half of the day it follows.
const PARTS: [(&str, &[&str]); 3] = [("Morning", &["Morning", "Afternoon"]), ("Evening", &["Evening"]), ("Night", &["Night"])];

/// What the question gives of the event of the addressee: its concept's name and the nodes of its roles.
struct Shape<'m> {
    name: &'static str,
    role: Box<dyn Fn(Role) -> Option<&'m Node> + 'm>,
}

fn shape(m: &Message) -> Option<Shape<'_>> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskWh || attrs.negative || attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    let role = move |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    matches!(role(Role::Agent), Some(Node::En(Ent::Addressee))).then(|| Shape { name: legend::name_of(*concept), role: Box::new(role) })
}

fn asked(n: Option<&Node>) -> bool {
    matches!(n, Some(Node::En(Ent::Asked)))
}

/// The answer to a question of this file's, or none when the line is not one.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if let Some(plan) = business(a, m) {
        return Some(plan);
    }
    let s = shape(m)?;
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    // "What do you do in the evening?": the doing of the part, or the home when the plan holds nothing for it.
    if s.name == "Do" && asked((s.role)(Role::Theme)) {
        let Some(Node::En(Ent::Desc { concept, .. })) = (s.role)(Role::Time) else { return None };
        let word = legend::name_of(*concept);
        let range = part_range(word)?;
        return Some(match longest(person, range).filter(|_| !person.routine.is_empty()) {
            Some((activity, place)) => routine_sentence(a, activity, place, Some(word)),
            None => at_home(a, word),
        });
    }
    let (_, activity, everyone) = ROUTINE.iter().find(|(n, ..)| *n == s.name)?;
    let pred = lingua::concepts::from_mcl(legend::concept(s.name)?)?;
    let place = person.routine.iter().find(|x| x.activity == *activity).map(|x| x.place).or(everyone.then_some(person.home));
    // "What do you eat?": what the town's books last have it eat; a line the books say nothing to is left to the other answers.
    if s.name == "Eat" && asked((s.role)(Role::Theme)) {
        // what the town's books last have it eat, else what it has to eat from
        if let Some(food) = last_eaten(a).or_else(|| a.g.living.and_then(|l| l.meal_kind(a.g.sim.world(), person)).and_then(crate::reply::concept_of)) {
            return Some(Say::new(Act::Assert, pred).agent(Np::Speaker).thing(Np::Bare(food)).register(a.reg).said());
        }
        // The books name no meal and no place answers "what": the plain don't-know of its own doing.
        return Some(Say::bare(Act::Assert).certainty(lingua::marks::Certainty::DontKnow).register(a.reg).said());
    }
    // "Where do you eat?": at the place of the meal.
    if s.name == "Eat" && asked((s.role)(Role::Place)) {
        return Some(at_slot(Activity::Meal, world.place(place?), true).register(a.reg).said());
    }
    // "When do you work?": the part of the day that has most of it.
    if asked((s.role)(Role::Time)) {
        place?;
        let minutes = |names: &[&str]| names.iter().filter_map(|n| part_range(n)).map(|r| (r.0..r.1).filter(|&min| person.slot_at(min).activity == *activity).count()).sum::<usize>();
        let (_, word) = PARTS.iter().map(|(word, names)| (minutes(names), *word)).filter(|(n, _)| *n > 0).max_by_key(|(n, _)| *n)?;
        let say = Say::new(Act::Assert, pred).agent(Np::Speaker).register(a.reg);
        return in_part(say, word, a.reg);
    }
    None
}

/// What the resident ate last, by the ledger of the town (`Entry::Eaten`).
fn last_eaten(a: &Ask) -> Option<Concept> {
    use crate::ledger::Entry;
    a.g.living?.ledger.entries().iter().rev().find_map(|e| match e {
        Entry::Eaten { by, kind, .. } if *by == a.me => crate::reply::concept_of(*kind),
        _ => None,
    })
}

/// "I am at home in the evening.": the part of the day spent at home.
fn at_home(a: &Ask, part: &str) -> SpeechPlan {
    let say = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).place(Np::Bare(Concept::Home)).register(a.reg);
    in_part(say.clone(), part, a.reg).unwrap_or_else(|| say.said())
}


/// Whether a trade is work of the body: the world's files have it make things, or work the land, the ground or the woods. None for a
/// trade of which they tell no doing.
fn by_the_body(trade: &str) -> Option<bool> {
    let g = worldgraph::graph();
    let mine = crate::graph_view::trade_entry(trade)?;
    let mut acts = g.activities().into_iter().filter(|&x| g.doer_of(&g.resolve(x)) == Some(mine)).peekable();
    acts.peek()?;
    Some(acts.any(|x| ["craft_act", "land_act", "ground_act", "wild_act"].iter().any(|k| g.under(x, k))))
}

/// "How's business?", "How is work?", "Long day?": how its own work goes. The strongest signal the simulation holds of
/// its working day: it is at work now (busy), or the day has worn it (tired); else the neutral "It is work.".
fn business(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || legend::name_of(*concept) != "Be" || attrs.tense.is_some_and(|(t, _)| t != Tense::Now) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let name = |n: Option<&Node>| match n {
        Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)),
        _ => None,
    };
    let how_work = m.act == MAct::AskWh && matches!(name(at(Role::Theme)), Some("Work" | "Job")) && asked(at(Role::Quality));
    let long_day = m.act == MAct::AskIf && name(at(Role::Theme)) == Some("Day") && matches!(name(at(Role::Quality)), Some("Long" | "Busy"));
    // "Is your work hard?": its own work, whatever is asked of it, is answered with how the work goes
    let own_work = m.act == MAct::AskIf && !matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) && at(Role::Quality).is_some() && matches!(at(Role::Theme),
        Some(Node::En(Ent::Desc { concept, of: Some(o), .. }))
            if matches!(legend::name_of(*concept), "Work" | "Job") && m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Addressee)));
    if !(how_work || long_day || own_work) {
        return None;
    }
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let be = |q: Quality| Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(q).register(a.reg).said();
    // "Is your work hard?": by what is done in it, not by how it goes today
    if own_work && name(at(Role::Quality)) == Some("Hard") {
        let hard = me.tired() || by_the_body(&a.g.sim.world().people.get(a.me.index())?.trade)?;
        return Some(Say::new(Act::Assert, Concept::Be).agent(Np::Det(Concept::Work, lingua::marks::Det::My, None)).quality(Quality::Hard).negated(!hard).register(a.reg).said());
    }
    Some(if me.working {
        be(Quality::Busy)
    } else if me.tired() {
        be(Quality::Tired)
    } else {
        Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).thing(Np::Bare(Concept::Work)).register(a.reg).said()
    })
}
