//! What a person does at a station: which one they have come to, what of their work is shown there, and where the
//! furniture puts them.

use crate::game::Game;
use art::people::Action;
use faces::folk::On;
use kernel::PersonId;
use setting::Rest;
use world::built::{units, FixtureKind, Station, Task, UNIT};

/// The top of a table, over the floor, in metres.
const TABLE: f64 = 0.77;
/// How far before the front of a bench or an anvil a worker stands, to the middle of their feet, and how far at most
/// they are moved there from the middle of their cell.
const AT_WORK: f64 = 0.25;
const MOVED: f64 = 0.6;
/// Under this a counter is not one to stand at with the hands on it, in metres.
const LOW: f64 = 0.6;

/// The station a person has come to and does not leave this frame.
#[derive(Clone, Copy)]
pub(super) struct Use {
    pub station: Station,
    fixture: FixtureKind,
    /// A table stands before who sits there.
    table: bool,
    /// The feet can be brought to the edge of the counter the station is at.
    edge: bool,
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
    let at = built.fixtures.get(usize::from(station.fixture))?;
    let metres = f64::from(g.sim.world().params.tile_cm) / f64::from(UNIT) / 100.0;
    let (f, facing) = (at.floor, setting::plan::turn_of(station.facing));
    let across = [f64::from(f.x1 - f.x0) * metres, f64::from(f.y1 - f.y0) * metres];
    let deep = if facing.to_radians().cos().abs() > 0.5 { across[1] } else { across[0] } / 2.0;
    let to_mid = [f64::from(f.x0 + f.x1) / 2.0 - f64::from(station.rest.0), f64::from(f.y0 + f.y1) / 2.0 - f64::from(station.rest.1)];
    let edge = at.kind == FixtureKind::Counter && to_edge(to_mid.map(|x| x * metres), facing, deep).abs() < MOVED;
    Some(Use { station, fixture: at.kind, table, edge })
}

/// How far ahead the feet have to go to stand before a fixture: `to_mid` from them to its middle, `facing` in degrees,
/// `deep` from its middle to its front.
fn to_edge(to_mid: [f64; 2], facing: f64, deep: f64) -> f64 {
    let (s, c) = facing.to_radians().sin_cos();
    to_mid[0] * s + to_mid[1] * c - deep - AT_WORK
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
            // the counter is the one of the room: the hands go on it
            FixtureKind::Counter => served(used),
            // nobody digs in a house
            _ if action == Action::Dig => Action::Tend,
            _ => action,
        },
        Task::Serve => served(used),
        Task::Buy | Task::Fetch => Action::Idle,
        _ => action,
    }
}

/// Hands on the counter for who stands close enough to it; anybody else waits.
fn served(used: &Use) -> Action {
    if used.edge { Action::Serve } else { Action::Idle }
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
    let mut on = On::Work;
    if matches!(used.station.task, Task::Work | Task::Cook | Task::Serve) {
        let (s, c) = facing.to_radians().sin_cos();
        let off = to_edge([rest.mid[0] - at[0], rest.mid[1] - at[2]], facing, rest.deep);
        if off.abs() < MOVED {
            feet = [at[0] + s * off, at[1], at[2] + c * off];
            if action == Action::Serve && rest.upper >= LOW {
                on = On::Counter { top: rest.upper };
            }
        }
    }
    (!action.lying()).then_some((on, feet, facing))
}

/// Work at a board brings its board with it. In a room the counter, the table or the oven stands there already, and the
/// board would stand through it.
pub(super) fn at_work(g: &Game, action: Action) -> Action {
    if g.indoors() && action == Action::Tend { Action::Idle } else { action }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::built::{Cell, Side};

    fn at_counter(task: Task, edge: bool) -> Use {
        let station = Station { fixture: 0, task, stand: Cell::new(0, 0), facing: Side::South, rest: (0, 0) };
        Use { station, fixture: FixtureKind::Counter, table: false, edge }
    }

    #[test]
    fn who_serves_has_the_hands_on_the_counter_and_a_buyer_waits() {
        let serving = at_counter(Task::Serve, true);
        assert_eq!(action_at(&serving, Action::Idle), Action::Serve);
        assert_eq!(action_at(&serving, Action::Talk), Action::Talk, "talk goes before serving");
        assert_eq!(action_at(&at_counter(Task::Work, true), Action::Idle), Action::Serve);
        assert_eq!(action_at(&at_counter(Task::Buy, true), Action::Idle), Action::Idle);
        assert_eq!(action_at(&at_counter(Task::Serve, false), Action::Idle), Action::Idle, "too far from the edge");
    }

    #[test]
    fn who_serves_stands_at_the_edge_of_the_counter() {
        let rest = Rest { mid: [0.0, 1.0], turn: 180.0, deep: 0.35, top: 0.0, upper: 1.02, pillow: 0.0, head: [0.0; 2] };
        let (on, feet, _) = posed(&at_counter(Task::Serve, true), rest, Action::Serve, false, [0.0; 3]).expect("on their feet");
        assert_eq!(on, On::Counter { top: 1.02 });
        assert!((feet[2] - 0.4).abs() < 1e-9, "{feet:?}");
        let talking = posed(&at_counter(Task::Serve, true), rest, Action::Talk, false, [0.0; 3]).map(|p| p.0);
        assert_eq!(talking, Some(On::Work));
    }
}
