//! Turns (packet OC, docs/dialogs/organic.md; the switch `Organic.turns`).
//!
//! A talk is more than a line and its answer. A resident whose question to the player goes
//! unanswered prompts ("Well?") and then closes it ("Never mind."), by its patience. After its own
//! answer it may add a line when it holds more on the topic ("Oh, and I have 5 loaves."). It ends
//! a talk itself when work waits, the body wants food, the hour is late or a grudge says so, with
//! the reason ("I should get back to work."), and for a while it does not take the talk up again.
//! A topic cut off by another line is returned to once ("Anyway, about the bread, ..."). A resident
//! woken at night answers once, curtly ("Go away, I'm sleeping.").
//! One who is hungry, late or wanted at work says so once and still gives a visitor a few short answers before it goes
//! (`pressed.rs`).
//!
//! This module keeps what is owed and decides; `speech.rs` hooks it in at the places where lines
//! are heard and said and says the due lines in its tick, through the floor. The words are the
//! composer's (`Say`, worded by the tongue). The state is kept and hashed only while the switch
//! is on. No clock but the game's; chance only through `kernel::draw` with a salt of its own.
use kernel::{draw_below, stream, GameTime, Hash64, PersonId};
use lingua::response::Leaving;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::say::Arg;
use lingua::speech_plan::LanguageContext;
use lingua::mcl::{Ent, Message, Node, Role};
use world::Activity;

use crate::reply;
use crate::speech::Ground;

const SALT: u64 = 0x4F43_5455;
/// Waits are in game seconds: the prompt comes this long after the question at patience 0 (a person types
/// the answer in this time, which at the pace of an open talk is some twenty real seconds) ...
pub const PROMPT_MIN: u64 = 200;
/// ... and the closing this long after the prompt.
const CLOSE_MIN: u64 = 300;
/// The same between two residents, who answer at once.
const PROMPT_BETWEEN: u64 = 14;
const CLOSE_BETWEEN: u64 = 20;
/// A topic cut off is returned to this long after the line that cut it.
const RETURN_AFTER: u64 = 14;
/// An afterthought comes this long after the answer, at least, and at most this much later.
const AFTER_MIN: u64 = 4;
const AFTER_SPREAD: u64 = 5;
/// A woken resident answers a line this long after it, and not again within a night.
const WOKEN_AFTER: u64 = 3;
const WOKEN_GAP: u64 = 6 * GameTime::HOUR;
/// A resident who left a talk does not take it up for this long.
pub const WALKED_FOR: u64 = 5 * GameTime::MINUTE;
/// A run of replies is over when the pair has been quiet this long.
const RUN_GAP: u64 = 5 * GameTime::MINUTE;
/// The hunger from which a resident leaves to eat, and the hour from which it is late.
const HUNGRY: u8 = 70;
const LATE_FROM: u32 = 21;
/// Below this willingness a resident has had enough of the other.
const GRUDGE: u8 = 20;
const ITEMS_MAX: usize = 32;

/// What is owed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// "Well?"
    Prompt,
    /// "Never mind."
    Close,
    /// "Oh, and I have 5 loaves."
    After,
    /// "Anyway, about the bread, ..."
    Return,
    /// "I should get back to work."
    Leave(Leaving),
    /// The farewell of one who said it must go and stayed for a few lines (`pressed.rs`): then it goes.
    Farewell(Leaving),
    /// "Go away, I'm sleeping."
    Woken,
    /// One acknowledgement to a fresh invitation while walking away.
    Decline,
    /// Courtesy as the two people part, without reopening the talk.
    Parting { thanks: bool },
    /// "You said you would kill the boar.": the other owes this duty (its id, `norms.rs`) and it has stood over a day.
    Remind(u32),
    /// "Did you kill the boar?": the other agreed to this request (its id) that the resident posted.
    Check(u32),
    /// "Which product?": two goods wait for a bare count and the line named none (`QuantityBinding::Tie`).
    Which,
    /// The resident said yes to a deed the game could not do: "Sorry, that did not work." (`Undone`).
    Undone(Undone),
}

