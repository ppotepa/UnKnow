//! What a resident can tell of tasks, assignments and orders (packet P35a, part 2): the tasks it made, took, or was
//! given by the leader; the wage it was offered; the orders the leader gave it; and whether a wage was paid.
//!
//! Evidence only. These functions read one resident's view of the chain and return small typed values. They never
//! word, decide, write, assign or pledge. Nothing here changes a task, an errand, a wage or a ledger. P35 wires them.
//!
//! Ground carries no leader, treasury or chain state, so these take the `Chain` as well (the smallest change: see
//! the report). The resident's knowledge is read from the record of the one resident only.
#![allow(dead_code)] // P35 wires these; until then nothing calls them.

use kernel::{GameTime, PersonId};
use overmind::leader::{Decree, Deed, Receiver, RuleKind, Task as LeaderTask, TaskState};
use overmind::picture::Measure;

use super::works::How;
use crate::chain::{Chain, Event, Reply};

/// A task as one resident knows it. `state` is what the resident last knew, which may be older than the leader's books.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Task {
    pub id: u32,
    pub what: Deed,
    pub author: PersonId,
    /// The one the task names (`Receiver::Person`, overmind leader.rs:36); None when anyone may take it.
    pub recipient: Option<PersonId>,
    /// The wage this resident knows of: the budget for the author (leader.rs:86), the wage offered for a hire
    /// (`Decree::Hire`, leader.rs:184). None for an order, and for a volunteer, who was given no wage.
    pub wage: Option<u32>,
    /// The deadline: known to the author only. The order message names the deed and the thing, not the day
    /// (orders.rs:60-72).
    pub deadline: Option<u32>,
    pub state: TaskState,
    pub known: How,
}

/// What the chain log says of one task and one resident, in order.
#[derive(Default)]
struct Record {
    /// Took the task without an offer (`Event::Volunteered`, chain.rs:231).
    volunteered: bool,
    /// The last answer this resident gave to an offer or an order (`Event::Answered`, chain.rs:357).
    last: Option<Reply>,
    /// Whether the counter on the wage that followed this resident's bargain was met (`Event::Counter`, chain.rs:376).
    counter_met: Option<bool>,
    /// The resident delivered the goods (`Event::Done`, chain.rs:324).
    done: bool,
    /// The resident said the task was impossible for them (`Event::Failed`, chain.rs:388).
    failed: bool,
}

fn record(log: &[(u32, Event)], task: u32, who: PersonId) -> Record {
    let mut r = Record::default();
    // Who was asked to bargain last on this task; the counter that follows belongs to them.
    let mut bargaining: Option<PersonId> = None;
    for &(_, e) in log {
        match e {
            Event::Volunteered { task: t, who: w } if t == task && w == who => r.volunteered = true,
            Event::Answered { task: t, who: w, reply } if t == task => {
                bargaining = (reply == Reply::Bargain).then_some(w);
                if w == who {
                    r.last = Some(reply);
                    r.counter_met = None;
                }
            }
            Event::Counter { task: t, met, .. } if t == task => {
                if bargaining == Some(who) {
                    r.counter_met = Some(met);
                }
                bargaining = None;
            }
            Event::Done { task: t, who: w } if t == task && w == who => r.done = true,
            Event::Failed { task: t, who: w, .. } if t == task && w == who => r.failed = true,
            // Outside this record: the same events of another task or of another person, a report of the
            // measure, and a postponement, which the record has no field for (kept as it was: no mark is set).
            Event::Volunteered { .. } | Event::Answered { .. } | Event::Counter { .. } => {}
            Event::Done { .. } | Event::Failed { .. } | Event::Reported(..) | Event::Postponed { .. } => {}
        }
    }
    r
}

/// Whether an offer this resident answered is a taking-on. An offer answered with a postponement, a refusal, a
/// wage counter the stores did not meet, or "impossible" is none of `Taken` (chain.rs:333-335, 358-389).
fn accepted(r: &Record) -> bool {
    match r.last {
        Some(Reply::Accept) => true,
        Some(Reply::Bargain) => r.counter_met == Some(true),
        Some(Reply::Refuse | Reply::Postpone | Reply::Impossible) | None => false,
    }
}

