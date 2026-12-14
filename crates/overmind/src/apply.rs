//! The interpreter: checks every operation against hard limits, clamps what
//! breaks a limit, drops what is not allowed at all, and carries out the rest.
//!
//! The limits: a mind changes only itself, and speaks only as itself or hears
//! only for itself; a person may state only what they hold, their own feelings,
//! or what was just said aloud by them; no step is larger than its bound.

use crate::op::{Bond, Op, Strand};
use crate::society::Situation;
use crate::town::Town;
use kernel::{GameTime, PersonId, Unit};
use know::{Heard, Minds};
use world::{Belief, Claim, Evidence, Tension};

/// The most operations one decision may carry; the rest are dropped.
pub const MAX_OPS: usize = 12;
const MAX_RELATE: i8 = 20;
const MAX_TENSE: i8 = 15;
const MAX_BELIEVE: i8 = 30;
const MAX_RUMOUR: i8 = 20;

/// What `apply` may change.
pub struct Book<'a> {
    pub minds: &'a mut Minds,
    pub town: &'a mut Town,
    /// Everybody's tension, indexed by person, the player included.
    pub tension: &'a mut [Tension],
}

/// How an operation fared.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    /// Carried out as given.
    Done,
    /// Carried out with its amount cut to the limit.
    Clamped,
    /// Not allowed; nothing changed.
    Dropped,
    /// A telling, and how the listener took it.
    Heard(Heard),
}

/// One operation as it was carried out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Done {
    pub op: Op,
    pub note: Note,
}

impl Done {
    /// True when the operation changed a mind, the town or tension.
    pub fn changed(&self) -> bool {
        !matches!(self.note, Note::Dropped) && !matches!(self.op, Op::Say { .. } | Op::End)
    }

    /// The spelling with a remark when the interpreter stepped in.
    pub fn spell(&self, name: &dyn Fn(PersonId) -> String) -> String {
        let remark = match self.note {
            Note::Done => "",
            Note::Clamped => "  (clamped)",
            Note::Dropped => "  (dropped)",
            Note::Heard(Heard::New) => "  (new)",
            Note::Heard(Heard::Known) => "  (known)",
            Note::Heard(Heard::Doubted) => "  (doubted)",
            Note::Heard(Heard::Refuted { .. }) => "  (refuted)",
        };
        format!("{}{}", self.op.spell(name), remark)
    }
}

/// Cuts `by` to `max` either way; says whether it had to.
fn bound(by: i8, max: i8) -> (i8, bool) {
    let cut = by.clamp(-max, max);
    (cut, cut != by)
}

fn noted(clamped: bool) -> Note {
    if clamped {
        Note::Clamped
    } else {
        Note::Done
    }
}

fn part(t: &mut Tension, s: Strand) -> &mut Unit {
    match s {
        Strand::Anxiety => &mut t.anxiety,
        Strand::Irritability => &mut t.irritability,
        Strand::Suspicion => &mut t.suspicion,
    }
}

/// True when `who` is the doer, the one done to, or the one who feels.
fn party(who: PersonId, c: &Claim) -> bool {
    match *c {
        Claim::Did { who: w, to, .. } => w == who || to == Some(who),
        Claim::Feels { who: w, toward, .. } => w == who || toward == who,
        Claim::Owes { who: w, to } => w == who || to == who,
        Claim::Happened { .. } => false,
    }
}

/// True when `from` may state `claim`: they hold it, it is their own feeling, or they just said it aloud.
fn may_state(minds: &Minds, s: &Situation, from: PersonId, claim: &Claim) -> bool {
    let own_feeling = matches!(*claim, Claim::Feels { who, .. } if who == from);
    let said = from == s.mv.actor && s.mv.topic == Some(*claim);
    minds.holds(from, claim).is_some() || own_feeling || said
}

/// Carries out a decision made by `s.me` facing `s`. Returns every operation with how it fared, in order.
pub fn apply(ops: &[Op], s: &Situation, book: &mut Book, now: GameTime) -> Vec<Done> {
    let people = book.tension.len();
    let real = |p: PersonId| p.index() < people;
    let me = s.me;
    let mut out = Vec::with_capacity(ops.len());
    for (i, &op) in ops.iter().enumerate() {
        let note = if i >= MAX_OPS { Note::Dropped } else { carry(op, s, book, now, me, &real) };
        out.push(Done { op, note });
    }
    out
}

fn carry(op: Op, s: &Situation, book: &mut Book, now: GameTime, me: PersonId, real: &dyn Fn(PersonId) -> bool) -> Note {
    match op {
        Op::Say { .. } | Op::End => Note::Done,
        Op::Tell { from, to, claim } => {
            let ok = from != to && real(from) && real(to) && (from == me || to == me) && may_state(book.minds, s, from, &claim);
            if !ok {
                return Note::Dropped;
            }
            Note::Heard(book.minds.tell(from, to, claim, now))
        }
        Op::Believe { who, claim, by } => {
            let Some(old) = book.minds.holds(who, &claim).copied().filter(|_| who == me) else {
                return Note::Dropped;
            };
            let (by, cut) = bound(by, MAX_BELIEVE);
            let lo = Unit::from_percent(5).0 as i32;
            let hi = Unit::from_percent(95).0 as i32;
            let step = Unit::from_percent(by.unsigned_abs()).0 as i32 * by.signum() as i32;
            let confidence = Unit((old.confidence.0 as i32 + step).clamp(lo, hi) as u16);
            book.minds.learn(who, Belief { confidence, ..old });
            noted(cut)
        }
        Op::Relate { from, to, bond, by } => {
            if from != me || to == me || !real(to) {
                return Note::Dropped;
            }
            let (by, cut) = bound(by, MAX_RELATE);
            let by = by as i16;
            match bond {
                Bond::Familiarity => book.minds.adjust(from, to, by, 0, 0),
                Bond::Liking => book.minds.adjust(from, to, 0, by, 0),
                Bond::Trust => book.minds.adjust(from, to, 0, 0, by),
            }
            noted(cut)
        }
        Op::Tense { who, strand, by } => {
            if who != me || !real(who) {
                return Note::Dropped;
            }
            let (by, cut) = bound(by, MAX_TENSE);
            let p = part(&mut book.tension[who.index()], strand);
            let step = Unit::from_percent(by.unsigned_abs());
            *p = if by >= 0 { p.saturating_add(step) } else { p.saturating_sub(step) };
            noted(cut)
        }
        Op::Rumour { claim, by } => {
            let (by, cut) = bound(by, MAX_RUMOUR);
            book.town.add(claim, by);
            noted(cut)
        }
        Op::Remember { who, claim } => {
            if who != me {
                return Note::Dropped;
            }
            let (evidence, confidence) = if party(who, &claim) { (Evidence::Own, Unit::ONE) } else { (Evidence::Witnessed, Unit::from_percent(95)) };
            let belief = Belief { claim, confidence, evidence, teller: None, via: None, hops: 0, acquired: now };
            book.minds.learn(who, belief);
            Note::Done
        }
    }
}