/// A deed the resident agreed to in talk and the game then refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Undone {
    /// The cut of meat held out was not moved.
    Meat,
    /// The terms of a request (taken up or accepted) were not written.
    Terms,
}

/// What the resident says when a deed it agreed to did not happen (the receipt is `Rejected`).
pub fn undone_text(what: Undone) -> &'static str {
    match what {
        Undone::Meat => "Sorry, I could not take the meat after all.",
        Undone::Terms => "Sorry, that did not work out: it is not settled.",
    }
}

/// One line a resident means to say, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub me: PersonId,
    pub to: PersonId,
    pub kind: Kind,
    pub due: GameTime,
    /// The line this one follows.
    pub because: u64,
    /// The resident's own question (prompt, closing, return) or the sentence it adds (afterthought).
    pub text: String,
    pub topic: Option<Concept>,
    /// The stock count to recheck before saying an afterthought.
    pub qty: Option<u32>,
    // The pair and source are the item's me, to and because. Floor delays change
    // due, never this boundary. A question and its prompt share one deadline.
    expectation: Option<Expectation>,
    /// The roles this question still waits to have filled, oldest first. A line closes only the roles it answers;
    /// the item goes when none is left. Empty for lines that wait for nothing. `topic` mirrors the first one.
    pub open: Vec<OpenRole>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Expectation {
    AnswerUntil(GameTime),
    ReturnUntil(GameTime),
}

/// What an open role waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    /// Any answer about the topic.
    Answer,
    /// A count of the topic's good ("How many bags of flour?").
    Quantity,
    /// What the listener meant ("Which item do you mean?"): prompted and closed, never come back to.
    Meaning,
}

/// One thing the resident's question still waits for, with the good it is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRole {
    pub topic: Option<Concept>,
    pub slot: Slot,
    expectation: Expectation,
}

/// What a line heard from the one the resident asked is, for closing open roles.
#[derive(Clone, Copy, Debug)]
pub struct Heard {
    /// The line was clear; an unclear one closes nothing.
    pub understood: bool,
    /// The line asks something.
    pub asks: bool,
    /// The line is a bare yes or no (`Accept`, `Refuse`) with nothing of its own to name.
    pub replies: bool,
    /// The thing the line is about.
    pub topic: Option<Concept>,
}

impl Heard {
    /// Whether the line closes the role at `at` (0 is the oldest): the role's topic is the line's topic; a
    /// topicless role is closed by any statement; a bare yes or no closes the oldest only. A statement with no
    /// topic closes no role that has one.
    fn closes(&self, role: &OpenRole, at: usize) -> bool {
        self.understood
            && ((!self.asks && role.topic.is_none())
                || (self.topic.is_some() && role.topic == self.topic)
                || (self.replies && self.topic.is_none() && at == 0))
    }
}

/// What a bare count ("Five bags.") did to the open quantity roles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuantityBinding {
    /// No quantity role was open; nothing was bound.
    NoRole,
    /// The count is bound to the one open role for this good, which is closed. Nothing is bought here.
    Bound { topic: Option<Concept>, qty: u32, unit: Option<Concept> },
    /// Two or more goods are waiting for a count and the line names none: ask [`WHICH_PRODUCT`], bind nothing.
    Tie(Vec<Option<Concept>>),
}

/// What the resident says on a [`QuantityBinding::Tie`].
pub const WHICH_PRODUCT: &str = "Which product?";

impl Item {
    /// Puts the line and its deadline off by `by` game seconds.
    fn shift(&mut self, by: u64) {
        self.due = self.due.plus(by);
        let later = |e: Expectation| match e {
            Expectation::AnswerUntil(t) => Expectation::AnswerUntil(t.plus(by)),
            Expectation::ReturnUntil(t) => Expectation::ReturnUntil(t.plus(by)),
        };
        self.expectation = self.expectation.map(later);
        for r in &mut self.open {
            r.expectation = later(r.expectation);
        }
    }

