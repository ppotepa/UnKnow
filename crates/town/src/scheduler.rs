//! Pending speech and its lifecycle (wave O03, packet M2).
//!
//! A line a resident chose to say is not said at once: it is `Proposed`, `Scheduled` for a moment
//! (the floor head may put it a little later), and just before it would go out it is
//! `Revalidated` against the world as it is then. It ends `Emitted`, `Cancelled` with a reason,
//! or `Replanned` to another listener. A line never goes out on what was true when it was chosen.
//!
//! The scheduler is a plain state machine: it is given the facts of the moment (`Facts`) and
//! answers with a verdict; the town computes the facts. Bounded, fixed point, no clock of its own.

use kernel::{GameTime, PersonId};

use crate::motive::{CandKind, Candidate};
use crate::organic::SpeechTarget;

/// Pending lines kept at once, and events kept in the log.
const ACTIVE_MAX: usize = 64;
const LOG_MAX: usize = 256;

/// Why a pending line was dropped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    /// The speaker or the listener is no longer within hearing of the other.
    Left,
    /// The speaker has spoken since: the turn is no longer theirs to take.
    Superseded,
    /// The need or the support behind the line is gone.
    NoLongerRelevant,
    /// The speaker cannot speak now: asleep, on an errand, or the words could not be made.
    Blocked,
}

impl Reason {
    pub fn word(self) -> &'static str {
        match self {
            Reason::Left => "left",
            Reason::Superseded => "superseded",
            Reason::NoLongerRelevant => "no_longer_relevant",
            Reason::Blocked => "blocked",
        }
    }
}

/// Where a pending line stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Proposed,
    Scheduled,
    Revalidated,
    Emitted,
    Cancelled(Reason),
    /// Given to another listener; the new line has an id of its own.
    Replanned,
}

/// One line waiting to go out.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Pending {
    pub id: u32,
    pub speaker: PersonId,
    pub cand: Candidate,
    pub proposed_at: GameTime,
    pub due: GameTime,
    pub state: State,
    pub replans: u8,
}

/// What the world is, at the moment of revalidation.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Facts {
    /// The speaker is awake and standing somewhere.
    pub present: bool,
    /// The speaker is free to speak: not on an errand.
    pub free: bool,
    /// The listener (if the line has one) stands within hearing of the speaker.
    pub near: bool,
    /// The assertion the line makes is still admitted from the speaker's own beliefs.
    pub supported: bool,
    /// The need the line answers still exists.
    pub relevant: bool,
    /// The speaker spoke since the line was proposed.
    pub spoke_since: bool,
    /// Someone else within hearing who could take the line.
    pub other: Option<PersonId>,
}

impl Facts {
    /// Everything still as it was.
    pub fn unchanged() -> Facts {
        Facts { present: true, free: true, near: true, supported: true, relevant: true, spoke_since: false, other: None }
    }
}

/// What revalidation decided.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// Say it now.
    Emit,
    Cancelled(Reason),
    /// A new pending line (this id) for another listener, due at once.
    Replanned(u32),
}

/// One step of a pending line, kept for the trace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Event {
    pub id: u32,
    pub speaker: PersonId,
    pub kind: CandKind,
    pub state: State,
    pub at: GameTime,
}

/// The lines waiting and what became of the others.
#[derive(Clone, Debug, Default)]
pub struct Scheduler {
    next: u32,
    active: Vec<Pending>,
    log: Vec<Event>,
}

/// Kinds that can go to another listener when the first has gone.
fn replannable(k: CandKind) -> bool {
    matches!(k, CandKind::ExpressNeed | CandKind::AskMissing | CandKind::Greet | CandKind::Suggest)
}

/// Small talk: lines that yield to anything addressed to their speaker.
fn light(k: CandKind) -> bool {
    matches!(k, CandKind::Greet | CandKind::Suggest)
}

impl Scheduler {
    fn note(&mut self, p: &Pending, state: State, at: GameTime) {
        self.log.push(Event { id: p.id, speaker: p.speaker, kind: p.cand.kind, state, at });
        if self.log.len() > LOG_MAX {
            self.log.remove(0);
        }
    }

