//! What a resident can tell of its own making and gathering (packet P34a). Two questions: what it works at now,
//! read from the runs the engine makes for it (`Living::cook_once`, `Living::saw_planks`, `Living::fell_one`,
//! `Living::harvest`), and what it made or gathered on a day, read only from a record of its own in memory.
//!
//! A recipe is what the engine runs for a job (`Task::Recipe`); a product is what a run gives (`Product`). The two
//! are kept in different types: that bread needs flour and an oven says nothing about bread being made. The ledger
//! knows `Made`, `Felled` and `Import` rows, but a ledger row is not a memory: `made` never reads the ledger, and
//! when no record of the resident's own holds the day, it returns nothing.
//!
//! Evidence only: nothing here changes a world, a mind or a conversation, and nothing here words, decides or
//! promises. The stock read is the town's, not the resident's sight, so a state that rests on the stock is
//! `Standing::Unknown` (see `standing`).
// P34 wires these functions into the answers; until then nothing calls them.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId};
use world::things::Kind;
use world::PlaceKind;

use super::exchange::Standing;
use crate::admit::{self, Holder};
use crate::ledger::Recipe;
use crate::living::{self, Living};
use crate::memory::{self, Ev, Memory};
use crate::speech::Ground;

/// What the engine runs for a resident's job.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Task {
    /// One run of a recipe: the cook's bake or stew (`Living::cook_once`), the carpenter's saw (`Living::saw_planks`).
    Recipe(Recipe),
    /// The forester's felling of the nearest mature tree (`Living::fell_one`).
    Fell,
    /// The farmer's harvest on a harvest day (`Living::harvest`).
    Harvest,
}

/// Where a resident's work stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum State {
    /// The engine ran it on the day's pass (`LivingReport::made`, `felled`, or no `idle_for_lack` for the spade).
    Doing,
    /// Its inputs and tool are in the town where the engine would run it: the next pass can start it.
    CouldStart,
    /// The kinds the engine's check finds missing (the inputs), or the tool it needs in hand.
    Lacks(Vec<Kind>),
    /// The engine has no place to run it now: no room for the output (`Living::room_for_food`), no tree in reach
    /// (`Living::nearest_tree`).
    NoPlace,
    /// The engine runs nothing for this resident now: not its job, not a harvest day, or the stock cap is met.
    NotMyWork,
}

/// What a resident works at now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Work {
    /// The recipe or job the engine runs for the resident; `None` when it runs none (`State::NotMyWork`).
    pub task: Option<Task>,
    pub state: State,
    pub standing: Standing,
}

/// What a run gives: a thing made, or a thing gathered from the land. Never a recipe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Product {
    Made(Kind),
    Gathered(Kind),
}

/// The work a resident does now, from the runs the engine makes for it. `None` only when there is no town
/// with its own engine (`g.living` is absent); a resident the engine runs nothing for is `NotMyWork`.
///
/// The selection is the engine's own: a cook is the one `living::cook_of` names for a tavern (`Living::cook_once`
/// is run for it); the carpenter is a `carpenter` by the filter of `Living::saw_planks`; the forester is the one
/// `living::axe_holder` names (`Living::fell_trees`); a farmer is a `farmer` by the filter of `Living::harvest`.
/// The day's report (`Living::last_report`) says what ran; it is read only when its day is today.
pub(crate) fn now_making(me: PersonId, g: &Ground, now: GameTime) -> Option<Work> {
    let l = g.living?;
    let world = g.sim.world();
    let person = world.people.get(me.index())?;
    let day = now.day() as u32;
    let todays = l.last_report.day == day;
    let job: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
    let ran = |task_done: bool| todays && task_done;
    let not_mine = |task: Option<Task>| Work { task, state: State::NotMyWork, standing: Standing::Held };

    // The cook: the tavern whose cook (or host, or any worker there) is this resident, as `Living::cook` finds it.
    let tavern = world.places.iter().filter(|p| p.kind == PlaceKind::Tavern).map(|p| p.id).find(|&t| living::cook_of(world, &job, t) == Some(me));
    if let Some(t) = tavern {
        let done = l.last_report.made.iter().rev().find(|(p, r)| *p == me && matches!(r, Recipe::Bake | Recipe::Stew | Recipe::Mill)).map(|&(_, r)| r);
        if let (true, Some(r)) = (todays, done) {
            return Some(Work { task: Some(Task::Recipe(r)), state: State::Doing, standing: Standing::Held });
        }
        // The cook tries a bake first (the mill runs inside it when flour is lacking), else a stew (`Living::cook`).
        let bake_ok = missing(l, Recipe::Bake, t, me).is_empty() || (missing(l, Recipe::Bake, t, me) == [Kind::Flour] && missing(l, Recipe::Mill, t, me).is_empty());
        let (r, state) = if bake_ok {
            (Recipe::Bake, State::CouldStart)
        } else if missing(l, Recipe::Stew, t, me).is_empty() {
            (Recipe::Stew, State::CouldStart)
        } else {
            (Recipe::Bake, State::Lacks(missing(l, Recipe::Bake, t, me)))
        };
        let state = if room_full(l, t) { State::NoPlace } else { state };
        return Some(Work { task: Some(Task::Recipe(r)), state, standing: Standing::Unknown });
    }

    // The carpenter: the engine's filter on the trade (`Living::saw_planks`), at the workplace.
    if person.trade == "carpenter" {
        let shop = person.work;
        let sawn = ran(l.last_report.made.iter().any(|&(p, r)| p == me && r == Recipe::Saw));
        if sawn {
            return Some(Work { task: Some(Task::Recipe(Recipe::Saw)), state: State::Doing, standing: Standing::Held });
        }
        if l.things.total(Kind::Plank) >= living::PLANK_CAP {
            return Some(not_mine(Some(Task::Recipe(Recipe::Saw))));
        }
        let lacks = missing(l, Recipe::Saw, shop, me);
        let state = if !lacks.is_empty() {
            State::Lacks(lacks)
        } else if !in_hand(l, me, Kind::Saw) {
            State::Lacks(vec![Kind::Saw])
        } else {
            State::CouldStart
        };
        return Some(Work { task: Some(Task::Recipe(Recipe::Saw)), state, standing: Standing::Unknown });
    }

    // The forester: the one `living::axe_holder` names; it fells while the wood is under the target.
    if living::axe_holder(world) == Some(me) {
        if ran(l.last_report.felled.iter().any(|&(p, _)| p == me)) {
            return Some(Work { task: Some(Task::Fell), state: State::Doing, standing: Standing::Held });
        }
        if l.things.total(Kind::Wood) >= living::wood_target(world) {
            return Some(not_mine(Some(Task::Fell)));
        }
        let state = if !in_hand(l, me, Kind::Axe) {
            State::Lacks(vec![Kind::Axe])
        } else if l.nearest_tree(world.place(person.work).entry).is_none() {
            State::NoPlace
        } else {
            State::CouldStart
        };
        return Some(Work { task: Some(Task::Fell), state, standing: Standing::Unknown });
    }

    // The farmer: harvests on harvest days only (`Living::harvest`), with a spade in hand.
    if person.trade == "farmer" {
        if !living::is_harvest_day(day) {
            return Some(not_mine(Some(Task::Harvest)));
        }
        let spade = in_hand(l, me, Kind::Spade);
        let state = if !spade {
            State::Lacks(vec![Kind::Spade])
        } else if ran(!l.last_report.idle_for_lack.contains(&(me, Kind::Spade))) {
            State::Doing
        } else {
            State::CouldStart
        };
        let standing = if state == State::Doing { Standing::Held } else { Standing::Unknown };
        return Some(Work { task: Some(Task::Harvest), state, standing });
    }

    Some(not_mine(None))
}

