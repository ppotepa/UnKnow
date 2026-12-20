//! Shared projects of the town: a road that residents form from a measured need,
//! staff with pledges, supply with real tools and carry out as checked terrain
//! edits that cost time, food and tool wear.
//!
//! A need is measured from what people actually walk (`Projects::needs`): the steps
//! they take minus the steps the direct route would take. Trips whose ends lie
//! close together on both sides of the obstacle are one route, and its need is the
//! sum of the detours of everyone who walks it. When the sum passes the threshold,
//! the user with the largest own detour proposes it; nobody proposes the same road
//! twice. Everyone in town is asked for a pledge, the strongest lean first, and
//! weighs it by their own walking, hunger, tools, liking for the proposer and the
//! pledged workers, and the shared need (`weigh_pledge`). When the next tile needs a
//! tool that no fit pledged worker holds, a holder who likes the borrower (or has
//! pledged) lends it; the loan is returned when the project ends or the pledge does.
//! Once a day every pledged worker who
//! is not hungry and holds the tool the next step needs does one step: a mature
//! tree on the plan is felled through `Ledger::fell` (the wood goes to the worker),
//! anything else is cleared or laid as road through `Terrain::apply`. Tools wear and
//! working adds strain, which counts as hunger for the next days. A project can stall
//! (no tool, no workers, hunger, blocked), be abandoned, or be done when every plan
//! tile is a road.
//!
//! Free text is never a command: nothing here reads a request string, and the only
//! way a project changes the map is `Ledger::fell` and `Terrain::apply`. This is a
//! core crate: no floats, no hash maps, chance only through `kernel::draw_below`.

use crate::living::Living;
use kernel::hash::Hash64;
use kernel::{draw_below, PersonId};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};
use world::terrain::{Edit, Terrain, MATURE};
use world::things::{Kind as Tool, ThingId};
use world::{Map, Pos, Tile, World};

/// Detour times trips from which a resident proposes a road.
const THRESHOLD: u64 = 100;
/// Score from which a candidate pledges.
const PLEDGE_AT: i32 = 30;
/// Liking (-100..100) from which a holder lends a tool to a worker.
const LEND_LIKING: i32 = 20;
/// Extra lean of a holder of the one tool the crew lacks: without them nothing starts.
const GAP_BONUS: i32 = 15;
/// Strain from which a resident is too tired to be asked.
const OVERWORKED_AT: u8 = 30;
/// Chebyshev distance within which two route ends count as the same crossing.
const REACH: i32 = 16;
/// Largest random lean added to a pledge score.
const JITTER: u32 = 5;
/// Pledges one project takes at most.
const MAX_PLEDGES: usize = 4;
/// Days of labour one pledge promises.
const LABOUR_DAYS: u8 = 8;
/// Days a pledge stays valid.
const DEADLINE: u32 = 20;
/// Hunger (with strain) from which a worker does not work.
const HUNGRY_AT: u16 = 70;
/// Strain one day of work adds; it counts as hunger.
const WORK_COST: u8 = 10;
/// Strain that wears off each day.
const STRAIN_DECAY: u8 = 6;
/// Wear a spade takes for one step.
const SPADE_WEAR: u8 = 2;
/// Days without a pledge after which a proposal is dropped.
const GATHER_DAYS: u32 = 5;
/// Days of stalling after which a project is abandoned.
const STALL_LIMIT: u32 = 10;
/// A stream of draws of this module.
const STREAM: u16 = 0x5052;

/// Identifies a project.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ProjectId(pub u32);

/// What a project makes. The ends are kept in map order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Road { from: Pos, to: Pos },
}

/// How a project stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Proposed,
    Gathering,
    Working,
    Stalled(Stall),
    Done,
    Abandoned(Why),
}

/// Why work does not go on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stall {
    NoTool(Tool),
    NoWorkers,
    Hungry,
    Blocked,
}

/// Why a project was given up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    NoSupport,
    StalledTooLong,
    NotNeeded,
}

