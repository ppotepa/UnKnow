//! The floor (wave O08, packet G1; docs/overmind.md).
//!
//! When three or more people stand within hearing of each other, their talk has a floor: one
//! audible turn at a time. A line may not start while another in the group is still being said,
//! and for a beat after it the floor belongs to the one addressed. Whoever is held back waits in
//! a queue and is served in order. Credit keeps one voice from taking every turn (it is spent by
//! speaking, earned when the others speak, and refills slowly); small talk waits for a quiet
//! spell; and an explicit warning ("Fire!") may break the floor, once in a while, with a
//! reason on record. A resident who overhears a topic it cares about joins the group (and walks
//! over if it must); it leaves when the topic no longer concerns it or work calls. Each line
//! has its roles: the addressee, the side participants (members of the group), the bystanders.
//!
//! Organic mode only. Everything here is bounded, fixed point, and in no hash.

use kernel::{GameTime, PersonId, PlaceId};
use lingua::acts::Act;
use lingua::concepts::Concept;
use sim::{Goal, Sim};
use world::Activity;

use crate::handle::Stand;
use crate::sight::Sight;
use crate::motive::{CandKind, Candidate};
use crate::organic::{PerceivedAddress, PerceivedSpeaker};
use crate::{asleep, Ctx, Life};

/// How near, in tiles, people must stand to be one local group (as `motive::NEAR`).
pub const NEAR: i32 = 5;
/// The smallest group the floor governs.
pub const GROUP_MIN: usize = 3;
/// Game seconds after a line ends in which the floor is the addressee's.
const BEAT: u64 = 30;
/// Small talk waits this long after any turn of the group.
const QUIET: u64 = 5 * GameTime::MINUTE;
/// The credit a member starts with and may hold at most.
pub const CREDIT_MAX: u8 = 3;
/// One credit comes back by itself this often.
const REFILL: u64 = 20 * GameTime::MINUTE;
/// A member who has neither spoken nor been spoken to for this long has no part in the topic.
const TOPIC_FOR: u64 = 15 * GameTime::MINUTE;
/// A resident waiting for its turn is forgotten after this long.
const QUEUE_FOR: u64 = 5 * GameTime::MINUTE;
/// The same voice may break the floor once in this long.
const INTERRUPT_GAP: u64 = 10 * GameTime::MINUTE;
/// A resident who has joined (or left) a group does not do so again for this long.
const JOIN_GAP: u64 = 30 * GameTime::MINUTE;
/// Two voices answering each other turn after turn (with no third voice and no quiet spell between) may do so this
/// many times; then the floor is quiet for `QUIET` unless something else is said. This bounds a talk that adds no news.
pub const RUN_MAX: u8 = 8;
const GROUPS_MAX: usize = 32;
const MEMBERS_MAX: usize = 12;
const QUEUE_MAX: usize = 8;
const LOG_MAX: usize = 128;

/// How much a line is worth saying now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Value {
    /// Small talk: waits for a quiet spell.
    Low,
    Normal,
    /// A warning that cannot wait: may break the floor.
    Urgent,
}

/// Why a line was held back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// Another line is still being said.
    Overlap,
    /// The floor is the addressee's for a beat.
    TheirTurn,
    /// Small talk, and the group spoke a moment ago.
    Quiet,
    /// The speaker has had its share; the others have not spoken since.
    NoCredit,
    /// Someone has been waiting longer.
    Queue,
    /// Two voices have answered each other `RUN_MAX` times running: the floor is quiet for a spell.
    Run,
}

/// What the floor decided about a line about to be said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Permit {
    Allow,
    /// Allowed over another's line, because it is urgent.
    Interrupt,
    Defer(Why),
}

/// How a resident came to be in a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JoinReason {
    /// It overheard a topic it cares about.
    Topic(Concept),
    /// It was spoken to.
    Addressed,
}

/// Why a resident left a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeaveReason {
    /// Nothing said lately concerns it.
    TopicOver,
    /// Its work calls it away.
    WorkCalls,
    /// It walked off.
    Walked,
}

impl LeaveReason {
    pub fn word(self) -> &'static str {
        match self {
            LeaveReason::TopicOver => "topic_over",
            LeaveReason::WorkCalls => "work_calls",
            LeaveReason::Walked => "walked",
        }
    }
}

