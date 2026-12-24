//! Threads: the questions and replies in flight between two people of a room (B06A, O10.05 to O10.07).
//!
//! A thread is one line of `by` to `to`, named by its speech id, that is still owed something: its answer, or the parts of a
//! reply that were not said yet. Two pairs asking alike keep their own threads, so a reply finds the one it answers:
//! first by the turn it names, then by the one open thread of the pair and topic; when two fit, the floor says which to ask
//! about and chooses none. An interruption suspends only what was not said; the rest comes back once, when the line in the way
//! has ended and the two are still near, awake and still need it. An exit, a closed topic or the clock ends a thread, and
//! nothing queued for it is revived.
//!
//! Everything is bounded and in no hash: it is a view over the lines said, and replay builds it again.

use super::*;
use lingua::speech_plan::SpeechPlan;

/// The most threads kept.
pub const THREADS_MAX: usize = 16;
/// How long a thread waits for its answer or its resumption.
pub const THREAD_FOR: u64 = 5 * GameTime::MINUTE;
/// The most resumptions kept for reading.
const RESUMED_MAX: usize = 32;
/// The most unsaid parts a thread keeps (a reply has at most this many parts, `reply::PLAN_CAP`).
pub const REST_MAX: usize = 4;

/// Why a thread ended without an answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CloseWhy {
    /// One of the two went out of hearing or away.
    Exit,
    /// The topic was closed: the talk ended, or the thing is no longer needed.
    Topic,
    /// Nobody took it up in time.
    Expired,
}

/// Where a thread stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThreadState {
    /// Waits for its answer.
    Open,
    Answered,
    /// An interruption cut it short: the parts not said wait for a quiet spell.
    Suspended { at: GameTime },
    /// The rest was taken up again; it cannot be suspended and taken up a second time.
    Resumed { at: GameTime },
    Closed(CloseWhy),
}

/// One line that is owed something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thread {
    /// The speech that began it: the id every answer, repair and interruption of it carries.
    pub speech: u64,
    pub by: PersonId,
    pub to: PersonId,
    pub topic: Option<Concept>,
    pub opened: GameTime,
    /// How many parts the line has, and how many were said.
    pub parts: u8,
    pub said: u8,
    /// The plans of the parts not said yet, in order, kept by the speaker's line (`Floor::keep_rest`): what an interruption cut
    /// off. Bounded by `REST_MAX`; taken once when the thread is taken up again (`Floor::take_rest`) and gone when it ends.
    pub rest: Vec<SpeechPlan>,
    pub state: ThreadState,
}

impl Thread {
    fn waits(&self, now: GameTime) -> bool {
        matches!(self.state, ThreadState::Open | ThreadState::Suspended { .. } | ThreadState::Resumed { .. }) && now.since(self.opened) <= THREAD_FOR
    }

    fn between(&self, a: PersonId, b: PersonId) -> bool {
        (self.by == a && self.to == b) || (self.by == b && self.to == a)
    }
}

/// Which thread a reply belongs to.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Resolved {
    /// The one thread, by its speech id.
    One(u64),
    /// Two or more fit alike: the ids, lowest first. The listener asks which; none is chosen by order.
    Which(Vec<u64>),
    /// None fits: nothing is bound, nothing revived.
    None,
}

/// What is checked before the rest of a suspended reply is said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recheck {
    /// The two are still within hearing of each other.
    pub near: bool,
    /// Both are awake and free to speak.
    pub awake: bool,
    /// The rest is still wanted: the thread was not answered or closed meanwhile.
    pub needed: bool,
}

/// The rest of a reply that was taken up again: from which part, and how many remain.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Resumed {
    pub speech: u64,
    pub by: PersonId,
    pub to: PersonId,
    pub from_part: u8,
    pub left: u8,
    pub at: GameTime,
}

impl Floor {
    /// A line of `by` to `to` that is owed something, with `parts` to say. False when the speech has a thread already.
    pub fn open_thread(&mut self, speech: u64, by: PersonId, to: PersonId, topic: Option<Concept>, parts: u8, now: GameTime) -> bool {
        if self.threads.iter().any(|t| t.speech == speech) {
            return false;
        }
        let thread = Thread { speech, by, to, topic, opened: now, parts: parts.max(1), said: 0, rest: Vec::new(), state: ThreadState::Open };
        // A full list lets go of the oldest thread that no longer waits (answered, closed, expired) before any that still does.
        if self.threads.len() >= THREADS_MAX {
            let spent = self.threads.iter().position(|t| !t.waits(now)).unwrap_or(0);
            self.threads.remove(spent);
        }
        push_bounded(&mut self.threads, thread, THREADS_MAX);
        true
    }