/// A measured need for a way between two places.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Need {
    pub from: Pos,
    pub to: Pos,
    /// Walking steps minus direct-route steps, or `u32::MAX` when unreachable.
    pub detour: u32,
    /// Trips that would use it, measured.
    pub trips: u32,
    /// The detours of all trips on the route added up.
    pub total: u64,
}

/// A tool lent to a pledged worker for one project; ownership does not change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Loan {
    pub thing: ThingId,
    pub owner: PersonId,
    pub borrower: PersonId,
}

/// A promise to work.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pledge {
    pub who: PersonId,
    pub labour_days: u8,
    pub tool: Option<ThingId>,
    pub until_day: u32,
    pub kept_days: u8,
}

/// One shared project.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Project {
    pub id: ProjectId,
    pub kind: Kind,
    pub proposer: PersonId,
    /// The tiles to make road, in order.
    pub plan: Vec<Pos>,
    pub done: usize,
    pub pledges: Vec<Pledge>,
    pub loans: Vec<Loan>,
    pub state: State,
    pub since_day: u32,
    pub causes: Vec<u64>,
}

/// What happened to a project.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Event {
    Proposed(ProjectId, PersonId, Need),
    Pledged(ProjectId, PersonId),
    Refused(ProjectId, PersonId),
    Worked(ProjectId, PersonId, Pos),
    Stalled(ProjectId, Stall),
    Resumed(ProjectId),
    Done(ProjectId),
    Abandoned(ProjectId, Why),
    /// A pledge not kept.
    Broke(ProjectId, PersonId),
    /// A tool lent: project, owner, borrower, thing.
    Lent(ProjectId, PersonId, PersonId, ThingId),
    /// A loan given back to its owner.
    Returned(ProjectId, PersonId, PersonId, ThingId),
}

/// All projects of the town.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Projects {
    list: Vec<Project>,
    next: u32,
    last: Option<u32>,
    /// (project, person) pairs that said no once, sorted.
    declined: Vec<(u32, u32)>,
    /// Strain from work by person, sorted, never zero.
    strain: Vec<(u32, u8)>,
    /// (holder, toward, liking) as last set by the caller, sorted.
    ties: Vec<(PersonId, PersonId, i8)>,
    /// What people expect of each other, renewed each morning when the culture is on; not saved.
    norms: crate::culture::Norms,
}

/// What one candidate brings to a pledge.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Lean {
    /// Their own trips on the route.
    pub walks: u32,
    /// Hunger including strain.
    pub hunger: u16,
    pub strain: u8,
    pub has_tool: bool,
    /// Holds a tool the plan still needs that no worker pledged so far holds.
    pub fills_gap: bool,
    /// Pledged elsewhere with labour still owed.
    pub busy: bool,
    pub jitter: i32,
    /// Their liking (-100..100) for the proposer; 0 for the proposer.
    pub toward_proposer: i32,
    /// Their liking added up over the workers already pledged.
    pub toward_workers: i32,
    /// The shared need of the route.
    pub need: u64,
    /// What the person's expectations add (`crate::culture`); 0 when the culture is off.
    pub culture: i32,
}

/// How much a candidate is for a pledge. They refuse outright (a large negative) when
/// hungry (`HUNGRY_AT`), overworked (`OVERWORKED_AT`) or with work pressing (pledged
/// to another project). Otherwise the terms are: 15 per own trip (at most 4), 20 for a
/// tool in hand, minus half the hunger, the proposer's liking over 4, the workers'
/// liking over 8 (at most 16 either way), a civic term of the shared need over 60 (at
/// most 5, smaller than any other pull), and a small lean. Small and replaceable.
pub fn weigh_pledge(l: &Lean) -> i32 {
    if l.hunger >= HUNGRY_AT || l.strain >= OVERWORKED_AT || l.busy {
        return -1000;
    }
    15 * l.walks.min(4) as i32 + if l.has_tool { 20 } else { 0 } + if l.fills_gap { GAP_BONUS } else { 0 } - (l.hunger / 2) as i32 + l.jitter + l.toward_proposer / 4 + (l.toward_workers / 8).clamp(-16, 16) + (l.need / 60).min(5) as i32 + l.culture
}

