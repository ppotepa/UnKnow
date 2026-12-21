//! What a resident can tell of tasks, assignments and orders (packet P35a, part 2): the tasks it made, took, or was
//! given by the leader; the wage it was offered; the orders the leader gave it; and whether a wage was paid.
//!
//! Evidence only. These functions read one resident's view of the chain and return small typed values. They never
//! word, decide, write, assign or pledge. Nothing here changes a task, an errand, a wage or a ledger. P35 wires them.
//!
//! A resident is told only what reached it (card B06B): an order or a hire is its own once the chain wrote an `Issue` for it
//! (`chain::receipt`), and the one who gave it is the leader of that morning, not the one in office now. What it carried is
//! the `Delivery` it made as the hand; what it was paid is the `Receipt` of its wage. A person with none of these has no record
//! of the task and `known` leaves it out, so a bystander, a witness or a successor is told nothing by the books.
//!
//! Ground carries no leader, treasury or chain state, so these take the `Chain` as well (the smallest change: see
//! the report). The resident's knowledge is read from the record of the one resident only.
#![allow(dead_code)] // P35 wires these; until then nothing calls them.

use kernel::{GameTime, PersonId};
use overmind::leader::{Decree, Deed, Receiver, RuleKind, Task as LeaderTask, TaskState};
use lingua::concepts::Concept;
use overmind::picture::Measure;
use world::things::Kind;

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
    /// The leader who gave this resident the order or the hire; None when none reached it (it made the task or took it unasked).
    pub issuer: Option<PersonId>,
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
    let mut out = Vec::new();
    for t in chain.lead.leader.tasks() {
        let author = t.author == me;
        let issue = chain.issued.iter().rev().find(|i| i.task == t.id && i.to == me).copied();
        let decree = chain.treasury.decrees.iter().rev().find_map(|&(_, d)| match d {
            Decree::Hire { task, who, wage } if task == t.id && who == me => Some(Some(wage)),
            Decree::Order { task, who } if task == t.id && who == me => Some(None),
            // Outside the pay and the order of this task: a decree of another task or of another person, and the
            // decrees that name no task (tax, store, rule, warning, delegation).
            Decree::Hire { .. } | Decree::Order { .. } => None,
            Decree::Tax(_) | Decree::Store(_) | Decree::Rule(_) | Decree::Warn(_) | Decree::Delegate { .. } => None,
        });
        // Told only when the order or the hire reached it: a decree naming a person who was gone or never answered tells it nothing.
        let told = issue.is_some();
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
        let known = match (author, took || r.done || r.failed, issue) {
            (true, _, _) => How::Made,
            (_, true, _) => How::TakesPart,
            (_, _, Some(i)) => How::Heard(i.by),
            (_, _, None) => How::OnTheBoard,
        };
        let wage = if author { (t.budget > 0).then_some(t.budget) } else if told { decree.flatten() } else { None };
        out.push(Task {
            id: t.id,
            what: t.deed,
            author: t.author,
            recipient: recipient(t),
            wage,
            deadline: author.then_some(t.deadline),
            state,
            known,
            issuer: issue.map(|i| i.by),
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
    /// A hire, with a wage, and not an order: the leader asked it all the same.
    pub hired: bool,
}

/// The orders and hires this resident was told of, oldest first. Only `Decree::Order` and `Decree::Hire` reach a resident (the message to the
/// receiver, `Chain::receive`), and only one that reached it counts (`Chain::issued`). Taxes, rules and warnings reach nobody here, so the `Tax`, `Rule` and
/// `Warn` kinds are never produced. `by` is the leader who gave the order that morning: a later change of office does not rename it.
pub(crate) fn orders(me: PersonId, chain: &Chain) -> Vec<Order> {
    chain
        .issued
        .iter()
        .filter(|i| i.to == me)
        .map(|i| Order { kind: OrderKind::Task(i.task), day: i.day, by: i.by, known: How::Heard(i.by), hired: i.hired })
        .collect()
}

/// Whether a wage for the task was received, from the receipt the chain wrote when the ledger paid it (`chain::receipt`). Assigned,
/// done and paid are three facts, and the wage is a ledger `Pay` tagged `WHY_WAGE` with no task in it (treasury.rs), which is
/// why the receipt keys it by task and payee. `NotYet` is only for a resident the stores still owe this task's wage to; every
/// other resident, with no receipt, has no record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Paid {
    Received(u32),
    NotYet,
    NoRecord,
}

pub(crate) fn paid(me: PersonId, task: &Task, chain: &Chain) -> Paid {
    if let Some(r) = chain.receipts.iter().rev().find(|r| r.task == task.id && r.payee == me) {
        return Paid::Received(r.coins);
    }
    // Owed to it, for this task, and still owed: the chain frees the coins of a task that failed or lapsed, so this is a live wage.
    if chain.treasury.owed.iter().any(|o| o.0 == task.id && o.1 == me) {
        Paid::NotYet
    } else {
        Paid::NoRecord
    }
}

/// What the resident carried for a task: only the hand knows. The author of a task, a witness and an outsider carried nothing and have no record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Delivered {
    /// This resident carried it: the day, the good (None when the deed had none), what was asked and what moved. A partial move says so
    /// (`moved < requested`); the rest is not claimed.
    Carried { day: u32, goods: Option<world::things::Kind>, requested: u16, moved: u16 },
    /// The resident holds the task and has carried nothing yet.
    NotYet,
    NoRecord,
}