/// The tasks this resident may speak of: those it made, those it was given by a hire or an order, and those it took
/// or delivered. A task that was only posted on the board is not among them: its board entry has no claim
/// (leader.rs:63), so a reader learns none of it (board.rs:706). Sorted by id.
pub(crate) fn known(me: PersonId, chain: &Chain, _now: GameTime) -> Vec<Task> {
    let leader = chain.lead.leader.who;
    let mut out = Vec::new();
    for t in chain.lead.leader.tasks() {
        let author = t.author == me;
        let decree = chain.treasury.decrees.iter().rev().find_map(|&(_, d)| match d {
            Decree::Hire { task, who, wage } if task == t.id && who == me => Some(Some(wage)),
            Decree::Order { task, who } if task == t.id && who == me => Some(None),
            // Outside the pay and the order of this task: a decree of another task or of another person, and the
            // decrees that name no task (tax, store, rule, warning, delegation).
            Decree::Hire { .. } | Decree::Order { .. } => None,
            Decree::Tax(_) | Decree::Store(_) | Decree::Rule(_) | Decree::Warn(_) | Decree::Delegate { .. } => None,
        });
        let told = decree.is_some();
        let r = record(&chain.log, t.id, me);
        let took = r.volunteered || accepted(&r);
        if !(author || told || took || r.done || r.failed) {
            continue;
        }
        let state = if author {
            t.state
        } else if r.done {
            TaskState::Done
        } else if r.failed {
            TaskState::Failed
        } else if took {
            TaskState::Taken(me)
        } else {
            TaskState::Open
        };
        let known = if author {
            How::Made
        } else if took || r.done || r.failed {
            How::TakesPart
        } else {
            How::Heard(leader)
        };
        let wage = if author { (t.budget > 0).then_some(t.budget) } else { decree.flatten() };
        out.push(Task {
            id: t.id,
            what: t.deed,
            author: t.author,
            recipient: recipient(t),
            wage,
            deadline: author.then_some(t.deadline),
            state,
            known,
        });
    }
    out.sort_by_key(|t| t.id);
    out
}

fn recipient(t: &LeaderTask) -> Option<PersonId> {
    match t.receiver {
        Receiver::Person(p) => Some(p),
        Receiver::Anyone | Receiver::Trade(_) => None,
    }
}

/// What the leader's orders told a resident, or what is in force for the town.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum OrderKind {
    /// An order to do a task (`Decree::Order`, leader.rs:186). The only kind a resident is ever told of.
    Task(u32),
    /// A tax rate (`Decree::Tax`, leader.rs:180). Nobody is told: the rate is taken from purses with no message
    /// (treasury.rs:85-96), so no resident can tell of it.
    Tax(u8),
    /// A rule (`Decree::Rule`, leader.rs:187). Its note carries no claim (treasury.rs:138), so no reader learns it.
    Rule(RuleKind),
    /// A warning of the leader (`Decree::Warn`, leader.rs:188). Its note carries no claim (treasury.rs:143), so no
    /// reader learns it.
    Warn(Measure),
}

/// One order a resident was told of, with the day it was given and by whom.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Order {
    pub kind: OrderKind,
    pub day: u32,
    pub by: PersonId,
    pub known: How,
}

/// The orders this resident was told of. Only `Decree::Order` reaches a resident (the message to the receiver,
/// chain.rs:331-349). Taxes, rules and warnings reach nobody here, so the `Tax`, `Rule` and `Warn` kinds are never
/// produced. `by` is the leader now in office; a decree made under an earlier leader is named by the present one.
pub(crate) fn orders(me: PersonId, chain: &Chain) -> Vec<Order> {
    let by = chain.lead.leader.who;
    chain
        .treasury
        .decrees
        .iter()
        .filter_map(|&(day, d)| match d {
            Decree::Order { task, who } if who == me => Some(Order { kind: OrderKind::Task(task), day, by, known: How::Heard(by) }),
            // Outside the orders of this person: an order to another, a pay, and the decrees that are not orders.
            Decree::Order { .. } | Decree::Hire { .. } => None,
            Decree::Tax(_) | Decree::Store(_) | Decree::Rule(_) | Decree::Warn(_) | Decree::Delegate { .. } => None,
        })
        .collect()
}

/// Whether a wage for the task was received, from a record the resident has. None exists, so this is always
/// `NoRecord`: the wage is a ledger `Pay` tagged `WHY_WAGE` with no task in it (treasury.rs:101), the owed entry is
/// dropped once it is paid (treasury.rs:104), and no memory note records a wage (`memory::trade` covers sales and
/// loans only). Assigned, done and paid are three facts; only the first two reach a resident.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Paid {
    Received(u32),
    NoRecord,
}

pub(crate) fn paid(_me: PersonId, _task: &Task) -> Paid {
    Paid::NoRecord
}
