//! The one who answers, as messages with the world's ids (docs/lingua.md 22.16): the first source of `answers::query`.
//!
//! Each fact is a message that one who answers would say of themself, read from what the world holds and nothing else:
//! the name, the trade, where they live and work, the kin of the household, and what the routine has them doing now.
//! The age and the kin are private: one who is reserved and hardly knows the asker gives them none here, and the older
//! answers of `answers::own` then refuse as they always did. The routine of tomorrow is read by `answers::plans`; the
//! age is worded by `answer::exact_age` and stays with `answers::own`.
use kernel::{GameTime, PersonId};
use lingua::say::{Arg, Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::mcl::{legend, Ent, Message, Node, Role};
use lingua::speech_plan::Content;
use world::{Activity, Kin};

use super::me::{Matter, Me};
use super::query::{beliefs, found_of, said_unasked, Query};
use crate::basis::Basis;
use crate::reply::Turn;
use crate::speech::Ground;

pub(crate) mod fears;
pub(crate) mod feelings;
mod around;
mod by_trade;
mod standing;
pub(crate) use standing::answer as stands;
mod day;
mod likes;
mod habits;
mod daily;
mod asked_life;
pub(crate) mod kin;
mod naming;
mod others;
mod people;
mod safety;
pub(crate) mod ties;
mod faith;
mod fellows_held;
mod craft;
pub(crate) mod traits;
pub(crate) mod wants;
mod wishes;
mod view;
pub(crate) use view::{answer as viewed, in_focus, words as viewed_words};
#[cfg(test)]
mod view_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod lived_tests;

/// What each kind of fact reads: who answers, who asks, when, the town, and how the one who answers is (`Me`).
struct Cx<'a> {
    me: PersonId,
    asker: PersonId,
    now: GameTime,
    g: &'a Ground<'a>,
    state: &'a Me,
    /// Reserved and hardly knowing the asker: feelings, fears and people are kept to oneself.
    private: bool,
}

/// Keeps a line when its message says all of it and is valid, with the speaker and the asker bound to their ids.
fn keep(out: &mut Vec<Message>, say: Say, me: PersonId, asker: PersonId) {
    if !say.lossless() {
        return;
    }
    let message = say.message();
    if message.validate().is_err() {
        return;
    }
    out.extend(crate::memory::bound(&message, me, asker));
}

/// Whether the model lists every true fact of an event about the one who answers (needs, wants, fears, the
/// home and the work; the habits of a day are listed for yesterday only, so they are not whole), and not only the strong cases (likings, trust): a yes-or-no about itself that no
/// fact agrees with is then a no.
pub(crate) fn complete(event: lingua::mcl::Concept) -> bool {
    [Concept::Need, Concept::Want, Concept::Frighten, Concept::Live, Concept::WorkV].iter().any(|c| c.mcl() == event)
}

/// Whether the one who answers keeps itself to itself with this asker: feelings, fears and people are then not listed,
/// and the lack of a fact says nothing.
pub(crate) fn private(me: PersonId, asker: PersonId, now: GameTime, g: &Ground) -> bool {
    Me::of(me, asker, now, g).is_none_or(|state| state.keeps(Matter::Feeling))
}