    /// Which thread a reply of `replier` to `asker` belongs to: the turn it names (when that turn is a live thread of the pair),
    /// else the one live thread of the pair, narrowed to `topic` when the reply has one. Two that fit give `Which`.
    pub fn resolve(&self, asker: PersonId, replier: PersonId, explicit: Option<u64>, topic: Option<Concept>, now: GameTime) -> Resolved {
        let mine = |t: &&Thread| t.by == asker && t.to == replier && t.waits(now);
        if let Some(id) = explicit {
            return if self.threads.iter().filter(mine).any(|t| t.speech == id) { Resolved::One(id) } else { Resolved::None };
        }
        let mut ids: Vec<u64> = self.threads.iter().filter(mine).filter(|t| topic.is_none() || t.topic == topic).map(|t| t.speech).collect();
        ids.sort_unstable();
        match ids.as_slice() {
            [] => Resolved::None,
            [one] => Resolved::One(*one),
            _ => Resolved::Which(ids),
        }
    }

    /// The thread of a speech.
    pub fn thread(&self, speech: u64) -> Option<&Thread> {
        self.threads.iter().find(|t| t.speech == speech)
    }

    /// Every thread kept, oldest first.
    pub fn threads(&self) -> &[Thread] {
        &self.threads
    }

    /// The rests of replies taken up again, oldest first (bounded).
    pub fn resumed(&self) -> &[Resumed] {
        &self.resumed
    }

    /// The thread was answered. False when it is not live.
    pub fn answer(&mut self, speech: u64, now: GameTime) -> bool {
        match self.threads.iter_mut().find(|t| t.speech == speech && t.waits(now)) {
            Some(t) => {
                t.state = ThreadState::Answered;
                true
            }
            None => false,
        }
    }

    /// One more part of the line was said. False past the last part or when the thread is not live.
    pub fn part_said(&mut self, speech: u64, now: GameTime) -> bool {
        match self.threads.iter_mut().find(|t| t.speech == speech && t.waits(now) && t.said < t.parts) {
            Some(t) => {
                t.said += 1;
                if !t.rest.is_empty() {
                    t.rest.remove(0);
                }
                true
            }
            None => false,
        }
    }

    /// The line `speech` has these plans for its parts, in order, none said yet: what is not said when an interruption breaks it
    /// is kept (bounded) and said once afterwards. False when the thread is not live or the line has no more than one part.
    pub fn keep_rest(&mut self, speech: u64, plans: Vec<SpeechPlan>) -> bool {
        match self.threads.iter_mut().find(|t| t.speech == speech && matches!(t.state, ThreadState::Open) && t.said == 0) {
            Some(t) if t.parts > 1 => {
                t.rest = plans.into_iter().take(REST_MAX).collect();
                true
            }
            _ => false,
        }
    }

    /// The plans of the parts of a reply that were cut off and taken up again, once: a second call, a thread not taken up and one
    /// that ended give none. The thread stays taken up until `rest_said`.
    pub fn take_rest(&mut self, speech: u64) -> Vec<SpeechPlan> {
        match self.threads.iter_mut().find(|t| t.speech == speech && matches!(t.state, ThreadState::Resumed { .. })) {
            Some(t) => std::mem::take(&mut t.rest),
            None => Vec::new(),
        }
    }

    /// The threads taken up again whose rest waits to be said, oldest first: the speech, who says it and to whom.
    pub fn rests_due(&self) -> Vec<(u64, PersonId, PersonId)> {
        self.threads.iter().filter(|t| matches!(t.state, ThreadState::Resumed { .. }) && !t.rest.is_empty()).map(|t| (t.speech, t.by, t.to)).collect()
    }

    /// The rest of the reply was said: the thread is done.
    pub fn rest_said(&mut self, speech: u64) -> bool {
        match self.threads.iter_mut().find(|t| t.speech == speech && matches!(t.state, ThreadState::Resumed { .. })) {
            Some(t) => {
                t.said = t.parts;
                t.rest.clear();
                t.state = ThreadState::Answered;
                true
            }
            None => false,
        }
    }

    /// The rest of a reply is no longer wanted, or cannot be said (out of hearing, asleep, the talk closed): the thread ends with
    /// `why`, nothing of it is said and nothing queued for it is revived. False when it is not live.
    pub fn end_thread(&mut self, speech: u64, why: CloseWhy) -> bool {
        match self.threads.iter_mut().find(|t| t.speech == speech && matches!(t.state, ThreadState::Open | ThreadState::Suspended { .. } | ThreadState::Resumed { .. })) {
            Some(t) => {
                t.rest.clear();
                t.state = ThreadState::Closed(why);
                true
            }
            None => false,
        }
    }

    /// The talk of the two, or the thing it was about, is over: its threads end and nothing queued for them is revived.
    pub fn close_pair(&mut self, a: PersonId, b: PersonId, topic: Option<Concept>, why: CloseWhy) -> usize {
        let mut n = 0;
        for t in self.threads.iter_mut().filter(|t| t.between(a, b) && matches!(t.state, ThreadState::Open | ThreadState::Suspended { .. } | ThreadState::Resumed { .. })) {
            if topic.is_none() || t.topic == topic {
                t.rest.clear();
                t.state = ThreadState::Closed(why);
                n += 1;
            }
        }
        n
    }

