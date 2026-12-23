//! The interpreter: checks every operation against hard limits, clamps what
//! breaks a limit, drops what is not allowed at all, and carries out the rest.
//!
//! The limits: a mind changes only itself, and speaks only as itself or hears
//! only for itself; a person may state only what they hold, their own feelings,
//! or what was just said aloud by them; no step is larger than its bound.
//! Goods and coins leave a holder only by that holder's own decision, or by
//! the exact bargain the other side put on the table.

use crate::affect::{self, AffectStore, Social};
use crate::op::{Bond, Op, Strand};
use crate::society::{Persona, Situation};
use crate::trade::Deal;
use crate::town::Town;
use crate::wounds::{self, Wounds};
use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{Heard, Held, Minds, Told};
use talk::Act;
use world::items::{Holdings, Kind};
use world::things::MAX_TAKE;
use world::{About, Evidence, Namer, Tension};

/// The most operations one decision may carry; the rest are dropped.
pub const MAX_OPS: usize = 12;
const MAX_RELATE: i8 = 20;
const MAX_TENSE: i8 = 15;
const MAX_BELIEVE: i8 = 30;
const MAX_RUMOUR: i8 = 20;
/// The most health one wound takes.
const MAX_WOUND: u8 = 40;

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
    /// The places that are stores; a store into any other place is refused (as `world::things::check`: NotAStore).
    pub stores: &'a [PlaceId],
    /// Feelings and relation side fields, when the affect model is on.
    pub affect: Option<&'a mut AffectStore>,
    /// Everybody's wounds and scars, indexed by person.
    pub wounds: &'a mut [Wounds],
    /// The seed a wound is drawn from.
    pub seed: u64,
}