    fn expired(&self, now: GameTime) -> bool {
        match self.expectation {
            Some(Expectation::AnswerUntil(end)) if self.kind == Kind::Close => now.since(end) >= RUN_GAP,
            Some(Expectation::AnswerUntil(end) | Expectation::ReturnUntil(end)) => now >= end,
            None => false,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Run {
    me: PersonId,
    to: PersonId,
    conv: u32,
    n: u32,
    last: GameTime,
}

#[derive(Clone, Copy, Debug)]
enum Parting {
    Done,
    CanDefer,
    CourtesyOnly,
    /// Turned away after an affront: no sale and no talk until it runs out or is forgiven.
    Shunned,
}

#[derive(Clone, Copy, Debug)]
struct Departure {
    me: PersonId,
    to: PersonId,
    until: GameTime,
    parting: Parting,
    /// The one refusal of this departure has been owed: later lines are not answered.
    declined: bool,
}

#[derive(Clone, Copy, Debug)]
struct SharedStock {
    me: PersonId,
    to: PersonId,
    concept: Concept,
    qty: u32,
    day: u64,
}

/// What the residents still owe in turns.
#[derive(Clone, Debug, Default)]
pub struct Turns {
    items: Vec<Item>,
    runs: Vec<Run>,
    walked: Vec<Departure>,
    /// Those who said they must go and still answer a few lines.
    pressed: Vec<Pressed>,
    /// Who was asked something by whom in the last line heard: a question that is open holds back the leave for food.
    asking: Vec<(PersonId, PersonId)>,
    /// Who was told of a wrong by whom, and on which day.
    wronged: Vec<(PersonId, PersonId, u64)>,
    woken: Vec<(PersonId, GameTime)>,
    shared_stock: Vec<SharedStock>,
    /// Residents who said a leave-taking and whose body has not been sent yet (drained the same tick).
    gone: Vec<(PersonId, Leaving)>,
    /// The pairs a duty or a request was spoken of on a day (one each a day), as (who, to, day); only with `norms`.
    needs: Vec<(PersonId, PersonId, u64)>,
    /// Counts bound to a closed quantity role, newest last (at most `BOUND_MAX`). Facts of what was said, not purchases.
    bound: Vec<BoundQuantity>,
}

/// A count a bare line ("Five bags.") gave to the open role of one good.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundQuantity {
    pub me: PersonId,
    pub to: PersonId,
    pub topic: Option<Concept>,
    pub qty: u32,
    pub unit: Option<Concept>,
}

const BOUND_MAX: usize = 8;

mod helpers;
#[allow(unused_imports)]
pub use helpers::*;

impl Turns {
    /// Nothing is owed or kept.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.runs.is_empty() && self.walked.is_empty() && self.pressed.is_empty() && self.wronged.is_empty() && self.woken.is_empty() && self.shared_stock.is_empty()
            && self.needs.is_empty() && self.bound.is_empty()
    }

    /// The counts bound to closed roles, oldest first.
    pub fn bound(&self) -> &[BoundQuantity] {
        &self.bound
    }

    /// `me` asks `to` which product a bare count is for (once while it is owed).
    pub fn ask_which(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64) {
        if self.items.iter().any(|i| i.me == me && i.to == to && i.kind == Kind::Which) {
            return;
        }
        self.push(Item { me, to, kind: Kind::Which, due: now.plus(WOKEN_AFTER), because, text: WHICH_PRODUCT.to_string(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    /// `me` agreed to a deed that the game then refused: it says so once, at the next tick (the line `because` it answered
    /// was already thanked for).
    pub fn undone(&mut self, me: PersonId, to: PersonId, because: u64, what: Undone) {
        if self.items.iter().any(|i| i.me == me && i.to == to && i.kind == Kind::Undone(what)) {
            return;
        }
        self.push(Item { me, to, kind: Kind::Undone(what), due: GameTime(0), because, text: undone_text(what).to_string(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    /// `me` is to remind `to` of a duty, or to ask about a request (`Kind::Remind`, `Kind::Check`): once for a pair and day,
    /// said as an afterthought to the reply. Gives whether it was planned.
    pub fn plan_need(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, kind: Kind) -> bool {
        let day = now.day();
        if self.needs.iter().any(|n| n.0 == me && n.1 == to && n.2 == day) {
            return false;
        }
        self.needs.push((me, to, day));
        self.push(Item { me, to, kind, due: now.plus(AFTER_MIN), because, text: String::new(), topic: None, qty: None, expectation: None, open: Vec::new() });
        true
    }

    /// The resident's own question to `to` was answered: its prompt, its closing and its return are not wanted any more.
    pub fn answered(&mut self, me: PersonId, to: PersonId) {
        self.items.retain(|i| !(i.me == me && i.to == to && i.expectation.is_some()));
    }

    /// What is owed, oldest first.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// Some line is due.
    pub fn due(&self, now: GameTime) -> bool {
        self.items.iter().any(|i| i.due <= now)
    }

    /// A reply to a line is owed (a woken resident's), so the lab and the game wait for it.
    pub fn owes(&self) -> bool {
        self.items.iter().any(|i| matches!(i.kind, Kind::Woken | Kind::Decline | Kind::Parting { .. }))
    }

    fn push(&mut self, i: Item) {
        self.items.push(i);
        if self.items.len() > ITEMS_MAX {
            self.items.remove(0);
        }
    }

    /// A line was said to a sleeping resident: it will answer, once, curtly.
    pub fn woke(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64) {
        if self.items.iter().any(|i| i.me == me && i.kind == Kind::Woken) {
            return;
        }
        self.push(Item { me, to, kind: Kind::Woken, due: now.plus(WOKEN_AFTER), because, text: String::new(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    /// Whether `me` has been woken in the night already.
    pub fn was_woken(&self, me: PersonId, now: GameTime) -> bool {
        self.woken.iter().any(|&(w, at)| w == me && now.since(at) < WOKEN_GAP)
    }

    /// `me` answered a woken line.
    pub fn note_woken(&mut self, me: PersonId, now: GameTime) {
        self.woken.retain(|&(w, at)| w != me && now.since(at) < WOKEN_GAP);
        self.woken.push((me, now));
    }

    /// Remembers the latest count clearly delivered to this listener today.
    pub fn note_stock(&mut self, me: PersonId, to: PersonId, concept: Concept, qty: u32, day: u64) {
        self.shared_stock.retain(|s| s.day == day && (s.me, s.to, s.concept) != (me, to, concept));
        self.shared_stock.push(SharedStock { me, to, concept, qty, day });
    }

    /// Whether this listener already knows the resident's current count today.
    pub fn shared_stock(&self, me: PersonId, to: PersonId, concept: Concept, qty: u32, day: u64) -> bool {
        self.shared_stock.iter().any(|s| (s.me, s.to, s.concept, s.qty, s.day) == (me, to, concept, qty, day))
    }

    /// Plans an unsaid stock count. Only delivery makes it shared.
    pub fn plan_stock(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, concept: Concept, qty: u32, rest: String, seed: u64, adds: u8) -> bool {
        if self.shared_stock(me, to, concept, qty, now.day()) {
            return false;
        }
        self.plan_after(Item { me, to, kind: Kind::After, due: now, because, text: rest, topic: Some(concept), qty: Some(qty), expectation: None, open: Vec::new() }, seed, adds)
    }

    fn plan_after(&mut self, mut after: Item, seed: u64, adds: u8) -> bool {
        let same_pair = |i: &Item| i.me == after.me && i.to == after.to && i.kind == Kind::After;
        if self.items.iter().any(|i| same_pair(i) && i.topic == after.topic && i.qty == after.qty) {
            return false;
        }
        let who = u64::from(after.me.0);
        if draw_below(seed, stream::TALK, who, SALT ^ after.because, 0, 100) >= u32::from(adds) {
            return false;
        }
        let wait = AFTER_MIN + u64::from(draw_below(seed, stream::TALK, who, SALT ^ 0x41 ^ after.because, 1, AFTER_SPREAD as u32));
        self.items.retain(|i| !same_pair(i));
        after.due = after.due.plus(wait);
        self.push(after);
        true
    }

    /// `me` replied to `to` in `conv`: how many replies in a row, with a quiet gap or another talk starting over.
    pub fn replied(&mut self, me: PersonId, to: PersonId, conv: u32, now: GameTime) -> u32 {
        self.runs.retain(|r| now.since(r.last) < RUN_GAP);
        match self.runs.iter_mut().find(|r| r.me == me && r.to == to) {
            Some(r) if r.conv == conv => {
                r.n += 1;
                r.last = now;
                r.n
            }
            Some(r) => {
                *r = Run { me, to, conv, n: 1, last: now };
                1
            }
            None => {
                self.runs.push(Run { me, to, conv, n: 1, last: now });
                1
            }
        }
    }

    /// Plans the ending of a talk by `me`.
    pub fn plan_leave(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, why: Leaving) {
        if self.items.iter().any(|i| i.me == me && matches!(i.kind, Kind::Leave(_))) {
            return;
        }
        // Hunger waits while a question of the one spoken to is open; a grudge, work and the hour do not.
        if why == Leaving::Hunger && self.asking.contains(&(me, to)) {
            return;
        }
        self.items.retain(|i| !(i.me == me && i.to == to && i.kind == Kind::After));
        self.push(Item { me, to, kind: Kind::Leave(why), due: now.plus(WOKEN_AFTER), because, text: String::new(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    pub fn run_length(&self, me: PersonId, to: PersonId, now: GameTime) -> u32 {
        self.runs.iter().find(|r| r.me == me && r.to == to && now.since(r.last) < RUN_GAP).map_or(0, |r| r.n)
    }

    /// `me` said a leave-taking for `why`: its body is to go to work or to food.
    pub fn note_gone(&mut self, me: PersonId, why: Leaving) {
        self.gone.push((me, why));
    }

    /// The residents to send on their way, once.
    pub fn take_gone(&mut self) -> Vec<(PersonId, Leaving)> {
        std::mem::take(&mut self.gone)
    }

    /// Cancel only the lines that belonged to this conversation. Waking is independent.
    pub fn end(&mut self, me: PersonId, to: PersonId) {
        self.items.retain(|i| (i.me, i.to) != (me, to) || i.kind == Kind::Woken);
        self.runs.retain(|r| (r.me, r.to) != (me, to));
        self.pressed.retain(|p| (p.me, p.to) != (me, to));
        self.asking.retain(|&pair| pair != (me, to));
        self.bound.retain(|b| (b.me, b.to) != (me, to));
    }

    /// `me` has left the talk with `to` and does not take it up until `until`.
    pub fn walk_on(&mut self, me: PersonId, to: PersonId, until: GameTime, why: Leaving) {
        self.walked.retain(|w| !(w.me == me && w.to == to));
        let parting = match why {
            // A talk ended for a grudge is a turning away: an apology ends it.
            Leaving::Grudge => Parting::Shunned,
            Leaving::Busy | Leaving::Work | Leaving::Bored => Parting::CanDefer,
            Leaving::Hunger | Leaving::Late => Parting::Done,
        };
        self.walked.push(Departure { me, to, until, parting, declined: false });
        self.end(me, to);
    }

    /// `me` turns away from `to` until `until`.
    pub fn shun(&mut self, me: PersonId, to: PersonId, until: GameTime) {
        self.walked.retain(|w| !(w.me == me && w.to == to));
        self.walked.push(Departure { me, to, until, parting: Parting::Shunned, declined: false });
        self.end(me, to);
    }

    /// Whether `me` has turned away from `to`.
    pub fn shuns(&self, me: PersonId, to: PersonId, now: GameTime) -> bool {
        self.walked.iter().any(|w| w.me == me && w.to == to && now < w.until && matches!(w.parting, Parting::Shunned))
    }

    /// An apology is taken: `me` turns back to `to`.
    pub fn forgive(&mut self, me: PersonId, to: PersonId) {
        self.walked.retain(|w| !(w.me == me && w.to == to && matches!(w.parting, Parting::Shunned)));
    }

    pub fn decline_once(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64) {
        self.acknowledge(me, to, now, because, Kind::Decline);
    }

    pub fn part_once(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, thanks: bool) {
        self.acknowledge(me, to, now, because, Kind::Parting { thanks });
    }

    /// The line owed to one said to a resident who walked off: one refusal for the departure (later lines are met with
    /// silence), and the courtesy of each thanks or farewell; never two for the same line.
    fn acknowledge(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, kind: Kind) {
        let Some(w) = self.walked.iter_mut().find(|w| w.me == me && w.to == to && now < w.until) else { return };
        if self.items.iter().any(|i| i.me == me && i.to == to && i.because == because && matches!(i.kind, Kind::Decline | Kind::Parting { .. })) {
            return;
        }
        if kind == Kind::Decline {
            if w.declined {
                return;
            }
            w.declined = true;
        }
        w.parting = match (w.parting, kind) {
            (Parting::Shunned, _) => Parting::Shunned,
            (Parting::CanDefer, Kind::Decline) => Parting::CourtesyOnly,
            (_, Kind::Parting { .. }) => Parting::Done,
            (state, _) => state,
        };
        self.push(Item { me, to, kind, due: now.plus(1), because, text: String::new(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    /// `to` has called `me` back: the departure is forgotten.
    pub fn call_back(&mut self, me: PersonId, to: PersonId) {
        self.walked.retain(|w| !(w.me == me && w.to == to));
    }

    /// Whether `me` has left the talk with `to` and is not answering yet.
    pub fn walking(&self, me: PersonId, to: PersonId, now: GameTime) -> bool {
        self.walked.iter().any(|w| w.me == me && w.to == to && now < w.until)
    }

    /// Forgets what has run out.
    pub fn tidy(&mut self, now: GameTime) {
        self.walked.retain(|w| now < w.until);
        // One whose farewell is no longer owed is not pressed any more.
        let items = &self.items;
        self.pressed.retain(|p| items.iter().any(|i| i.me == p.me && i.to == p.to && matches!(i.kind, Kind::Farewell(_))));
        self.wronged.retain(|w| w.2 == now.day());
        self.woken.retain(|w| now.since(w.1) < WOKEN_GAP);
        self.shared_stock.retain(|s| s.day == now.day());
        self.needs.retain(|n| n.2 == now.day());
    }

    /// Takes the lines whose time has come, in the order of their time.
    pub fn take_due(&mut self, now: GameTime) -> Vec<Item> {
        self.items.retain(|i| !i.expired(now));
        let (mut due, keep): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items).into_iter().partition(|i| i.due <= now);
        self.items = keep;
        due.sort_by_key(|i| (i.due, i.me.0, i.to.0));
        due
    }

    /// Puts a line back, due later (the floor is held by another).
    pub fn put_back(&mut self, mut i: Item, until: GameTime) {
        if i.expired(until) {
            return;
        }
        i.due = until;
        self.push(i);
    }
}

mod pressed;
pub use pressed::PRESSED_LINES;
use pressed::Pressed;

mod heard;
pub(crate) use heard::return_fits;
#[allow(unused_imports)]
use heard::*;

mod keep;
#[allow(unused_imports)]
use keep::*;


#[cfg(test)]
mod tests;
