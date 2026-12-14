//! The interpreter: checks every operation against hard limits, clamps what
//! breaks a limit, drops what is not allowed at all, and carries out the rest.
//!
//! The limits: a mind changes only itself, and speaks only as itself or hears
//! only for itself; a person may state only what they hold, their own feelings,
//! or what was just said aloud by them; no step is larger than its bound.
//! Goods and coins leave a holder only by that holder's own decision, or by
//! the exact bargain the other side put on the table.

use crate::op::{Bond, Op, Strand};
use crate::society::{Persona, Situation};
use crate::town::Town;
use kernel::{GameTime, PersonId, Unit};
use know::{Heard, Minds, Told};
use world::items::{Holdings, Kind};
use world::{Belief, Claim, Evidence, Tension};

/// The most operations one decision may carry; the rest are dropped.
pub const MAX_OPS: usize = 12;
const MAX_RELATE: i8 = 20;
const MAX_TENSE: i8 = 15;
const MAX_BELIEVE: i8 = 30;
const MAX_RUMOUR: i8 = 20;
/// The most health one wound takes.
const MAX_WOUND: u8 = 40;
/// The most items one taking finds on the land.
const MAX_TAKE: u16 = 4;

/// What `apply` may change.
pub struct Book<'a> {
    pub minds: &'a mut Minds,
    pub town: &'a mut Town,
    /// Everybody's tension, indexed by person, the player included.
    pub tension: &'a mut [Tension],
    /// What everybody holds, indexed by person.
    pub goods: &'a mut [Holdings],
    /// Everybody's health, 0 to 100.
    pub health: &'a mut [u8],
    /// Everybody's sheet and temperament; practice changes the sheet.
    pub people: &'a mut [Persona],
    /// The town's common store, which anyone may give to and nobody takes from here.
    pub common: &'a mut Holdings,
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
    /// The value the operation moved, before and after, where it moves a number: a bond in points,
    /// a tension strand, a confidence or a rumour in percent, coins, a count of items, health.
    pub change: Option<Change>,
    /// For a telling: what it changed in the listener.
    pub told: Option<Told>,
}

