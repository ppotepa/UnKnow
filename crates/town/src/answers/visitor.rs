//! What a resident says to a visitor's line about themselves (decision 307, overmind.md "Facts about a visitor"):
//! the engine picks the reaction from the world, the first rule that holds. Filled by card H5.
//!
//! The order of the rules: a name is answered by H3, so a line that gives one gets nothing here; then the trade,
//! the origin, the arrival, the state (hunger, thirst, tiredness, sickness), the purpose, kin and friends, the skill
//! and the plan. A rule the world does not back gives no line, and the next fact of the line is tried.
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::Quality;
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{Ent, Node, Op, Role};
use world::items::Item;
use world::PlaceKind;

use super::news;
use super::own::Ask;
use super::people::held_node;
use super::place;
use super::Said as _;
use crate::player_facts::{Fact, Kind, Said};

/// The reaction to `told`, the facts this line gave, with `known` the facts already held of the visitor;
/// `None` when no rule holds and the caller keeps its own answer.
pub(crate) fn react(a: &Ask, told: &[Said], known: &[Fact]) -> Option<SpeechPlan> {
    // What the line says decides the reaction; the facts held before do not change which rule holds.
    let _ = known;
    if told.iter().any(|s| s.kind == Kind::Name) {
        return None;
    }
    const ORDER: [Kind; 9] = [Kind::Trade, Kind::Origin, Kind::Arrival, Kind::State, Kind::Purpose, Kind::Kin, Kind::Friend, Kind::Skill, Kind::Plan];
    ORDER.iter().find_map(|&kind| told.iter().filter(|s| s.kind == kind).find_map(|s| answer(a, s)))
}

fn answer(a: &Ask, s: &Said) -> Option<SpeechPlan> {
    match s.kind {
        Kind::Trade => trade(a, s),
        Kind::Origin => origin(a, s),
        Kind::Arrival => arrival(a),
        Kind::State => state(a, s),
        Kind::Purpose => purpose(a, s),
        Kind::Kin | Kind::Friend => where_person(a, &s.text),
        Kind::Skill => skill(a),
        Kind::Plan => plan(a, s),
        _ => None,
    }
}

/// The first inn of the town (the tavern): "The Ember Plow".
fn inn<'a>(a: &'a Ask) -> Option<&'a world::Place> {
    a.g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Tavern)
}

/// "The inn is The Ember Plow."
fn inn_is(inn: &world::Place) -> Say {
    Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Inn)).thing(Np::Name(inn.name.clone()))
}

/// "You can sleep at The Ember Plow.": the offer of the inn, as the place answers give it.
fn sleep_at_inn(a: &Ask) -> Option<SpeechPlan> {
    let inn = inn(a)?;
    Some(Say::new(Act::Offer, Concept::Sleep).agent(Np::Addressee).place(Np::Name(inn.name.clone())).register(a.reg).said())
}

/// "Bread costs 2 coins.", the price of bread as the world holds it before anyone haggles.
fn bread_costs() -> Say {
    Say::new(Act::Assert, Concept::Cost).thing(Np::Bare(Concept::Bread)).coins(Item::Bread.base())
}

/// "Wis Dray is a baker.", a resident known to have the trade the visitor has; else no line.
/// The resident who answers counts too ("I am a baker."), and the visitor's own trade is never asked of them.
fn trade(a: &Ask, s: &Said) -> Option<SpeechPlan> {
    let c = s.concept?;
    let want = c.mcl();
    let world = a.g.sim.world();
    let has = |p: &world::Person| crate::concepts::mcl_of_trade(&p.trade) == Some(want);
    let known_to_have = |p: &world::Person| {
        a.g.soc.minds.relation(a.me, p.id).familiarity > 0
            && matches!(held_node(a.g, a.me, p.id, "Be", Role::Quality), Some((_, Node::En(Ent::Desc { concept, .. }))) if *concept == want)
    };
    if let Some(p) = world.people.iter().find(|p| p.id != a.me && known_to_have(p)) {
        return Some(Say::new(Act::Assert, Concept::Be).agent(Np::Name(p.name.clone())).thing(Np::A(c)).register(a.reg).said());
    }
    if world.people.get(a.me.index()).is_some_and(has) {
        return Some(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(c)).register(a.reg).said());
    }
    None
}

