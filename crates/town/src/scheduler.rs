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

use crate::admit::Intent;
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

    /// Feeds the waiting lines into a state hash: each one's id, speaker, candidate (with its motive, evidence, scores,
    /// plan and intent, field by field), listener, times, state and replans, in queue order (the order they were proposed). Nothing is fed while the queue is empty, so a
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
            hash_cand(h, &p.cand);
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

// --- The candidate of a pending line, as bytes (field by field; never the Debug text) ---------------------------

fn hash_cand(h: &mut kernel::Hash64, c: &Candidate) {
    use crate::motive::Motive;
    match c.motive {
        Motive::Shortage(k) => h.u8(0).u8(k as u8),
        Motive::Hunger => h.u8(1),
        Motive::Body => h.u8(2),
        Motive::HeardNeed => h.u8(3),
        Motive::Question => h.u8(4),
        Motive::Greeting => h.u8(5),
    };
    match c.evidence {
        None => h.u8(0),
        Some(k) => h.u8(1).u16(k.kind).u32(k.subject),
    };
    h.u8(c.expected_cost).u8(c.urgency).u8(c.relevance);
    match &c.plan {
        None => h.u8(0),
        Some(p) => {
            h.u8(1);
            hash_act(h, p.utt.act);
            match &p.utt.content {
                None => h.u8(0),
                Some(content) => hash_content(h.u8(1), content),
            };
            match p.utt.cue {
                None => h.u8(0),
                Some(cue) => {
                    use lingua::speech_plan::Cue;
                    match cue {
                        Cue::Smile => h.u8(1),
                        Cue::Laugh => h.u8(2),
                        Cue::Frown => h.u8(3),
                        Cue::Wink => h.u8(4),
                        Cue::Heart => h.u8(5),
                        Cue::Wave => h.u8(6),
                        Cue::Tears => h.u8(7),
                        Cue::Shrug => h.u8(8),
                        Cue::Other(ch) => h.u8(9).u32(ch as u32),
                    }
                }
            };
            h.u8(p.certainty as u8).u8(p.register as u8).u8(p.emoji as u8)
        }
    };
    match &c.intent {
        Intent::Sincere => h.u8(0),
        Intent::Opinion => h.u8(1),
        Intent::Figurative => h.u8(2),
        Intent::Inference(premises) => {
            h.u8(3).u64(premises.len() as u64);
            for q in premises {
                h.u16(q.key.kind).u32(q.key.subject).i32(q.value);
            }
            &mut *h
        }
        Intent::Deceive(m) => h.u8(4).u8(*m as u8),
        Intent::Held(_) => h.u8(5),
    };
    match c.alt_of {
        None => h.u8(0),
        Some(a) => h.u8(1).u16(a),
    };
}

fn hash_act(h: &mut kernel::Hash64, a: lingua::acts::Act) {
    use lingua::acts::Act;
    match a {
        Act::Greet => h.u8(0), Act::Farewell => h.u8(1), Act::Thank => h.u8(2), Act::Apologize => h.u8(3),
        Act::Assert => h.u8(4), Act::AskWh(w) => h.u8(5).u8(w as u8), Act::AskIf => h.u8(6), Act::Request => h.u8(7),
        Act::Offer => h.u8(8), Act::Promise => h.u8(9), Act::Propose => h.u8(10), Act::Accept => h.u8(11),
        Act::Refuse => h.u8(12), Act::Clarify => h.u8(13), Act::Exclaim => h.u8(14), Act::Warn => h.u8(15), Act::Praise => h.u8(16),
    };
}

fn hash_arg(h: &mut kernel::Hash64, a: &lingua::say::Arg) {
    use lingua::say::Arg;
    match a {
        Arg::None => h.u8(0),
        Arg::Unknown => h.u8(1),
        Arg::Speaker => h.u8(2),
        Arg::Addressee => h.u8(3),
        Arg::Third(n) => h.u8(4).u8(*n),
        Arg::Name(s) => h.u8(5).u64(s.len() as u64).bytes(s.as_bytes()),
        Arg::Thing { concept, det, referent } => {
            h.u8(6).u16(*concept as u16).u8(*det as u8);
            match referent {
                None => h.u8(0),
                Some(r) => h.u8(1).u32(*r),
            }
        }
        Arg::Asked => h.u8(7),
    };
}

