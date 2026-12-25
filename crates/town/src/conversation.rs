use std::fmt;

use kernel::{chance, stream, GameTime, Hash64, PersonId, PlaceId, Unit};

use crate::{Cause, Ctx, Life, What};
use talk::{Act, Move, Tone};
use know::claim::Claim;
use overmind::{group_catch_claim, group_correction_claim, group_hear_claim};
use world::{About, Gist};

use crate::sight::{gap, Sight};

const TURN_SECONDS: u64 = 120;
const MAX_TURNS: usize = 12;
/// Patience at or above this keeps the whole turn limit; below it the limit shrinks in proportion.
const PATIENT: u32 = 60;
/// How many tiles away a line said in a circle is still heard, by its members and by who stands by.
const HEARD: u32 = 5;
/// Salt of the draws that decide whether someone is in the mood to talk.
const MOOD: u64 = 0x4d4f_4f44;

impl Life {
    /// With the affect model on, whether `who` is in the mood to start or join talk now:
    /// the chance is their willingness to talk doubled, so a person at rest always is and
    /// a frightened or sad one seldom is. Always true with it off.
    pub(crate) fn in_mood(&self, who: PersonId, cx: &Ctx, salt: u64) -> bool {
        if !self.affect || who.index() >= self.folk {
            return true;
        }
        let Some(w) = cx.soc.willing_to_talk(who, cx.sim.tension(who)) else { return true };
        let p = (u32::from(w) * 2).min(100) as u8;
        chance(self.seed, stream::AFFECT, who.0 as u64, MOOD, cx.sim.now().0 ^ salt, Unit::from_percent(p))
    }

    /// How many turns a talk may run: the full limit, or, with the affect model on, less when
    /// someone in it has run short of patience. (There is no interruption in this model, so
    /// `interrupt_threshold` has nothing to bound.)
    fn turn_limit(&self, index: usize, cx: &Ctx) -> usize {
        if !self.affect {
            return MAX_TURNS;
        }
        let least = self.conversations.active[index].circle.members().iter()
            .filter(|who| who.index() < self.folk)
            .filter_map(|&who| cx.soc.patience(who, cx.sim.tension(who)))
            .map(u32::from).min().unwrap_or(PATIENT);
        (MAX_TURNS * least.min(PATIENT) as usize / PATIENT as usize).clamp(2, MAX_TURNS)
    }
}

impl Life {
    pub fn group_ready(&self, id: u32, now: GameTime) -> bool {
        self.conversations.active.iter().any(|group|
            group.id == id && group.next_turn.0.saturating_sub(TURN_SECONDS) <= now.0
                && group.circle.turns().len() < MAX_TURNS
        )
    }

    pub fn group_pending(&self, id: u32) -> bool {
        self.conversations.active.iter().any(|group| group.id == id && group.pending.is_some())
    }

    pub(crate) fn begin_public_telling(
        &mut self, from: PersonId, to: PersonId, topic: &Claim, cause: Cause, cx: &mut Ctx,
    ) -> bool {
        if !self.conversations.enabled
            || self.speech_mode() == crate::organic::SpeechMode::Organic
            || self.keeps_for_own_claim(from, PersonId(u32::MAX), topic, cx)
            || !self.in_mood(from, cx, u64::from(to.0)) {
            return false;
        }
        let Some(place) = self.place_of(from, cx.sim) else { return false; };
        let inside = cx.sim.bodies()[from.index()].inside().is_some();
        let listeners: Vec<_> = (0..self.folk as u32).map(PersonId)
            .filter(|&who| who != from && who != to && cx.sim.close(from, who))
            .filter(|&who| !self.conversations.active.iter().any(|group| group.circle.members().contains(&who)))
            .filter(|&who| self.in_mood(who, cx, 1 << 32 | u64::from(from.0)))
            .take(3).collect();
        if listeners.is_empty() || !cx.sim.close(from, to) { return false; }
        let Some(id) = self.start_group(place, inside, from, to, cause.clone(), cx) else { return false; };
        for who in listeners { self.join_group(id, who, cause.clone()); }
        self.group_turn(id, Move::new(from, to, Act::Tell, Tone::Plain, Some(topic)), false, cx)
    }