mod walking;
#[allow(unused_imports)]
use walking::*;

/// A shared route: trips whose ends are close together on both sides.
struct Route {
    from: Pos,
    to: Pos,
    detour: u32,
    trips: u32,
    total: u64,
    proposer: PersonId,
}

mod routing;
#[allow(unused_imports)]
use routing::*;

/// What a step on a tile does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Act {
    Fell,
    Clear,
    Road,
}

#[derive(Clone, Copy)]
enum Fail {
    NoTool(Tool),
    Blocked,
}

fn classify(terrain: &Terrain, t: Pos) -> Option<(Tool, Act)> {
    let tile = terrain.map().get(t);
    let rec = terrain.trees().binary_search_by_key(&t, |x| x.pos).ok().map(|i| terrain.trees()[i].size);
    match (tile, rec) {
        (Tile::Tree, Some(MATURE)) => Some((Tool::Axe, Act::Fell)),
        (Tile::Tree, _) | (_, Some(_)) => Some((Tool::Spade, Act::Clear)),
        (Tile::Grass | Tile::Tuft | Tile::Dirt, None) => Some((Tool::Spade, Act::Road)),
        _ => None,
    }
}

fn find_tool(living: &Living, who: PersonId, kind: Tool) -> Option<ThingId> {
    living.things.held_by(who).into_iter().find(|&id| living.things.get(id).is_some_and(|t| t.kind == kind && t.condition > 0))
}

fn any_tool(living: &Living, who: PersonId) -> Option<ThingId> {
    find_tool(living, who, Tool::Axe).or_else(|| find_tool(living, who, Tool::Spade))
}

/// One step on tile `t` by `who`, through the ledger or the checked terrain.
fn step(world: &World, living: &mut Living, who: PersonId, t: Pos, day: u32) -> Result<(), Fail> {
    let (need, act) = classify(&living.terrain, t).ok_or(Fail::Blocked)?;
    let tool = find_tool(living, who, need).ok_or(Fail::NoTool(need))?;
    match act {
        Act::Fell => {
            living.ledger.fell(world, &mut living.things, &mut living.terrain, who, tool, t, day).map_err(|_| Fail::Blocked)?;
        }
        Act::Clear | Act::Road => {
            let edit = if act == Act::Clear { Edit::Clear(t) } else { Edit::Road(t) };
            living.terrain.apply(edit, day).map_err(|_| Fail::Blocked)?;
            living.things.wear(tool, SPADE_WEAR);
        }
    }
    Ok(())
}

impl Projects {
    pub fn new() -> Projects {
        Projects::default()
    }

    pub fn list(&self) -> &[Project] {
        &self.list
    }

    /// Whether an active pledged worker's current project step requires this tool.
    /// Expiry is measured against the last project day processed.
    pub(crate) fn requires_tool(&self, who: PersonId, kind: Tool, living: &Living) -> bool {
        self.list.iter().any(|p| {
            let pledged = p.pledges.iter().any(|pl| {
                pl.who == who && pl.kept_days < pl.labour_days && self.last.is_none_or(|day| day <= pl.until_day)
            });
            if matches!(p.state, State::Done | State::Abandoned(_)) || !pledged {
                return false;
            }
            let Some(tile) = p.plan.iter().skip(p.done).copied().find(|&t| living.terrain.map().get(t) != Tile::Path) else {
                return false;
            };
            classify(&living.terrain, tile).is_some_and(|(need, _)| need == kind)
        })
    }

