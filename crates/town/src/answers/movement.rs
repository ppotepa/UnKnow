//! What a resident can tell of walking: its own walk, where its round takes it next, and another person's walk
//! as far as the resident sees it or remembers it (packet P32a, part 1).
//!
//! Evidence only. These functions read the world for one resident, return small typed values, and never word,
//! decide, write or promise. Nothing here changes a body, an errand, a routine or a memory. P32 wires them.
#![allow(dead_code)] // P32 wires these; until then nothing calls them.

use kernel::{GameTime, PersonId, PlaceId};
use lingua::mcl::{Ent, Message, Node, Role};
use sim::Goal;
use world::Activity;

use crate::memory::{Ev, Kind, Memory};
use crate::speech::Ground;

/// Whether the resident's own walk is under way, or its body stands in the place it was walking to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum State {
    Walking,
    Arrived,
}

/// The resident's own walk: the place it goes to, and whether it is on the way or has got there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Trip {
    /// The walk's place while it is held (`Sim::bound_for`, sim errand.rs:161), else the place the body stands at.
    pub to: PlaceId,
    /// Where it set out from. The engine keeps no such record (`Sim::plan` takes `at_place` and forgets it, sim
    /// lib.rs:1002-1030), so this is None until the engine keeps one (see the report).
    pub from: Option<PlaceId>,
    pub state: State,
}

/// How a resident tells of another person's walk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Seen {
    /// Seen now, standing still: in the same place as the resident, or outdoors within its sight.
    Here,
    /// Seen now, walking. `towards` is None: the witness rule (speech.rs:3188-3197) hands an onlooker a position
    /// and no heading, so the engine shows where the walk leads to nobody who watches it.
    Walking { towards: Option<PlaceId> },
    /// Remembered as seen (a `Sight` record, memory.rs:360), at the last minute it was laid down.
    Remembered { place: Option<PlaceId>, at: GameTime, source: Source },
    Unknown,
}

/// How a remembered sighting was known. Only `Saw` is produced: a heard line names the place it talks about, not
/// where the speaker stands, and no live record says a person was told where another walks (`Ev::Told` is written
/// only in tests, memory.rs:827 and day.rs:178). `Heard` and `Told` are kept so the source is never invented.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Source {
    Saw,
    Heard,
    Told,
}

/// The resident's own walk now, or None when the engine keeps no place for it.
///
/// Who decides what. The body decides whether it walks: `Body::moving` (sim lib.rs:96-108) is set by `Sim::plan`
/// (lib.rs:1002-1030) and cleared by `Sim::arrive` (lib.rs:1032-1043) and by the end of a walk in `step_walkers`
/// (lib.rs:1045-1080). Walking and Arrived are read from the body, never from the errand. The destination is
/// `Sim::bound_for` (errand.rs:161): the walk's place while a walk is held, else `at_place`, which only `arrive`
/// sets. The errand (`Sim::errand`, errand.rs:55) decides the place a walk is planned to (`walk_to`, errand.rs:192)
/// and where a slot that begins during the errand leads (`on_errand`, errand.rs:168, unless the slot is sleep). It
/// is not read here. The routine (`Person::routine`, world lib.rs:267; `slot_at`, lib.rs:280) decides the place only
/// when no errand is live, and only when a slot begins (`slot_starts`, sim lib.rs:939-967).
///
/// When the errand and the routine disagree, the walk under way is not re-planned: it goes on to the place it was
/// given, and the next slot changes it only when that slot begins. An errand past its `until` is no longer
/// returned by `Sim::errand`, but the walk it began continues until it ends, and nothing ends it by itself
/// (`Sim::end_errand` is called by the town, act.rs:99, act.rs:107, floor.rs:617, hunt.rs:74, hunt.rs:106).
///
/// Arrived only when the body stands in the place: for an indoor place the body must be inside it
/// (`inside == Some(place)`); for an outdoor place `at_place` set by `arrive` is the standing. Setting out is
/// Walking, never Arrived. A walk that has no route left stops where it stands (`Sim::set_terrain`, sim
/// lib.rs:971-1000): then `moving` is false and `bound_for` is `at_place`, so it reads as Arrived where the body is.
pub(crate) fn own(me: PersonId, g: &Ground, _now: GameTime) -> Option<Trip> {
    let sim = g.sim;
    let body = *sim.bodies().get(me.index())?;
    let to = sim.bound_for(me)?;
    if body.moving {
        return Some(Trip { to, from: None, state: State::Walking });
    }
    let indoor = sim.world().places.get(to.index())?.indoor;
    if indoor && body.inside != Some(to) {
        return None;
    }
    Some(Trip { to, from: None, state: State::Arrived })
}