/// A resident came into a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Joined {
    pub who: PersonId,
    pub group: u32,
    pub at: GameTime,
    pub reason: JoinReason,
}

/// A resident went out of a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Left {
    pub who: PersonId,
    pub group: u32,
    pub at: GameTime,
    pub reason: LeaveReason,
}

/// A line that broke the floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Interruption {
    pub by: PersonId,
    pub over: PersonId,
    pub group: u32,
    pub at: GameTime,
    /// The speech that was broken into: what is not said of it waits (`Floor::resume`).
    pub over_speech: u64,
}

/// What each hearer of a line was to it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Roles {
    pub speech: u64,
    pub speaker: PersonId,
    pub addressee: Option<PersonId>,
    /// Members of the group who heard it and were not addressed.
    pub side: Vec<PersonId>,
    /// Those who heard it and have no part in the talk: they overheard.
    pub bystanders: Vec<PersonId>,
}

/// What a hearer was to a line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Addressee,
    Side,
    Bystander,
}

impl Roles {
    pub fn of(&self, who: PersonId) -> Option<Role> {
        if self.addressee == Some(who) {
            Some(Role::Addressee)
        } else if self.side.contains(&who) {
            Some(Role::Side)
        } else if self.bystanders.contains(&who) {
            Some(Role::Bystander)
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
struct Member {
    who: PersonId,
    /// When it came into the group. Membership grants no history: nothing said before this is the member's.
    since: GameTime,
    /// When it last spoke or was spoken to.
    last: GameTime,
    credit: u8,
    refilled: GameTime,
}

#[derive(Clone, Copy, Debug)]
struct Turn {
    /// The speech of the line.
    speech: u64,
    speaker: PersonId,
    to: Option<PersonId>,
    at: GameTime,
    ends: GameTime,
}

#[derive(Clone, Debug)]
struct Group {
    id: u32,
    place: Option<PlaceId>,
    members: Vec<Member>,
    last: Option<Turn>,
    queue: Vec<(PersonId, GameTime)>,
    interrupted: Vec<(PersonId, GameTime)>,
    /// How many turns in a row the last two voices have answered each other (see `RUN_MAX`).
    run: u8,
}

/// Counts of what the floor did, for reading.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tally {
    pub allowed: u32,
    pub interrupted: u32,
    pub overlap: u32,
    pub their_turn: u32,
    pub quiet: u32,
    pub no_credit: u32,
    pub queue: u32,
    pub run: u32,
}

/// A line that was held back: who waited, in which group, when, and why (bounded; repeats of the same wait are one entry).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deferral {
    pub who: PersonId,
    pub group: u32,
    pub at: GameTime,
    pub why: Why,
}

/// The floors of every local group, and what became of those who came and went.
#[derive(Clone, Debug, Default)]
pub struct Floor {
    next: u32,
    groups: Vec<Group>,
    joined: Vec<Joined>,
    left: Vec<Left>,
    interruptions: Vec<Interruption>,
    deferrals: Vec<Deferral>,
    /// The questions and replies in flight between pairs (`threads.rs`; in no hash).
    threads: Vec<Thread>,
    /// The rests of suspended replies that were taken up again (in no hash).
    resumed: Vec<Resumed>,
    roles: Vec<Roles>,
    /// Residents sent walking to a group: (who, toward whom, until).
    walking: Vec<(PersonId, PersonId, GameTime)>,
    tally: Tally,
}

/// Whether two stand within hearing of each other for the floor: together (`Sight::sees`) and near.
pub fn close(sight: &Sight, a: &Stand, b: &Stand) -> bool {
    sight.together(a, b, NEAR)
}

fn push_bounded<T>(v: &mut Vec<T>, x: T, max: usize) {
    v.push(x);
    if v.len() > max {
        v.remove(0);
    }
}

impl Floor {
    /// Feeds the live floor (groups, members with their credit, turns, queues, walkers, tally) into
    /// a hash. Organic speech only: the caller hashes it only then.
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u8(0xF1).u32(self.next).u64(self.groups.len() as u64);
        for g in &self.groups {
            h.u32(g.id).u32(g.place.map_or(u32::MAX, |p| p.0)).u64(g.members.len() as u64).u8(g.run);
            for m in &g.members {
                h.u32(m.who.0).u64(m.last.0).u8(m.credit).u64(m.refilled.0);
            }
            match &g.last {
                Some(t) => {
                    h.u8(1).u32(t.speaker.0).u32(t.to.map_or(u32::MAX, |p| p.0)).u64(t.at.0).u64(t.ends.0);
                }
                None => {
                    h.u8(0);
                }
            }
            for (who, at) in g.queue.iter().chain(g.interrupted.iter()) {
                h.u32(who.0).u64(at.0);
            }
        }
        h.u64(self.walking.len() as u64);
        for (a, b, until) in &self.walking {
            h.u32(a.0).u32(b.0).u64(until.0);
        }
        let t = &self.tally;
        for n in [t.allowed, t.interrupted, t.overlap, t.their_turn, t.quiet, t.no_credit, t.queue, t.run] {
            h.u32(n);
        }
    }

