//! `--leader off|calm|neurotic` and `--leader-change DAY` (packet 6S11): the town's leader in a
//! real run. Each morning, after the town's own morning, the villagers' reports reach the leader
//! (`town::chain::Chain::day`), who reads the board, publishes tasks, hires, orders and pays wages
//! through the treasury. Off by default: no `Run` is made and nothing here is called, so no hash moves.

use overmind::council::Council;
use overmind::leader::{Character, TaskState};
use overmind::picture::Report;
use town::chain::{Chain, Event};
use town::ledger::Entry;
use town::treasury::{WHY_TAX, WHY_WAGE};

/// The two kinds of leader: calm acts late with more time, neurotic acts early with less.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Calm,
    Neurotic,
}

impl Kind {
    pub fn character(self) -> Character {
        match self {
            Kind::Calm => Character::from_neuroticism(10),
            Kind::Neurotic => Character::from_neuroticism(90),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Calm => "calm",
            Kind::Neurotic => "neurotic",
        }
    }
    fn other(self) -> Kind {
        match self {
            Kind::Calm => Kind::Neurotic,
            Kind::Neurotic => Kind::Calm,
        }
    }
}

/// The value of `--leader`: `None` for off.
pub fn parse_kind(word: Option<&str>) -> Result<Option<Kind>, String> {
    match word {
        None | Some("off") => Ok(None),
        Some("calm") => Ok(Some(Kind::Calm)),
        Some("neurotic") => Ok(Some(Kind::Neurotic)),
        Some(w) => Err(format!("unknown --leader {w}; use off, calm or neurotic")),
    }
}

/// The leader and what is kept to read the run afterwards.
pub struct Run {
    pub chain: Chain,
    pub kind: Kind,
    pub change_on: Option<u32>,
    pub changed_to: Option<(u32, u32)>,
    pub last: Option<String>,
    /// Mornings seen: `--leader-change DAY` counts the run's days from 1.
    mornings: u32,
    /// `--council N` (packet 8S1): the members behind the chair, who hear different reports, sit every
    /// few days and vote the tax and the decrees.
    pub council: Option<CouncilRun>,
}

/// A council beside the chain, and what it did.
pub struct CouncilRun {
    pub council: Council,
    log_seen: usize,
    decrees_seen: usize,
    /// Sittings held, decrees carried and outvoted on a majority, days the voted tax differed from the chair's.
    pub sittings: u32,
    pub carried: u32,
    pub outvoted: u32,
    pub tax_overruled: u32,
}

impl CouncilRun {
    /// The council of the first `n` people from the office holder on, each with a character from their own
    /// neuroticism; its chair has the median one.
    pub fn new(soc: &overmind::Society, world: &world::World, n: usize) -> Option<CouncilRun> {
        let first = soc.office()?;
        let folk = world.people.len() as u32;
        let members = (0..n as u32)
            .map(|i| {
                let id = kernel::PersonId((first.0 + i) % folk.max(1));
                let nervous = world.person(id).temperament.neuroticism;
                (id, Character::from_neuroticism((u32::from(nervous.0) * 100 / 65535) as u8))
            })
            .collect();
        Some(CouncilRun { council: Council::new(members)?, log_seen: 0, decrees_seen: 0, sittings: 0, carried: 0, outvoted: 0, tax_overruled: 0 })
    }
}

impl Run {
    /// A copy of the leader in the run, for the copy of a town; none with a council, which is not copied. Every field
    /// is named, so that a new one cannot be left out unseen.
    pub fn fork(&self) -> Option<Run> {
        let Run { chain, kind, change_on, changed_to, last, mornings, council } = self;
        if council.is_some() {
            return None;
        }
        Some(Run { chain: chain.clone(), kind: *kind, change_on: *change_on, changed_to: *changed_to, last: last.clone(), mornings: *mornings, council: None })
    }

    pub fn new(mut chain: Chain, kind: Kind, change_on: Option<u32>) -> Run {
        // A task is the leader's to hire or order for a day before a villager may offer (packet 6S6).
        chain.head_start = 1;
        Run { chain, kind, change_on, changed_to: None, last: None, mornings: 0, council: None }
    }