    /// A line is chosen: it is proposed and scheduled `delay` game seconds from now. False when
    /// the speaker already has a line waiting or the queue is full.
    pub fn propose(&mut self, speaker: PersonId, cand: Candidate, now: GameTime, delay: u64) -> Option<u32> {
        if self.waiting_for(speaker) || self.active.len() >= ACTIVE_MAX {
            return None;
        }
        // A line waiting for the floor is a line the listener is about to hear: it will answer it,
        // and light talk of its own would cost it the answer (a later line of the same
        // conversation replaces a reply still waiting). So small talk makes way for what is
        // addressed to its speaker, whichever was chosen first.
        let addressed = |q: &Pending| q.state == State::Scheduled && q.speaker != speaker && q.cand.target == SpeechTarget::Person(speaker) && !light(q.cand.kind);
        if light(cand.kind) && self.active.iter().any(addressed) {
            return None;
        }
        if !light(cand.kind) {
            if let SpeechTarget::Person(to) = cand.target {
                while let Some(at) = self.active.iter().position(|q| q.speaker == to && q.state == State::Scheduled && light(q.cand.kind)) {
                    let old = self.active.remove(at);
                    self.note(&old, State::Cancelled(Reason::Superseded), now);
                }
            }
        }
        self.next += 1;
        let mut p = Pending { id: self.next, speaker, cand, proposed_at: now, due: now.plus(delay), state: State::Proposed, replans: 0 };
        self.note(&p, State::Proposed, now);
        p.state = State::Scheduled;
        self.note(&p, State::Scheduled, now);
        let id = p.id;
        self.active.push(p);
        Some(id)
    }

    /// True while the speaker has a line waiting.
    pub fn waiting_for(&self, speaker: PersonId) -> bool {
        self.active.iter().any(|p| p.speaker == speaker)
    }

    /// The scheduled lines, oldest first.
    pub fn active(&self) -> &[Pending] {
        &self.active
    }

    /// The next scheduled line whose time has come (lowest id first).
    pub fn next_due(&self, now: GameTime) -> Option<Pending> {
        self.active.iter().filter(|p| p.state == State::Scheduled && p.due <= now).min_by_key(|p| p.id).cloned()
    }

    /// Feeds the waiting lines into a state hash: each one's id, speaker, candidate, listener, times, state and
    /// replans, in queue order (the order they were proposed). Nothing is fed while the queue is empty, so a
    /// town with no pending line hashes as before. The log and the id counter are traces, not state.
    pub(crate) fn hash_active(&self, h: &mut kernel::Hash64) {
        if self.active.is_empty() {
            return;
        }
        h.u8(0x5C).u64(self.active.len() as u64);
        for p in &self.active {
            h.u32(p.id).u32(p.speaker.0).u16(p.cand.id).u8(p.cand.kind as u8);
            match p.cand.target {
                SpeechTarget::Open => h.u8(0),
                SpeechTarget::Person(w) => h.u8(1).u32(w.0),
                SpeechTarget::Group(g) => h.u8(2).u32(g),
                SpeechTarget::SelfTalk => h.u8(3),
            };
            let (tag, why) = match p.state {
                State::Proposed => (0, 0),
                State::Scheduled => (1, 0),
                State::Revalidated => (2, 0),
                State::Emitted => (3, 0),
                State::Cancelled(r) => (4, r as u8),
                State::Replanned => (5, 0),
            };
            h.u64(p.proposed_at.0).u64(p.due.0).u8(tag).u8(why).u8(p.replans);
        }
    }

    /// The trace of every step, oldest first (bounded).
    pub fn log(&self) -> &[Event] {
        &self.log
    }

    /// The states one line went through, from the log.
    pub fn history(&self, id: u32) -> Vec<State> {
        self.log.iter().filter(|e| e.id == id).map(|e| e.state).collect()
    }

    fn take(&mut self, id: u32) -> Option<Pending> {
        let at = self.active.iter().position(|p| p.id == id)?;
        Some(self.active.remove(at))
    }