    pub fn joins(&self) -> &[Joined] {
        &self.joined
    }

    pub fn leaves(&self) -> &[Left] {
        &self.left
    }

    pub fn interruptions(&self) -> &[Interruption] {
        &self.interruptions
    }

    /// Who was held back, in which group, when and why (oldest first, bounded).
    pub fn deferrals(&self) -> &[Deferral] {
        &self.deferrals
    }

    /// When `who` came into its group, if it is in one.
    pub fn member_since(&self, who: PersonId) -> Option<GameTime> {
        self.groups.iter().flat_map(|g| g.members.iter()).find(|m| m.who == who).map(|m| m.since)
    }

    pub fn roles(&self) -> &[Roles] {
        &self.roles
    }

    pub fn roles_of(&self, speech: u64) -> Option<&Roles> {
        self.roles.iter().rev().find(|r| r.speech == speech)
    }

    pub fn tally(&self) -> Tally {
        self.tally
    }

    /// The members of the group `who` is in, if any (oldest member first).
    pub fn members_of(&self, who: PersonId) -> Vec<PersonId> {
        self.groups.iter().find(|g| g.members.iter().any(|m| m.who == who)).map_or(Vec::new(), |g| g.members.iter().map(|m| m.who).collect())
    }

    /// The group `who` is a member of.
    pub fn group_of(&self, who: PersonId) -> Option<u32> {
        self.groups.iter().find(|g| g.members.iter().any(|m| m.who == who)).map(|g| g.id)
    }

    /// The credit `who` holds in its group.
    pub fn credit(&self, who: PersonId) -> Option<u8> {
        self.groups.iter().flat_map(|g| g.members.iter()).find(|m| m.who == who).map(|m| m.credit)
    }

    /// Whom the one who spoke last is waiting to hear from, and who has the floor.
    pub fn holder(&self, who: PersonId) -> Option<PersonId> {
        self.groups.iter().find(|g| g.members.iter().any(|m| m.who == who)).and_then(|g| g.last).map(|t| t.speaker)
    }

    /// The index of the group `me` belongs to, or the one in `me`'s place that a member of stands
    /// within hearing of `me`.
    fn locate(&self, me: &Stand, sight: &Sight) -> Option<usize> {
        if let Some(i) = self.groups.iter().position(|g| g.place == me.place && g.members.iter().any(|m| m.who == me.who)) {
            return Some(i);
        }
        self.groups.iter().position(|g| g.place == me.place && g.members.iter().any(|m| sight.stands.iter().any(|s| s.who == m.who && close(sight, s, me))))
    }

