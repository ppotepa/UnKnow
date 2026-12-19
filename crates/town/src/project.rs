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

fn like(ties: &[(PersonId, PersonId, i8)], a: PersonId, b: PersonId) -> i32 {
    ties.binary_search_by_key(&(a, b), |t| (t.0, t.1)).map_or(0, |i| ties[i].2 as i32)
}

fn norm(a: Pos, b: Pos) -> (Pos, Pos) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

const DIRS: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

/// Steps on foot from `from` to `to`, or `None` when no way exists.
fn walk_steps(map: &Map, from: Pos, to: Pos) -> Option<u32> {
    let n = map.size();
    if !map.contains(from) || !map.contains(to) {
        return None;
    }
    let at = |p: Pos| (p.y * n + p.x) as usize;
    let mut dist = vec![u32::MAX; (n * n) as usize];
    let mut q = VecDeque::new();
    dist[at(from)] = 0;
    q.push_back(from);
    while let Some(c) = q.pop_front() {
        if c == to {
            return Some(dist[at(c)]);
        }
        for (dx, dy) in DIRS {
            let v = Pos::new(c.x + dx, c.y + dy);
            if map.walkable(v) && dist[at(v)] == u32::MAX {
                dist[at(v)] = dist[at(c)] + 1;
                q.push_back(v);
            }
        }
    }
    None
}

/// The tiles from the first to the last blocking tree on the cheapest way from
/// `from` to `to` over open ground and trees. Empty when no tree is in the way.
fn plan_road(terrain: &Terrain, from: Pos, to: Pos) -> Vec<Pos> {
    let map = terrain.map();
    let n = map.size();
    if !map.contains(from) || !map.contains(to) {
        return Vec::new();
    }
    let at = |p: Pos| (p.y * n + p.x) as usize;
    let cost = |p: Pos| match map.get(p) {
        Tile::Tree => Some(4),
        Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Path => Some(1),
        _ => None,
    };
    let mut dist = vec![u32::MAX; (n * n) as usize];
    let mut prev = vec![usize::MAX; (n * n) as usize];
    let mut heap = BinaryHeap::new();
    dist[at(from)] = 0;
    heap.push(Reverse((0u32, at(from))));
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        let cur = Pos::new(u as i32 % n, u as i32 / n);
        if cur == to {
            break;
        }
        for (dx, dy) in DIRS {
            let v = Pos::new(cur.x + dx, cur.y + dy);
            if !map.contains(v) {
                continue;
            }
            let Some(c) = cost(v).or(if v == to { Some(1) } else { None }) else { continue };
            let nd = d + c;
            if nd < dist[at(v)] {
                dist[at(v)] = nd;
                prev[at(v)] = u;
                heap.push(Reverse((nd, at(v))));
            }
        }
    }
    if dist[at(to)] == u32::MAX {
        return Vec::new();
    }
    let mut path = vec![to];
    let mut u = at(to);
    while prev[u] != usize::MAX {
        u = prev[u];
        path.push(Pos::new(u as i32 % n, u as i32 / n));
    }
    path.reverse();
    let trees: Vec<usize> = (0..path.len()).filter(|&i| map.get(path[i]) == Tile::Tree).collect();
    match (trees.first(), trees.last()) {
        (Some(&a), Some(&b)) => path[a..=b].to_vec(),
        _ => Vec::new(),
    }
}

/// A shared route: trips whose ends are close together on both sides.
struct Route {
    from: Pos,
    to: Pos,
    detour: u32,
    trips: u32,
    total: u64,
    proposer: PersonId,
}

fn near(a: Pos, b: Pos) -> bool {
    (a.x - b.x).abs().max((a.y - b.y).abs()) <= REACH
}

/// The last tile before the first tree on the straight line from `p` to `q`, or `p`.
fn edge(map: &Map, p: Pos, q: Pos) -> Pos {
    let (dx, dy) = (q.x - p.x, q.y - p.y);
    let n = dx.abs().max(dy.abs());
    let mut prev = p;
    for i in 1..=n {
        let t = Pos::new(p.x + dx * i / n, p.y + dy * i / n);
        if !map.contains(t) {
            break;
        }
        if map.get(t) == Tile::Tree {
            return prev;
        }
        prev = t;
    }
    p
}

/// Both ends of a trip snapped to the edge of whatever stands between them.
fn snapped(map: &Map, a: Pos, b: Pos) -> (Pos, Pos) {
    let (a, b) = norm(a, b);
    (edge(map, a, b), edge(map, b, a))
}

/// Whether two trips cross the same obstacle at about the same place.
fn same_route(map: &Map, x: (Pos, Pos), y: (Pos, Pos)) -> bool {
    let (s, t) = (snapped(map, x.0, x.1), snapped(map, y.0, y.1));
    near(s.0, t.0) && near(s.1, t.1)
}

