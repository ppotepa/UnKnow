//! The state of one reply, and what follows from it (packet P26a). Pure: every function is a function of the present
//! phase, one event and the numbers given; nothing here reads the world, the clock or a mind, and nothing is written.
//!
//! A reply is said in parts, each a sentence of the plan. It is `Pending` until the first part is heard, `Speaking`
//! while parts go on, `Delivered` when all were heard, `CutShort` when something cut it after `said` whole parts, or
//! `Cancelled` when it is dropped before it is heard. Only the parts heard whole may set an anchor, an open quote, a
//! memory, a claim or a story row (`owed`): a part not said never does. What is left is not said from the old plan:
//! `rest` says for each part whether it is asked anew from the evidence (a price, a stock, a place), said again as it
//! stands, gone on from where it stopped (a story), or dropped.
//!
//! The coordinator wires it in `speech.rs`; the lines are in the report of P26a. The module has no clock: the caller
//! gives `now`. `Pending` here is the phase; `speech::Pending` is the queued reply and is only read.
#![allow(dead_code)]

use kernel::{GameTime, Hash64, PersonId};

/// What cut a reply short.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cut {
    /// The visitor spoke over it.
    Spoken,
    /// The visitor went away.
    Left,
    /// Something raised an alarm (an attack, a shout).
    Alarm,
    /// The resident was called away or took up something else.
    Busy,
}

/// Why a reply was dropped before it was heard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Why {
    /// The state it was made from changed (the price, the stock, the place).
    Changed,
    /// The listener left before it began.
    Left,
    /// A newer reply took its place.
    Superseded,
    /// The resident fell asleep.
    Asleep,
}

/// Where a reply stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase {
    /// Made and queued; no part heard yet.
    Pending,
    /// This many parts were heard whole and more are to come.
    Speaking { said: u8 },
    /// All parts were heard.
    Delivered,
    /// Cut after `said` whole parts (maybe none, when it was cut before the first was heard).
    CutShort { said: u8, by: Cut },
    Cancelled(Why),
}

/// What happens to a reply.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Event {
    /// One more part was heard whole.
    PartHeard,
    /// Something cut the reply.
    Cut(Cut),
    /// The reply is dropped before it is heard.
    Cancel(Why),
}

/// An event that makes no sense in a phase: the phase stays and the pair is returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Refused {
    pub phase: Phase,
    pub event: Event,
}

impl Phase {
    /// Whether nothing more can happen to the reply.
    pub(super) fn ended(self) -> bool {
        matches!(self, Phase::Delivered | Phase::CutShort { .. } | Phase::Cancelled(_))
    }

    /// The parts heard whole in this phase, of `parts` in all.
    pub(super) fn heard(self, parts: u8) -> u8 {
        match self {
            Phase::Pending | Phase::Cancelled(_) => 0,
            Phase::Speaking { said } | Phase::CutShort { said, .. } => said.min(parts),
            Phase::Delivered => parts,
        }
    }
}

/// The next phase of a reply of `parts` parts (at least one) after one event. An ended phase refuses every event; a
/// cancel is refused once the first part was heard, since a heard part cannot be unheard (`Cut` is the event for that).
pub(super) fn step(phase: Phase, event: Event, parts: u8) -> Result<Phase, Refused> {
    let refused = Refused { phase, event };
    let parts = parts.max(1);
    Ok(match (phase, event) {
        (Phase::Pending, Event::PartHeard) => if parts == 1 { Phase::Delivered } else { Phase::Speaking { said: 1 } },
        (Phase::Speaking { said }, Event::PartHeard) => {
            let said = said.saturating_add(1);
            if said >= parts { Phase::Delivered } else { Phase::Speaking { said } }
        }
        (Phase::Pending, Event::Cut(by)) => Phase::CutShort { said: 0, by },
        (Phase::Speaking { said }, Event::Cut(by)) => Phase::CutShort { said, by },
        (Phase::Pending, Event::Cancel(why)) => Phase::Cancelled(why),
        _ => return Err(refused),
    })
}