    /// Looks again at a scheduled line against the facts of the moment. Only a `Scheduled` line whose time has come
    /// (`due <= now`) can be looked at; any other id or state answers `None` and changes nothing. Cancelled and replanned
    /// lines leave the queue; a revalidated one stays until `finish` says whether it went out.
    pub fn revalidate(&mut self, id: u32, f: &Facts, now: GameTime) -> Option<Verdict> {
        let at = self.active.iter().position(|p| p.id == id && p.state == State::Scheduled && p.due <= now)?;
        let p = &self.active[at];
        // Either end has gone: the listener may be given the line once more, to another.
        if !f.present || !f.near {
            if let (true, Some(o), true) = (f.present, f.other, replannable(p.cand.kind) && p.replans == 0) {
                let old = self.take(id).expect("present");
                self.note(&old, State::Replanned, now);
                self.next += 1;
                let mut cand = old.cand.clone();
                cand.target = SpeechTarget::Person(o);
                let new = Pending { id: self.next, speaker: old.speaker, cand, proposed_at: old.proposed_at, due: now, state: State::Scheduled, replans: old.replans + 1 };
                self.note(&new, State::Proposed, now);
                self.note(&new, State::Scheduled, now);
                let nid = new.id;
                self.active.push(new);
                return Some(Verdict::Replanned(nid));
            }
            return Some(self.cancel(id, Reason::Left, now));
        }
        let reason = if f.spoke_since {
            Some(Reason::Superseded)
        } else if !f.relevant || !f.supported {
            Some(Reason::NoLongerRelevant)
        } else if !f.free {
            Some(Reason::Blocked)
        } else {
            None
        };
        if let Some(r) = reason {
            return Some(self.cancel(id, r, now));
        }
        let p = &mut self.active[at];
        p.state = State::Revalidated;
        let snap = p.clone();
        self.note(&snap, State::Revalidated, now);
        Some(Verdict::Emit)
    }

    fn cancel(&mut self, id: u32, r: Reason, now: GameTime) -> Verdict {
        if let Some(old) = self.take(id) {
            self.note(&old, State::Cancelled(r), now);
        }
        Verdict::Cancelled(r)
    }

    /// The line that was revalidated went out (`true`), or could not be made (`false`: blocked). Only a
    /// `Revalidated` line can be finished; a second `finish`, an unknown id or a line not yet revalidated does nothing.
    pub fn finish(&mut self, id: u32, emitted: bool, now: GameTime) {
        if !self.active.iter().any(|p| p.id == id && p.state == State::Revalidated) {
            return;
        }
        let Some(p) = self.take(id) else { return };
        self.note(&p, if emitted { State::Emitted } else { State::Cancelled(Reason::Blocked) }, now);
    }