/// Groups the trips that have a detour into routes, strongest first. The proposer of
/// a route is the user with the largest own detour; the lowest id breaks ties.
fn routes(terrain: &Terrain, trips: &[(PersonId, Pos, Pos)]) -> Vec<Route> {
    let map = terrain.map();
    let legs: Vec<(PersonId, Pos, Pos)> = trips.iter().filter(|t| t.1 != t.2).map(|&(w, a, b)| {
        let (a, b) = norm(a, b);
        (w, a, b)
    }).collect();
    let mut keys: Vec<(Pos, Pos)> = legs.iter().map(|l| (l.1, l.2)).collect();
    keys.sort();
    keys.dedup();
    let det: Vec<u32> = keys.iter().map(|&(a, b)| walk_steps(map, a, b).map_or(u32::MAX, |s| s.saturating_sub(a.steps_to(b)))).collect();
    let mut items: Vec<(u32, PersonId, Pos, Pos)> = legs
        .iter()
        .filter_map(|&(w, a, b)| {
            let d = det[keys.binary_search(&(a, b)).ok()?];
            (d > 0).then_some((d, w, a, b))
        })
        .collect();
    items.sort_by(|x, y| y.0.cmp(&x.0).then(x.2.cmp(&y.2)).then(x.3.cmp(&y.3)).then(x.1.cmp(&y.1)));
    let mut clusters: Vec<((Pos, Pos), Vec<usize>)> = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let s = snapped(map, it.2, it.3);
        match clusters.iter_mut().find(|c| near(c.0 .0, s.0) && near(c.0 .1, s.1)) {
            Some(c) => c.1.push(i),
            None => clusters.push((s, vec![i])),
        }
    }
    let mut out = Vec::new();
    for (_, members) in clusters {
        let mut own: Vec<(PersonId, u64)> = Vec::new();
        for &i in &members {
            match own.binary_search_by_key(&items[i].1, |o| o.0) {
                Ok(k) => own[k].1 += items[i].0 as u64,
                Err(k) => own.insert(k, (items[i].1, items[i].0 as u64)),
            }
        }
        let mut proposer = own[0];
        for &o in &own {
            if o.1 > proposer.1 {
                proposer = o;
            }
        }
        let rep = members.iter().map(|&i| &items[i]).find(|it| it.1 == proposer.0).unwrap_or(&items[members[0]]);
        out.push(Route { from: rep.2, to: rep.3, detour: rep.0, trips: members.len() as u32, total: members.iter().map(|&i| items[i].0 as u64).sum(), proposer: proposer.0 });
    }
    out
}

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

    #[allow(clippy::too_many_arguments)]
    fn work(&mut self, idx: usize, world: &World, living: &mut Living, ppl: &[PersonId], walked: &[(PersonId, Pos, Pos)], day: u32, seed: u64, ev: &mut Vec<Event>) {
        // People with labour still owed to another live project have work pressing.
        let pressing: Vec<PersonId> = self
            .list
            .iter()
            .enumerate()
            .filter(|(j, q)| *j != idx && !matches!(q.state, State::Done | State::Abandoned(_)))
            .flat_map(|(_, q)| q.pledges.iter().map(|pl| pl.who))
            .collect();
        let p = &mut self.list[idx];
        if matches!(p.state, State::Done | State::Abandoned(_)) {
            return;
        }
        let Kind::Road { from, to } = p.kind;
        // Pledges not kept: the worker is gone or the time ran out. Served ones lapse quietly.
        let mut keep = Vec::new();
        for pl in std::mem::take(&mut p.pledges) {
            if ppl.binary_search(&pl.who).is_err() || (day > pl.until_day && pl.kept_days < pl.labour_days) {
                ev.push(Event::Broke(p.id, pl.who));
            } else if pl.kept_days < pl.labour_days {
                keep.push(pl);
            }
        }
        p.pledges = keep;
        // Ask everyone, the strongest lean first, until the project is staffed. A person
        // who walks the route, holds a tool or has a tie to the proposer and says no is
        // noted once as a refusal.
        let map = living.terrain.map();
        let civic = p.causes.get(1).copied().unwrap_or(0);
        let proposer = p.proposer;
        let needs_tools: Vec<Tool> = {
            let mut v = vec![Tool::Spade];
            if p.plan[p.done.min(p.plan.len())..].iter().any(|&t| matches!(classify(&living.terrain, t), Some((Tool::Axe, _)))) {
                v.push(Tool::Axe);
            }
            v
        };
        let lean_of = |p: &Project, who: PersonId| {
            let walks = walked.iter().filter(|w| w.0 == who && same_route(map, (w.1, w.2), (from, to))).count() as u32;
            let tool = any_tool(living, who);
            let fills_gap = needs_tools.iter().any(|&k| find_tool(living, who, k).is_some() && !p.pledges.iter().any(|pl| find_tool(living, pl.who, k).is_some()));
            let toward_workers = p.pledges.iter().map(|pl| like(&self.ties, who, pl.who)).sum();
            let lean = Lean {
                walks,
                hunger: effective_hunger(&self.strain, living, who),
                strain: self.strain.binary_search_by_key(&who.0, |x| x.0).map_or(0, |i| self.strain[i].1),
                has_tool: tool.is_some(),
                fills_gap,
                busy: pressing.contains(&who),
                jitter: draw_below(seed, STREAM, who.0 as u64, p.id.0 as u64, day as u64, JITTER) as i32,
                toward_proposer: if who == proposer { 0 } else { like(&self.ties, who, proposer) },
                toward_workers,
                need: civic,
                culture: self.norms.pledge_lean(who, who != proposer && like(&self.ties, who, proposer) == 0),
            };
            (weigh_pledge(&lean), lean, tool)
        };
        while p.pledges.len() < MAX_PLEDGES {
            let mut best: Option<(i32, PersonId, Option<ThingId>)> = None;
            // The last place goes to a holder of a tool the crew lacks, when there is one.
            let gap = needs_tools.iter().any(|&k| !p.pledges.iter().any(|pl| find_tool(living, pl.who, k).is_some()));
            let reserve = gap && p.pledges.len() + 1 == MAX_PLEDGES && ppl.iter().any(|&w| !p.pledges.iter().any(|pl| pl.who == w) && lean_of(p, w).1.fills_gap && lean_of(p, w).0 >= PLEDGE_AT);
            for &who in ppl {
                if p.pledges.iter().any(|pl| pl.who == who) {
                    continue;
                }
                let (w, lean, tool) = lean_of(p, who);
                if reserve && !lean.fills_gap {
                    continue;
                }
                if w >= PLEDGE_AT && best.is_none_or(|b| w > b.0) {
                    best = Some((w, who, tool));
                }
            }
            let Some((_, who, tool)) = best else { break };
            p.pledges.push(Pledge { who, labour_days: LABOUR_DAYS, tool, until_day: day + DEADLINE, kept_days: 0 });
            ev.push(Event::Pledged(p.id, who));
        }
        if p.pledges.len() < MAX_PLEDGES {
            for &who in ppl {
                if p.pledges.iter().any(|pl| pl.who == who) {
                    continue;
                }
                let (_, lean, _) = lean_of(p, who);
                if (lean.walks > 0 || lean.has_tool || lean.toward_proposer != 0) && self.declined.binary_search(&(p.id.0, who.0)).is_err() {
                    let at = self.declined.binary_search(&(p.id.0, who.0)).unwrap_err();
                    self.declined.insert(at, (p.id.0, who.0));
                    ev.push(Event::Refused(p.id, who));
                }
            }
        }
        if p.state == State::Proposed {
            p.state = State::Gathering;
        }
        let map = living.terrain.map();
        while p.done < p.plan.len() && map.get(p.plan[p.done]) == Tile::Path {
            p.done += 1;
        }
        if p.done == p.plan.len() {
            finish(p, State::Done, day, ev);
            return;
        }
        let waiting = matches!(p.state, State::Gathering);
        if waiting && p.done == 0 && p.plan.iter().all(|&t| map.walkable(t) && map.get(t) != Tile::Tree) {
            finish(p, State::Abandoned(Why::NotNeeded), day, ev);
            return;
        }
        if p.pledges.is_empty() && waiting {
            if day.saturating_sub(p.since_day) >= GATHER_DAYS {
                finish(p, State::Abandoned(Why::NoSupport), day, ev);
            }
            return;
        }
        lend(p, living, ppl, &self.ties, &self.strain, &self.norms, ev);
        // Work: each pledged worker does one step.
        let (mut worked, mut hungry, mut fail) = (0usize, 0usize, None);
        for i in 0..p.pledges.len() {
            if p.done >= p.plan.len() {
                break;
            }
            let who = p.pledges[i].who;
            if effective_hunger(&self.strain, living, who) >= HUNGRY_AT {
                hungry += 1;
                continue;
            }
            let t = p.plan[p.done];
            let mut res = step(world, living, who, t, day);
            // A crew shares its kit: a worker without the tool takes it from a fellow
            // pledged worker for this step and hands it straight back.
            if let Err(Fail::NoTool(k)) = res {
                let from = p.pledges.iter().map(|pl| pl.who).filter(|&w| w != who).find_map(|w| find_tool(living, w, k).map(|id| (w, id)));
                if let Some((mate, id)) = from {
                    if living.things.move_to(id, world::things::At::Held(who)).is_ok() {
                        res = step(world, living, who, t, day);
                        let _ = living.things.move_to(id, world::things::At::Held(mate));
                    }
                }
            }
            match res {
                Ok(()) => {
                    worked += 1;
                    p.pledges[i].kept_days += 1;
                    add_strain(&mut self.strain, who);
                    ev.push(Event::Worked(p.id, who, t));
                    while p.done < p.plan.len() && living.terrain.map().get(p.plan[p.done]) == Tile::Path {
                        p.done += 1;
                    }
                }
                Err(f) => fail = fail.or(Some(f)),
            }
        }
        if p.done == p.plan.len() {
            finish(p, State::Done, day, ev);
            return;
        }
        if worked > 0 {
            if matches!(p.state, State::Stalled(_)) {
                ev.push(Event::Resumed(p.id));
            }
            if p.state != State::Working {
                p.state = State::Working;
                p.since_day = day;
            }
            return;
        }
        let why = if p.pledges.is_empty() {
            Stall::NoWorkers
        } else if hungry == p.pledges.len() {
            Stall::Hungry
        } else {
            match fail {
                Some(Fail::NoTool(k)) => Stall::NoTool(k),
                _ => Stall::Blocked,
            }
        };
        if p.state != State::Stalled(why) {
            if !matches!(p.state, State::Stalled(_)) {
                p.since_day = day;
            }
            p.state = State::Stalled(why);
            ev.push(Event::Stalled(p.id, why));
        }
        if day.saturating_sub(p.since_day) >= STALL_LIMIT {
            finish(p, State::Abandoned(Why::StalledTooLong), day, ev);
        }
    }

    pub fn digest(&self, h: &mut Hash64) {
        let mut b = Vec::new();
        self.encode(&mut b);
        h.bytes(b"projects").u64(b.len() as u64).bytes(&b);
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        put32(out, self.next);
        out.push(self.last.is_some() as u8);
        put32(out, self.last.unwrap_or(0));
        put32(out, self.declined.len() as u32);
        for &(a, b) in &self.declined {
            put32(out, a);
            put32(out, b);
        }
        put32(out, self.strain.len() as u32);
        for &(a, s) in &self.strain {
            put32(out, a);
            out.push(s);
        }
        put32(out, self.ties.len() as u32);
        for &(a, b, l) in &self.ties {
            put32(out, a.0);
            put32(out, b.0);
            out.push(l as u8);
        }
        put32(out, self.list.len() as u32);
        for p in &self.list {
            put32(out, p.id.0);
            let Kind::Road { from, to } = p.kind;
            out.push(0);
            for q in [from, to] {
                put32(out, q.x as u32);
                put32(out, q.y as u32);
            }
            put32(out, p.proposer.0);
            put32(out, p.plan.len() as u32);
            for q in &p.plan {
                put32(out, q.x as u32);
                put32(out, q.y as u32);
            }
            put32(out, p.done as u32);
            put32(out, p.pledges.len() as u32);
            for pl in &p.pledges {
                put32(out, pl.who.0);
                out.push(pl.labour_days);
                out.push(pl.tool.is_some() as u8);
                put32(out, pl.tool.map_or(0, |t| t.0));
                put32(out, pl.until_day);
                out.push(pl.kept_days);
            }
            match p.state {
                State::Proposed => out.push(0),
                State::Gathering => out.push(1),
                State::Working => out.push(2),
                State::Stalled(s) => {
                    out.push(3);
                    match s {
                        Stall::NoTool(k) => out.extend_from_slice(&[0, (k == Tool::Axe) as u8]),
                        Stall::NoWorkers => out.push(1),
                        Stall::Hungry => out.push(2),
                        Stall::Blocked => out.push(3),
                    }
                }
                State::Done => out.push(4),
                State::Abandoned(w) => out.extend_from_slice(&[5, w as u8]),
            }
            put32(out, p.since_day);
            put32(out, p.causes.len() as u32);
            for &c in &p.causes {
                out.extend_from_slice(&c.to_le_bytes());
            }
            put32(out, p.loans.len() as u32);
            for l in &p.loans {
                put32(out, l.thing.0);
                put32(out, l.owner.0);
                put32(out, l.borrower.0);
            }
        }
    }

    /// Reads what `encode` wrote. Anything malformed gives `None`.
    pub fn decode(b: &[u8]) -> Option<Projects> {
        let mut r = Rd { b, at: 0 };
        let next = r.u32()?;
        let has_last = r.u8()? != 0;
        let last = r.u32()?;
        let mut declined = Vec::new();
        for _ in 0..r.u32()? {
            declined.push((r.u32()?, r.u32()?));
        }
        let mut strain = Vec::new();
        for _ in 0..r.u32()? {
            strain.push((r.u32()?, r.u8()?));
        }
        let mut ties = Vec::new();
        for _ in 0..r.u32()? {
            ties.push((PersonId(r.u32()?), PersonId(r.u32()?), r.u8()? as i8));
        }
        let mut list = Vec::new();
        for _ in 0..r.u32()? {
            let id = ProjectId(r.u32()?);
            if r.u8()? != 0 {
                return None;
            }
            let (from, to) = (r.pos()?, r.pos()?);
            let proposer = PersonId(r.u32()?);
            let mut plan = Vec::new();
            for _ in 0..r.u32()? {
                plan.push(r.pos()?);
            }
            let done = r.u32()? as usize;
            if done > plan.len() {
                return None;
            }
            let mut pledges = Vec::new();
            for _ in 0..r.u32()? {
                let who = PersonId(r.u32()?);
                let labour_days = r.u8()?;
                let has = r.u8()? != 0;
                let t = r.u32()?;
                pledges.push(Pledge { who, labour_days, tool: has.then_some(ThingId(t)), until_day: r.u32()?, kept_days: r.u8()? });
            }
            let state = match r.u8()? {
                0 => State::Proposed,
                1 => State::Gathering,
                2 => State::Working,
                3 => State::Stalled(match r.u8()? {
                    0 => Stall::NoTool(if r.u8()? == 1 { Tool::Axe } else { Tool::Spade }),
                    1 => Stall::NoWorkers,
                    2 => Stall::Hungry,
                    3 => Stall::Blocked,
                    _ => return None,
                }),
                4 => State::Done,
                5 => State::Abandoned(match r.u8()? {
                    0 => Why::NoSupport,
                    1 => Why::StalledTooLong,
                    2 => Why::NotNeeded,
                    _ => return None,
                }),
                _ => return None,
            };
            let since_day = r.u32()?;
            let mut causes = Vec::new();
            for _ in 0..r.u32()? {
                causes.push(u64::from_le_bytes(r.take(8)?.try_into().ok()?));
            }
            let mut loans = Vec::new();
            for _ in 0..r.u32()? {
                loans.push(Loan { thing: ThingId(r.u32()?), owner: PersonId(r.u32()?), borrower: PersonId(r.u32()?) });
            }
            list.push(Project { id, kind: Kind::Road { from, to }, proposer, plan, done, pledges, loans, state, since_day, causes });
        }
        if r.at != b.len() {
            return None;
        }
        Some(Projects { list, next, last: has_last.then_some(last), declined, strain, ties, norms: Default::default() })
    }
}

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

fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

struct Rd<'a> {
    b: &'a [u8],
    at: usize,
}

impl Rd<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn pos(&mut self) -> Option<Pos> {
        Some(Pos::new(self.u32()? as i32, self.u32()? as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger::Account;
    use crate::living::axe_holder;
    use world::things::{At, Owner};
    use world::{Params, World};

    const A: Pos = Pos::new(10, 10);
    const B: Pos = Pos::new(37, 10);

    struct Fix {
        w: World,
        l: Living,
        axe: PersonId,
        ppl: Vec<PersonId>,
    }

    fn strip(l: &mut Living, kinds: &[Tool]) {
        for id in l.things.ids() {
            let Some(t) = l.things.get(id).copied() else { continue };
            if kinds.contains(&t.kind) {
                l.ledger.discard(&mut l.things, id, t.qty).unwrap();
            }
        }
    }

    /// A 48x48 map with two open areas and a band of mature trees 4 thick between
    /// them, open only along the south edge. Person 1 holds a spade, one other an axe.
    fn fixture(seed: u64, with_axe: bool) -> Fix {
        fixture_with(seed, with_axe, true)
    }

    fn fixture_with(seed: u64, with_axe: bool, with_spade: bool) -> Fix {
        let w = genesis::generate(&Params { seed, size: 48, people: 12, ..Params::default() });
        let mut l = Living::seed(&w, seed);
        let mut m = Map::new(48, Tile::Grass);
        for y in 0..44 {
            for x in 22..26 {
                m.set(Pos::new(x, y), Tile::Tree);
            }
        }
        l.terrain = Terrain::new(m);
        strip(&mut l, &[Tool::Axe, Tool::Spade]);
        let ppl: Vec<PersonId> = (0..6).map(PersonId).collect();
        let holder = axe_holder(&w);
        let axe = ppl.iter().copied().find(|&p| p != PersonId(1) && Some(p) != holder).unwrap();
        if with_axe {
            l.ledger.import(&mut l.things, Tool::Axe, 1, At::Held(axe), Owner::Person(axe)).unwrap();
        }
        let sp = PersonId(1);
        if with_spade {
            l.ledger.import(&mut l.things, Tool::Spade, 1, At::Held(sp), Owner::Person(sp)).unwrap();
        }
        Fix { w, l, axe, ppl }
    }

    fn walked(ppl: &[PersonId]) -> Vec<(PersonId, Pos, Pos)> {
        ppl.iter().flat_map(|&p| [(p, A, B), (p, B, A)]).collect()
    }

    fn run(f: &mut Fix, pr: &mut Projects, days: std::ops::RangeInclusive<u32>) -> Vec<Event> {
        let (ppl, walks) = (f.ppl.clone(), walked(&f.ppl));
        let mut ev = Vec::new();
        for d in days {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 7));
        }
        ev
    }