impl Done {
    /// True when the operation changed a mind, the town or tension.
    pub fn changed(&self) -> bool {
        !matches!(self.note, Note::Dropped) && !matches!(self.op, Op::Say { .. } | Op::End | Op::Practise { .. })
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
    // The payment for a bargain goes only after its goods changed hands.
    let mut handed = false;
    for (i, &op) in ops.iter().enumerate() {
        let unpaid = matches!(op, Op::Pay { from, to, n } if s.deal.is_some_and(|d| d.buyer == from && d.seller == to && d.coins == n)) && !handed;
        let before = gauge(&op, book);
        let mut told = None;
        let note = if i >= MAX_OPS || unpaid { Note::Dropped } else { carry(op, s, book, now, me, &real, &mut told) };
        let change = match (before, note) {
            (_, Note::Dropped) => None,
            (Some(before), _) => gauge(&op, book).map(|after| Change { before, after }),
            _ => None,
        };
        handed |= note == Note::Done && matches!(op, Op::Give { from, to, item, n } if s.deal.is_some_and(|d| d.seller == from && d.buyer == to && d.item == item && d.count == n));
        out.push(Done { op, note, change, told });
    }
    out
}

fn carry(op: Op, s: &Situation, book: &mut Book, now: GameTime, me: PersonId, real: &dyn Fn(PersonId) -> bool, told: &mut Option<Told>) -> Note {
    match op {
        Op::Say { .. } | Op::End => Note::Done,
        Op::Tell { from, to, claim } => {
            let ok = from != to && real(from) && real(to) && (from == me || to == me) && may_state(book.minds, s, from, &claim);
            if !ok {
                return Note::Dropped;
            }
            let t = book.minds.tell_reported(from, to, claim, now);
            *told = Some(t);
            Note::Heard(t.heard)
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
        Op::Give { from, to, item, n } => {
            let bargain = s.deal.is_some_and(|d| d.seller == from && d.buyer == to && d.item == item && d.count == n);
            if from == to || !real(from) || !real(to) || !(from == me || bargain) || !book.goods[from.index()].take(item, n) {
                return Note::Dropped;
            }
            book.goods[to.index()].add(item, n);
            Note::Done
        }
        Op::Pay { from, to, n } => {
            let bargain = s.deal.is_some_and(|d| d.buyer == from && d.seller == to && d.coins == n);
            if from == to || !real(from) || !real(to) || !(from == me || bargain) || book.goods[from.index()].coins < n {
                return Note::Dropped;
            }
            book.goods[from.index()].coins -= n;
            book.goods[to.index()].coins += n;
            Note::Done
        }
        Op::Wound { who, by } => {
            if who != me || !real(who) {
                return Note::Dropped;
            }
            let cut = by.min(MAX_WOUND);
            // A wound leaves the person standing: health never falls below one.
            let h = &mut book.health[who.index()];
            *h = h.saturating_sub(cut).max(1);
            noted(cut != by)
        }
        Op::Take { who, item, n } => {
            if who != me || !real(who) || n == 0 {
                return Note::Dropped;
            }
            let cut = n.min(MAX_TAKE);
            book.goods[who.index()].add(item, cut);
            noted(cut != n)
        }
        Op::Store { from, item, n } => {
            if from != me || !real(from) || n == 0 || !book.goods[from.index()].take(item, n) {
                return Note::Dropped;
            }
            book.common.add(item, n);
            Note::Done
        }
        Op::Use { who, item } if who == me && real(who) => use_item(book, who, item),
        Op::Use { .. } => Note::Dropped,
        Op::Practise { who, skill } => {
            if who != me || !real(who) {
                return Note::Dropped;
            }
            book.people[who.index()].sheet.practise(skill);
            Note::Done
        }
    }
}

/// Eats or drinks an item, or takes up or puts down a weapon or armour.
fn use_item(book: &mut Book, who: PersonId, item: world::items::Item) -> Note {
    let i = who.index();
    let held = &mut book.goods[i];
    if held.count(item) == 0 {
        return Note::Dropped;
    }
    match item.kind() {
        Kind::Weapon => held.wielded = if held.wielded == Some(item) { None } else { Some(item) },
        Kind::Armour => held.worn = if held.worn == Some(item) { None } else { Some(item) },
        Kind::Potion | Kind::Food => {
            held.take(item, 1);
            let e = item.effect();
            let calm = Unit::from_percent(e.calm);
            let t = &mut book.tension[i];
            *t = Tension { anxiety: t.anxiety.saturating_sub(calm), irritability: t.irritability.saturating_sub(calm), suspicion: t.suspicion.saturating_sub(calm) };
            book.health[i] = book.health[i].saturating_add(e.heal).min(100);
        }
        Kind::Goods => return Note::Dropped,
    }
    Note::Done
}

/// A number an operation moved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Change {
    pub before: i32,
    pub after: i32,
}

fn percent(u: Unit) -> i32 {
    u.0 as i32 * 100 / 65535
}

/// Reads the number an operation is about to move, if it moves one.
fn gauge(op: &Op, book: &Book) -> Option<i32> {
    let at = |p: PersonId| p.index() < book.tension.len();
    match *op {
        Op::Believe { who, claim, .. } => book.minds.holds(who, &claim).map(|b| percent(b.confidence)),
        Op::Relate { from, to, bond, .. } if at(from) && at(to) => {
            let r = book.minds.relation(from, to);
            Some(match bond {
                Bond::Familiarity => r.familiarity as i32,
                Bond::Liking => r.liking as i32,
                Bond::Trust => r.trust as i32,
            })
        }
        Op::Tense { who, strand, .. } if at(who) => {
            let t = book.tension[who.index()];
            Some(percent(match strand {
                Strand::Anxiety => t.anxiety,
                Strand::Irritability => t.irritability,
                Strand::Suspicion => t.suspicion,
            }))
        }
        Op::Rumour { claim, .. } => Some(book.town.strength(&claim) as i32),
        Op::Give { from, item, .. } | Op::Store { from, item, .. } if at(from) => Some(book.goods[from.index()].count(item) as i32),
        Op::Take { who, item, .. } if at(who) => Some(book.goods[who.index()].count(item) as i32),
        Op::Pay { from, .. } if at(from) => Some(book.goods[from.index()].coins as i32),
        Op::Wound { who, .. } | Op::Use { who, .. } if at(who) => Some(book.health[who.index()] as i32),
        _ => None,
    }
}