    pub fn group_turn(&mut self, id: u32, speech: Move, private: bool, cx: &mut Ctx) -> bool {
        if self.speech_mode() == crate::organic::SpeechMode::Organic { return false; }
        let Some(index) = self.conversations.active.iter().position(|group| group.id == id) else {
            return false;
        };
        let Some(frame) = speech.claim() else { return false; };
        let group = &self.conversations.active[index];
        let now = cx.sim.now();
        if !self.group_ready(id, now) || !group.circle.admits(&speech)
            || !matches!(speech.act, Act::Tell | Act::Confirm)
            || (if speech.actor.index() < self.folk && speech.target.index() < self.folk {
                !cx.sim.close(speech.actor, speech.target)
            } else {
                !self.group_distance(cx, speech.actor, speech.target).is_some_and(|steps| steps <= 3)
            })
            || cx.soc.minds.held(speech.actor, frame).is_none() {
            return false;
        }
        let (place, anchor) = (group.place, group.last_mark);
        let members = group.circle.members().to_vec();
        let mut audience = members.clone();
        if !private {
            audience.extend((0..self.folk as u32).map(PersonId).filter(|who|
                !members.contains(who) && self.group_distance(cx, speech.actor, *who).is_some_and(|steps| steps <= HEARD)
            ));
            audience.sort_unstable();
        }
        let ordinal = (group.circle.turns().len() + 1) as u8;
        let may_change_topic = ordinal >= 2 && !group.changed_topic;
        if speech.actor.index() < self.folk && self.place_of(speech.actor, cx.sim) != Some(place) {
            return false;
        }
        let mark = self.note(Some(place), What::Group(GroupEvent::Turn {
            id, ordinal, speaker: speech.actor, target: speech.target, private,
        }), [Cause::Mark(anchor), Cause::Source(speech.actor, Box::new(frame.clone()))]);
        let account = cx.soc.minds.account_of_claim(speech.actor, frame);
        let mut next = None;
        for who in audience {
            if who == speech.actor { continue; }
            if private && who != speech.target {
                // Overhearing (packet OA): a member of the group who is not the addressee catches the telling
                // with loss and keeps it as overheard; nothing is told to them and nothing is noted as told.
                if self.organic().overhear && who.index() < self.folk && members.contains(&who) {
                    let salt = (u64::from(id) << 8) | u64::from(ordinal);
                    if let (Some(steps), Some(told)) = (self.group_distance(cx, speech.actor, who), cx.soc.minds.held(speech.actor, frame)) {
                        if let Some(caught) = group_catch_claim(cx.soc, frame, who, steps, now, self.seed, salt) {
                            if let Some(held) = crate::overhear::keep_claim(&mut self.chat.overheard, &told, &caught, who, speech.actor, now, salt) {
                                cx.soc.minds.hear_held(who, held, now);
                            }
                        }
                    }
                }
                continue;
            }
            let heard = if who == speech.target {
                frame.clone()
            } else {
                let Some(steps) = self.group_distance(cx, speech.actor, who) else { continue; };
                let Some(caught) = group_catch_claim(cx.soc, frame, who, steps, now, self.seed, (u64::from(id) << 8) | u64::from(ordinal)) else { continue; };
                caught
            };
            let candidate = !private && who.index() < self.folk && members.contains(&who);
            let correction = candidate.then(|| group_correction_claim(cx.soc, who, &heard, account)).flatten();
            let firsthand = candidate && correction.is_none() && match account {
                Some(id) => cx.soc.minds.held_account(who, &heard, id)
                    .is_some_and(|belief| belief.evidence >= world::Evidence::Witnessed),
                None => heard.gist().day().is_some() && matches!(heard.gist().place, world::Site::At(_))
                    && cx.soc.minds.has_seen_claim(who, &heard),
            };
            let Some(told) = group_hear_claim(cx.soc, speech.actor, who, frame, &heard, now) else { continue; };
            let hear = self.note(Some(place), What::Group(GroupEvent::Hear { id, ordinal, who }), [Cause::Mark(mark), Cause::None]);
            self.note(Some(place), What::GroupTold { id, from: speech.actor, to: who, claim: heard.clone(), told: told.clone(), private, primary: who == speech.target },
                [Cause::Mark(hear), Cause::Source(speech.actor, Box::new(frame.clone()))]);
            if told.new_belief { self.weigh(who, &heard, cx); }
            if candidate {
                let mut ranking = if correction.is_some() { 2 } else { 1 };
                let mut claim = correction.or_else(|| firsthand.then(|| heard.clone()));
                if claim.is_none() && may_change_topic {
                    claim = self.tellable(who, speech.actor, cx)
                        .filter(|other| topics_overlap(heard.gist(), other.gist()));
                    ranking = 0;
                }
                let already_told = |claim: &Claim| self.conversations.active[index].circle.turns()
                    .iter().any(|turn| turn.actor == who && turn.topic.as_ref() == Some(claim));
                if let Some(claim) = claim.filter(|claim| !already_told(claim)
                    && !self.keeps_for_own_claim(who, PersonId(u32::MAX), claim, cx)) {
                    if next.as_ref().is_none_or(|(priority, _)| *priority < ranking) {
                        next = Some((ranking, Move::new(
                            who, speech.actor, if ranking == 0 { Act::Tell } else { Act::Confirm },
                            Tone::Plain, Some(&claim),
                        )));
                    }
                }
            }
        }
        let group = &mut self.conversations.active[index];
        group.circle.note(speech);
        group.last_mark = mark;
        group.next_turn = now.plus(TURN_SECONDS);
        group.pending = next.map(|(_, speech)| speech);
        true
    }