    /// Measures needs from what people actually walk: `trips` are (from, to) pairs
    /// walked today. A route and its way back count as one, and trips that cross
    /// the same obstacle at about the same place are one route whose `total` is the
    /// sum of their detours. Only routes with a detour are listed, strongest first.
    pub fn needs(terrain: &Terrain, trips: &[(Pos, Pos)]) -> Vec<Need> {
        let t: Vec<(PersonId, Pos, Pos)> = trips.iter().map(|&(a, b)| (PersonId(0), a, b)).collect();
        routes(terrain, &t).into_iter().map(|r| Need { from: r.from, to: r.to, detour: r.detour, trips: r.trips, total: r.total }).collect()
    }

    /// Sets how much each person likes each other: (holder, toward, -100..100).
    /// The caller sets it each day before `day`; what is not given counts as 0.
    pub fn set_ties(&mut self, ties: Vec<(PersonId, PersonId, i8)>) {
        let mut t = ties;
        t.sort_by_key(|x| (x.0, x.1));
        t.dedup_by_key(|x| (x.0, x.1));
        self.ties = t;
    }

    /// Sets the expectations that enter pledging and lending (`--culture on`).
    pub fn set_norms(&mut self, norms: crate::culture::Norms) {
        self.norms = norms;
    }

    /// The expectations now in force; empty when the culture is off.
    pub fn norms(&self) -> &crate::culture::Norms {
        &self.norms
    }

    /// One day of the projects. Calling it again for the same or an earlier day does nothing.
    pub fn day(&mut self, world: &World, living: &mut Living, people: &[PersonId], walked: &[(PersonId, Pos, Pos)], day: u32, seed: u64) -> Vec<Event> {
        let mut ev = Vec::new();
        if self.last.is_some_and(|d| d >= day) {
            return ev;
        }
        self.last = Some(day);
        for s in &mut self.strain {
            s.1 = s.1.saturating_sub(STRAIN_DECAY);
        }
        self.strain.retain(|s| s.1 > 0);
        let mut ppl = people.to_vec();
        ppl.sort();
        ppl.dedup();
        self.propose(&living.terrain, &ppl, walked, day, &mut ev);
        for i in 0..self.list.len() {
            self.run(i, world, living, &ppl, walked, day, seed, &mut ev);
        }
        ev
    }

    fn propose(&mut self, terrain: &Terrain, ppl: &[PersonId], walked: &[(PersonId, Pos, Pos)], day: u32, ev: &mut Vec<Event>) {
        let trips: Vec<(PersonId, Pos, Pos)> = walked.iter().filter(|w| ppl.binary_search(&w.0).is_ok()).copied().collect();
        let mut best: Option<(Route, Vec<Pos>)> = None;
        for r in routes(terrain, &trips) {
            if r.total < THRESHOLD || best.as_ref().is_some_and(|b| b.0.total >= r.total) {
                continue;
            }
            let ends = (r.from, r.to);
            if self.list.iter().any(|p| matches!(p.kind, Kind::Road { from, to } if same_route(terrain.map(), (from, to), ends))) {
                continue;
            }
            let plan = plan_road(terrain, r.from, r.to);
            let busy = self.list.iter().any(|p| !matches!(p.state, State::Done | State::Abandoned(_)) && p.plan.iter().any(|t| plan.contains(t)));
            if plan.is_empty() || busy {
                continue;
            }
            best = Some((r, plan));
        }
        let Some((r, plan)) = best else { return };
        // The town puts its labour into one road at a time.
        if self.list.iter().any(|p| !matches!(p.state, State::Done | State::Abandoned(_))) {
            return;
        }
        let id = ProjectId(self.next);
        self.next += 1;
        self.list.push(Project {
            id,
            kind: Kind::Road { from: r.from, to: r.to },
            proposer: r.proposer,
            plan,
            done: 0,
            pledges: Vec::new(),
            loans: Vec::new(),
            state: State::Proposed,
            since_day: day,
            causes: vec![((r.detour as u64) << 32) | r.trips as u64, r.total],
        });
        ev.push(Event::Proposed(id, r.proposer, Need { from: r.from, to: r.to, detour: r.detour, trips: r.trips, total: r.total }));
    }

