//! What a resident can tell of the shared projects (packet P35a, part 1): which roads it proposed or pledged
//! labour to, how far they stand, and what a worker still lacks.
//!
//! Evidence only. These functions read one resident's view of the projects and return small typed values. They
//! never word, decide, write, pledge or assign. Nothing here changes a project, a pledge or a loan. P35 wires them.
#![allow(dead_code)] // P35 wires these; until then nothing calls them.

use kernel::{GameTime, PersonId};
use world::things::Kind as Tool;
use world::{Pos, Tile};

use crate::living::Living;
use crate::project::{Kind, ProjectId, Stall, State};
use crate::speech::Ground;

/// How a resident came to know of a project or a task.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum How {
    /// Took part: pledged labour to the project (`Pledge.who`, project.rs:132), or took the task.
    TakesPart,
    /// Made it: proposed the road (`Project.proposer`, project.rs:145), or published the task (`Task.author`).
    Made,
    /// Was told by someone: a hire or an order from the leader reached the one it names (`Decree`, treasury.rs:120).
    Heard(PersonId),
    /// Read on the board. Never produced for a project: no section of the board holds a road (board.rs, `Section`).
    /// For a task the board entry has no claim (leader.rs:63), and a reader learns only entries with a claim
    /// (board.rs:706 in `readers`).
    OnTheBoard,
    /// Seen at work. Never produced: the engine keeps no record of who watched a project's work. `work` (project.rs:593
    /// on) emits `Worked` and `Stalled` as events only, and nothing files them in a resident's memory.
    Saw,
}

/// Whether a resident has pledged labour to a project, and whether it has worked on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mine {
    /// Pledged, and no day of labour yet (`Pledge.kept_days` is 0, project.rs:137).
    Pledged,
    /// Pledged, and at least one day of labour kept.
    Works,
    /// Neither pledged: the resident proposed it, or knows of it from the proposal alone, or no longer holds a pledge.
    Neither,
}

/// A project as one resident speaks of it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Job {
    pub id: ProjectId,
    pub kind: Kind,
    /// The engine's state of the project (project.rs:83). A resident who takes part speaks of it as it stands.
    pub state: State,
    /// The first tile still to be made road, when the living world shows one (project.rs:480-493 reads the same tile
    /// for the tool check). None without the living world.
    pub spot: Option<Pos>,
    pub mine: Mine,
    pub known: How,
}

/// How far a project has got, in words a resident can use. Never a share.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Progress {
    Begun,
    GoingOn,
    StandingStill,
    Done,
}

/// What a worker still lacks for a project. Only for a resident who takes part or proposed it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Needs {
    /// No more hands are wanted for this project: it is still gathering, or stalled for want of workers.
    pub hands: bool,
    /// A tool the next step needs and the resident does not hold (`Projects::requires_tool`, project.rs:480).
    /// None when no tool is lacking. Materials: the engine uses none (food and tool wear only).
    pub tool: Option<Tool>,
}

/// The projects this resident may speak of: those it pledged labour to, and those it proposed. A project reaches no
/// one else here. It is not on the board and not in the news, and nothing files who watched its work. Sorted by id.
pub(crate) fn known(me: PersonId, g: &Ground, _now: GameTime) -> Vec<Job> {
    let mut out = Vec::new();
    for p in g.projects.list() {
        let pledge = p.pledges.iter().find(|pl| pl.who == me);
        let known = match (pledge, p.proposer == me) {
            (Some(_), _) => How::TakesPart,
            (None, true) => How::Made,
            (None, false) => continue,
        };
        let mine = match pledge {
            Some(pl) if pl.kept_days > 0 => Mine::Works,
            Some(_) => Mine::Pledged,
            None => Mine::Neither,
        };
        let spot = g.living.and_then(|l| first_unmade(l, &p.plan, p.done));
        out.push(Job { id: p.id, kind: p.kind, state: p.state, spot, mine, known });
    }
    out.sort_by_key(|j| j.id);
    out
}

/// The first tile from `done` on that is not road yet, in plan order.
fn first_unmade(living: &Living, plan: &[Pos], done: usize) -> Option<Pos> {
    plan.iter().skip(done).copied().find(|&t| living.terrain.map().get(t) != Tile::Path)
}

/// How far the project has got, from its state alone. Making some of the road is not the whole road: only the
/// engine's Done means done. A pledge is not work done, so a pledged project still gathering is only begun.
/// Abandoned gives no word (None): it is not a stage of progress.
pub(crate) fn progress(job: &Job) -> Option<Progress> {
    match job.state {
        State::Proposed | State::Gathering => Some(Progress::Begun),
        State::Working => Some(Progress::GoingOn),
        State::Stalled(_) => Some(Progress::StandingStill),
        State::Done => Some(Progress::Done),
        State::Abandoned(_) => None,
    }
}

/// What the job still lacks, for a resident who takes part. None for a resident who only proposed it, since it
/// then tells it nothing about the work (the packet's rule: only when the resident takes part).
pub(crate) fn needs(me: PersonId, job: &Job, g: &Ground) -> Option<Needs> {
    if job.mine == Mine::Neither {
        return None;
    }
    let hands = matches!(job.state, State::Gathering | State::Stalled(Stall::NoWorkers));
    let tool = g.living.and_then(|l| {
        [Tool::Axe, Tool::Spade].into_iter().find(|&k| g.projects.requires_tool(me, k, l) && !holds(l, me, k))
    });
    Some(Needs { hands, tool })
}

/// Whether the resident holds a working tool of this kind: the check `find_tool` makes (project.rs:444), written
/// here from the public parts of `Things` because that helper is private.
fn holds(living: &Living, who: PersonId, kind: Tool) -> bool {
    living.things.held_by(who).into_iter().any(|id| living.things.get(id).is_some_and(|t| t.kind == kind && t.condition > 0))
}