    /// One morning, after the town's own: the reports, the leader, the stores. Returns the day's line.
    pub fn morning(&mut self, town: &mut crate::Town, day: u32) -> String {
        self.mornings += 1;
        if self.change_on == Some(self.mornings) && self.changed_to.is_none() {
            self.kind = self.kind.other();
            if let Some(who) = self.chain.change_leader(&town.soc, self.kind.character()) {
                self.changed_to = Some((self.mornings, who.0));
            }
        }
        let rep = town.life.living().map(|l| l.last_report.clone()).unwrap_or_default();
        let world = town.sim.world();
        if let Some(c) = &self.council {
            self.chain.lead.leader.tax = c.council.tax;
        }
        self.chain.day(world, &mut town.life, &mut town.soc, &mut town.board, day, &rep);
        town.life.show_tasks(&self.chain);
        if let Some(c) = &mut self.council {
            // The members hear what the villagers reported, each only some of it; the chair's decrees
            // are put to the members; on a sitting day they vote the tax, which is the council's alone.
            let heard: Vec<(u32, Event)> = self.chain.log[c.log_seen..].to_vec();
            c.log_seen = self.chain.log.len();
            for (d, e) in heard {
                if let Event::Reported(measure, v) = e {
                    c.council.hear_some(Report { measure, value: v as u8, evidence: world::Evidence::Told, day: d });
                }
            }
            let decrees: Vec<overmind::leader::Decree> = self.chain.treasury.decrees[c.decrees_seen..].iter().map(|d| d.1).collect();
            c.decrees_seen = self.chain.treasury.decrees.len();
            for d in decrees {
                if c.council.passes(day, d) {
                    c.carried += 1;
                } else {
                    c.outvoted += 1;
                }
            }
            if c.council.sitting(day) {
                c.sittings += 1;
                c.council.vote_tax(day);
            }
            if self.chain.lead.leader.tax != c.council.tax {
                c.tax_overruled += 1;
            }
            self.chain.lead.leader.tax = c.council.tax;
        }
        let line = self.line(town, day);
        self.last = Some(line.clone());
        line
    }

    fn count(&self, f: impl Fn(TaskState) -> bool) -> usize {
        self.chain.lead.leader.tasks().iter().filter(|t| f(t.state)).count()
    }

    fn line(&self, town: &crate::Town, day: u32) -> String {
        let t = self.chain.lead.leader.tasks();
        format!(
            "LEADER day:{day} holder:{} kind:{} tasks:{} open:{} taken:{} done:{} stores:{} tax:{} carried:{}",
            self.chain.lead.leader.who.0,
            self.kind.name(),
            t.len(),
            self.count(|s| s == TaskState::Open),
            self.count(|s| matches!(s, TaskState::Taken(_))),
            self.count(|s| s == TaskState::Done),
            self.chain.treasury.coins(&town.life),
            self.chain.lead.leader.tax,
            self.chain.carried,
        )
    }

    /// The orders of the run (packet 6S6): the count of each of the five outcomes, then the first
    /// orders and answers as MCL text.
    pub fn orders(&self) -> String {
        let o = self.chain.outcomes;
        let mut s = format!("orders: accept {} refuse {} bargain {} postpone {} impossible {} counters_met {} failed_reasons {}", o[0], o[1], o[2], o[3], o[4], self.chain.counters.iter().filter(|c| c.4).count(), self.chain.failures.iter().map(|f| f.3.word()).collect::<Vec<_>>().join(","));
        for (day, task, order, said, reply) in &self.chain.samples {
            s.push_str(&format!("\n  ORDER day:{day} task:{task} {order} -> {said} = {reply:?}"));
        }
        s
    }

    /// The run's end: tasks by state, wages and taxes paid, goods carried, what a hand found short.
    pub fn summary(&self, town: &crate::Town) -> String {
        let (mut wages, mut tax) = (0u32, 0u32);
        if let Some(l) = town.life.living() {
            for e in l.ledger.entries() {
                if let Entry::Pay { coins, why, .. } = e {
                    if *why == WHY_WAGE {
                        wages += coins;
                    } else if *why == WHY_TAX {
                        tax += coins;
                    }
                }
            }
        }
        let t = self.chain.lead.leader.tasks();
        let change = self.changed_to.map_or("none".to_string(), |(d, w)| format!("run day {d} to person {w}"));
        let council = self.council.as_ref().map_or(String::new(), |c| {
            format!(" council {} sittings {} decrees carried {} outvoted {} tax overruled {} tax {}", c.council.members.len(), c.sittings, c.carried, c.outvoted, c.tax_overruled, c.council.tax)
        });
        format!(
            "leader: kind {} change {change} tasks {} done {} lapsed {} failed {} wages {wages} tax {tax} stores {} carried {} short {}",
            self.kind.name(),
            t.len(),
            self.count(|s| s == TaskState::Done),
            self.count(|s| matches!(s, TaskState::Lapsed(_))),
            self.count(|s| s == TaskState::Failed),
            self.chain.treasury.coins(&town.life),
            self.chain.carried,
            self.chain.short,
        ) + &council
    }
}

/// Goods that changed hands by sale between two people: the town's trades.
pub fn trades(town: &crate::Town) -> usize {
    use world::things::Owner;
    town.life.living().map_or(0, |l| l.ledger.entries().iter().filter(|e| matches!(e, Entry::Moved { from: Owner::Person(_), to: Owner::Person(_), .. })).count())
}