/// What the resident made or gathered on `day`, from a record of its own only: a memory it holds of doing it
/// (`Ev::Did`), with the day of the record. `None` when no such record is held, which is the case for every
/// day until the engine writes one: no deed writer in town makes a `Make` or `Gather` record today (the
/// witnesses of `remember_witnesses` are attacks and hunts). A ledger row is not read here.
pub(crate) fn made(me: PersonId, _g: &Ground, memory: &Memory, day: u32) -> Option<Product> {
    memory
        .of(me)
        .into_iter()
        .filter(|m| m.kind == memory::Kind::Deed && m.ev == Ev::Did && m.day == day)
        .find_map(|m| {
            let gist = world::Gist::of(&m.msg).ok()?;
            let kind = stuff_kind(gist.thing)?;
            match gist.verb {
                "Make" => Some(Product::Made(kind)),
                "Gather" => Some(Product::Gathered(kind)),
                _ => None,
            }
        })
}

/// The thing a gist names, when it is a thing the town makes or gathers.
fn stuff_kind(s: world::Stuff) -> Option<Kind> {
    Some(match s {
        world::Stuff::Grain => Kind::Grain,
        world::Stuff::Flour => Kind::Flour,
        world::Stuff::Wood => Kind::Wood,
        world::Stuff::Loaf => Kind::Loaf,
        world::Stuff::Stew => Kind::Stew,
        _ => return None,
    })
}

/// The stock of a kind the engine's check counts for a run at `at`: the lots rooted at the place, and those the
/// resident holds (`admit::world_stock`). Negative counts are not possible; zero when none.
fn stock(l: &Living, kind: Kind, at: PlaceId, who: PersonId) -> u32 {
    let n = admit::world_stock(&l.things, kind, Holder::Place(at)) + admit::world_stock(&l.things, kind, Holder::Person(who));
    n.max(0) as u32
}

/// The input kinds a recipe lacks at `at`, in the order of `RecipeInfo::inputs`.
fn missing(l: &Living, r: Recipe, at: PlaceId, who: PersonId) -> Vec<Kind> {
    r.info().inputs.iter().filter(|&&(k, n)| stock(l, k, at, who) < u32::from(n)).map(|&(k, _)| k).collect()
}

/// Whether the resident holds a usable thing of a kind (condition above zero, as `Living::tool_of` checks).
fn in_hand(l: &Living, who: PersonId, kind: Kind) -> bool {
    l.things.held_by(who).into_iter().any(|id| l.things.get(id).is_some_and(|t| t.kind == kind && t.condition > 0))
}

/// Whether a tavern has no room for one more food (`Living::room_for_food` < 1). The engine also lets a stack of
/// the same food join; that is not read here.
fn room_full(l: &Living, tavern: PlaceId) -> bool {
    l.room_for_food(tavern) < 1
}