fn hash_time(h: &mut kernel::Hash64, t: &lingua::marks::Time) {
    use lingua::marks::Time;
    match t {
        Time::None => h.u8(0),
        Time::Now => h.u8(1),
        Time::Today => h.u8(2),
        Time::Tonight => h.u8(3),
        Time::Tomorrow => h.u8(4),
        Time::Yesterday => h.u8(5),
        Time::Ago(n) => h.u8(11).u32(u32::from(*n)),
        Time::Day(d) => h.u8(6).u32(*d),
        Time::Weekday(c) => h.u8(7).u16(*c as u16),
        Time::Later => h.u8(8),
        Time::Earlier => h.u8(9),
        Time::Until(t) => {
            h.u8(10);
            hash_time(h, t);
            &mut *h
        }
    };
}

fn hash_op(h: &mut kernel::Hash64, o: lingua::mcl::Op) {
    use lingua::mcl::Op;
    match o {
        Op::Not => h.u8(0), Op::And => h.u8(1), Op::Or => h.u8(2),
        Op::If(k) => h.u8(3).u8(k as u8), Op::Because => h.u8(4), Op::SoThat => h.u8(5),
        Op::Before => h.u8(6), Op::After => h.u8(7), Op::While => h.u8(8),
        Op::Says => h.u8(9), Op::Believes => h.u8(10), Op::Knows => h.u8(11),
        Op::Wants => h.u8(12), Op::AsksWhether => h.u8(13), Op::AsksFor(r) => h.u8(14).u8(r as u8),
        Op::Rel => h.u8(15), Op::Although => h.u8(16), Op::Result => h.u8(17),
        Op::InCase => h.u8(18), Op::AsIf => h.u8(19), Op::Wishes => h.u8(20),
        Op::Causes => h.u8(21),
    };
}

fn hash_opt<T: Copy>(h: &mut kernel::Hash64, v: Option<T>, tag: impl Fn(T) -> u8) {
    match v {
        None => h.u8(0),
        Some(x) => h.u8(1).u8(tag(x)),
    };
}

/// A clause, every field the town can read. (`brief_age`, `open_participant` and `participants` are crate-private to
/// lingua and are not fed; see the report of S42.)
fn hash_content<'a>(h: &'a mut kernel::Hash64, c: &lingua::speech_plan::Content) -> &'a mut kernel::Hash64 {
    h.u16(c.pred as u16);
    for a in [&c.agent, &c.patient, &c.thing, &c.owner, &c.place] {
        hash_arg(h, a);
    }
    hash_time(h, &c.time);
    match c.qty {
        None => h.u8(0),
        Some(q) => h.u8(1).u32(q),
    };
    match c.coins {
        None => h.u8(0),
        Some(q) => h.u8(1).u32(q),
    };
    h.u8(c.neg as u8);
    match &c.reason {
        None => h.u8(0),
        Some(r) => hash_content(h.u8(1), r),
    };
    hash_opt(h, c.quality, |q| q as u8);
    hash_arg(h, &c.source);
    h.u8(c.ongoing as u8);
    hash_arg(h, &c.inner_agent);
    match &c.link {
        None => h.u8(0),
        Some(l) => {
            h.u8(1);
            hash_op(h, l.op);
            h.u64(l.others.len() as u64);
            for o in &l.others {
                hash_content(h, o);
            }
            hash_arg(h, &l.holder);
            &mut *h
        }
    };
    match &c.frame {
        None => h.u8(0),
        Some(f) => {
            h.u8(1);
            hash_opt(h, f.tense, |t| t as u8);
            hash_opt(h, f.aspect, |t| t as u8);
            h.u8(f.modality as u8);
            hash_opt(h, f.act, |t| t as u8);
            match &f.message {
                None => h.u8(0),
                Some(m) => {
                    let text = m.spell();
                    h.u8(1).u64(text.len() as u64).bytes(text.as_bytes())
                }
            }
        }
    };
    &mut *h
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