/// Where the round takes the resident next, as an expectation: the place of the next slot that begins after `now`,
/// and the minute it is due. Not a fact about the future.
///
/// The slot is the first of `Person::routine` (world lib.rs:267) after the minute of `now`, else the first slot of
/// tomorrow. Two changes the engine makes at the slot's start are applied as the engine applies them: an errand
/// live at that moment leads to its place (`Goal::Place`; `Goal::Person` has no place of its own, so None), except
/// that sleep wins over an errand (`on_errand`, errand.rs:168); and an avoided place becomes home (`shun`,
/// errand.rs:183, read through the public `Sim::avoids`). Not applied: the mood-based stay at home (`stays_in`,
/// sim lib.rs:1327, private), so a social or errand slot may be kept at home on the day. The due minute is the
/// slot's minute; the engine adds a seeded offset of up to 15 minutes (`SLOT_JITTER`, sim lib.rs:33, private).
pub(crate) fn next(me: PersonId, g: &Ground, now: GameTime) -> Option<(PlaceId, GameTime)> {
    let sim = g.sim;
    let person = sim.world().people.get(me.index())?;
    let minute = (now.second_of_day() / 60) as u16;
    let (slot, day) = match person.routine.iter().find(|s| s.minute > minute) {
        Some(s) => (*s, now.day()),
        None => (*person.routine.first()?, now.day() + 1),
    };
    let due = GameTime(day * GameTime::DAY + u64::from(slot.minute) * GameTime::MINUTE);
    let place = match sim.errand(me) {
        Some(e) if slot.activity != Activity::Sleep => match e.goal {
            Goal::Place(p) => p,
            Goal::Person(_) => return None,
        },
        // No errand, or an errand while asleep: the slot's place, or home when the slot's place is avoided.
        None | Some(_) if sim.avoids(me, slot.place) => person.home,
        None | Some(_) => slot.place,
    };
    Some((place, due))
}

/// Whether another person is in sight of `me` now, by the witness rule speech.rs:3188-3197 (`remember_sights`):
/// both in the same place, or both outdoors within the resident's sight in tiles (`Profile::sight_tiles`). A
/// sleeping resident sees nobody (speech.rs:3183).
fn witnessed(me: PersonId, whom: PersonId, g: &Ground) -> bool {
    let sim = g.sim;
    let Some(a) = g.stands.iter().find(|s| s.who == me) else { return false };
    let Some(b) = g.stands.iter().find(|s| s.who == whom) else { return false };
    if sim.bodies().get(me.index()).is_some_and(|body| body.activity == Activity::Sleep) {
        return false;
    }
    let Some(person) = sim.world().people.get(me.index()) else { return false };
    let sight = i32::from(crate::memory::Profile::of(person).sight_tiles);
    let distance = (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs());
    match (a.place, b.place) {
        (Some(x), Some(y)) => x == y,
        (None, None) => distance <= sight,
        _ => false,
    }
}

/// What `me` may say of `whom`'s walk, from what `me` sees now. Returns Unknown when `me` does not see `whom`:
/// the position of `whom` is read only to decide that rule, and its walk only after it holds. Memory is not
/// read here (the Ground does not carry it); see `remembered`.
///
/// Walking is read from the body of `whom` (`Body::moving`, sim lib.rs:96-108) and only when `whom` is seen. A
/// visitor has no body, so a seen visitor is Unknown (its walking is not established), not Here.
pub(crate) fn of(me: PersonId, whom: PersonId, g: &Ground, _now: GameTime) -> Seen {
    if me == whom || !witnessed(me, whom, g) {
        return Seen::Unknown;
    }
    match g.sim.bodies().get(whom.index()) {
        Some(body) if body.moving => Seen::Walking { towards: None },
        Some(_) => Seen::Here,
        None => Seen::Unknown,
    }
}

/// The place a message puts its event in, read as `memory::place_of` does (memory.rs:673).
fn place_in(m: &Message) -> Option<u32> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Place)?;
    match m.nodes.get(id.0 as usize)? {
        Node::En(Ent::Place(l)) => Some(*l),
        // Outside on purpose: another entity (a person, a thing, a description), an event, an operator, a number, or a
        // part not understood. None of them is a place.
        Node::En(_) | Node::Ev { .. } | Node::Op { .. } | Node::Nu { .. } | Node::Nx { .. } => None,
    }
}

/// The person a message is about, in its theme role.
fn theme_in(m: &Message) -> Option<u32> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Theme)?;
    match m.nodes.get(id.0 as usize)? {
        Node::En(Ent::Person(p)) => Some(*p),
        // Outside on purpose: another entity (a place, a thing, a description), an event, an operator, a number, or
        // a part not understood. None of them is a person.
        Node::En(_) | Node::Ev { .. } | Node::Op { .. } | Node::Nu { .. } | Node::Nx { .. } => None,
    }
}

/// When a record says it happened: the day, and the last minute of that day, as an engine time.
fn at_of(day: u32, last: u16) -> GameTime {
    GameTime(u64::from(day) * GameTime::DAY + u64::from(last) * GameTime::MINUTE)
}

/// What `me` remembers of `whom`'s walk: the latest `Sight` record of `whom` (memory.rs:360, kind Sight, Ev Saw) laid
/// down by `now` or before. None when there is no such record. The place is the one the record names, None when
/// the sighting was outdoors. Heard and told records are not read (see `Source`).
pub(crate) fn remembered(me: PersonId, whom: PersonId, memory: &Memory, now: GameTime) -> Option<Seen> {
    memory
        .of(me)
        .into_iter()
        .filter(|m| m.kind == Kind::Sight && m.ev == Ev::Saw && theme_in(&m.msg) == Some(whom.0))
        .filter(|m| at_of(m.day, m.last) <= now)
        .max_by_key(|m| (m.day, m.last, m.fp))
        .map(|m| Seen::Remembered {
            place: place_in(&m.msg).map(PlaceId),
            at: at_of(m.day, m.last),
            source: Source::Saw,
        })
}