    /// `who` went out of the talk: every thread of it ends and it leaves every queue.
    pub fn forget(&mut self, who: PersonId, why: CloseWhy) -> usize {
        let mut n = 0;
        for t in self.threads.iter_mut().filter(|t| (t.by == who || t.to == who) && matches!(t.state, ThreadState::Open | ThreadState::Suspended { .. } | ThreadState::Resumed { .. })) {
            t.rest.clear();
            t.state = ThreadState::Closed(why);
            n += 1;
        }
        for g in &mut self.groups {
            g.queue.retain(|&(w, _)| w != who);
        }
        n
    }

    /// An interruption broke the line `speech`, said from `at` to `ends`, at `now`: of its parts, those that fall in the time already
    /// gone were said and the rest waits (the plans of those are what `rest` keeps). A thread with every part said, one already
    /// suspended or taken up again, and one that is not live are left as they are.
    pub(super) fn suspend_in(threads: &mut [Thread], speech: u64, at: GameTime, ends: GameTime, now: GameTime) -> bool {
        let Some(t) = threads.iter_mut().find(|t| t.speech == speech && t.state == ThreadState::Open && t.said < t.parts && t.waits(now)) else { return false };
        let length = ends.since(at).max(1);
        let gone = u64::from(t.parts) * now.since(at).min(length) / length;
        let said = u8::try_from(gone).unwrap_or(u8::MAX).max(t.said).min(t.parts);
        let skip = usize::from(said - t.said).min(t.rest.len());
        t.rest.drain(..skip).for_each(|_| ());
        t.said = said;
        if t.said >= t.parts {
            t.rest.clear();
            return false;
        }
        t.state = ThreadState::Suspended { at: now };
        true
    }

    /// Takes up the rest of a suspended reply, once, after `check`: a failed check closes the thread instead (out of reach or
    /// asleep is an exit, a rest no longer wanted is a closed topic). Nothing but a suspended thread can be taken up, so a rest
    /// is never said twice.
    pub fn resume(&mut self, speech: u64, now: GameTime, check: Recheck) -> Option<Resumed> {
        let t = self.threads.iter_mut().find(|t| t.speech == speech && matches!(t.state, ThreadState::Suspended { .. }))?;
        if now.since(t.opened) > THREAD_FOR {
            t.rest.clear();
            t.state = ThreadState::Closed(CloseWhy::Expired);
            return None;
        }
        if !check.near || !check.awake {
            t.rest.clear();
            t.state = ThreadState::Closed(CloseWhy::Exit);
            return None;
        }
        if !check.needed || t.said >= t.parts {
            t.rest.clear();
            t.state = ThreadState::Closed(CloseWhy::Topic);
            return None;
        }
        t.state = ThreadState::Resumed { at: now };
        let back = Resumed { speech, by: t.by, to: t.to, from_part: t.said, left: t.parts - t.said, at: now };
        push_bounded(&mut self.resumed, back, RESUMED_MAX);
        Some(back)
    }

    /// Once a look: a thread whose two are no longer within hearing ends; one that waited too long expires; a suspended one
    /// whose floor is free again is taken up (`resume`), awake being what `awake` says. Returns what was taken up.
    pub fn tend_threads(&mut self, sight: &Sight, now: GameTime, awake: &dyn Fn(PersonId) -> bool) -> Vec<Resumed> {
        let mut back = Vec::new();
        let ids: Vec<u64> = self.threads.iter().map(|t| t.speech).collect();
        for id in ids {
            let Some(t) = self.threads.iter().find(|t| t.speech == id).cloned() else { continue };
            if !matches!(t.state, ThreadState::Open | ThreadState::Suspended { .. } | ThreadState::Resumed { .. }) {
                continue;
            }
            let end = |floor: &mut Floor, why: CloseWhy| {
                if let Some(x) = floor.threads.iter_mut().find(|x| x.speech == id) {
                    x.rest.clear();
                    x.state = ThreadState::Closed(why);
                }
            };
            if now.since(t.opened) > THREAD_FOR {
                end(self, CloseWhy::Expired);
                continue;
            }
            let (a, b) = (sight.stands.iter().find(|s| s.who == t.by), sight.stands.iter().find(|s| s.who == t.to));
            let near = matches!((a, b), (Some(x), Some(y)) if close(sight, x, y));
            if !near {
                end(self, CloseWhy::Exit);
                continue;
            }
            if matches!(t.state, ThreadState::Suspended { .. }) && a.is_some_and(|x| self.busy_until(x, sight, now).is_none()) {
                let check = Recheck { near, awake: awake(t.by) && awake(t.to), needed: true };
                back.extend(self.resume(id, now, check));
            }
        }
        back
    }
}