    /// Lets those go from a circle who have left its place, or whom no other member sees and hears any more. The circle goes
    /// on while two remain.
    pub(crate) fn let_go(&mut self, id: u32, cx: &Ctx) {
        let Some(group) = self.conversations.active.iter().find(|group| group.id == id) else { return };
        let gone = |who: PersonId| {
            let Some(body) = cx.sim.bodies().get(who.index()) else { return false };
            body.inside().is_some() != group.inside || self.place_of(who, cx.sim) != Some(group.place)
        };
        let unheard = |who: PersonId| !group.circle.members().iter().any(|&other| other != who && self.hears(cx, other, who));
        let departed: Vec<_> = group.circle.members().iter().copied().filter(|&who| gone(who) || unheard(who)).collect();
        for who in departed {
            self.leave_group(id, who, Cause::None);
        }
    }

    pub(crate) fn tick_groups(&mut self, cx: &mut Ctx) -> bool {
        let now = cx.sim.now();
        let due: Vec<_> = self.conversations.active.iter()
            .filter(|group| group.next_turn <= now).map(|group| group.id).collect();
        let changed = !due.is_empty();
        for id in due {
            self.let_go(id, cx);
            let Some(index) = self.conversations.active.iter().position(|group| group.id == id) else { continue; };
            self.pass_word(index, cx);
            if self.conversations.active[index].circle.turns().len() >= self.turn_limit(index, cx) {
                self.end_group(index);
                continue;
            }
            if let Some(speech) = self.conversations.active[index].pending.take() {
                if speech.act == Act::Tell { self.conversations.active[index].changed_topic = true; }
                if self.group_turn(id, speech, false, cx) { continue; }
            }
            self.end_group(index);
        }
        changed
    }
}

fn topics_overlap(a: &Gist, b: &Gist) -> bool {
    a.verb != b.verb && [a.agent, a.patient].into_iter().any(|reference|
        matches!(reference, world::Who::Person(_)) && (reference == b.agent || reference == b.patient)
    )
}

/// The tiles between two residents who are together (`Sight::sees`): none for two whom a wall or a floor parts.
/// `stands` are those of everybody (`Life::chat_stands`).
fn npc_distance(cx: &Ctx, stands: &[crate::handle::Stand], a: PersonId, b: PersonId) -> Option<u32> {
    let (a, b) = (stands.get(a.index())?, stands.get(b.index())?);
    if !Sight::in_town(cx.sim, stands).sees(a, b) { return None; }
    if a.place.is_none() { return Some(a.tile().steps_to(b.tile())); }
    Some(gap(a, b) as u32)
}

impl Life {
    pub fn enable_group_conversations(&mut self) {
        self.conversations.enabled = true;
    }

    /// The adapter owns the player's position and room layout.
    pub fn set_group_player_earshot(&mut self, near: Vec<(PersonId, u32)>) {
        self.conversations.player_earshot = near;
    }