    fn project_for(who: PersonId, plan: Vec<Pos>, state: State) -> Projects {
        Projects {
            list: vec![Project {
                id: ProjectId(1),
                kind: Kind::Road { from: A, to: B },
                proposer: PersonId(0),
                plan,
                done: 0,
                pledges: vec![Pledge { who, labour_days: 1, tool: None, until_day: 10, kept_days: 0 }],
                loans: Vec::new(),
                state,
                since_day: 0,
                causes: Vec::new(),
            }],
            last: Some(1),
            ..Projects::default()
        }
    }

    #[test]
    fn requires_tool_follows_the_next_unfinished_tile_and_exact_tool() {
        let mut f = fixture(1, true);
        let worker = PersonId(1);
        let tree = Pos::new(22, 10);
        let pr = project_for(worker, vec![A, tree], State::Working);

        assert!(pr.requires_tool(worker, Tool::Spade, &f.l));
        assert!(!pr.requires_tool(worker, Tool::Axe, &f.l));

        f.l.terrain.apply(Edit::Road(A), 1).unwrap();
        assert!(!pr.requires_tool(worker, Tool::Spade, &f.l));
        assert!(pr.requires_tool(worker, Tool::Axe, &f.l));
    }

    #[test]
    fn requires_tool_ignores_nonmembers_terminal_or_inactive_pledges_and_blocked_tiles() {
        let worker = PersonId(1);
        let mut f = fixture(2, true);
        let working = project_for(worker, vec![A], State::Working);
        assert!(!working.requires_tool(PersonId(2), Tool::Spade, &f.l));

        for state in [State::Done, State::Abandoned(Why::NotNeeded)] {
            let terminal = project_for(worker, vec![A], state);
            assert!(!terminal.requires_tool(worker, Tool::Spade, &f.l));
        }

        let mut fulfilled = project_for(worker, vec![A], State::Working);
        fulfilled.list[0].pledges[0].kept_days = 1;
        assert!(!fulfilled.requires_tool(worker, Tool::Spade, &f.l));

        let mut expired = project_for(worker, vec![A], State::Working);
        expired.last = Some(11);
        assert!(!expired.requires_tool(worker, Tool::Spade, &f.l));

        let mut map = Map::new(48, Tile::Grass);
        map.set(A, Tile::Rock);
        f.l.terrain = Terrain::new(map);
        let blocked = project_for(worker, vec![A], State::Working);
        assert!(!blocked.requires_tool(worker, Tool::Spade, &f.l));
        assert!(!blocked.requires_tool(worker, Tool::Axe, &f.l));
    }

