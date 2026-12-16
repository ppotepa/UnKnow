//! The leader's side of the town (packet 6S5): an ordinary mind with another picture and other
//! acts. The leader holds a `Picture` of reports that reached them and acts only on what that
//! picture believes, never on the true state. From a reported need the leader publishes a task
//! (cause, author, receiver, deed, budget, deadline, consequences) and withdraws it when the
//! cause is believed gone, when the deadline passes or when the author takes it back. All integers.

use crate::picture::{Measure, Picture, Report};
use kernel::PersonId;

/// What a task asks to be done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Bring,
    Make,
    Repair,
    Find,
    Guard,
}

/// The deed that answers a need of the town.
pub fn deed_for(m: Measure) -> Deed {
    match m {
        Measure::Food => Deed::Bring,
        Measure::Economy => Deed::Make,
        Measure::Trust => Deed::Find,
        Measure::Safety => Deed::Guard,
        Measure::Wellbeing => Deed::Repair,
    }
}

/// Who may take a task.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Receiver {
    Anyone,
    Trade(String),
    Person(PersonId),
}

/// Why a task lapsed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lapse {
    /// The leader's picture says the need is met.
    CauseGone,
    /// The deadline passed and nobody had taken it.
    Deadline,
    /// The author withdrew it.
    Withdrawn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TaskState {
    Open,
    Taken(PersonId),
    Done,
    Failed,
    Lapsed(Lapse),
}

/// The need a task follows from, as the leader believed it when the task was made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cause {
    pub measure: Measure,
    /// The value believed then.
    pub believed: u8,
    /// How sure the leader was.
    pub confidence: u8,
    /// The day the report that raised it was given.
    pub reported_on: u32,
}

/// A change of one measure, in points of the town's state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Effect {
    pub measure: Measure,
    pub points: i8,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Task {
    pub id: u32,
    pub cause: Cause,
    pub author: PersonId,
    pub receiver: Receiver,
    pub deed: Deed,
    /// Coins from the common stores for whoever does it.
    pub budget: u32,
    pub deadline: u32,
    pub made_on: u32,
    /// What changes if it is done.
    pub if_done: Effect,
    /// What goes on if it is not.
    pub if_not: Effect,
    pub state: TaskState,
}

impl Task {
    /// Open or taken: still counts against the need.
    pub fn live(&self) -> bool {
        matches!(self.state, TaskState::Open | TaskState::Taken(_))
    }
}

/// What the leader did in a day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Publish(u32),
    Lapse(u32, Lapse),
    Fail(u32),
}

/// The leader's character as it bears on tasks: how bad a believed measure must be to act, how
/// good for the need to count as met, how many days a task is given, coins per point of need.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Character {
    pub alarm_below: u8,
    pub relief_from: u8,
    pub days: u32,
    pub coins_per_point: u32,
}

impl Default for Character {
    fn default() -> Character {
        Character { alarm_below: 40, relief_from: 60, days: 3, coins_per_point: 1 }
    }
}

impl Character {
    /// A nervous leader acts earlier and gives less time; `neuroticism` is 0 to 100.
    pub fn from_neuroticism(neuroticism: u8) -> Character {
        let n = neuroticism.min(100);
        Character { alarm_below: 30 + n / 5, relief_from: 55 + n / 10, days: (5 - u32::from(n) / 40).max(2), ..Character::default() }
    }
}

#[derive(Clone, Debug)]
pub struct Leader {
    pub who: PersonId,
    pub character: Character,
    picture: Picture,
    tasks: Vec<Task>,
    next: u32,
    /// The tax now posted, in percent of a person's coins a day (0 to 10; packet 6S7).
    pub tax: u8,
    /// A power lent to a person until a day.
    pub delegated: Option<(PersonId, Power, u32)>,
    last_rule: Option<u32>,
    last_warn: [Option<u32>; 5],
}

/// The leader's powers beyond the task (docs/overmind.md section 11; packet 6S7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Power {
    Post,
    Task,
    Hire,
    Order,
    Store,
    Tax,
    Repair,
    Rule,
    Warn,
    Delegate,
}

impl Power {
    pub const ALL: [Power; 10] = [Power::Post, Power::Task, Power::Hire, Power::Order, Power::Store, Power::Tax, Power::Repair, Power::Rule, Power::Warn, Power::Delegate];
}