/// A social act done to `who`, felt by them and, at a quarter of the weight, by those in
/// earshot of it. Does nothing while the affect model is off.
fn feel(book: &mut Book, s: &Situation, who: PersonId, social: Social, by: Option<PersonId>, percent: u8) {
    if book.affect.is_none() {
        return;
    }
    let one = |book: &mut Book, p: PersonId, social: Social, percent: u8| {
        if p.index() >= book.tension.len() || p.index() >= book.people.len() {
            return;
        }
        let temper = book.people[p.index()].temperament;
        let a = affect::social_appraisal(social, by, Unit::from_percent(percent));
        if let Some(store) = book.affect.as_deref_mut() {
            store.feel(book.minds, &temper, p, &a, by, &mut book.tension[p.index()]);
        }
    };
    one(book, who, social, percent);
    let witness = if social == Social::Gift { Social::Praise } else { social };
    for &p in s.earshot.iter().filter(|p| **p != who && Some(**p) != by) {
        one(book, p, witness, percent / 4);
    }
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
#[derive(Clone, PartialEq, Eq, Debug)]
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
    pub fn spell(&self, n: &dyn Namer) -> String {
        let remark = match self.note {
            Note::Done => "",
            Note::Clamped => "  (clamped)",
            Note::Dropped => "  (dropped)",
            Note::Heard(Heard::New) => "  (new)",
            Note::Heard(Heard::Known) => "  (known)",
            Note::Heard(Heard::Doubted) => "  (doubted)",
            Note::Heard(Heard::Refuted { .. }) => "  (refuted)",
        };
        format!("{}{}", self.op.spell(n), remark)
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
    c.gist().involves(who)
}

/// A separate transfer conflicts when it can alter either deal purse or either
/// participant's count of the traded item.
fn conflicts_with_deal(op: &Op, deal: Deal) -> bool {
    match *op {
        Op::Pay { from, to, .. } => [from, to].iter().any(|p| *p == deal.buyer || *p == deal.seller),
        Op::Give { from, to, item, .. } if item == deal.item => [from, to].iter().any(|p| *p == deal.buyer || *p == deal.seller),
        Op::Store { from, item, .. } if item == deal.item => from == deal.seller || from == deal.buyer,
        Op::Take { who, item, .. } | Op::Use { who, item } if item == deal.item => who == deal.seller || who == deal.buyer,
        _ => false,
    }
}

/// True when `from` may state `claim`: they hold it, it is their own feeling,
/// or they just said it aloud (or as much of it as a listener caught).
fn may_state(minds: &Minds, s: &Situation, from: PersonId, claim: &Claim) -> bool {
    let own_feeling = claim.is_feeling() && claim.doer() == Some(from);
    let said = from == s.mv.actor && s.mv.topic.as_ref().is_some_and(|t| t == claim || minds.fits_claims(t, claim));
    minds.held(from, claim).is_some() || own_feeling || said
}

/// Carries out a decision made by `s.me` facing `s`. Returns every operation with how it fared, in order.
pub fn apply(ops: &[Op], s: &Situation, book: &mut Book, now: GameTime) -> Vec<Done> {
    let people = book.tension.len();
    if book.goods.len() != people || book.health.len() != people || book.people.len() != people || book.wounds.len() != people {
        return ops.iter().map(|op| Done {
            op: op.clone(),
            note: Note::Dropped,
            change: None,
            told: None,
        }).collect();
    }
    if let Some(store) = book.affect.as_deref_mut() {
        store.set_clock(now);
    }
    let real = |p: PersonId| p.index() < people;
    let me = s.me;
    let mut out = Vec::with_capacity(ops.len());
    let deal_transfer = s.deal.and_then(|deal| {
        let give = Op::Give { from: deal.seller, to: deal.buyer, item: deal.item, n: deal.count };
        let pay = Op::Pay { from: deal.buyer, to: deal.seller, n: deal.coins };
        let give_at = ops.iter().position(|op| *op == give)?;
        let pay_at = ops.iter().position(|op| *op == pay)?;
        // A bargain cannot share its stock or either purse with other transfers
        // in the same decision. This makes the preflight remain true until both
        // legs have run, and rejects duplicate or interleaved payments.
        let conflict = ops.iter().enumerate().any(|(i, op)| i != give_at && i != pay_at && conflicts_with_deal(op, deal));
        let valid = deal.seller != deal.buyer
            && deal.count != 0
            && deal.seller.index() < book.goods.len()
            && deal.buyer.index() < book.goods.len()
            && real(deal.seller)
            && real(deal.buyer)
            && (s.mv.actor == deal.seller || s.mv.actor == deal.buyer)
            && (s.mv.target == deal.seller || s.mv.target == deal.buyer)
            && s.mv.actor != s.mv.target
            && s.me == s.mv.target
            && ops.iter().filter(|op| **op == give).count() == 1
            && ops.iter().filter(|op| **op == pay).count() == 1
            && !conflict
            && give_at < pay_at
            && pay_at < MAX_OPS
            && book.goods[deal.seller.index()].count(deal.item) >= deal.count
            && u16::MAX - book.goods[deal.buyer.index()].count(deal.item) >= deal.count
            && book.goods[deal.buyer.index()].coins >= deal.coins
            && u32::MAX - book.goods[deal.seller.index()].coins >= deal.coins;
        valid.then_some((give_at, pay_at))
    });
    let has_deal = s.deal.is_some();
    // The payment for a bargain goes only after its goods changed hands.
    let mut handed = false;
    for (i, op) in ops.iter().enumerate() {
        let bargain_give = matches!(*op, Op::Give { from, to, item, n } if s.deal.is_some_and(|d| d.seller == from && d.buyer == to && d.item == item && d.count == n));
        let bargain_pay = matches!(*op, Op::Pay { from, to, n } if s.deal.is_some_and(|d| d.buyer == from && d.seller == to && d.coins == n));
        let invalid_bargain = has_deal && deal_transfer.is_none() && (bargain_give || bargain_pay || s.deal.is_some_and(|d| conflicts_with_deal(op, d)));
        let unpaid = bargain_pay && (!handed || deal_transfer.is_none());
        let before = gauge(op, book);
        let mut told = None;
        let mut applied_op = op.clone();
        let mut note = if i >= MAX_OPS || unpaid || invalid_bargain { Note::Dropped } else { carry(op, s, book, now, me, &real, &mut told) };
        if i < MAX_OPS && has_deal && deal_transfer.is_none() {
            if let Op::Say { act: Act::Accept, tone, topic } = op {
                applied_op = Op::Say { act: Act::Refuse, tone: *tone, topic: topic.clone() };
                note = Note::Done;
            }
        }
        let change = match (before, note) {
            (_, Note::Dropped) => None,
            (Some(before), _) => gauge(op, book).map(|after| Change { before, after }),
            _ => None,
        };
        handed |= note == Note::Done && bargain_give;
        out.push(Done { op: applied_op, note, change, told });
    }
    out
}

fn carry(op: &Op, s: &Situation, book: &mut Book, now: GameTime, me: PersonId, real: &dyn Fn(PersonId) -> bool, told: &mut Option<Told>) -> Note {
    match *op {
        Op::Say { .. } | Op::End => Note::Done,
        Op::Tell { from, to, .. } => {
            let Some(claim) = op.claim_ref() else { return Note::Dropped };
            let ok = from != to && real(from) && real(to) && (from == me || to == me) && may_state(book.minds, s, from, claim);
            if !ok {
                return Note::Dropped;
            }
            let t = book.minds.tell_held(from, to, claim, now);
            let heard = t.heard;
            *told = Some(t);
            Note::Heard(heard)
        }
        Op::Believe { who, by, .. } => {
            let Some(claim) = op.claim_ref() else { return Note::Dropped };
            let Some(old) = book.minds.held(who, claim).cloned().filter(|_| who == me) else {
                return Note::Dropped;
            };
            let (by, cut) = bound(by, MAX_BELIEVE);
            let lo = Unit::from_percent(5).0 as i32;
            let hi = Unit::from_percent(95).0 as i32;
            let step = Unit::from_percent(by.unsigned_abs()).0 as i32 * by.signum() as i32;
            let confidence = Unit((old.confidence.0 as i32 + step).clamp(lo, hi) as u16);
            book.minds.learn_held(who, Held { confidence, ..old });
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
        Op::Rumour { by, .. } => {
            let Some(claim) = op.claim_ref() else { return Note::Dropped };
            let (by, cut) = bound(by, MAX_RUMOUR);
            book.town.add_claim(claim, by);
            noted(cut)
        }
        Op::Remember { who, .. } => {
            let Some(claim) = op.claim_ref() else { return Note::Dropped };
            if who != me {
                return Note::Dropped;
            }
            let (evidence, confidence) = if party(who, claim) { (Evidence::Own, Unit::ONE) } else { (Evidence::Witnessed, Unit::from_percent(95)) };
            let belief = Held { claim: claim.clone(), confidence, evidence, teller: None, via: None, hops: 0, acquired: now, worn: 0 };
            book.minds.absorb_held(who, belief);
            Note::Done
        }
        Op::Give { from, to, item, n } => {
            let bargain = s.deal.is_some_and(|d| d.seller == from && d.buyer == to && d.item == item && d.count == n);
            // A give of nothing moves nothing, so it is not done (as `world::things::check`: TooFew).
            if n == 0 || from == to || !real(from) || !real(to) || !(from == me || bargain)
                || book.goods[to.index()].count(item).checked_add(n).is_none()
                || !book.goods[from.index()].take(item, n)
            {
                return Note::Dropped;
            }
            book.goods[to.index()].add(item, n);
            if !bargain {
                feel(book, s, to, Social::Gift, Some(from), 50);
            }
            Note::Done
        }
        Op::Pay { from, to, n } => {
            let bargain = s.deal.is_some_and(|d| d.buyer == from && d.seller == to && d.coins == n);
            if from == to || !real(from) || !real(to) || !(from == me || bargain) || book.goods[from.index()].coins < n {
                return Note::Dropped;
            }
            let Some(balance) = book.goods[to.index()].coins.checked_add(n) else {
                return Note::Dropped;
            };
            book.goods[from.index()].coins -= n;
            book.goods[to.index()].coins = balance;
            if !bargain && n > 0 {
                feel(book, s, to, Social::Gift, Some(from), 50);
            }
            Note::Done
        }
        Op::Wound { who, by } => {
            if who != me || !real(who) {
                return Note::Dropped;
            }
            let cut = by.min(MAX_WOUND);
            // A wound leaves the person standing: health never falls below one.
            let i = who.index();
            wounds::blow(&mut book.health[i], &mut book.wounds[i], who, cut, now, book.seed);
            // A wound is a loss, scaled by how deep it is; nobody is named as its author.
            feel(book, s, who, Social::Loss, None, (cut as u16 * 100 / MAX_WOUND as u16).clamp(10, 100) as u8);
            noted(cut != by)
        }
        Op::Take { who, item, n } => {
            if who != me || !real(who) || n == 0 {
                return Note::Dropped;
            }
            // A take above the limit is refused whole, not cut: what the ledger sees is what was asked
            // (as `world::things::check`: TooFew above `MAX_TAKE`).
            if n > MAX_TAKE {
                return Note::Dropped;
            }
            book.goods[who.index()].add(item, n);
            Note::Done
        }
        Op::Store { from, item, n, at } => {
            if from != me || !real(from) || n == 0 || !book.stores.contains(&at) || !book.goods[from.index()].take(item, n) {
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
            if item.kind() == Kind::Potion {
                book.wounds[i].dress();
            }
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
        Op::Believe { who, .. } => book.minds.held(who, op.claim_ref()?).map(|b| percent(b.confidence)),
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
        Op::Rumour { .. } => Some(book.town.strength_of(op.claim_ref()?) as i32),
        Op::Give { from, item, .. } | Op::Store { from, item, .. } if at(from) => Some(book.goods[from.index()].count(item) as i32),
        Op::Take { who, item, .. } if at(who) => Some(book.goods[who.index()].count(item) as i32),
        Op::Pay { from, .. } if at(from) => Some(book.goods[from.index()].coins as i32),
        Op::Wound { who, .. } | Op::Use { who, .. } if at(who) => Some(book.health[who.index()] as i32),
        _ => None,
    }
}
