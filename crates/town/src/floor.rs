//! The floor (wave O08, packet G1; docs/organic-speech-implementation.md section 5.3).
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
use lingua::english::{Act, Concept};
use sim::{Goal, Sim};
use world::Activity;

use crate::handle::Stand;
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
    /// When it last spoke or was spoken to.
    last: GameTime,
    credit: u8,
    refilled: GameTime,
}

#[derive(Clone, Copy, Debug)]
struct Turn {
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
}

/// The floors of every local group, and what became of those who came and went.
#[derive(Clone, Debug, Default)]
pub struct Floor {
    next: u32,
    groups: Vec<Group>,
    joined: Vec<Joined>,
    left: Vec<Left>,
    interruptions: Vec<Interruption>,
    roles: Vec<Roles>,
    /// Residents sent walking to a group: (who, toward whom, until).
    walking: Vec<(PersonId, PersonId, GameTime)>,
    tally: Tally,
}

fn gap(a: &Stand, b: &Stand) -> i32 {
    (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs())
}

/// Whether two stand within hearing of each other for the floor.
pub fn close(a: &Stand, b: &Stand) -> bool {
    a.place == b.place && gap(a, b) <= NEAR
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
            h.u32(g.id).u32(g.place.map_or(u32::MAX, |p| p.0)).u64(g.members.len() as u64);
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
        for n in [t.allowed, t.interrupted, t.overlap, t.their_turn, t.quiet, t.no_credit, t.queue] {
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
    fn locate(&self, me: &Stand, stands: &[Stand]) -> Option<usize> {
        if let Some(i) = self.groups.iter().position(|g| g.place == me.place && g.members.iter().any(|m| m.who == me.who)) {
            return Some(i);
        }
        self.groups.iter().position(|g| g.place == me.place && g.members.iter().any(|m| stands.iter().any(|s| s.who == m.who && close(s, me))))
    }

    /// Lets go of members whose interest in the topic has lapsed, and of groups with too few left.
    /// A member who is not in `stands` any more has walked off. Returns who left, with why.
    pub fn review(&mut self, stands: &[Stand], now: GameTime, works: &dyn Fn(PersonId) -> bool) -> Vec<Left> {
        let mut gone = Vec::new();
        for g in &mut self.groups {
            let (place, gid) = (g.place, g.id);
            let others: Vec<PersonId> = g.members.iter().map(|m| m.who).collect();
            g.members.retain(|m| {
                let me = stands.iter().find(|s| s.who == m.who);
                // Away: not beside any other member any more.
                let away = match me {
                    Some(me) => !others.iter().any(|&o| o != m.who && stands.iter().any(|s| s.who == o && s.place == place && close(s, me))),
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
                g.members.push(Member { who, last: now, credit: CREDIT_MAX, refilled: now });
                g.members.last_mut().expect("just pushed")
            }
        }
    }

    /// One credit comes back for every `REFILL` since the last.
    fn refill(m: &mut Member, now: GameTime) {
        let n = (now.since(m.refilled) / REFILL).min(u64::from(CREDIT_MAX)) as u8;
        if n > 0 {
            m.credit = (m.credit + n).min(CREDIT_MAX);
            m.refilled = now;
        }
    }

    /// Decides whether `me` may start a line now. `near` counts the awake people within hearing of
    /// `me` besides itself; the floor governs groups of at least three. `answer` marks a reply to
    /// the line just said to `me`: it is the floor's own next turn.
    pub fn permit(&mut self, me: &Stand, stands: &[Stand], near: usize, value: Value, answer: bool, now: GameTime) -> Permit {
        if near + 1 < GROUP_MIN {
            return Permit::Allow;
        }
        let Some(gi) = self.locate(me, stands) else {
            self.tally.allowed += 1;
            return Permit::Allow;
        };
        let g = &mut self.groups[gi];
        g.queue.retain(|&(_, at)| now.since(at) <= QUEUE_FOR);
        let turn = g.last.filter(|t| t.speaker != me.who);
        let overlap = turn.is_some_and(|t| now < t.ends);
        // Urgent: breaks the floor, but not every few minutes.
        let may_break = value == Value::Urgent && !g.interrupted.iter().any(|&(w, at)| w == me.who && now.since(at) < INTERRUPT_GAP);
        if may_break {
            g.interrupted.retain(|&(_, at)| now.since(at) < INTERRUPT_GAP);
            g.interrupted.push((me.who, now));
            g.queue.retain(|&(w, _)| w != me.who);
            let gid = g.id;
            return match turn.filter(|t| now < t.ends.plus(BEAT)) {
                Some(t) => {
                    push_bounded(&mut self.interruptions, Interruption { by: me.who, over: t.speaker, group: gid, at: now }, LOG_MAX);
                    self.tally.interrupted += 1;
                    Permit::Interrupt
                }
                None => {
                    self.tally.allowed += 1;
                    Permit::Allow
                }
            };
        }
        let m = Self::member_mut(g, me.who, now);
        Self::refill(m, now);
        let credit = m.credit;
        let theirs = turn.is_some_and(|t| t.to == Some(me.who) && now < t.ends.plus(BEAT));
        let why = if overlap {
            Some(Why::Overlap)
        } else if turn.is_some_and(|t| now < t.ends.plus(BEAT)) && !theirs && !answer {
            Some(Why::TheirTurn)
        } else if value == Value::Low && !answer && g.last.is_some_and(|t| now.since(t.at) < QUIET) {
            Some(Why::Quiet)
        } else if credit == 0 && !answer && !theirs {
            Some(Why::NoCredit)
        } else if !answer && !theirs && value != Value::Low {
            // Served in order: the first still waiting that could speak goes first.
            let head = g.queue.iter().find(|&&(w, _)| g.members.iter().any(|m| m.who == w && m.credit > 0));
            head.filter(|&&(w, _)| w != me.who).map(|_| Why::Queue)
        } else {
            None
        };
        match why {
            None => {
                g.queue.retain(|&(w, _)| w != me.who);
                self.tally.allowed += 1;
                Permit::Allow
            }
            Some(why) => {
                // Small talk and the spent do not queue.
                if value != Value::Low && why != Why::NoCredit && !g.queue.iter().any(|&(w, _)| w == me.who) {
                    push_bounded(&mut g.queue, (me.who, now), QUEUE_MAX);
                }
                match why {
                    Why::Overlap => self.tally.overlap += 1,
                    Why::TheirTurn => self.tally.their_turn += 1,
                    Why::Quiet => self.tally.quiet += 1,
                    Why::NoCredit => self.tally.no_credit += 1,
                    Why::Queue => self.tally.queue += 1,
                }
                Permit::Defer(why)
            }
        }
    }

    /// When the line being said in `me`'s group ends, if it is still being said.
    pub fn busy_until(&self, me: &Stand, stands: &[Stand], now: GameTime) -> Option<GameTime> {
        let g = &self.groups[self.locate(me, stands)?];
        g.last.filter(|t| t.speaker != me.who && now < t.ends).map(|t| t.ends)
    }

    /// The group a line to nobody in particular is for: the group of the speaker, when it has
    /// two other members standing within hearing.
    pub fn target_group(&self, speaker: &Stand, stands: &[Stand]) -> Option<u32> {
        let g = &self.groups[self.locate(speaker, stands)?];
        let here = g.members.iter().filter(|m| m.who != speaker.who && stands.iter().any(|s| s.who == m.who && close(s, speaker))).count();
        (here >= 2).then_some(g.id)
    }

    /// A line was said: it takes the floor, spends the speaker's credit, earns the others', makes
    /// members of the speaker and the one spoken to, and records the roles of everyone who heard it.
    #[allow(clippy::too_many_arguments)]
    pub fn note_turn(&mut self, speech: u64, speaker: &Stand, to: Option<PersonId>, hearers: &[PersonId], stands: &[Stand], duration: u32, now: GameTime) -> Roles {
        let gi = match self.locate(speaker, stands) {
            Some(i) => i,
            None => {
                self.next += 1;
                if self.groups.len() >= GROUPS_MAX {
                    self.groups.remove(0);
                }
                self.groups.push(Group { id: self.next, place: speaker.place, members: Vec::new(), last: None, queue: Vec::new(), interrupted: Vec::new() });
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
        g.last = Some(Turn { speaker: speaker.who, to, at: now, ends: now.plus(u64::from(duration.max(1))) });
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
    pub fn arrived(&mut self, stands: &[Stand], now: GameTime) -> Vec<(PersonId, bool)> {
        let mut out = Vec::new();
        self.walking.retain(|&(who, to, until)| {
            let here = match (stands.iter().find(|s| s.who == who), stands.iter().find(|s| s.who == to)) {
                (Some(a), Some(b)) => close(a, b),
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

/// How much a candidate line is worth saying now, to the floor: a warning that presses breaks
/// it, small talk and lines that matter little wait for a quiet spell.
pub fn value_of(c: &Candidate) -> Value {
    let act = c.plan.as_ref().map(|p| p.utt.act);
    if matches!(act, Some(Act::Warn | Act::Exclaim)) && c.urgency >= URGENT {
        Value::Urgent
    } else if matches!(c.kind, CandKind::Greet | CandKind::Suggest) || i32::from(c.urgency) * i32::from(c.relevance) / 100 < LOW_BELOW {
        Value::Low
    } else {
        Value::Normal
    }
}

/// The urgency from which a warning or an outcry may break the floor.
const URGENT: u8 = 90;
/// A line whose urgency times relevance (in percent) is below this is small talk.
const LOW_BELOW: i32 = 25;
/// How long a resident who went to join a group keeps walking.
const WALK_FOR: u64 = 10 * GameTime::MINUTE;
/// How long a line heard stays a reason to join.
const OVERHEARD_FOR: u64 = 2 * GameTime::MINUTE;

impl Life {
    /// The people awake who have a body: townsfolk who are not asleep, and visitors.
    fn sounding(&self, sim: &Sim) -> Vec<Stand> {
        self.chat_stands(sim).into_iter().filter(|s| s.who.index() >= self.folk || !asleep(sim, s.who)).collect()
    }

    /// Whether the floor lets `who` say the candidate now (organic mode; a group of three or more).
    pub(crate) fn floor_allows(&mut self, who: PersonId, me: &Stand, c: &Candidate, cx: &Ctx) -> bool {
        let now = cx.sim.now();
        let stands = self.sounding(cx.sim);
        let near = stands.iter().filter(|s| s.who != who && close(s, me)).count();
        let answer = c.kind == CandKind::Answer;
        matches!(self.chat.floor_mut().permit(me, &stands, near, value_of(c), answer, now), Permit::Allow | Permit::Interrupt)
    }

    /// Once a look: residents who walked over have arrived, members whose part is over leave, and
    /// a resident who overheard a topic it cares about joins the ones who are talking of it.
    pub(crate) fn floor_look(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let stands = self.sounding(cx.sim);
        for (who, _) in self.chat.floor_mut().arrived(&stands, now) {
            if matches!(cx.sim.errand(who), Some(e) if matches!(e.goal, Goal::Person(_))) {
                cx.sim.end_errand(who);
            }
        }
        let folk = self.folk;
        let works = |w: PersonId| w.index() < folk && cx.sim.bodies()[w.index()].activity == Activity::Work;
        self.chat.floor_mut().review(&stands, now, &works);
        // What residents overheard since the last look, oldest first.
        let heard: Vec<(PersonId, PersonId, String)> = self
            .chat
            .heard_log()
            .iter()
            .rev()
            .take_while(|h| now.since(h.at) <= OVERHEARD_FOR)
            .filter(|h| h.listener.index() < folk && h.perceived_address != PerceivedAddress::ToMe && !h.perceived_surface.contains("..."))
            .filter_map(|h| match h.perceived_speaker {
                PerceivedSpeaker::Known(p) if p != h.listener => Some((h.listener, p, h.perceived_surface.clone())),
                _ => None,
            })
            .collect();
        for (who, from, text) in heard.into_iter().rev() {
            if asleep(cx.sim, who) || self.chat.floor().group_of(who).is_some() {
                continue;
            }
            let Some(topic) = self.cared_topic(who, from, &text, cx) else { continue };
            if self.chat.floor_mut().join(who, from, topic, now).is_none() {
                continue;
            }
            // Come over, when not at work or on the way elsewhere, and the speaker is a townsman to walk to.
            let (me, them) = (stands.iter().find(|s| s.who == who), stands.iter().find(|s| s.who == from));
            let far = matches!((me, them), (Some(a), Some(b)) if !close(a, b));
            let free = cx.sim.errand(who).is_none() && !matches!(cx.sim.bodies()[who.index()].activity, Activity::Work | Activity::Errand);
            if far && free && from.index() < folk {
                let until = now.plus(WALK_FOR);
                cx.sim.send(who, Goal::Person(from), until);
                self.chat.floor_mut().walks(who, from, until);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Pos;

    fn at(who: u32, x: i32) -> Stand {
        Stand { who: PersonId(who), place: Some(PlaceId(1)), tile: Pos::new(x, 0) }
    }

    fn t(s: u64) -> GameTime {
        GameTime(10_000 + s)
    }

    fn room() -> Vec<Stand> {
        vec![at(0, 0), at(1, 1), at(2, 2), at(3, 3)]
    }

    /// Person `w` says a line to `to`, heard by the others.
    fn say(f: &mut Floor, st: &[Stand], w: u32, to: Option<u32>, secs: u64, id: u64) -> Roles {
        let hearers: Vec<PersonId> = st.iter().filter(|s| s.who.0 != w).map(|s| s.who).collect();
        f.note_turn(id, &st[w as usize], to.map(PersonId), &hearers, st, 3, t(secs))
    }

    fn ask(f: &mut Floor, st: &[Stand], w: u32, value: Value, answer: bool, secs: u64) -> Permit {
        f.permit(&st[w as usize], st, st.len() - 1, value, answer, t(secs))
    }

    #[test]
    fn two_people_have_no_floor_and_a_group_of_three_does() {
        let mut f = Floor::default();
        let st = room();
        say(&mut f, &st, 0, Some(1), 0, 1);
        // Two: nobody waits.
        assert_eq!(f.permit(&st[2], &st[..2], 1, Value::Normal, false, t(1)), Permit::Allow);
        // Three or more: while it is being said and for a beat after, the floor is not theirs.
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 10), Permit::Defer(Why::TheirTurn));
        // The one addressed may answer once the line has ended, and not before.
        assert_eq!(ask(&mut f, &st, 1, Value::Normal, true, 1), Permit::Defer(Why::Overlap));
        assert_eq!(ask(&mut f, &st, 1, Value::Normal, true, 10), Permit::Allow);
        // After the beat the one who waited first may.
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 40), Permit::Allow);
    }

    #[test]
    fn waiting_is_served_in_order() {
        let mut f = Floor::default();
        let st = room();
        say(&mut f, &st, 0, None, 0, 1);
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
        assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 2), Permit::Defer(Why::Overlap));
        // The beat is over: the one who waited first goes first.
        assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 60), Permit::Defer(Why::Queue));
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Allow);
        say(&mut f, &st, 2, None, 60, 2);
        assert_eq!(ask(&mut f, &st, 3, Value::Normal, false, 100), Permit::Allow);
    }

    #[test]
    fn credit_is_bounded_and_comes_back_when_others_speak() {
        let mut f = Floor::default();
        let st = room();
        let mut said = 0;
        // One voice tries every two minutes for an hour; nobody else speaks.
        for k in 0..30u64 {
            if ask(&mut f, &st, 0, Value::Normal, false, k * 120) == Permit::Allow {
                say(&mut f, &st, 0, None, k * 120, k + 1);
                said += 1;
            }
        }
        // Three credits, and one back every twenty minutes.
        assert!(said <= u64::from(CREDIT_MAX) + 3, "{said}");
        assert!(said >= u64::from(CREDIT_MAX), "{said}");
        // Another voice speaks: the first has something again.
        say(&mut f, &st, 1, None, 3500, 80);
        assert_eq!(ask(&mut f, &st, 0, Value::Normal, false, 3600), Permit::Allow);
        say(&mut f, &st, 0, None, 3600, 90);
        let before = f.credit(PersonId(0)).unwrap();
        say(&mut f, &st, 1, None, 3700, 91);
        assert_eq!(f.credit(PersonId(0)), Some((before + 1).min(CREDIT_MAX)));
        assert!(f.credit(PersonId(0)).unwrap() <= CREDIT_MAX);
    }

    #[test]
    fn small_talk_waits_for_a_quiet_spell() {
        let mut f = Floor::default();
        let st = room();
        say(&mut f, &st, 0, Some(1), 0, 1);
        assert_eq!(ask(&mut f, &st, 2, Value::Low, false, 60), Permit::Defer(Why::Quiet));
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 60), Permit::Allow);
        assert_eq!(ask(&mut f, &st, 2, Value::Low, false, 400), Permit::Allow);
    }

    #[test]
    fn an_urgent_warning_breaks_the_floor_once_in_a_while() {
        let mut f = Floor::default();
        let st = room();
        say(&mut f, &st, 0, Some(1), 0, 1);
        assert_eq!(ask(&mut f, &st, 2, Value::Normal, false, 1), Permit::Defer(Why::Overlap));
        assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 1), Permit::Interrupt);
        assert_eq!(f.interruptions().len(), 1);
        assert_eq!((f.interruptions()[0].by, f.interruptions()[0].over), (PersonId(2), PersonId(0)));
        say(&mut f, &st, 2, None, 1, 2);
        // The same voice does not break in again at once.
        say(&mut f, &st, 0, Some(1), 100, 3);
        assert_eq!(ask(&mut f, &st, 2, Value::Urgent, false, 101), Permit::Defer(Why::Overlap));
        // A quiet floor needs no breaking.
        assert_eq!(ask(&mut f, &st, 3, Value::Urgent, false, 700), Permit::Allow);
    }

    #[test]
    fn roles_addressee_side_bystander() {
        let mut f = Floor::default();
        let st = vec![at(0, 0), at(1, 1), at(2, 2), at(3, 3)];
        // The first line makes 0 and 1 members.
        let r = say(&mut f, &st, 0, Some(1), 0, 1);
        assert_eq!(r.of(PersonId(1)), Some(Role::Addressee));
        assert_eq!((r.of(PersonId(2)), r.of(PersonId(3))), (Some(Role::Bystander), Some(Role::Bystander)));
        assert_eq!(r.of(PersonId(0)), None, "the speaker has no role in its own line");
        // 2 joins by being spoken to; 3 stays outside the talk.
        say(&mut f, &st, 1, Some(2), 60, 2);
        let r = say(&mut f, &st, 0, Some(1), 120, 3);
        assert_eq!(r.of(PersonId(1)), Some(Role::Addressee));
        assert_eq!(r.of(PersonId(2)), Some(Role::Side));
        assert_eq!(r.of(PersonId(3)), Some(Role::Bystander));
        assert_eq!(f.roles_of(3), Some(&r));
        // A line to nobody is for the group when it has others near.
        assert_eq!(f.target_group(&st[0], &st), f.group_of(PersonId(0)));
        assert!(f.target_group(&st[0], &st[..2]).is_none());
    }

    #[test]
    fn joining_records_its_reason() {
        let mut f = Floor::default();
        let st = room();
        say(&mut f, &st, 0, Some(1), 0, 1);
        assert!(f.join(PersonId(3), PersonId(0), Concept::Wheat, t(5)).is_some());
        let j = *f.joins().last().unwrap();
        assert_eq!((j.who, j.reason), (PersonId(3), JoinReason::Topic(Concept::Wheat)));
        assert!(f.members_of(PersonId(0)).contains(&PersonId(3)));
        // Not twice, and not into a group it is already in.
        assert!(f.join(PersonId(3), PersonId(0), Concept::Wheat, t(6)).is_none());
        // Where nobody has spoken there is nothing to join.
        assert!(f.join(PersonId(2), PersonId(9), Concept::Wheat, t(6)).is_none());
    }

    #[test]
    fn leaving_has_a_reason() {
        let mut f = Floor::default();
        let st = room();
        say(&mut f, &st, 0, Some(1), 0, 1);
        say(&mut f, &st, 1, Some(0), 40, 2);
        f.join(PersonId(2), PersonId(0), Concept::Wheat, t(41)).unwrap();
        say(&mut f, &st, 0, Some(1), 60, 3);
        let never = |_: PersonId| false;
        assert!(f.review(&st, t(100), &never).is_empty(), "all still near and recent");
        // Person 3 (never a member) is not reviewed. Person 2 has heard nothing that concerns it
        // for a quarter of an hour, the pair 0 and 1 keep talking: 2 leaves, the topic over.
        for k in 1..=3u64 {
            say(&mut f, &st, 0, Some(1), 60 + k * 400, 10 + k);
            say(&mut f, &st, 1, Some(0), 90 + k * 400, 20 + k);
        }
        let gone = f.review(&st, t(1300), &never);
        assert_eq!(gone.iter().map(|l| (l.who, l.reason)).collect::<Vec<_>>(), vec![(PersonId(2), LeaveReason::TopicOver)]);
        assert_eq!(f.leaves().last().unwrap().reason, LeaveReason::TopicOver);
        assert!(!f.members_of(PersonId(0)).contains(&PersonId(2)));
        // Work calls: 1 walks off to its work and is no longer beside the others.
        let mut away = st.clone();
        away[1].tile = Pos::new(40, 0);
        say(&mut f, &st, 0, Some(1), 1400, 30);
        let gone = f.review(&away, t(1500), &|w| w == PersonId(1));
        assert!(gone.iter().any(|l| l.who == PersonId(1) && l.reason == LeaveReason::WorkCalls), "{gone:?}");
        // And one who simply wanders off has walked.
        let mut f2 = Floor::default();
        say(&mut f2, &st, 0, Some(1), 0, 1);
        let mut away = st.clone();
        away[1].tile = Pos::new(40, 0);
        let gone = f2.review(&away, t(100), &never);
        assert!(gone.iter().any(|l| l.who == PersonId(1) && l.reason == LeaveReason::Walked), "{gone:?}");
    }

    #[test]
    fn walking_to_a_group_ends_on_arrival_or_when_time_runs_out() {
        let mut f = Floor::default();
        let mut st = room();
        st[3].tile = Pos::new(30, 0);
        f.walks(PersonId(3), PersonId(0), t(600));
        assert!(f.is_walking(PersonId(3)));
        assert!(f.arrived(&st, t(10)).is_empty());
        st[3].tile = Pos::new(2, 0);
        assert_eq!(f.arrived(&st, t(20)), vec![(PersonId(3), true)]);
        f.walks(PersonId(3), PersonId(0), t(30));
        st[3].tile = Pos::new(30, 0);
        assert_eq!(f.arrived(&st, t(40)), vec![(PersonId(3), false)]);
        assert!(!f.is_walking(PersonId(3)));
    }
}

#[cfg(test)]
mod life_tests {
    use super::*;
    use crate::admit::Intent;
    use crate::board::Board;
    use crate::living::{cook_of, Without};
    use crate::motive::Motive;
    use crate::organic::{SpeechMode, SpeechTarget};
    use crate::speech::{Utter, Volume};
    use kernel::Unit;
    use lingua::english::{Certainty, Register, SpeechPlan, Utterance};
    use overmind::{Persona, Society};
    use world::things::Kind as Thing;
    use world::{Params, PlaceKind, Sheet, Skill, Temperament};

    struct Fix {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
        inn: PlaceId,
        cook: PersonId,
    }

    impl Fix {
        fn new() -> Fix {
            let h = Unit::HALF;
            let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
            let world = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() });
            let board = Board::on_square(&world);
            let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
            let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
            let cook = cook_of(&world, &jobs, inn).expect("a cook");
            let mut sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona, sim.now());
            let mut life = Life::new(&sim, &mut soc);
            life.set_living(&sim);
            life.set_without(&[Without::Food]);
            life.set_speech_mode(SpeechMode::Organic);
            for _ in 0..(24 * 60) {
                if sim.bodies()[cook.index()].inside == Some(inn) && sim.bodies()[cook.index()].activity == Activity::Work {
                    break;
                }
                sim.advance(60);
            }
            assert_eq!(sim.bodies()[cook.index()].inside, Some(inn), "the cook reaches the inn");
            Fix { sim, soc, board, life, inn, cook }
        }

        fn run(&mut self, minutes: u32) {
            for _ in 0..minutes {
                self.sim.advance(60);
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                self.life.tick(&mut cx);
            }
        }

        fn stand(&self, who: PersonId) -> Stand {
            self.life.chat_stands(&self.sim).into_iter().find(|s| s.who == who).expect("a stand")
        }

        /// Visitors standing beside the cook, one tile apart.
        fn visitors(&mut self, n: u32) -> Vec<PersonId> {
            let at = self.stand(self.cook);
            let base = self.sim.world().people.len() as u32;
            let v: Vec<Stand> = (0..n).map(|i| Stand { who: PersonId(base + i), place: at.place, tile: world::Pos::new(at.tile.x + 1 + i as i32, at.tile.y) }).collect();
            self.life.set_visitors(v.clone(), 0);
            v.iter().map(|s| s.who).collect()
        }

        fn say(&mut self, who: PersonId, text: &str, to: Option<PersonId>) {
            let id = self.life.next_line_id();
            let from = self.stand(who);
            let u = Utter { id, speaker: who, from, text: text.into(), volume: Volume::Say, to };
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.say(u, &mut cx);
        }

        /// Whether the floor would let `who` say a line of this worth now.
        fn may(&mut self, who: PersonId, c: &Candidate) -> bool {
            let me = self.stand(who);
            let cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.floor_allows(who, &me, c, &cx)
        }
    }

    fn cand(kind: CandKind, act: Option<Act>, urgency: u8) -> Candidate {
        let plan = act.map(|act| SpeechPlan { utt: Utterance { act, content: None, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false });
        Candidate { id: 1, kind, target: SpeechTarget::Open, motive: Motive::Hunger, evidence: None, expected_cost: 5, urgency, relevance: 80, plan, claim: None, intent: Intent::Sincere, alt_of: None }
    }

    #[test]
    fn t38_one_audible_turn_per_group_with_fair_credit() {
        let mut f = Fix::new();
        let (cook, inn) = (f.cook, f.inn);
        // Three more residents come to the inn and stay there: four at the inn.
        let others: Vec<PersonId> = f.sim.world().people.iter().map(|p| p.id).filter(|&p| p != cook).take(3).collect();
        let until = f.sim.now().plus(8 * GameTime::HOUR);
        for &o in &others {
            f.sim.send(o, Goal::Place(inn), until);
        }
        for _ in 0..240 {
            if others.iter().all(|&o| f.sim.bodies()[o.index()].inside == Some(inn)) {
                break;
            }
            f.run(1);
        }
        assert!(others.iter().all(|&o| f.sim.bodies()[o.index()].inside == Some(inn)), "three more reach the inn");
        let four: Vec<PersonId> = std::iter::once(cook).chain(others.iter().copied()).collect();
        let stands: Vec<Stand> = four.iter().map(|&w| f.stand(w)).collect();
        assert!(stands.iter().all(|s| four.iter().all(|&o| close(s, &f.stand(o)))), "they stand within hearing of each other: {stands:?}");
        let start = f.life.chat().emissions().len();
        let talk = cand(CandKind::ExpressNeed, Some(Act::Assert), 60);
        // Two hours: every minute each of the three wants a word, in the same order every time.
        for _ in 0..120 {
            f.run(1);
            for (i, &w) in others.iter().enumerate() {
                if f.may(w, &talk) {
                    let to = others[(i + 1) % others.len()];
                    f.say(w, "The bread is good today.", Some(to));
                }
            }
        }
        let lines: Vec<_> = f.life.chat().emissions()[start..].iter().filter(|e| four.contains(&e.speaker)).cloned().collect();
        assert!(lines.len() >= 40, "{} lines", lines.len());
        // One audible turn at a time: no line starts while the one before it is being said.
        for w in lines.windows(2) {
            assert!(w[1].at >= w[0].at.plus(u64::from(w[0].duration)), "{:?} over {:?}", w[1], w[0]);
        }
        // For a beat after a line the floor is its addressee's, unless something broke it.
        let broke = f.life.chat().floor().interruptions().len();
        for w in lines.windows(2) {
            let own = w[1].at >= w[0].at.plus(u64::from(w[0].duration) + 30);
            assert!(own || w[0].target == SpeechTarget::Person(w[1].speaker) || broke > 0, "{:?} after {:?}", w[1], w[0]);
        }
        // Fair: nobody has more than its share, and everyone who wanted a word had one.
        let mut count = std::collections::BTreeMap::new();
        for e in &lines {
            *count.entry(e.speaker).or_insert(0usize) += 1;
        }
        let top = count.values().copied().max().unwrap_or(0);
        assert!(top * 100 <= lines.len() * 40, "{count:?} of {}", lines.len());
        assert!(others.iter().all(|o| count.get(o).copied().unwrap_or(0) >= 5), "{count:?}");
        assert!(f.life.chat().floor().tally().overlap + f.life.chat().floor().tally().queue > 0, "the floor held lines back");
    }

    #[test]
    fn t39_urgent_interruption_breaks_the_floor() {
        let mut f = Fix::new();
        let v = f.visitors(2);
        f.say(v[0], "Hello there.", Some(v[1]));
        let talk = cand(CandKind::ExpressNeed, Some(Act::Assert), 70);
        let warn = cand(CandKind::ExpressNeed, Some(Act::Warn), 95);
        // Another line is being said and the floor is the addressee's: an ordinary line waits.
        assert!(!f.may(f.cook, &talk));
        // A warning does not.
        assert!(f.may(f.cook, &warn));
        let broke = f.life.chat().floor().interruptions();
        assert_eq!(broke.len(), 1);
        assert_eq!((broke[0].by, broke[0].over), (f.cook, v[0]));
        // A warning that presses less is just a line; and the same voice cannot break in again at once.
        assert!(!f.may(f.cook, &cand(CandKind::ExpressNeed, Some(Act::Warn), 50)));
        assert!(!f.may(f.cook, &warn));
        assert_eq!(f.life.chat().floor().interruptions().len(), 1);
    }

    #[test]
    fn overhearing_a_cared_topic_makes_a_resident_join() {
        let mut f = Fix::new();
        let v = f.visitors(2);
        let cook = f.cook;
        // The cook has seen its shelves bare.
        let now = f.sim.now();
        for k in [Thing::Flour, Thing::Grain] {
            let key = crate::motive::place_key(k, f.inn);
            f.soc.minds.observe_state(cook, key, 0, now, now, know::state::Stability::Mutable);
        }
        // Small talk that does not concern it: it stays out.
        f.say(v[0], "Good day to you.", Some(v[1]));
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.floor_look(&mut cx);
        }
        assert!(f.life.chat().floor().joins().iter().all(|j| j.who != cook), "{:?}", f.life.chat().floor().joins());
        // A request for wheat, said to someone else, is a topic it cares about.
        f.say(v[0], "Can you bring me some wheat?", Some(v[1]));
        {
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            f.life.floor_look(&mut cx);
        }
        let joins: Vec<_> = f.life.chat().floor().joins().iter().filter(|j| j.who == cook).collect();
        assert_eq!(joins.len(), 1, "{:?}", f.life.chat().floor().joins());
        assert_eq!(joins[0].reason, JoinReason::Topic(Concept::Wheat));
        assert!(f.life.chat().floor().members_of(v[0]).contains(&cook));
        // And it is a side participant of what is said there next.
        f.say(v[1], "I will see.", Some(v[0]));
        let last = f.life.chat().emissions().last().unwrap().id.0;
        assert_eq!(f.life.chat().floor().roles_of(last).and_then(|r| r.of(cook)), Some(Role::Side));
    }
}