pub(crate) fn delivered(me: PersonId, task: &Task, chain: &Chain) -> Delivered {
    if let Some(d) = chain.deliveries_of(task.id).filter(|d| d.hand == me && d.landed()).last() {
        return Delivered::Carried { day: d.day, goods: d.goods.map(|g| g.0), requested: d.requested, moved: d.moved };
    }
    // A task the books say is done but whose try the chain no longer keeps (the records are capped) is not "not yet".
    match task.state {
        TaskState::Taken(w) if w == me => Delivered::NotYet,
        _ => Delivered::NoRecord,
    }
}

/// One task as this resident stands to it: what it was told, what it carried, what it was paid.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Standing {
    pub task: Task,
    pub delivered: Delivered,
    pub paid: Paid,
}

/// The task this resident was a hand of (it took it, was hired or ordered and said yes, or delivered it), the newest first, with
/// what it carried and what it was paid. A task it only made, was only told of and did not take, or never heard of is not here.
pub(crate) fn as_hand(me: PersonId, chain: &Chain, now: GameTime) -> Vec<Standing> {
    let mut out: Vec<Standing> = known(me, chain, now)
        .into_iter()
        .filter(|t| t.known == How::TakesPart)
        .map(|task| {
            let (delivered, paid) = (delivered(me, &task, chain), paid(me, &task, chain));
            Standing { task, delivered, paid }
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.task.id));
    out
}

/// How much of a request moved, as the hand that carried it knows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Amount {
    pub moved: u16,
    pub requested: u16,
}

/// Where an errand stands, as a participant knows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stage {
    /// Made or told of, and nobody has taken it on.
    NotStarted,
    /// Taken on by a hand, nothing carried yet.
    UnderWay,
    /// Done. `Some` when this resident carried it; `None` for one who only knows it is done.
    Delivered(Option<Amount>),
    /// Carried in part by this resident: `moved` of `requested`.
    Short(Amount),
    /// Failed: a hand took it and could not do it, or the deadline passed on a task that was taken.
    Failed,
}

/// What a resident answers to "What happened to the bread?".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Outcome {
    /// The stage of the latest errand of that good the resident takes part in. `hand` is true when the resident is the
    /// one who was to carry it; false for the author of the task.
    Known { stage: Stage, hand: bool },
    /// No errand of that good this resident may speak of: a bystander, or a good no errand of its own is for.
    Unknown,
}