/// What `me` holds of itself, as messages, for a question of `asker` at `now`.
pub(crate) fn facts(me: PersonId, asker: PersonId, now: GameTime, g: &Ground) -> Vec<Message> {
    let world = g.sim.world();
    let (Some(person), Some(state)) = (world.people.get(me.index()), Me::of(me, asker, now, g)) else { return Vec::new() };
    let private = state.keeps(Matter::Feeling);
    let mut out = Vec::new();
    keep(&mut out, Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(person.name.clone())), me, asker);
    if let Some(trade) = crate::concepts::mcl_of_trade(&person.trade).and_then(lingua::concepts::from_mcl) {
        keep(&mut out, Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).thing(Np::A(trade)), me, asker);
    }
    let site = |id: kernel::PlaceId| {
        let place = world.place(id);
        Np::site(place.name.clone(), place.id.0)
    };
    keep(&mut out, Say::new(Act::Assert, Concept::Live).agent(Np::Speaker).place(site(person.home)), me, asker);
    if let Some(bio) = world.bio(me) {
        let mut kinds: Vec<Kin> = bio.kin.iter().map(|(_, kin)| *kin).collect();
        kinds.sort_unstable_by_key(|kin| *kin as usize);
        kinds.dedup();
        for kin in kinds {
            // the dictionary puts a son and a daughter under a person only: children stay children, so they are found
            let thing = match kin {
                Kin::Child => Concept::Child,
                _ => kin::kin_word_for(world, kin, bio.kin.iter().filter(|(_, k)| *k == kin).map(|(p, _)| *p)),
            };
            keep(&mut out, Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(thing)), me, asker);
        }
    }
    keep(&mut out, Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).place(site(person.work)), me, asker);
    // What the routine has them doing now: where they stand is the place of the slot, or they are on their way to it.
    if !person.routine.is_empty() {
        let slot = person.slot_at((now.hour() * 60 + now.minute()) as u16);
        let here = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) == Some(slot.place);
        let pred = match (slot.activity, here) {
            (Activity::Sleep, true) => Concept::Sleep,
            (Activity::Meal, true) => Concept::Eat,
            (Activity::Work, true) => Concept::WorkV,
            (Activity::Home | Activity::Social | Activity::Worship | Activity::Errand, true) => Concept::Stay,
            _ => Concept::Go,
        };
        keep(&mut out, Say::new(Act::Assert, pred).agent(Np::Speaker).ongoing().place(site(slot.place)), me, asker);
    }
    let cx = Cx { me, asker, now, g, state: &state, private };
    wants::add(&mut out, &cx);
    feelings::add(&mut out, &cx);
    fears::add(&mut out, &cx);
    people::add(&mut out, &cx);
    day::add(&mut out, &cx);
    safety::add(&mut out, &cx);
    traits::add(&mut out, &cx);
    likes::add(&mut out, &cx);
    out
}

/// What the one who answers is asked of its own life in a yes-or-no question or a question of the day, answered from what it
/// holds and always answered: its doings (`habits`), its day (`daily`), its friends and kin (`kin`). `None` when the line is
/// none of these.
pub(crate) use around::words;
pub(crate) use craft::{made_by_trade, wares};
pub(crate) use ties::them_as_kin;

pub(crate) fn lived(a: &super::own::Ask, m: &Message, graph_on: bool) -> Option<lingua::speech_plan::SpeechPlan> {
    naming::answer(a, m).or_else(|| others::answer(a, m)).or_else(|| fears::answer(a, m)).or_else(|| faith::answer(a, m)).or_else(|| craft::answer(a, m, graph_on)).or_else(|| ties::answer(a, m)).or_else(|| super::own::pastime(a, m)).or_else(|| asked_life::answer(a, m)).or_else(|| habits::answer(a, m, graph_on)).or_else(|| daily::answer(a, m)).or_else(|| kin::answer(a, m)).or_else(|| traits::answer(a, m))
        .or_else(|| wants::answer(a, m))
        .or_else(|| feelings::answer(a, m))
        .or_else(|| safety::answer(a, m))
        .or_else(|| wishes::answer(a, m)).or_else(|| by_trade::answer(a, m)).or_else(|| fellows_held::answer(a, m))
}

/// "Tell me about your life.": the trade, where it was born, and where it left or how long it has been here.
pub(crate) fn life(q: &Query, reg: Register) -> Option<Turn> {
    let own = super::own::Ask { me: q.me, asker: q.asker, now: q.now, reg, g: q.g };
    let mut work = Content::new(Concept::Be);
    work.agent = Arg::Addressee;
    work.thing = Arg::Asked;
    let held = |name: &str| {
        beliefs(q, false).find_map(|h| {
            let Some(Node::Ev { concept, roles, .. }) = h.claim.message().nodes.first() else { return None };
            let mine = roles.iter().any(|(r, id)| matches!(r, Role::Agent | Role::Theme)
                && matches!(h.claim.message().nodes.get(usize::from(id.0)), Some(Node::En(Ent::Person(p))) if *p == q.me.0));
            (mine && legend::name_of(*concept) == name).then(|| said_unasked(q, &found_of(q, h, *concept), reg)).flatten()
        })
    };
    let parts = [
        super::own::reply(&own, Act::AskWh(Wh::What), &work),
        held("Born"),
        held("Leave").or_else(|| super::own::years(&own)),
    ];
    let plans: Vec<_> = parts.into_iter().flatten().collect();
    if plans.is_empty() {
        return None;
    }
    if let (Some(out), true) = (q.tr.beside, plans.len() > 1) {
        out.borrow_mut().get_or_insert_with(Default::default).more = plans[1..].iter().cloned().map(|p| (p, Basis::SelfModel)).collect();
    }
    Some(Turn::of(plans, 0, None, 0).with_basis(Basis::SelfModel))
}