/// What kind of part a sentence of the plan is: what decides whether it may be said again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Part {
    /// A sentence whose truth does not move with the town: said again only while it is still true.
    Plain,
    /// A price: asked anew from the evidence, never said from the old plan.
    Price,
    /// A stock.
    Stock,
    /// A place.
    Place,
    /// A step of a story that has `told` steps told; it goes on from there.
    Story { told: u8 },
}

/// The parts heard whole, by index in the plan: the only parts that may set an anchor, open a quote, write a memory,
/// make a claim or a story row. A deed belongs to its part: the caller keeps the deed of part `i` only when `i` is here.
pub(super) fn owed(phase: Phase, parts: u8) -> Vec<usize> {
    (0..usize::from(phase.heard(parts))).collect()
}

/// What may be done with a part not heard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum How {
    /// Ask the evidence again (price, stock, place) and say what it gives now.
    Anew,
    /// Say it as it stands: it is still true.
    Again,
    /// Go on from the step it stopped at.
    From { told: u8 },
    /// Say nothing: it is not true now, or the reply was dropped.
    Drop,
}

/// One part left to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Left {
    pub index: usize,
    pub part: Part,
    pub how: How,
}

/// What is left of a reply after it ended, in the order of the plan. `still_true[i]` is whether a plain part `i` is
/// still true now (a missing entry is not true). A delivered reply has nothing left; a cancelled one keeps every part
/// as `Drop`, since nothing of it was heard and the new answer is made anew by the caller.
pub(super) fn rest(phase: Phase, parts: &[Part], still_true: &[bool]) -> Vec<Left> {
    let heard = usize::from(phase.heard(u8::try_from(parts.len()).unwrap_or(u8::MAX)));
    parts.iter().enumerate().skip(heard).map(|(index, &part)| {
        let how = match (phase, part) {
            (Phase::Cancelled(_) | Phase::Delivered, _) => How::Drop,
            (_, Part::Price | Part::Stock | Part::Place) => How::Anew,
            (_, Part::Story { told }) => How::From { told },
            (_, Part::Plain) if still_true.get(index).copied().unwrap_or(false) => How::Again,
            (_, Part::Plain) => How::Drop,
        };
        Left { index, part, how }
    }).filter(|l| !(phase == Phase::Delivered && l.how == How::Drop)).collect()
}

/// How many nested asides one interrupted reply allows before the old line is let go (the limit of `expect.rs`: a
/// resident answers what it was asked, once, and goes back).
const ASIDES: u8 = 1;
/// How long an interrupted reply can still be gone back to.
const WAITS: u64 = 5 * GameTime::MINUTE;

/// An interrupted reply that may be taken up again. Bound to one listener: it never crosses to another visitor.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Thread {
    pub listener: PersonId,
    /// What was left to say when it was interrupted.
    pub left: Vec<Left>,
    /// The asides answered since.
    pub asides: u8,
    /// "As I was saying" was said once already.
    pub resumed: bool,
    pub at: GameTime,
}

/// What the listener did, as far as the thread is concerned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Moved {
    /// A question or remark on the same subject.
    Same,
    /// The subject changed.
    Other,
    /// The visitor took its leave.
    Left,
}

/// What reaches the thread.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Resumption {
    /// This person spoke while the reply was incomplete.
    Interrupted { by: PersonId, moved: Moved },
    /// The aside was answered; the old line can be taken up.
    AsideAnswered { by: PersonId },
}

/// Why a thread is let go.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Dropped {
    /// A different visitor: never across two visitors.
    Visitor,
    /// The visitor left, or turned to another subject.
    Moved,
    /// Too long ago.
    Late,
    /// Nothing left that is still to be said.
    Nothing,
    /// "As I was saying" was said once already.
    Once,
}