    pub fn group_player_present(&self) -> bool {
        let player = PersonId(self.folk as u32);
        self.conversations.active.iter().any(|group| group.circle.members().contains(&player))
    }

    fn group_distance(&self, cx: &Ctx, a: PersonId, b: PersonId) -> Option<u32> {
        match (a.index() == self.folk, b.index() == self.folk) {
            (false, false) => npc_distance(cx, &self.chat_stands(cx.sim), a, b),
            (true, false) => self.conversations.player_earshot.iter().find(|p| p.0 == b).map(|p| p.1),
            (false, true) => self.conversations.player_earshot.iter().find(|p| p.0 == a).map(|p| p.1),
            (true, true) => None,
        }
    }

    /// Whether two people are near enough, with nothing between them, to hear each other in a circle.
    pub(crate) fn hears(&self, cx: &Ctx, a: PersonId, b: PersonId) -> bool {
        self.group_distance(cx, a, b).is_some_and(|steps| steps <= HEARD)
    }

    /// Puts right the next line of a circle that somebody has left. A line meant for who is gone goes to another member by
    /// the speaker; when the speaker is gone, the first member with something to tell another has the word.
    fn pass_word(&mut self, index: usize, cx: &Ctx) {
        let group = &self.conversations.active[index];
        let Some(speech) = &group.pending else { return };
        let members = group.circle.members();
        let folk = |who: PersonId| who.index() < self.folk;
        let by = |a: PersonId, b: PersonId| a != b && if folk(a) && folk(b) { cx.sim.close(a, b) } else { self.hears(cx, a, b) };
        let next = if !members.contains(&speech.actor) {
            let pairs = members.iter().filter(|&&a| folk(a)).flat_map(|&a| members.iter().map(move |&b| (a, b)));
            pairs.filter(|&(a, b)| by(a, b)).find_map(|(a, b)| Some(Move::new(a, b, Act::Tell, Tone::Plain, Some(&self.tellable(a, b, cx)?))))
        } else if !members.contains(&speech.target) {
            members.iter().copied().find(|&who| by(speech.actor, who)).map(|target| Move { target, ..speech.clone() })
        } else {
            return;
        };
        self.conversations.active[index].pending = next;
    }

    /// The first circle at a place. A building may have one in each room: `group_with` finds the one somebody is by.
    pub fn group_at(&self, place: PlaceId, inside: bool) -> Option<(u32, &[PersonId])> {
        self.group_with(place, inside, |_| true)
    }

    /// The first circle at a place that has a member `by` accepts.
    pub fn group_with(&self, place: PlaceId, inside: bool, by: impl Fn(PersonId) -> bool) -> Option<(u32, &[PersonId])> {
        self.conversations.active.iter()
            .find(|group| group.place == place && group.inside == inside && group.circle.members().iter().any(|&who| by(who)))
            .map(|group| (group.id, group.circle.members()))
    }

    /// Starts a circle of two, unless they are in one or in the hearing of one: two rooms of a house may each have
    /// their own.
    pub(crate) fn start_group(
        &mut self, place: PlaceId, inside: bool, first: PersonId, second: PersonId, cause: Cause, cx: &Ctx,
    ) -> Option<u32> {
        if !self.conversations.enabled || self.speech_mode() == crate::organic::SpeechMode::Organic {
            return None;
        }
        if self.group_with(place, inside, |who| [first, second].into_iter().any(|p| self.hears(cx, p, who))).is_some() {
            return None;
        }
        let now = cx.sim.now();
        if self.conversations.active.iter().any(|group|
            group.circle.members().contains(&first) || group.circle.members().contains(&second)
        ) {
            return None;
        }
        let circle = talk::Circle::new(first, second)?;
        let id = self.conversations.next_id;
        self.conversations.next_id = id.checked_add(1)?;
        let last_mark = self.note(Some(place), What::Group(GroupEvent::Start { id, first, second }), [cause, Cause::None]);
        self.conversations.active.push(Conversation { id, place, inside, circle, last_mark, next_turn: now, pending: None, changed_topic: false });
        Some(id)
    }

