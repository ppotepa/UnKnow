//! One day of work on a project: tool, step, strain and stalls.

use super::*;

impl Projects {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn work(&mut self, idx: usize, world: &World, living: &mut Living, ppl: &[PersonId], walked: &[(PersonId, Pos, Pos)], day: u32, seed: u64, ev: &mut Vec<Event>) {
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
}