/// A local rule: an act forbidden in a place or at a time; the town posts it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RuleKind {
    NoNightWandering,
    NoBrawling,
}

/// What the leader decides in a day beyond tasks; the town applies each through its ledger.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decree {
    /// Post a new tax rate, percent a day.
    Tax(u8),
    /// The leader pays coins of their own into the common stores.
    Store(u32),
    /// Hire `who` for task `task` at a wage paid from the common stores when it is done.
    Hire { task: u32, who: PersonId, wage: u32 },
    /// Order `who` to do the task; no wage.
    Order { task: u32, who: PersonId },
    Rule(RuleKind),
    Warn(Measure),
    /// Lend a power to `who` for `days`.
    Delegate { who: PersonId, power: Power, days: u32 },
}

impl Leader {
    pub fn new(who: PersonId, character: Character) -> Leader {
        Leader { who, character, picture: Picture::new(), tasks: Vec::new(), next: 1, tax: 0, delegated: None, last_rule: None, last_warn: [None; 5] }
    }

    /// A report reaches the leader: told, seen or read.
    pub fn hear(&mut self, r: Report) {
        self.picture.take(r);
    }

    pub fn picture(&self) -> &Picture {
        &self.picture
    }

    pub fn picture_mut(&mut self) -> &mut Picture {
        &mut self.picture
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }

    pub fn task(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    /// Someone takes an open task.
    pub fn take(&mut self, id: u32, who: PersonId) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id && t.state == TaskState::Open) {
            Some(t) => { t.state = TaskState::Taken(who); true }
            None => false,
        }
    }

    /// A taken task goes back to open: the receiver refused or could not (packet 6S8).
    pub fn reopen(&mut self, id: u32) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id && matches!(t.state, TaskState::Taken(_))) {
            Some(t) => { t.state = TaskState::Open; true }
            None => false,
        }
    }

    /// A taken task is done.
    pub fn complete(&mut self, id: u32) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id && matches!(t.state, TaskState::Taken(_))) {
            Some(t) => { t.state = TaskState::Done; true }
            None => false,
        }
    }

    /// A taken task cannot be done by its receiver and fails (packet 6S6).
    pub fn fail(&mut self, id: u32) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id && matches!(t.state, TaskState::Taken(_))) {
            Some(t) => { t.state = TaskState::Failed; true }
            None => false,
        }
    }

    /// The author takes an open task back.
    pub fn withdraw(&mut self, id: u32) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id && t.state == TaskState::Open) {
            Some(t) => { t.state = TaskState::Lapsed(Lapse::Withdrawn); true }
            None => false,
        }
    }

    /// One day's acts, from the leader's picture alone. `purse` is what the common stores can
    /// pay out today; each task's budget is taken from it.
    pub fn act(&mut self, day: u32, mut purse: u32) -> Vec<Act> {
        let believed = self.picture.believed(day);
        let ch = self.character;
        let mut acts = Vec::new();
        for t in self.tasks.iter_mut().filter(|t| t.live()) {
            let now = believed.get(t.cause.measure);
            if t.state == TaskState::Open && now.is_some_and(|b| b.value >= ch.relief_from && day.saturating_sub(b.age) > t.cause.reported_on) {
                t.state = TaskState::Lapsed(Lapse::CauseGone);
                acts.push(Act::Lapse(t.id, Lapse::CauseGone));
            } else if day > t.deadline {
                if t.state == TaskState::Open {
                    t.state = TaskState::Lapsed(Lapse::Deadline);
                    acts.push(Act::Lapse(t.id, Lapse::Deadline));
                } else {
                    t.state = TaskState::Failed;
                    acts.push(Act::Fail(t.id));
                }
            }
        }
        for m in Measure::ALL {
            let Some(b) = believed.get(m) else { continue };
            if b.value >= ch.alarm_below || self.tasks.iter().any(|t| t.live() && t.cause.measure == m) {
                continue;
            }
            let budget = ((u32::from(ch.alarm_below - b.value)) * ch.coins_per_point).min(purse);
            purse -= budget;
            let id = self.next;
            self.next += 1;
            self.tasks.push(Task {
                id,
                cause: Cause { measure: m, believed: b.value, confidence: b.confidence, reported_on: day.saturating_sub(b.age) },
                author: self.who,
                receiver: Receiver::Anyone,
                deed: deed_for(m),
                budget,
                deadline: day + ch.days,
                made_on: day,
                if_done: Effect { measure: m, points: 10 },
                if_not: Effect { measure: m, points: -5 },
                state: TaskState::Open,
            });
            acts.push(Act::Publish(id));
        }
        acts
    }

    /// The rest of the leader's day (packet 6S7), from the picture alone. `free` is what the common
    /// stores hold that no wage is owed from; `hands` are the people who could be hired or ordered
    /// (never the leader). Decrees come in a fixed order and the leader's own state is updated here.
    pub fn govern(&mut self, day: u32, free: u32, hands: &[PersonId]) -> Vec<Decree> {
        let believed = self.picture.believed(day);
        let ch = self.character;
        let low = |m: Measure| believed.get(m).is_some_and(|b| b.value < ch.alarm_below);
        let fine = |m: Measure| believed.get(m).is_none_or(|b| b.value >= ch.relief_from);
        let mut out = Vec::new();
        if let Some((_, _, until)) = self.delegated {
            if day > until {
                self.delegated = None;
            }
        }
        // Tax: up in want, down in plenty.
        if (low(Measure::Food) || low(Measure::Economy)) && self.tax < 10 {
            self.tax = (self.tax + 2).min(10);
            out.push(Decree::Tax(self.tax));
        } else if self.tax > 0 && fine(Measure::Food) && fine(Measure::Economy) {
            self.tax -= 1;
            out.push(Decree::Tax(self.tax));
        }
        // Store: a leader in want puts a little of their own into an empty store.
        if Measure::ALL.iter().any(|&m| low(m)) && free < 20 {
            out.push(Decree::Store(20 - free));
        }
        // Warn: a need far below the alarm, once in five days.
        for m in Measure::ALL {
            let deep = believed.get(m).is_some_and(|b| b.value < ch.alarm_below / 2);
            let k = m as usize;
            if deep && self.last_warn[k].is_none_or(|d| day >= d + 5) {
                self.last_warn[k] = Some(day);
                out.push(Decree::Warn(m));
            }
        }
        // Rule: unsafe or distrustful, a rule once in twenty days.
        if (low(Measure::Safety) || low(Measure::Trust)) && self.last_rule.is_none_or(|d| day >= d + 20) {
            self.last_rule = Some(day);
            out.push(Decree::Rule(if low(Measure::Safety) { RuleKind::NoNightWandering } else { RuleKind::NoBrawling }));
        }
        // Hire with a wage if the stores can pay; order if they cannot; delegate under load.
        let mut free = free;
        let mut k = 0usize;
        let waiting: Vec<(u32, u32)> = self.tasks.iter().filter(|t| t.state == TaskState::Open && t.made_on < day).map(|t| (t.id, t.budget)).collect();
        if self.tasks.iter().filter(|t| t.live()).count() >= 2 && self.delegated.is_none() && !hands.is_empty() {
            let who = hands[(day as usize + 1) % hands.len()];
            self.delegated = Some((who, Power::Hire, day + 5));
            out.push(Decree::Delegate { who, power: Power::Hire, days: 5 });
        }
        for (id, budget) in waiting {
            if hands.is_empty() {
                break;
            }
            let who = hands[(id as usize + day as usize + k) % hands.len()];
            k += 1;
            if matches!(self.task(id).map(|t| t.deed), Some(Deed::Guard | Deed::Find)) {
                // Watch and search are a duty of the town, not a job for a wage.
                self.take(id, who);
                out.push(Decree::Order { task: id, who });
            } else if budget > 0 && free >= budget {
                free -= budget;
                self.take(id, who);
                out.push(Decree::Hire { task: id, who, wage: budget });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Evidence;

    fn rep(m: Measure, v: u8, e: Evidence, day: u32) -> Report {
        Report { measure: m, value: v, evidence: e, day }
    }

    fn leader() -> Leader {
        Leader::new(PersonId(0), Character::default())
    }

    #[test]
    fn nothing_reported_nothing_done() {
        let mut l = leader();
        for day in 0..5 {
            assert!(l.act(day, 100).is_empty());
        }
    }

    #[test]
    fn a_reported_need_becomes_a_task_with_its_fields() {
        let mut l = leader();
        l.hear(rep(Measure::Food, 10, Evidence::Told, 2));
        let acts = l.act(2, 100);
        assert_eq!(acts, vec![Act::Publish(1)]);
        let t = l.task(1).unwrap();
        assert_eq!((t.cause.measure, t.cause.believed, t.cause.reported_on), (Measure::Food, 10, 2));
        assert_eq!((t.author, t.deed, t.receiver.clone(), t.deadline, t.budget), (PersonId(0), Deed::Bring, Receiver::Anyone, 5, 30));
        assert_eq!(t.state, TaskState::Open);
        assert!(l.act(2, 100).is_empty(), "one task for one need");
    }

    #[test]
    fn the_task_lapses_when_the_cause_is_gone() {
        let mut l = leader();
        l.hear(rep(Measure::Food, 10, Evidence::Told, 2));
        l.act(2, 100);
        l.hear(rep(Measure::Food, 90, Evidence::Witnessed, 3));
        assert_eq!(l.act(3, 100), vec![Act::Lapse(1, Lapse::CauseGone)]);
        assert_eq!(l.task(1).unwrap().state, TaskState::Lapsed(Lapse::CauseGone));
    }

    #[test]
    fn a_task_lapses_at_its_deadline_and_a_taken_one_fails() {
        let mut l = leader();
        l.hear(rep(Measure::Safety, 10, Evidence::Own, 0));
        l.act(0, 100);
        assert!(l.act(3, 100).is_empty());
        assert_eq!(l.act(4, 100), vec![Act::Lapse(1, Lapse::Deadline), Act::Publish(2)], "the need is still believed, so it is asked again");
        let mut l = leader();
        l.hear(rep(Measure::Safety, 10, Evidence::Own, 0));
        l.act(0, 100);
        assert!(l.take(1, PersonId(4)));
        assert_eq!(l.act(4, 100), vec![Act::Fail(1), Act::Publish(2)]);
        assert_eq!(l.task(1).unwrap().state, TaskState::Failed);
    }

    #[test]
    fn done_and_withdrawn() {
        let mut l = leader();
        l.hear(rep(Measure::Food, 10, Evidence::Own, 0));
        l.act(0, 100);
        assert!(!l.complete(1), "not taken yet");
        assert!(l.take(1, PersonId(2)) && !l.take(1, PersonId(3)));
        assert!(l.complete(1));
        assert_eq!(l.task(1).unwrap().state, TaskState::Done);
        l.hear(rep(Measure::Safety, 5, Evidence::Own, 0));
        l.act(0, 100);
        assert!(l.withdraw(2));
        assert_eq!(l.task(2).unwrap().state, TaskState::Lapsed(Lapse::Withdrawn));
    }

    #[test]
    fn the_budget_comes_from_the_purse_and_character_changes_the_acts() {
        let mut l = leader();
        l.hear(rep(Measure::Food, 10, Evidence::Own, 0));
        l.act(0, 12);
        assert_eq!(l.task(1).unwrap().budget, 12);
        // A report of 35 stirs a nervous leader but not a calm one.
        let mut calm = Leader::new(PersonId(0), Character::from_neuroticism(0));
        let mut nervous = Leader::new(PersonId(0), Character::from_neuroticism(100));
        for l in [&mut calm, &mut nervous] {
            l.hear(rep(Measure::Food, 40, Evidence::Own, 0));
        }
        assert!(calm.act(0, 100).is_empty());
        assert_eq!(nervous.act(0, 100).len(), 1);
    }

    #[test]
    fn govern_acts_on_the_picture_only() {
        let mut l = leader();
        assert!(l.govern(0, 0, &[PersonId(1)]).is_empty(), "nothing reported, nothing decreed");
        l.hear(rep(Measure::Food, 5, Evidence::Told, 0));
        let d = l.govern(0, 0, &[PersonId(1)]);
        assert!(d.contains(&Decree::Tax(2)) && d.contains(&Decree::Store(20)) && d.contains(&Decree::Warn(Measure::Food)), "{d:?}");
        l.act(0, 50);
        let d = l.govern(1, 50, &[PersonId(1), PersonId(2)]);
        assert!(d.iter().any(|x| matches!(x, Decree::Hire { task: 1, .. })), "{d:?}");
        assert_eq!(l.tax, 4);
    }
}