    #[allow(clippy::too_many_arguments)]
    fn run(&mut self, idx: usize, world: &World, living: &mut Living, ppl: &[PersonId], walked: &[(PersonId, Pos, Pos)], day: u32, seed: u64, ev: &mut Vec<Event>) {
        self.work(idx, world, living, ppl, walked, day, seed, ev);
        let p = &mut self.list[idx];
        let over = matches!(p.state, State::Done | State::Abandoned(_));
        give_back(p, living, over, ev);
    }
}

mod labour;
#[allow(unused_imports)]
use labour::*;

mod save;
#[allow(unused_imports)]
use save::*;


fn finish(p: &mut Project, s: State, day: u32, ev: &mut Vec<Event>) {
    p.state = s;
    p.since_day = day;
    match s {
        State::Done => ev.push(Event::Done(p.id)),
        State::Abandoned(w) => ev.push(Event::Abandoned(p.id, w)),
        _ => {}
    }
}

/// Lends the tool the next tile needs to a fit pledged worker when none of them holds it.
/// A holder lends when they have pledged to this project or like the borrower at least
/// `LEND_LIKING`; a tool already on loan elsewhere is not lent on. Ownership stays.
#[allow(clippy::too_many_arguments)]
fn lend(p: &mut Project, living: &mut Living, ppl: &[PersonId], ties: &[(PersonId, PersonId, i8)], strain: &[(u32, u8)], norms: &crate::culture::Norms, ev: &mut Vec<Event>) {
    let Some(&t) = p.plan.get(p.done) else { return };
    let Some((need, _)) = classify(&living.terrain, t) else { return };
    let fit: Vec<PersonId> = p.pledges.iter().map(|pl| pl.who).filter(|&w| effective_hunger(strain, living, w) < HUNGRY_AT).collect();
    if fit.iter().any(|&w| find_tool(living, w, need).is_some()) {
        return;
    }
    let Some(&borrower) = fit.first() else { return };
    for &owner in ppl {
        if owner == borrower {
            continue;
        }
        let Some(id) = find_tool(living, owner, need) else { continue };
        if living.things.get(id).is_none_or(|x| !matches!(x.owner, world::things::Owner::Person(o) if o == owner)) {
            continue;
        }
        let pledged = p.pledges.iter().any(|pl| pl.who == owner);
        if !pledged && like(ties, owner, borrower) + norms.lend_bonus(owner) < LEND_LIKING {
            continue;
        }
        if living.things.move_to(id, world::things::At::Held(borrower)).is_ok() {
            p.loans.push(Loan { thing: id, owner, borrower });
            ev.push(Event::Lent(p.id, owner, borrower, id));
            return;
        }
    }
}

/// Returns the loans of a project whose borrower no longer holds a pledge, or all of them.
fn give_back(p: &mut Project, living: &mut Living, all: bool, ev: &mut Vec<Event>) {
    for l in std::mem::take(&mut p.loans) {
        if all || !p.pledges.iter().any(|pl| pl.who == l.borrower) {
            if living.things.get(l.thing).is_some_and(|x| x.at == world::things::At::Held(l.borrower)) && living.things.move_to(l.thing, world::things::At::Held(l.owner)).is_ok() {
                ev.push(Event::Returned(p.id, l.owner, l.borrower, l.thing));
            }
        } else {
            p.loans.push(l);
        }
    }
}

fn effective_hunger(strain: &[(u32, u8)], living: &Living, who: PersonId) -> u16 {
    let s = strain.binary_search_by_key(&who.0, |x| x.0).map_or(0, |i| strain[i].1);
    living.hunger(who) as u16 + s as u16
}

fn add_strain(strain: &mut Vec<(u32, u8)>, who: PersonId) {
    match strain.binary_search_by_key(&who.0, |x| x.0) {
        Ok(i) => strain[i].1 = strain[i].1.saturating_add(WORK_COST),
        Err(i) => strain.insert(i, (who.0, WORK_COST)),
    }
}

#[cfg(test)]
mod tests;
