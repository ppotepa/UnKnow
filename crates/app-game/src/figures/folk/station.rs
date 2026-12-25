//! What a person does at a station: which one they have come to, what of their work is shown there, and where the
//! furniture puts them.

use crate::game::Game;
use art::people::Action;
use faces::folk::On;
use kernel::PersonId;
use setting::Rest;
use world::built::{units, FixtureKind, Station, Task};

/// The top of a table, over the floor, in metres.
const TABLE: f64 = 0.77;
/// How far before the front of a bench or an anvil a worker stands, to the middle of their feet, and how far at most
/// they are moved there from the middle of their cell.
const AT_WORK: f64 = 0.25;
const MOVED: f64 = 0.6;

/// The station a person has come to and does not leave this frame.
#[derive(Clone, Copy)]
pub(super) struct Use {
    pub station: Station,
    fixture: FixtureKind,
    /// A table stands before who sits there.
    table: bool,
}

pub(super) fn use_of(g: &Game, who: PersonId) -> Option<Use> {
    let (place, level, nr) = g.sim.station_of(who)?;
    let body = &g.sim.bodies()[who.index()];
    let built = g.sim.world().built.iter().find(|b| b.place == place)?.level(level)?;
    let station = *built.stations.get(nr)?;
    if body.moving || (body.x, body.y) != station.rest || body.floor.place() != Some(place) || body.floor.level() != level {
        return None;
    }
    let (dx, dy) = station.facing.step();
    let ahead = units(45, i32::from(g.sim.world().params.tile_cm));
    let (x, y) = (station.rest.0 + dx * ahead, station.rest.1 + dy * ahead);
    let table = built.fixtures.iter().any(|f| f.kind == FixtureKind::Table && f.floor.holds(x, y));
    Some(Use { station, fixture: built.fixtures.get(usize::from(station.fixture))?.kind, table })
}

fn sits(used: &Use) -> bool {
    matches!(used.station.task, Task::Sit | Task::Pray) && matches!(used.fixture, FixtureKind::Bench | FixtureKind::Chair | FixtureKind::Stool)
}

/// What one does at a station in place of what they would do anywhere.
pub(super) fn action_at(used: &Use, action: Action) -> Action {
    let free = !matches!(action, Action::Sleep | Action::Talk | Action::Listen | Action::Death | Action::Stunned | Action::Hit);
    match used.station.task {
        _ if !free => action,
        _ if sits(used) => Action::Idle,
        Task::Work | Task::Cook => match used.fixture {
            FixtureKind::Anvil | FixtureKind::Forge => Action::Hammer,
            FixtureKind::Loom | FixtureKind::SpinningWheel => Action::Sew,
            FixtureKind::Oven | FixtureKind::Hearth | FixtureKind::Table => Action::Tend,
            // a counter is too high for hands at a board
            FixtureKind::Counter => Action::Idle,
            // nobody digs in a house
            _ if action == Action::Dig => Action::Tend,
            _ => action,
        },
        Task::Serve | Task::Buy | Task::Fetch => Action::Idle,
        _ => action,
    }
}

/// Where the furniture puts a person: on it or before it, the place of their feet and the way they face.
pub(super) fn posed(used: &Use, rest: Rest, action: Action, eats: bool, at: [f64; 3]) -> Option<(On, [f64; 3], f64)> {
    let facing = setting::plan::turn_of(used.station.facing);
    if used.station.task == Task::Sleep {
        let on = On::Bed { top: rest.top, pillow: rest.pillow };
        return (action == Action::Sleep).then_some((on, [rest.head[0], at[1], rest.head[1]], rest.turn));
    }
    if sits(used) {
        let table = used.table.then_some(TABLE);
        return (!action.lying()).then_some((On::Seat { top: rest.top, table, eats }, at, facing));
    }
    let mut feet = at;
    if matches!(used.station.task, Task::Work | Task::Cook) {
        let (s, c) = facing.to_radians().sin_cos();
        let off = (rest.mid[0] - at[0]) * s + (rest.mid[1] - at[2]) * c - rest.deep - AT_WORK;
        if off.abs() < MOVED {
            feet = [at[0] + s * off, at[1], at[2] + c * off];
        }
    }
    (!action.lying()).then_some((On::Work, feet, facing))
}

/// Work at a board brings its board with it. In a room the counter, the table or the oven stands there already, and the
/// board would stand through it.
pub(super) fn at_work(g: &Game, action: Action) -> Action {
    if g.indoors() && action == Action::Tend { Action::Idle } else { action }
}