/// The origin named: a place of this world is "near" when it lies within the near range of the resident's stand, else
/// "far". A name that is no place of the world is asked about ("Where is Varn?") only when it is a capitalised proper
/// name. A compass or landscape word ("I am from the north.", "the coast") names a direction or a kind of land, not a
/// place of the world, and gets no line.
fn origin(a: &Ask, s: &Said) -> Option<SpeechPlan> {
    const LAND: [&str; 10] = ["north", "south", "east", "west", "coast", "river", "forest", "town", "village", "mountains"];
    let world = a.g.sim.world();
    let name = s.text.trim();
    match world.places.iter().find(|p| p.name.eq_ignore_ascii_case(name)) {
        Some(p) => {
            let near = a.g.stands.iter().find(|st| st.who == a.me).is_some_and(|st| place::dist(st.tile, p.entry) <= place::NEAR);
            let range = if near { Quality::Near } else { Quality::Far };
            Some(Say::new(Act::Assert, Concept::Be).agent(Np::Name(p.name.clone())).quality(range).register(a.reg).said())
        }
        None if LAND.iter().any(|c| c.eq_ignore_ascii_case(name)) => None,
        None if name.chars().next().is_some_and(char::is_uppercase) => Some(Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::Name(name.to_string())).register(a.reg).said()),
        None => None,
    }
}

/// A road travelled is answered with a welcome to the town: "Welcome to Dunmere.".
fn arrival(a: &Ask) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    Some(lingua::english::say::welcome(&world.name, a.reg))
}

/// Hungry or thirsty: the inn, and the price of bread there. Tired: where to sleep. Sick: a healer of the town, if any.
/// Fine or well: gladness. Not well, sad or angry: sympathy. Busy: a word of the visitor's time. Old or young: no line.
fn state(a: &Ask, s: &Said) -> Option<SpeechPlan> {
    match s.text.trim().to_lowercase().as_str() {
        "thirsty" => place::drink(&place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g }),
        "hungry" => {
            let inn = inn(a)?;
            Some(inn_is(inn).link(Op::And, vec![bread_costs()], None).register(a.reg).said())
        }
        "tired" => sleep_at_inn(a),
        "sick" | "ill" => healer(a),
        "fine" | "well" => Some(feeling(a, Quality::Good)),
        "not well" | "sad" | "angry" => Some(feeling(a, Quality::Bad)),
        "busy" => Some(busy(a)),
        _ => None,
    }
}

/// "I am glad." (`Good`) or "I am sorry to hear that." (`Bad`): the acknowledgement of a feeling, as reply/reaction.rs
/// `acknowledge` words it.
fn feeling(a: &Ask, quality: Quality) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(quality).register(a.reg).plan()
}

/// "Oh, you are busy!": the nearest the composer says to a visitor who is busy.
fn busy(a: &Ask) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Addressee).quality(Quality::Busy).register(a.reg).plan()
}

/// A resident who is a healer: "Ora Vell is at The Mill." (where they work). None when the town has no healer.
fn healer(a: &Ask) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let p = world.people.iter().find(|p| p.id != a.me && p.trade == "healer")?;
    let work = world.place(p.work).name.clone();
    Some(Say::new(Act::Assert, Concept::Be).agent(Np::Name(p.name.clone())).place(Np::Name(work)).register(a.reg).said())
}

/// A purpose: work is the "X needs help." answer; a room or sleep is where to sleep; to settle or live here is the
/// open work of the board, if any; a person sought is where they are (none without a name).
fn purpose(a: &Ask, s: &Said) -> Option<SpeechPlan> {
    match s.concept {
        Some(Concept::Work | Concept::Job) => {
            let na = news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
            Some(news::tell(&na, news::Want::Help))
        }
        Some(Concept::Sleep | Concept::Rest | Concept::Room) => sleep_at_inn(a),
        Some(Concept::Live | Concept::Stay) => {
            let na = news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
            news::request_work(&na)
        }
        _ => where_person(a, &s.text),
    }
}

/// Where a named person is ("Mira is at the mill."), else "I don't know Mira."; none without a name.
fn where_person(a: &Ask, name: &str) -> Option<SpeechPlan> {
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let pa = place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    Some(place::person(&pa, name).unwrap_or_else(|| {
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Name(name.to_string())).no().register(a.reg).said()
    }))
}

/// A skill: a job that needs it, when one is posted (the open request the resident backs); else "Good to know.".
fn skill(a: &Ask) -> Option<SpeechPlan> {
    let na = news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    // only a posted job needs a skill: one's own need is told to whom asks for work
    Some(news::work_request(&na).map(|r| news::work_line(&na, r)).unwrap_or_else(|| Say::new(Act::Exclaim, Concept::Be).agent(Np::Third(2)).quality(Quality::Good).register(a.reg).said()))
}

/// A plan: leaving or going is a farewell ("Goodbye."), staying is the inn to sleep at; any other plan gives no line.
fn plan(a: &Ask, s: &Said) -> Option<SpeechPlan> {
    match s.pred? {
        Concept::Leave | Concept::Go => Some(Say::bare(Act::Farewell).register(a.reg).said()),
        Concept::Stay => sleep_at_inn(a),
        _ => None,
    }
}

#[cfg(test)]
#[path = "visitor_tests.rs"]
mod tests;
