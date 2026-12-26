//! Observations of the existing turn, from source evaluation to delivery. A proposal is not
//! a delivery. Join it to the scheduler journal and, if released, to a line by proposal id.

use std::collections::VecDeque;

use crate::speech::{Delivery, Reach};
use super::*;

/// Each stream has its own bound. Taking records resets that stream's loss count.
pub const KEEP: usize = 64;
pub const PICKS: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skip { Attention, Sleeping, Gone, Replying, Rate, Pending, NoStand }

/// Where the spontaneous news source stopped. Later listeners may never have been considered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum People { NotOrganic, Cooling, NewsDue, Quota, NoListener, NoPlan, Tell, AskAfter }

/// Candidate ids are positions in the original list, independently of the final ranking.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Source {
    pub name: &'static str,
    pub first: usize,
    pub count: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status { NotTried, NonPositive, Busy, Refused, NoWords, Floor, NotQueued, Chosen }

/// A state assertion, or a fingerprint of a specific held claim before wording.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fact { State(Claim), Held(u64) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Alternative {
    pub pick: Pick,
    pub source: Option<&'static str>,
    pub class: Option<Class>,
    pub alt_of: Option<u16>,
    pub fact: Option<Fact>,
    pub status: Status,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Look {
    pub who: PersonId,
    pub at: GameTime,
    pub skip: Option<Skip>,
    pub sources: Vec<Source>,
    pub people: Option<People>,
    pub rules_refused: u32,
    /// In actual ranking order. The winner stays in decision even when it falls beyond this list.
    pub ranked: Vec<Alternative>,
    pub omitted: usize,
    pub decision: Option<Decision>,
    pub proposal: Option<u32>,
    /// Immediate speech only. Scheduled speech is linked through Line::proposal.
    pub speech: Option<u64>,
}

impl Look {
    /// Unknown when not evaluated, or when the missing nomination could have been clipped.
    pub fn nominated(&self, kind: CandKind) -> Option<bool> {
        let d = self.decision?;
        if d.winner.kind == kind || d.rejected.is_some_and(|(p, _)| p.kind == kind) || self.ranked.iter().any(|a| a.pick.kind == kind) {
            Some(true)
        } else {
            (self.omitted == 0).then_some(false)
        }
    }

    pub(super) fn source(&mut self, name: &'static str, first: usize, end: usize) {
        self.sources.push(Source { name, first, count: end - first });
    }