/// The stage of one task for the resident. The author reads it from the books only; a hand also reads the tries it made.
fn stage(me: PersonId, task: &Task, carried: Delivered) -> Stage {
    if task.author == me {
        return match task.state {
            // A task that lapsed was never taken (only an open task lapses; a taken one past its deadline fails, `Leader::act`), so
            // nothing was brought and nobody tried: that is "not started", not "could not".
            TaskState::Open | TaskState::Lapsed(_) => Stage::NotStarted,
            TaskState::Taken(_) => Stage::UnderWay,
            TaskState::Done => Stage::Delivered(None),
            TaskState::Failed => Stage::Failed,
        };
    }
    match carried {
        Delivered::Carried { requested, moved, .. } if moved < requested => Stage::Short(Amount { moved, requested }),
        Delivered::Carried { requested, moved, .. } => Stage::Delivered(Some(Amount { moved, requested })),
        Delivered::NotYet => Stage::UnderWay,
        Delivered::NoRecord => match task.state {
            TaskState::Done => Stage::Delivered(None),
            TaskState::Failed => Stage::Failed,
            // Told of the errand and not taken on: nothing done yet.
            _ => Stage::NotStarted,
        },
    }
}

/// The answer from the tasks this resident may speak of, each with what it carried. The latest task (highest id) decides;
/// a task only seen on the board is not among them and never answers.
fn answer(me: PersonId, found: &[(Task, Delivered)]) -> Outcome {
    match found.iter().filter(|(t, _)| t.known != How::OnTheBoard).max_by_key(|(t, _)| t.id) {
        Some((task, carried)) => Outcome::Known { stage: stage(me, task, *carried), hand: task.author != me },
        None => Outcome::Unknown,
    }
}

/// Whether the chain names this good for the task: as the lack the errand answers (`Errand.goods`) or as the goods a try carried
/// (`Delivery.goods`). Nothing else binds a good to a task.
fn of_good(chain: &Chain, task: u32, kinds: &[Kind]) -> bool {
    chain.errands.iter().any(|e| e.task == task && e.goods.is_some_and(|(k, _, _)| kinds.contains(&k)))
        || chain.deliveries_of(task).any(|d| d.goods.is_some_and(|(k, _)| kinds.contains(&k)))
}

/// "What happened to the bread?": the stage of the latest errand of `good` that `me` takes part in. It reads only what `known`
/// gives the resident and the tries of its own hand, so a bystander gets `Unknown`, and so does a good no errand it may speak of is for.
pub(crate) fn outcome(me: PersonId, chain: &Chain, now: GameTime, good: Concept) -> Outcome {
    let kinds = crate::concepts::things_of_mcl(good.mcl());
    let found: Vec<(Task, Delivered)> = known(me, chain, now)
        .into_iter()
        .filter(|t| of_good(chain, t.id, kinds))
        .map(|t| {
            let carried = delivered(me, &t, chain);
            (t, carried)
        })
        .collect();
    answer(me, &found)
}

