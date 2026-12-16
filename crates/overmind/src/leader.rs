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
}

impl Leader {
    pub fn new(who: PersonId, character: Character) -> Leader {
        Leader { who, character, picture: Picture::new(), tasks: Vec::new(), next: 1 }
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

    /// A taken task is done.
    pub fn complete(&mut self, id: u32) -> bool {
        match self.tasks.iter_mut().find(|t| t.id == id && matches!(t.state, TaskState::Taken(_))) {
            Some(t) => { t.state = TaskState::Done; true }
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
}