/// What to do with the thread now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Resumed {
    /// Answer the interruption as one nested aside; the thread waits.
    Aside,
    /// Say the rest with "As I was saying": only these parts, and only once.
    AsISaid(Vec<Left>),
    Drop(Dropped),
}

/// The next move of a thread after an event, at `now`. Parts whose `how` is `Drop` are not counted as left.
pub(super) fn resume(thread: &Thread, event: Resumption, now: GameTime) -> Resumed {
    let by = match event {
        Resumption::Interrupted { by, .. } | Resumption::AsideAnswered { by } => by,
    };
    if by != thread.listener {
        return Resumed::Drop(Dropped::Visitor);
    }
    if now.since(thread.at) > WAITS {
        return Resumed::Drop(Dropped::Late);
    }
    let left: Vec<Left> = thread.left.iter().copied().filter(|l| l.how != How::Drop).collect();
    if left.is_empty() {
        return Resumed::Drop(Dropped::Nothing);
    }
    match event {
        Resumption::Interrupted { moved: Moved::Left | Moved::Other, .. } => Resumed::Drop(Dropped::Moved),
        Resumption::Interrupted { moved: Moved::Same, .. } if thread.asides < ASIDES => Resumed::Aside,
        Resumption::Interrupted { .. } => Resumed::Drop(Dropped::Once),
        Resumption::AsideAnswered { .. } if thread.resumed => Resumed::Drop(Dropped::Once),
        Resumption::AsideAnswered { .. } => Resumed::AsISaid(left),
    }
}

impl Thread {
    /// The thread after the move: an aside counted, or "As I was saying" marked as said.
    pub(super) fn after(&self, moved: &Resumed) -> Thread {
        let mut next = self.clone();
        match moved {
            Resumed::Aside => next.asides = next.asides.saturating_add(1),
            Resumed::AsISaid(_) => next.resumed = true,
            Resumed::Drop(_) => {}
        }
        next
    }
}

/// Why a resident called away ends the talk, as `presence.rs` says it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Called {
    Work,
    Hunger,
    Late,
    Rest,
    /// An errand it must keep.
    Errand,
}

/// What follows when a resident is called away in the middle of a talk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Busy {
    /// The reason it says in leaving, instead of silence.
    pub reason: Called,
    /// The reply, if it was still being said, is cut by this.
    pub cut: Cut,
    /// What it waited for (an answer, the goods) is dropped.
    pub drops_wait: bool,
}

/// A resident called away ends the talk with a reason; the reply under way is cut short by `Busy`, and what it waited for
/// is dropped. `None` when it is not called away.
pub(super) fn busy(called: Option<Called>) -> Option<Busy> {
    called.map(|reason| Busy { reason, cut: Cut::Busy, drops_wait: true })
}

// ---- the bytes of what is kept (tags from 0x6C) ----

impl Phase {
    pub(super) fn hash_into(self, h: &mut Hash64) {
        h.u8(0x6C);
        match self {
            Phase::Pending => { h.u8(0); }
            Phase::Speaking { said } => { h.u8(1).u8(said); }
            Phase::Delivered => { h.u8(2); }
            Phase::CutShort { said, by } => { h.u8(3).u8(said).u8(by as u8); }
            Phase::Cancelled(why) => { h.u8(4).u8(why as u8); }
        }
    }
}

impl Thread {
    pub(super) fn hash_into(&self, h: &mut Hash64) {
        h.u8(0x6D).u32(self.listener.0).u8(self.asides).u8(u8::from(self.resumed)).u64(self.at.0).u32(self.left.len() as u32);
        for l in &self.left {
            h.u32(l.index as u32);
            match l.part {
                Part::Plain => { h.u8(0); }
                Part::Price => { h.u8(1); }
                Part::Stock => { h.u8(2); }
                Part::Place => { h.u8(3); }
                Part::Story { told } => { h.u8(4).u8(told); }
            }
            h.u8(l.how as u8 + 0);
        }
    }
}