    pub(super) fn status(&mut self, id: u16, status: Status) {
        if let Some(a) = self.ranked.iter_mut().find(|a| a.pick.id == id) {
            a.status = status;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Line {
    pub who: PersonId,
    pub at: GameTime,
    pub proposal: Option<u32>,
    pub speech: u64,
    pub target: SpeechTarget,
    /// Count of listeners in range. An ignored line can still be audible.
    pub audible: usize,
    pub target_reach: Option<Reach>,
    pub target_understood: Option<bool>,
    pub fact: Option<Fact>,
    pub wording: u64,
}

impl Line {
    /// Different identity schemes, and lines without a fact, are not comparable.
    pub fn same_fact(&self, other: &Self) -> Option<bool> {
        match (self.fact?, other.fact?) {
            (Fact::State(a), Fact::State(b)) => Some(a == b),
            (Fact::Held(a), Fact::Held(b)) => Some(a == b),
            _ => None,
        }
    }

    pub(super) fn delivered(mut self, deliveries: &[Delivery]) -> Self {
        self.audible = deliveries.iter().filter(|d| d.reach != Reach::OutOfRange).count();
        if let Some(d) = deliveries.iter().find(|d| self.target == SpeechTarget::Person(d.listener)) {
            self.target_reach = Some(d.reach);
            self.target_understood = Some(d.understood);
        }
        self
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct InitiativeTrace {
    pub looks: VecDeque<Look>,
    pub lines: VecDeque<Line>,
    /// Old and replacement proposal ids, in order.
    pub replans: VecDeque<(u32, u32)>,
    pub dropped_looks: u32,
    pub dropped_lines: u32,
    pub dropped_replans: u32,
}

fn keep<T>(q: &mut VecDeque<T>, dropped: &mut u32, item: T) {
    if q.len() == KEEP {
        q.pop_front();
        *dropped = dropped.saturating_add(1);
    }
    q.push_back(item);
}

impl InitiativeTrace {
    pub(super) fn line(&mut self, line: Line) {
        if line.proposal.is_none() {
            if let Some(look) = self.current(line.who) {
                look.speech = Some(line.speech);
            }
        }
        keep(&mut self.lines, &mut self.dropped_lines, line);
    }

    pub(super) fn replan(&mut self, old: u32, new: u32) {
        keep(&mut self.replans, &mut self.dropped_replans, (old, new));
    }

    fn current(&mut self, who: PersonId) -> Option<&mut Look> {
        self.looks.back_mut().filter(|l| l.who == who && l.skip.is_none() && l.decision.is_none())
    }
}

fn fact(c: &Candidate, held: Option<&(PersonId, know::claim::Claim, Option<u32>)>) -> Option<Fact> {
    if matches!(c.intent, Intent::Held(_)) {
        return held.filter(|p| c.target == SpeechTarget::Person(p.0)).map(|p| Fact::Held(p.1.message().fingerprint()));
    }
    admit::claim_of_plan(c.plan.as_ref(), c.evidence).map(Fact::State)
}

impl Motives {
    pub(super) fn look(&mut self, who: PersonId, now: GameTime, skip: Option<Skip>) {
        if let Some(t) = self.initiative.as_mut() {
            let l = Look {
                who, at: now, skip, sources: Vec::new(), people: None, rules_refused: 0,
                ranked: Vec::new(), omitted: 0, decision: None, proposal: None, speech: None,
            };
            keep(&mut t.looks, &mut t.dropped_looks, l);
        }
    }

    pub(super) fn observing(&mut self, who: PersonId) -> Option<&mut Look> {
        self.initiative.as_mut()?.current(who)
    }

    pub(super) fn attempt(&mut self, who: PersonId, id: u16, status: Status) {
        if let Some(l) = self.observing(who) {
            l.status(id, status);
        }
    }

    pub(super) fn observe_rank(&mut self, t: &Turn<'_>) {
        let Some(l) = self.initiative.as_mut().and_then(|i| i.current(t.who)) else { return };
        let held = self.passing.get(&t.who.0);
        l.omitted = t.order.len().saturating_sub(PICKS);
        for &i in t.order.iter().take(PICKS) {
            let c = &t.cands[i];
            let source = l.sources.iter().find(|s| (s.first..s.first + s.count).contains(&i)).map(|s| s.name);
            l.ranked.push(Alternative {
                pick: t.pick(i), source, class: Class::of(c), alt_of: c.alt_of,
                fact: fact(c, held), status: Status::NotTried,
            });
        }
    }

    pub(super) fn decided(&mut self, d: Decision, proposal: Option<u32>, legacy: bool) {
        if let Some(l) = self.observing(d.who) {
            l.status(d.winner.id, Status::Chosen);
            l.decision = Some(d);
            l.proposal = proposal;
        }
        if legacy {
            self.trace.note(d);
        }
    }

    pub(super) fn observe_line(&self, u: &Utter, now: GameTime, c: &Candidate, proposal: Option<u32>) -> Option<Line> {
        self.initiative.as_ref()?;
        Some(Line {
            who: u.speaker, at: now, speech: u.id, proposal, target: c.target, audible: 0,
            target_reach: None, target_understood: None, fact: fact(c, self.passing.get(&u.speaker.0)),
            wording: crate::said_record::text_print(&u.text),
        })
    }
}

impl Life {
    /// Off by default. Switching off discards pending observations.
    pub fn watch_initiative(&mut self, on: bool) {
        let m = self.chat.motives_mut();
        if on {
            m.initiative.get_or_insert_with(Default::default);
        } else {
            m.initiative = None;
        }
    }

    pub fn initiative_observations(&self) -> Option<&InitiativeTrace> {
        self.chat.motives().initiative.as_deref()
    }

    /// Taking the observations neither replays the turn nor stops the observer.
    pub fn take_initiative(&mut self) -> Option<InitiativeTrace> {
        self.chat.motives_mut().initiative.as_deref_mut().map(std::mem::take)
    }
}