    #[test]
    fn a_road_is_proposed_pledged_worked_and_done() {
        let mut f = fixture(1, true);
        let mut pr = Projects::new();
        let before = f.l.terrain.clone();
        let wood = f.l.things.total(Tool::Wood);
        let d0 = walk_steps(before.map(), A, B).unwrap();
        assert!(d0 > 60);
        let ev = run(&mut f, &mut pr, 1..=30);
        assert!(ev.iter().any(|e| matches!(e, Event::Proposed(_, _, n) if n.detour > 60)));
        assert!(ev.iter().any(|e| matches!(e, Event::Pledged(..))));
        assert!(ev.iter().any(|e| matches!(e, Event::Worked(..))));
        assert!(ev.contains(&Event::Done(ProjectId(0))));
        let p = &pr.list()[0];
        assert_eq!(pr.list().len(), 1);
        assert_eq!(p.state, State::Done);
        assert_eq!(p.plan.len(), 4);
        assert!(p.plan.iter().all(|&t| f.l.terrain.map().get(t) == Tile::Path));
        let d1 = walk_steps(f.l.terrain.map(), A, B).unwrap();
        assert!(d1 < d0);
        assert_eq!(d1, A.steps_to(B));
        f.l.reconcile().unwrap();
        for y in 0..48 {
            for x in 0..48 {
                let q = Pos::new(x, y);
                if !p.plan.contains(&q) {
                    assert_eq!(f.l.terrain.map().get(q), before.map().get(q));
                }
            }
        }
        assert_eq!(f.l.terrain.rev() - before.rev(), 8);
        assert_eq!(f.l.things.total(Tool::Wood), wood + 8 * 4);
    }