#[cfg(test)]
mod paid_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use overmind::leader::Lapse;

    fn task(id: u32, author: u32, state: TaskState, known: How) -> Task {
        Task { id, what: Deed::Bring, author: PersonId(author), recipient: None, wage: None, deadline: None, state, known, issuer: None }
    }

    fn carried(requested: u16, moved: u16) -> Delivered {
        Delivered::Carried { day: 3, goods: None, requested, moved }
    }

    #[test]
    fn a_hand_who_carried_the_whole_request_sees_the_errand_delivered_with_its_amounts() {
        let t = task(1, 1, TaskState::Done, How::TakesPart);
        assert_eq!(answer(PersonId(2), &[(t, carried(2, 2))]), Outcome::Known {
            stage: Stage::Delivered(Some(Amount { moved: 2, requested: 2 })),
            hand: true,
        });
    }

    #[test]
    fn a_hand_who_carried_part_of_the_request_sees_the_errand_short_with_both_amounts() {
        let t = task(1, 1, TaskState::Done, How::TakesPart);
        assert_eq!(answer(PersonId(2), &[(t, carried(5, 2))]), Outcome::Known {
            stage: Stage::Short(Amount { moved: 2, requested: 5 }),
            hand: true,
        });
    }

    #[test]
    fn a_hand_who_took_the_errand_and_carried_nothing_yet_sees_it_under_way() {
        let t = task(1, 1, TaskState::Taken(PersonId(2)), How::TakesPart);
        assert_eq!(answer(PersonId(2), &[(t, Delivered::NotYet)]), Outcome::Known { stage: Stage::UnderWay, hand: true });
    }

    #[test]
    fn a_failed_errand_is_failed_for_the_hand_who_failed_it() {
        let t = task(1, 1, TaskState::Failed, How::TakesPart);
        assert_eq!(answer(PersonId(2), &[(t, Delivered::NoRecord)]), Outcome::Known { stage: Stage::Failed, hand: true });
    }

    #[test]
    fn the_author_of_an_errand_nobody_took_sees_it_not_started_and_no_amounts() {
        let t = task(1, 1, TaskState::Open, How::Made);
        assert_eq!(answer(PersonId(1), &[(t, Delivered::NoRecord)]), Outcome::Known { stage: Stage::NotStarted, hand: false });
    }

    #[test]
    fn the_author_of_a_done_errand_sees_it_delivered_without_the_amounts_the_hand_carried() {
        let t = task(1, 1, TaskState::Done, How::Made);
        assert_eq!(answer(PersonId(1), &[(t, carried(4, 1))]), Outcome::Known { stage: Stage::Delivered(None), hand: false });
    }

    #[test]
    fn a_resident_only_told_of_an_errand_it_has_not_taken_sees_it_not_started() {
        let t = task(1, 1, TaskState::Open, How::Heard(PersonId(1)));
        assert_eq!(answer(PersonId(2), &[(t, Delivered::NoRecord)]), Outcome::Known { stage: Stage::NotStarted, hand: true });
    }

    #[test]
    fn the_author_of_a_task_that_lapsed_unfinished_sees_it_not_started_not_failed() {
        for lapse in [Lapse::CauseGone, Lapse::Deadline, Lapse::Withdrawn] {
            let t = task(1, 1, TaskState::Lapsed(lapse), How::Made);
            assert_eq!(answer(PersonId(1), &[(t, Delivered::NoRecord)]), Outcome::Known { stage: Stage::NotStarted, hand: false }, "{lapse:?}");
        }
    }

    #[test]
    fn the_author_of_a_task_a_hand_could_not_do_sees_it_failed() {
        let t = task(1, 1, TaskState::Failed, How::Made);
        assert_eq!(answer(PersonId(1), &[(t, Delivered::NoRecord)]), Outcome::Known { stage: Stage::Failed, hand: false });
    }

    #[test]
    fn a_bystander_who_saw_the_errand_only_on_the_board_gets_unknown() {
        let t = task(1, 1, TaskState::Open, How::OnTheBoard);
        assert_eq!(answer(PersonId(3), &[(t, Delivered::NoRecord)]), Outcome::Unknown);
    }

    #[test]
    fn a_good_with_no_errand_this_resident_may_speak_of_is_unknown() {
        assert_eq!(answer(PersonId(2), &[]), Outcome::Unknown);
    }

    #[test]
    fn the_latest_errand_of_the_good_decides_the_answer() {
        let older = task(3, 1, TaskState::Failed, How::TakesPart);
        let newer = task(7, 1, TaskState::Taken(PersonId(2)), How::TakesPart);
        let found = [(older, Delivered::NoRecord), (newer, Delivered::NotYet)];
        assert_eq!(answer(PersonId(2), &found), Outcome::Known { stage: Stage::UnderWay, hand: true });
    }
}