    /// Counts of lines by final state, for the report: (emitted, cancelled, replanned).
    pub fn totals(&self) -> (u32, u32, u32) {
        let n = |f: fn(&State) -> bool| self.log.iter().filter(|e| f(&e.state)).count() as u32;
        (n(|s| *s == State::Emitted), n(|s| matches!(s, State::Cancelled(_))), n(|s| *s == State::Replanned))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admit::Intent;
    use crate::motive::Motive;

    fn cand(kind: CandKind, to: u32) -> Candidate {
        Candidate { id: 1, kind, target: SpeechTarget::Person(PersonId(to)), motive: Motive::Hunger, evidence: None, expected_cost: 5, urgency: 60, relevance: 80, plan: None, intent: Intent::Sincere, alt_of: None }
    }

    const T0: GameTime = GameTime(1000);

    #[test]
    fn a_line_unchanged_goes_out_through_every_state() {
        let mut s = Scheduler::default();
        let id = s.propose(PersonId(1), cand(CandKind::ExpressNeed, 9), T0, 60).unwrap();
        assert!(s.next_due(T0).is_none(), "not before its time");
        assert!(s.next_due(T0.plus(60)).is_some());
        assert_eq!(s.revalidate(id, &Facts::unchanged(), T0.plus(60)), Some(Verdict::Emit));
        s.finish(id, true, T0.plus(60));
        assert_eq!(s.history(id), vec![State::Proposed, State::Scheduled, State::Revalidated, State::Emitted]);
        assert!(s.active().is_empty());
    }

    #[test]
    fn each_change_cancels_with_its_reason() {
        let cases: [(Facts, Reason); 5] = [
            (Facts { present: false, ..Facts::unchanged() }, Reason::Left),
            (Facts { near: false, ..Facts::unchanged() }, Reason::Left),
            (Facts { spoke_since: true, ..Facts::unchanged() }, Reason::Superseded),
            (Facts { relevant: false, ..Facts::unchanged() }, Reason::NoLongerRelevant),
            (Facts { free: false, ..Facts::unchanged() }, Reason::Blocked),
        ];
        for (f, why) in cases {
            let mut s = Scheduler::default();
            let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 0).unwrap();
            assert_eq!(s.revalidate(id, &f, T0), Some(Verdict::Cancelled(why)), "{why:?}");
            assert_eq!(s.history(id).last(), Some(&State::Cancelled(why)));
            assert!(s.active().is_empty());
        }
        let mut s = Scheduler::default();
        let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 0).unwrap();
        let lost = Facts { supported: false, ..Facts::unchanged() };
        assert_eq!(s.revalidate(id, &lost, T0), Some(Verdict::Cancelled(Reason::NoLongerRelevant)), "support that no longer holds");
    }

    #[test]
    fn a_line_goes_to_another_listener_once() {
        let mut s = Scheduler::default();
        let id = s.propose(PersonId(1), cand(CandKind::ExpressNeed, 9), T0, 0).unwrap();
        let gone = Facts { near: false, other: Some(PersonId(4)), ..Facts::unchanged() };
        let Some(Verdict::Replanned(nid)) = s.revalidate(id, &gone, T0) else { panic!("replanned") };
        assert_eq!(s.history(id).last(), Some(&State::Replanned));
        assert_eq!(s.active()[0].cand.target, SpeechTarget::Person(PersonId(4)));
        // Gone again: once is enough.
        assert_eq!(s.revalidate(nid, &gone, T0), Some(Verdict::Cancelled(Reason::Left)));
        // An answer is for the one who asked and is not given to another.
        let id = s.propose(PersonId(1), cand(CandKind::Answer, 9), T0, 0).unwrap();
        assert_eq!(s.revalidate(id, &gone, T0), Some(Verdict::Cancelled(Reason::Left)));
    }

    #[test]
    fn small_talk_makes_way_for_a_line_addressed_to_its_speaker() {
        // The ask is waiting: the listener does not also greet, and the answer is not lost.
        let mut s = Scheduler::default();
        let ask = s.propose(PersonId(0), cand(CandKind::ExpressNeed, 1), T0, 60).unwrap();
        assert!(s.propose(PersonId(1), cand(CandKind::Greet, 0), T0, 60).is_none());
        assert!(s.propose(PersonId(1), cand(CandKind::Answer, 0), T0, 60).is_some());
        // The greeting was there first: the ask takes its place and the greeting is dropped, with a reason.
        let mut s = Scheduler::default();
        let greet = s.propose(PersonId(1), cand(CandKind::Greet, 0), T0, 60).unwrap();
        let ask2 = s.propose(PersonId(0), cand(CandKind::ExpressNeed, 1), T0, 60).unwrap();
        assert_eq!(s.history(greet).last(), Some(&State::Cancelled(Reason::Superseded)));
        assert_eq!(s.active().len(), 1);
        assert_eq!(s.active()[0].id, ask2);
        let _ = ask;
    }

    #[test]
    fn one_line_waits_per_speaker_and_the_log_is_bounded() {
        let mut s = Scheduler::default();
        assert!(s.propose(PersonId(1), cand(CandKind::Greet, 9), T0, 0).is_some());
        assert!(s.propose(PersonId(1), cand(CandKind::Greet, 9), T0, 0).is_none());
        for i in 0..400u32 {
            let id = s.propose(PersonId(2 + i % 3), cand(CandKind::Greet, 9), T0, 0);
            if let Some(id) = id {
                assert_eq!(s.revalidate(id, &Facts::unchanged(), T0), Some(Verdict::Emit));
                s.finish(id, true, T0);
            }
        }
        assert!(s.log().len() <= LOG_MAX);
    }
}

#[cfg(test)]
#[path = "scheduler_tests.rs"]
mod contract_tests;