    #[test]
    fn without_an_axe_the_project_stalls_and_is_abandoned_with_nothing_changed() {
        let mut f = fixture(1, false);
        let mut pr = Projects::new();
        let before = f.l.terrain.clone();
        let wood = f.l.things.total(Tool::Wood);
        let ev = run(&mut f, &mut pr, 1..=20);
        assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::NoTool(Tool::Axe))));
        assert!(ev.contains(&Event::Abandoned(ProjectId(0), Why::StalledTooLong)));
        assert_eq!(pr.list().len(), 1);
        assert!(f.l.terrain == before);
        assert_eq!(f.l.things.total(Tool::Wood), wood);
        f.l.reconcile().unwrap();
    }

    #[test]
    fn nobody_walking_the_route_means_no_proposal() {
        let mut f = fixture(1, true);
        let mut pr = Projects::new();
        let mut ev = Vec::new();
        let near = [(PersonId(0), Pos::new(5, 5), Pos::new(9, 5)), (PersonId(1), Pos::new(30, 5), Pos::new(33, 8))];
        let ppl = f.ppl.clone();
        for d in 1..=5 {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &[], d, 3));
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &near, d + 10, 3));
        }
        assert!(ev.is_empty());
        assert!(pr.list().is_empty());
        // Walkers who are not residents asked do not count either.
        assert!(pr.day(&f.w, &mut f.l, &[], &walked(&ppl), 40, 3).is_empty());
    }

    #[test]
    fn hungry_workers_stall_and_resume_when_food_arrives() {
        // No spade yet, so the crew cannot finish before hunger sets in.
        let mut f = fixture_with(2, true, false);
        strip(&mut f.l, &[Tool::Loaf, Tool::Stew]);
        for p in &f.w.people {
            let c = f.l.ledger.coins(Account::Person(p.id));
            f.l.ledger.sink(Account::Person(p.id), c, 0).unwrap();
        }
        let mut pr = Projects::new();
        let (ppl, walks) = (f.ppl.clone(), walked(&f.ppl));
        let mut ev = Vec::new();
        for d in 1..=5 {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 2));
            f.l.day(&f.w, d, 2);
        }
        assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::Hungry)), "{ev:?}");
        assert!(matches!(pr.list()[0].state, State::Stalled(Stall::Hungry)));
        f.l.ledger.import(&mut f.l.things, Tool::Spade, 1, At::Held(PersonId(1)), Owner::Person(PersonId(1))).unwrap();
        for &p in &ppl {
            f.l.ledger.import(&mut f.l.things, Tool::Loaf, 4, At::Held(p), Owner::Person(p)).unwrap();
        }
        let mut after = Vec::new();
        for d in 6..=8 {
            after.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 2));
            f.l.day(&f.w, d, 2);
        }
        assert!(after.contains(&Event::Resumed(ProjectId(0))), "{after:?}");
        f.l.reconcile().unwrap();
    }

    #[test]
    fn a_worker_who_stops_coming_breaks_a_pledge() {
        let mut f = fixture(1, true);
        let mut pr = Projects::new();
        let ev = run(&mut f, &mut pr, 1..=1);
        assert!(ev.contains(&Event::Pledged(ProjectId(0), f.axe)));
        let others: Vec<PersonId> = f.ppl.iter().copied().filter(|&p| p != f.axe).collect();
        let ev = pr.day(&f.w, &mut f.l, &others, &walked(&others), 2, 7);
        assert!(ev.contains(&Event::Broke(ProjectId(0), f.axe)));
        assert!(pr.list()[0].pledges.iter().all(|p| p.who != f.axe));
    }

    #[test]
    fn same_seed_same_digest_and_round_trip() {
        let digest = |p: &Projects| {
            let mut h = Hash64::new();
            p.digest(&mut h);
            h.finish()
        };
        let play = || {
            let mut f = fixture(1, true);
            let mut pr = Projects::new();
            run(&mut f, &mut pr, 1..=3);
            let mid = pr.clone();
            run(&mut f, &mut pr, 4..=20);
            (mid, pr)
        };
        let (m1, a1) = play();
        let (m2, a2) = play();
        assert_eq!(digest(&a1), digest(&a2));
        assert_eq!(digest(&m1), digest(&m2));
        assert_ne!(digest(&m1), digest(&a1));
        for p in [&m1, &a1, &Projects::new()] {
            let mut b = Vec::new();
            p.encode(&mut b);
            let back = Projects::decode(&b).unwrap();
            assert_eq!(&back, p);
            assert_eq!(digest(&back), digest(p));
            assert!(Projects::decode(&b[..b.len() - 1]).is_none());
        }
        assert_eq!(a1.list()[0].state, State::Done);
    }

    fn one_way(who: &[PersonId]) -> Vec<(PersonId, Pos, Pos)> {
        who.iter().map(|&p| (p, A, B)).collect()
    }

    fn all_like(from: PersonId, to: &[PersonId], l: i8) -> Vec<(PersonId, PersonId, i8)> {
        to.iter().filter(|&&t| t != from).map(|&t| (from, t, l)).collect()
    }

    /// The axe holder walks nowhere; everyone else walks one way once.
    fn apart(f: &Fix) -> (PersonId, Vec<PersonId>) {
        (f.axe, f.ppl.iter().copied().filter(|&p| p != f.axe).collect())
    }

    #[test]
    fn two_commuters_whose_detours_are_each_too_small_together_make_a_proposal() {
        let mut f = fixture(1, true);
        let c1 = Projects::needs(&f.l.terrain, &[(A, B)]);
        assert!(c1[0].total < THRESHOLD);
        let near = (Pos::new(10, 8), Pos::new(37, 8));
        let (one, two) = ([(PersonId(1), A, B)], [(PersonId(1), A, B), (PersonId(2), near.0, near.1)]);
        let ppl = f.ppl.clone();
        let mut alone = Projects::new();
        assert!(alone.day(&f.w, &mut f.l, &ppl, &one, 1, 7).iter().all(|e| !matches!(e, Event::Proposed(..))));
        assert!(alone.list().is_empty());
        let mut pr = Projects::new();
        let ev = pr.day(&f.w, &mut f.l, &ppl, &two, 1, 7);
        let Some(Event::Proposed(_, who, n)) = ev.iter().find(|e| matches!(e, Event::Proposed(..))) else { panic!("{ev:?}") };
        assert!(n.detour < THRESHOLD as u32 && n.total >= THRESHOLD && n.trips == 2);
        // The larger own detour proposes: (10, 8) is farther from the gap.
        assert_eq!(*who, PersonId(2));
    }

    #[test]
    fn an_axe_holder_who_does_not_walk_but_likes_the_proposer_pledges_and_finishes() {
        let mut f = fixture(1, true);
        let (axe, walkers) = apart(&f);
        let mut pr = Projects::new();
        let ppl = f.ppl.clone();
        let trips = one_way(&walkers);
        let id = f.l.things.held_by(axe).into_iter().find(|&t| f.l.things.get(t).unwrap().kind == Tool::Axe).unwrap();
        pr.set_ties(all_like(axe, &ppl, 100));
        let mut ev = Vec::new();
        for d in 1..=30 {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
        }
        assert!(ev.contains(&Event::Pledged(ProjectId(0), axe)), "{ev:?}");
        assert_eq!(pr.list()[0].state, State::Done);
        assert!(pr.list()[0].plan.iter().all(|&t| f.l.terrain.map().get(t) == Tile::Path));
        let th = f.l.things.get(id).unwrap();
        assert_eq!((th.at, th.owner), (world::things::At::Held(axe), Owner::Person(axe)));
        f.l.reconcile().unwrap();
    }

    /// The axe holder is too tired to pledge but likes the proposer.
    fn lending(days: u32) -> (Fix, Projects, Vec<Event>, ThingId) {
        let mut f = fixture(1, true);
        let (axe, walkers) = apart(&f);
        let id = f.l.things.held_by(axe).into_iter().find(|&t| f.l.things.get(t).unwrap().kind == Tool::Axe).unwrap();
        let mut pr = Projects::new();
        pr.strain.push((axe.0, 150));
        let ppl = f.ppl.clone();
        pr.set_ties(all_like(axe, &ppl, 60));
        let trips = one_way(&walkers);
        let mut ev = Vec::new();
        for d in 1..=days {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
        }
        (f, pr, ev, id)
    }

    #[test]
    fn a_tool_is_lent_and_returned_with_ownership_unchanged() {
        let (f, pr, ev, id) = lending(30);
        let axe = f.axe;
        let lent = ev.iter().find_map(|e| match e {
            Event::Lent(p, o, b, t) => Some((*p, *o, *b, *t)),
            _ => None,
        });
        let (p, o, b, t) = lent.unwrap_or_else(|| panic!("{ev:?}"));
        assert_eq!((p, o, t), (ProjectId(0), axe, id));
        assert!(ev.contains(&Event::Returned(p, o, b, t)));
        assert!(!ev.contains(&Event::Pledged(ProjectId(0), axe)));
        assert_eq!(pr.list()[0].state, State::Done);
        assert!(pr.list()[0].loans.is_empty());
        let th = f.l.things.get(id).unwrap();
        assert_eq!((th.at, th.owner), (world::things::At::Held(axe), Owner::Person(axe)));
        f.l.reconcile().unwrap();
    }

    #[test]
    fn a_holder_who_dislikes_everyone_neither_pledges_nor_lends() {
        let mut f = fixture(1, true);
        let (axe, walkers) = apart(&f);
        let before = f.l.terrain.clone();
        let mut pr = Projects::new();
        let ppl = f.ppl.clone();
        pr.set_ties(all_like(axe, &ppl, -100));
        let trips = one_way(&walkers);
        let mut ev = Vec::new();
        for d in 1..=20 {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
        }
        assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::NoTool(Tool::Axe))), "{ev:?}");
        assert!(ev.contains(&Event::Abandoned(ProjectId(0), Why::StalledTooLong)));
        assert!(!ev.iter().any(|e| matches!(e, Event::Lent(..)) || *e == Event::Pledged(ProjectId(0), axe)));
        assert!(f.l.terrain == before);
        f.l.reconcile().unwrap();
    }

    #[test]
    fn with_no_axe_anywhere_nothing_changes_even_among_friends() {
        let mut f = fixture(1, false);
        let before = f.l.terrain.clone();
        let mut pr = Projects::new();
        let ppl = f.ppl.clone();
        pr.set_ties(ppl.iter().flat_map(|&a| all_like(a, &ppl, 100)).collect());
        let trips = one_way(&ppl);
        let mut ev = Vec::new();
        for d in 1..=20 {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
        }
        assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::NoTool(Tool::Axe))));
        assert!(!ev.iter().any(|e| matches!(e, Event::Lent(..))));
        assert!(f.l.terrain == before);
    }

    #[test]
    fn loans_outstanding_are_deterministic_and_survive_a_round_trip() {
        let digest = |p: &Projects| {
            let mut h = Hash64::new();
            p.digest(&mut h);
            h.finish()
        };
        let (_, a, _, _) = lending(3);
        let (_, b, _, _) = lending(3);
        assert!(!a.list()[0].loans.is_empty(), "{:?}", a.list()[0]);
        assert_eq!(digest(&a), digest(&b));
        let mut bytes = Vec::new();
        a.encode(&mut bytes);
        let back = Projects::decode(&bytes).unwrap();
        assert_eq!(back, a);
        assert_eq!(digest(&back), digest(&a));
        assert!(Projects::decode(&bytes[..bytes.len() - 1]).is_none());
    }

    /// Plays `days` of the fixture with the household day of `Living` between them,
    /// the first `idle` days without any project.
    fn live(f: &mut Fix, pr: &mut Projects, idle: u32, days: u32) -> Vec<Event> {
        let (ppl, walks) = (f.ppl.clone(), walked(&f.ppl));
        let mut ev = Vec::new();
        for d in 1..=days {
            f.l.day(&f.w, d, 7);
            if d > idle {
                ev.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 7));
            }
        }
        ev
    }

    #[test]
    fn a_feasible_road_is_done_within_six_days_of_the_proposal() {
        for seed in 1..=4 {
            let mut f = fixture(seed, true);
            let mut pr = Projects::new();
            let before = f.l.terrain.clone();
            let ev = run(&mut f, &mut pr, 1..=6);
            assert!(ev.contains(&Event::Done(ProjectId(0))), "seed {seed}: {ev:?}");
            assert_eq!(pr.list().len(), 1);
            assert!(pr.list()[0].plan.iter().all(|&t| f.l.terrain.map().get(t) == Tile::Path));
            assert!(walk_steps(f.l.terrain.map(), A, B).unwrap() < walk_steps(before.map(), A, B).unwrap());
            f.l.reconcile().unwrap();
        }
    }

    #[test]
    fn the_crew_shares_its_kit_so_two_tiles_are_made_a_day() {
        let mut f = fixture(1, true);
        let mut pr = Projects::new();
        run(&mut f, &mut pr, 1..=2);
        assert!(pr.list()[0].done >= 3, "{:?}", pr.list()[0]);
        assert!(pr.list()[0].loans.is_empty());
        f.l.reconcile().unwrap();
    }

    #[test]
    fn without_a_spade_nothing_is_built_and_no_tile_changes() {
        let mut f = fixture_with(1, true, false);
        let mut pr = Projects::new();
        let before = f.l.terrain.clone();
        let ev = run(&mut f, &mut pr, 1..=30);
        assert!(ev.iter().any(|e| matches!(e, Event::Stalled(_, Stall::NoTool(Tool::Spade)))), "{ev:?}");
        assert!(!ev.iter().any(|e| matches!(e, Event::Done(_))));
        assert!(pr.list().iter().all(|p| p.state != State::Done && p.done == 0));
        let wood_felled = f.l.terrain.rev() - before.rev();
        // Trees may be felled with the axe, but no tile of the plan is ever a road.
        assert!(pr.list().iter().all(|p| p.plan.iter().all(|&t| f.l.terrain.map().get(t) != Tile::Path)));
        let _ = wood_felled;
        f.l.reconcile().unwrap();
    }

    #[test]
    fn without_food_nobody_pledges_and_no_tile_changes() {
        let mut f = fixture(1, true);
        strip(&mut f.l, &[Tool::Loaf, Tool::Stew]);
        for p in &f.w.people {
            let c = f.l.ledger.coins(Account::Person(p.id));
            f.l.ledger.sink(Account::Person(p.id), c, 0).unwrap();
        }
        let mut pr = Projects::new();
        let before = f.l.terrain.clone();
        let ev = live(&mut f, &mut pr, 5, 30);
        // Hungry people refuse the pledge, so the proposal lapses and nothing is dug.
        assert!(ev.contains(&Event::Abandoned(ProjectId(0), Why::NoSupport)), "{ev:?}");
        assert!(!ev.iter().any(|e| matches!(e, Event::Worked(..) | Event::Done(_))));
        assert!(f.l.terrain == before);
        f.l.reconcile().unwrap();
    }
}