    /// Lets go of members whose interest in the topic has lapsed, and of groups with too few left.
    /// A member who is not in `sight.stands` any more has walked off. Returns who left, with why.
    pub fn review(&mut self, sight: &Sight, now: GameTime, works: &dyn Fn(PersonId) -> bool) -> Vec<Left> {
        let mut gone = Vec::new();
        for g in &mut self.groups {
            let (place, gid) = (g.place, g.id);
            let others: Vec<PersonId> = g.members.iter().map(|m| m.who).collect();
            g.members.retain(|m| {
                let me = sight.stands.iter().find(|s| s.who == m.who);
                // Away: not beside any other member any more.
                let away = match me {
                    Some(me) => !others.iter().any(|&o| o != m.who && sight.stands.iter().any(|s| s.who == o && s.place == place && close(sight, s, me))),
                    None => true,
                };
                let reason = if away && now.since(m.last) > BEAT {
                    Some(if works(m.who) { LeaveReason::WorkCalls } else { LeaveReason::Walked })
                } else if now.since(m.last) > TOPIC_FOR {
                    Some(LeaveReason::TopicOver)
                } else {
                    None
                };
                if let Some(reason) = reason {
                    gone.push(Left { who: m.who, group: gid, at: now, reason });
                    false
                } else {
                    true
                }
            });
            let kept: Vec<PersonId> = g.members.iter().map(|m| m.who).collect();
            g.queue.retain(|&(w, at)| now.since(at) <= QUEUE_FOR && kept.contains(&w));
        }
        self.groups.retain(|g| g.members.len() >= 2 || g.last.is_some_and(|t| now.since(t.at) <= TOPIC_FOR));
        for l in &gone {
            push_bounded(&mut self.left, *l, LOG_MAX);
            // Whoever went out of the talk takes its threads with it: nothing queued for them is revived.
            self.forget(l.who, if l.reason == LeaveReason::TopicOver { CloseWhy::Topic } else { CloseWhy::Exit });
        }
        gone
    }

    fn member_mut(g: &mut Group, who: PersonId, now: GameTime) -> &mut Member {
        match g.members.iter().position(|m| m.who == who) {
            Some(i) => &mut g.members[i],
            None => {
                if g.members.len() >= MEMBERS_MAX {
                    g.members.remove(0);
                }
                g.members.push(Member { who, since: now, last: now, credit: CREDIT_MAX, refilled: now });
                g.members.last_mut().expect("just pushed")
            }
        }
    }

    /// One credit comes back for every `REFILL` since the last. The part of a step not yet whole carries over, so
    /// how often this is asked (a check of the floor, a turn) changes nothing; a full purse starts counting afresh.
    fn refill(m: &mut Member, now: GameTime) {
        let full = now.since(m.refilled) / REFILL;
        if full == 0 {
            return;
        }
        m.credit = (u64::from(m.credit) + full).min(u64::from(CREDIT_MAX)) as u8;
        m.refilled = if m.credit >= CREDIT_MAX { now } else { m.refilled.plus(full * REFILL) };
    }

    /// When the line being said in `me`'s group ends, if it is still being said.
    pub fn busy_until(&self, me: &Stand, sight: &Sight, now: GameTime) -> Option<GameTime> {
        let g = &self.groups[self.locate(me, sight)?];
        g.last.filter(|t| t.speaker != me.who && now < t.ends).map(|t| t.ends)
    }

    /// The group a line to nobody in particular is for: the group of the speaker, when it has
    /// two other members standing within hearing.
    pub fn target_group(&self, speaker: &Stand, sight: &Sight) -> Option<u32> {
        let g = &self.groups[self.locate(speaker, sight)?];
        let here = g.members.iter().filter(|m| m.who != speaker.who && sight.stands.iter().any(|s| s.who == m.who && close(sight, s, speaker))).count();
        (here >= 2).then_some(g.id)
    }