    pub fn join_group(&mut self, id: u32, who: PersonId, cause: Cause) -> bool {
        if who.index() > self.folk || self.conversations.active.iter().any(|group| group.circle.members().contains(&who)) {
            return false;
        }
        let Some(group) = self.conversations.active.iter_mut().find(|group| group.id == id) else {
            return false;
        };
        if !group.circle.join(who) { return false; }
        let (place, anchor) = (group.place, group.last_mark);
        self.note(Some(place), What::Group(GroupEvent::Join { id, who }), [Cause::Mark(anchor), cause]);
        true
    }

    pub fn leave_group(&mut self, id: u32, who: PersonId, cause: Cause) -> bool {
        let Some(index) = self.conversations.active.iter().position(|group| group.id == id) else {
            return false;
        };
        let group = &mut self.conversations.active[index];
        if !group.circle.leave(who) { return false; }
        let (place, anchor) = (group.place, group.last_mark);
        let end = group.circle.members().len() < 2;
        self.note(Some(place), What::Group(GroupEvent::Leave { id, who }), [Cause::Mark(anchor), cause]);
        if who.index() == self.folk { self.conversations.player_earshot.clear(); }
        if end { self.end_group(index); }
        true
    }

    fn end_group(&mut self, index: usize) {
        let group = self.conversations.active.remove(index);
        if group.circle.members().contains(&PersonId(self.folk as u32)) {
            self.conversations.player_earshot.clear();
        }
        self.note(Some(group.place), What::Group(GroupEvent::End { id: group.id }), [Cause::Mark(group.last_mark), Cause::None]);
    }
}

#[derive(Clone)]
pub(crate) struct Conversation {
    pub id: u32,
    pub place: PlaceId,
    pub inside: bool,
    pub circle: talk::Circle,
    pub last_mark: u32,
    pub next_turn: GameTime,
    pub pending: Option<Move>,
    pub changed_topic: bool,
}

#[derive(Default)]
#[derive(Clone)]
pub(crate) struct Conversations {
    pub enabled: bool,
    pub next_id: u32,
    pub active: Vec<Conversation>,
    pub player_earshot: Vec<(PersonId, u32)>,
}

impl Conversations {
    pub(crate) fn hash_into(&self, hash: &mut Hash64) {
        hash.u8(1).u32(self.next_id).u32(self.active.len() as u32);
        hash.u32(self.player_earshot.len() as u32);
        for &(person, distance) in &self.player_earshot {
            hash.u32(person.0).u32(distance);
        }
        for conversation in &self.active {
            hash.u32(conversation.id)
                .u32(conversation.place.0)
                .u8(u8::from(conversation.inside))
                .u32(conversation.last_mark)
                .u64(conversation.next_turn.0)
                .u8(u8::from(conversation.changed_topic));
            conversation.circle.hash_into(hash);
            if let Some(speech) = &conversation.pending {
                hash.u8(1).u32(speech.actor.0).u32(speech.target.0)
                    .u8(speech.act as u8).u8(speech.tone as u8);
                hash.u8(u8::from(speech.topic.is_some()));
                if let Some(claim) = &speech.topic { claim.hash_into(hash); }
            } else {
                hash.u8(0);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupEvent {
    Start { id: u32, first: PersonId, second: PersonId },
    Join { id: u32, who: PersonId },
    Leave { id: u32, who: PersonId },
    Turn { id: u32, ordinal: u8, speaker: PersonId, target: PersonId, private: bool },
    Hear { id: u32, ordinal: u8, who: PersonId },
    End { id: u32 },
}

impl fmt::Display for GroupEvent {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Start { id, first, second } => write!(out, "GROUP_START {id} {} {}", first.0, second.0),
            Self::Join { id, who } => write!(out, "GROUP_JOIN {id} {}", who.0),
            Self::Leave { id, who } => write!(out, "GROUP_LEAVE {id} {}", who.0),
            Self::Turn { id, ordinal, speaker, target, private } => {
                let scope = if private { "private" } else { "public" };
                write!(out, "GROUP_TURN {id} {ordinal} {} {} {scope}", speaker.0, target.0)
            }
            Self::Hear { id, ordinal, who } => write!(out, "GROUP_HEAR {id} {ordinal} {}", who.0),
            Self::End { id } => write!(out, "GROUP_END {id}"),
        }
    }
}