    /// A line was said: it takes the floor, spends the speaker's credit, earns the others', makes
    /// members of the speaker and the one spoken to, and records the roles of everyone who heard it.
    #[allow(clippy::too_many_arguments)]
    pub fn note_turn(&mut self, speech: u64, speaker: &Stand, to: Option<PersonId>, hearers: &[PersonId], sight: &Sight, duration: u32, now: GameTime) -> Roles {
        let gi = match self.locate(speaker, sight) {
            Some(i) => i,
            None => {
                self.next += 1;
                if self.groups.len() >= GROUPS_MAX {
                    self.groups.remove(0);
                }
                self.groups.push(Group { id: self.next, place: speaker.place, members: Vec::new(), last: None, queue: Vec::new(), interrupted: Vec::new(), run: 0 });
                self.groups.len() - 1
            }
        };
        let g = &mut self.groups[gi];
        // The roles are read before the turn changes who is a member.
        let side: Vec<PersonId> = hearers.iter().copied().filter(|&h| Some(h) != to && h != speaker.who && g.members.iter().any(|m| m.who == h)).collect();
        let bystanders: Vec<PersonId> = hearers.iter().copied().filter(|&h| Some(h) != to && h != speaker.who && !side.contains(&h)).collect();
        let roles = Roles { speech, speaker: speaker.who, addressee: to.filter(|t| hearers.contains(t)), side, bystanders };
        for m in &mut g.members {
            if m.who != speaker.who {
                Self::refill(m, now);
                m.credit = (m.credit + 1).min(CREDIT_MAX);
            }
        }
        let m = Self::member_mut(g, speaker.who, now);
        Self::refill(m, now);
        m.credit = m.credit.saturating_sub(1);
        m.last = now;
        let mut joined = Vec::new();
        if let Some(t) = to.filter(|t| hearers.contains(t)) {
            if !g.members.iter().any(|m| m.who == t) {
                joined.push(Joined { who: t, group: g.id, at: now, reason: JoinReason::Addressed });
            }
            Self::member_mut(g, t, now).last = now;
        }
        // Two voices answering each other, turn on turn, are counted; a third voice or a quiet spell ends the run.
        let answering = g.last.is_some_and(|p| Some(speaker.who) == p.to && to == Some(p.speaker) && now.since(p.at) < QUIET);
        g.run = if answering { g.run.saturating_add(1) } else { 0 };
        g.last = Some(Turn { speech, speaker: speaker.who, to, at: now, ends: now.plus(u64::from(duration.max(1))) });
        g.queue.retain(|&(w, _)| w != speaker.who);
        for j in joined {
            push_bounded(&mut self.joined, j, LOG_MAX);
        }
        push_bounded(&mut self.roles, roles.clone(), LOG_MAX / 2);
        roles
    }

    /// A resident who overheard a topic it cares about comes into the group of the one who spoke
    /// it. False when it is in a group already, has joined or left lately, or there is no group.
    pub fn join(&mut self, who: PersonId, near: PersonId, topic: Concept, now: GameTime) -> Option<u32> {
        if self.groups.iter().any(|g| g.members.iter().any(|m| m.who == who)) {
            return None;
        }
        let recent = |t: GameTime| now.since(t) < JOIN_GAP;
        if self.joined.iter().any(|j| j.who == who && recent(j.at) && matches!(j.reason, JoinReason::Topic(_))) || self.left.iter().any(|l| l.who == who && recent(l.at)) {
            return None;
        }
        let g = self.groups.iter_mut().find(|g| g.members.iter().any(|m| m.who == near))?;
        let id = g.id;
        let m = Self::member_mut(g, who, now);
        m.last = now;
        push_bounded(&mut self.joined, Joined { who, group: id, at: now, reason: JoinReason::Topic(topic) }, LOG_MAX);
        Some(id)
    }

    /// A resident was sent walking toward a person to join them.
    pub fn walks(&mut self, who: PersonId, to: PersonId, until: GameTime) {
        self.walking.retain(|w| w.0 != who);
        push_bounded(&mut self.walking, (who, to, until), QUEUE_MAX);
    }

    /// The residents who were walking to join and have arrived (or whose time ran out), no longer walking.
    pub fn arrived(&mut self, sight: &Sight, now: GameTime) -> Vec<(PersonId, bool)> {
        let mut out = Vec::new();
        self.walking.retain(|&(who, to, until)| {
            let here = match (sight.stands.iter().find(|s| s.who == who), sight.stands.iter().find(|s| s.who == to)) {
                (Some(a), Some(b)) => close(sight, a, b),
                _ => false,
            };
            if here || now >= until {
                out.push((who, here));
                false
            } else {
                true
            }
        });
        out
    }

    /// Whether `who` is on its way to join someone.
    pub fn is_walking(&self, who: PersonId) -> bool {
        self.walking.iter().any(|w| w.0 == who)
    }
}

mod permit;
#[allow(unused_imports)]
use permit::*;

mod threads;
pub use threads::*;


mod life;
#[allow(unused_imports)]
pub use life::*;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod life_tests;
