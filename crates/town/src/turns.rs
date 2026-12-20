//! Turns (packet OC, docs/overmind.md#talk-and-answers; the switch `Organic.turns`).
//!
//! A talk is more than a line and its answer. A resident whose question to the player goes
//! unanswered prompts ("Well?") and then closes it ("Never mind."), by its patience. After its own
//! answer it may add a line when it holds more on the topic ("Oh, and I have 5 loaves."). It ends
//! a talk itself when work waits, the body wants food, the hour is late or a grudge says so, with
//! the reason ("I should get back to work."), and for a while it does not take the talk up again.
//! A topic cut off by another line is returned to once ("Anyway, about the bread, ..."). A resident
//! woken at night answers once, curtly ("Go away, I'm sleeping.").
//!
//! This module keeps what is owed and decides; `speech.rs` hooks it in at the places where lines
//! are heard and said and says the due lines in its tick, through the floor. The words are the
//! composer's (`lingua::english::lead`, `Say`). The state is kept and hashed only while the switch
//! is on. No clock but the game's; chance only through `kernel::draw` with a salt of its own.
use kernel::{draw_below, stream, GameTime, Hash64, PersonId};
use lingua::english::lead::{self, Leaving};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Concept, Engine, LanguageContext, LanguageEngine};
use lingua::mcl::{Ent, Message, Node, Role};
use world::Activity;

use crate::reply;
use crate::speech::Ground;

const SALT: u64 = 0x4F43_5455;
/// Waits are in game seconds: the prompt comes this long after the question at patience 0 and 100 ...
const PROMPT_MIN: u64 = 14;
/// ... and the closing this long after the prompt.
const CLOSE_MIN: u64 = 20;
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
}

#[derive(Clone, Copy, Debug)]
struct Departure {
    me: PersonId,
    to: PersonId,
    until: GameTime,
    parting: Parting,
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

/// What a line of the resident is about: the thing of its first reading.
pub fn topic_of(text: &str) -> Option<Concept> {
    let a = Engine.analyze(text, &LanguageContext::everything());
    match &a.readings.first()?.utt.content.as_ref()?.thing {
        Arg::Thing { concept, .. } => Some(*concept),
        _ => None,
    }
}

/// How long `me` waits for `to` to answer: seconds to the prompt, and from it to the closing. Patience
/// from `reply::patience_toward`; a hungry resident waits less.
pub fn waits(me: PersonId, to: PersonId, g: &Ground) -> (u64, u64) {
    let patience = reply::patience_toward(me, to, g).clamp(0, 100) as u64;
    let (mut prompt, mut close) = (PROMPT_MIN + patience / 5, CLOSE_MIN + patience / 2);
    if reply::Mood::of(me, g).hungry {
        prompt = prompt * 3 / 4;
        close = close * 3 / 4;
    }
    (prompt, close)
}

/// Why `me` ends the talk with `to` now, after `n` replies in a row, if it does.
pub fn leaving(me: PersonId, to: PersonId, g: &Ground, n: u32) -> Option<Leaving> {
    leaving_with_listening(me, to, g, n, None)
}

/// As [`leaving`], modulated by `me`'s dynamic `listening` level (`0..=100`) when active (`Organic.listening`).
pub fn leaving_with_listening(me: PersonId, to: PersonId, g: &Ground, n: u32, listening: Option<u8>) -> Option<Leaving> {
    let patience = reply::patience_toward(me, to, g).clamp(0, 100) as u32;
    let hungry = g.living.is_some_and(|l| l.hunger(me) >= HUNGRY);
    let hour = g.sim.now().hour();
    let busy = g.sim.bodies().get(me.index()).is_some_and(|b| b.activity == Activity::Work) || reply::pledged(me, g);
    let why = if n >= 2 && reply::willing_toward(me, to, g) < GRUDGE {
        Some(Leaving::Grudge)
    } else if n >= 2 && hungry {
        Some(Leaving::Hunger)
    } else if n >= 3 && (LATE_FROM..24).contains(&hour) {
        Some(Leaving::Late)
    } else if let Some(lvl) = listening {
        if lvl < 30 && n >= 3 {
            Some(if busy { Leaving::Busy } else { Leaving::Bored })
        } else if busy && n >= 3 + patience / 34 + u32::from(lvl) / 15 {
            Some(Leaving::Work)
        } else {
            None
        }
    } else if busy && n >= 3 + patience / 34 {
        Some(Leaving::Work)
    } else {
        None
    };
    // Work, busyness and boredom do not end a talk while terms of a request between the two stand open.
    why.filter(|w| !matches!(w, Leaving::Work | Leaving::Busy | Leaving::Bored) || !terms_open(me, to, g))
}

/// True when the two have terms of an open request between them that are agreed or countered, in either direction.
fn terms_open(me: PersonId, to: PersonId, g: &Ground) -> bool {
    use crate::report::Answer;
    g.requests.iter().any(|r| {
        r.open() && r.terms.iter().any(|t| matches!(t.answer, Answer::Agree | Answer::Counter) && ((t.taker == to && t.with == me) || (t.taker == me && t.with == to)))
    })
}

/// Where a resident who says it must go is to go: to its work for "I should get back to work.", to a
/// place with food for "I must get something to eat." (the inn if there is one, else home), home when late.
/// `None` for a grudge or boredom (the body stays where it is).
pub fn destination(world: &world::World, who: PersonId, why: Leaving) -> Option<kernel::PlaceId> {
    let p = world.people.get(who.index())?;
    match why {
        Leaving::Work | Leaving::Busy => Some(p.work),
        Leaving::Hunger => world.places.iter().find(|pl| pl.kind == world::PlaceKind::Tavern).map(|pl| pl.id).or(Some(p.home)),
        Leaving::Late => Some(p.home),
        Leaving::Grudge | Leaving::Bored => None,
    }
}

/// How long the errand of a resident who walks on lasts.
pub const ERRAND_FOR: u64 = 20 * GameTime::MINUTE;

/// The current stock held by the resident for a concept that names a kind of thing.
pub fn stock_count(me: PersonId, concept: Concept, g: &Ground) -> Option<u32> {
    g.living?;
    let kind = reply::kind_for(concept, me, g, true)?;
    Some(reply::own_things(g, me, kind).iter().map(|&(_, qty)| u32::from(qty)).sum())
}

/// What more `me` holds on the topic of the answer it just gave, if anything: the stock of the thing
/// whose price it named, as it holds it (`reply::own_things`, the stock the price was asked of), said as the composer words it.
pub fn more(me: PersonId, said: &lingua::english::Utterance, g: &Ground) -> Option<(Concept, u32, String)> {
    let c = said.content.as_ref()?;
    if said.act != Act::Assert || c.pred != Concept::Cost {
        return None;
    }
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let n = stock_count(me, concept, g)?;
    if n == 0 {
        return None;
    }
    let plan = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).qty(n).plan();
    let words = Engine.realize(&plan, &LanguageContext::everything()).text;
    Some((concept, n, lead::afterthought(&words)))
}

/// A plan for the lines that are no answer to anything: the text says it, the plan only names the act.
pub fn plan_of(kind: Kind) -> lingua::english::SpeechPlan {
    Say::bare(match kind {
        Kind::Prompt | Kind::Return => Act::AskIf,
        Kind::Close => Act::Exclaim,
        Kind::After => Act::Assert,
        Kind::Leave(_) => Act::Farewell,
        Kind::Woken | Kind::Decline => Act::Refuse,
        Kind::Parting { thanks: true } => Act::Accept,
        Kind::Parting { thanks: false } => Act::Farewell,
        Kind::Remind(_) => Act::Assert,
        Kind::Check(_) | Kind::Which => Act::AskIf,
        Kind::Undone(_) => Act::Refuse,
    })
    .plan()
}

/// The deed a message names, as `Say` words it of the one spoken to: "bring the bread", "pay me 5 coins".
fn deed_say(m: &Message, me: PersonId, act: Act) -> Option<Say> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let mut say = Say::new(act, lingua::concepts::from_mcl(*concept)?).agent(Np::Addressee);
    for (role, id) in roles {
        match (role, m.nodes.get(usize::from(id.0))?) {
            (Role::Recipient | Role::Patient | Role::Theme, Node::En(Ent::Person(p))) if *p == me.0 => say = say.patient(Np::Speaker),
            (Role::Patient | Role::Theme, Node::En(Ent::Desc { concept, .. })) => {
                if let Some(c) = lingua::concepts::from_mcl(*concept) {
                    say = say.thing(Np::The(c));
                }
            }
            (Role::Amount, Node::Nu { n, coins: true }) => say = say.coins(*n),
            _ => {}
        }
    }
    Some(say)
}

/// "You said that you would kill the boar.": a report of the other's own words (`Op::Says`, the act `Report`: the saying in the past, the future of the deed backshifted to "would"); what the resident reminds the other of, from the duty's content.
pub fn remind_text(d: &crate::norms::Duty, me: PersonId) -> Option<String> {
    let say = deed_say(&d.content, me, Act::Assert)?
        .verb_group(Some(lingua::mcl::Tense::Future), None, lingua::mcl::Modality::None)
        .said_by(Np::Addressee);
    Some(Engine.realize(&say.plan(), &LanguageContext::everything()).text)
}

/// "Did you kill the boar?": what the resident asks of one who agreed to its request.
pub fn check_text(r: &crate::request::Request, other: PersonId, me: PersonId) -> Option<String> {
    let say = deed_say(r.deed_by(other).message(), me, Act::AskIf)?
        .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None);
    Some(Engine.realize(&say.plan(), &LanguageContext::everything()).text)
}

/// What `me` has to say of what the other owes or agreed to, when it is time: a duty of the other to `me` that has stood
/// over a day first, else a request `me` posted that the other agreed to do. `None` when there is nothing.
pub fn need_of(me: PersonId, other: PersonId, duties: &crate::norms::Duties, g: &Ground, now: GameTime) -> Option<Kind> {
    if let Some(d) = duties.between(me, other).into_iter().find(|d| d.debtor == other && d.creditor == me && now.since(d.made) > GameTime::DAY) {
        return Some(Kind::Remind(d.id));
    }
    use crate::report::Answer;
    g.requests.iter()
        .find(|r| r.open() && r.author == me && r.terms.iter().any(|t| t.taker == other && t.answer == Answer::Agree))
        .map(|r| Kind::Check(r.id))
}

impl Turns {
    /// Nothing is owed or kept.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.runs.is_empty() && self.walked.is_empty() && self.woken.is_empty() && self.shared_stock.is_empty()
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

    /// A resident asked a question of someone who is not a resident: it will prompt and close it.
    pub fn asked(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, text: &str, topic: Option<Concept>, waits: (u64, u64)) {
        self.answered(me, to);
        let first = now.plus(waits.0);
        let end = first.plus(waits.1);
        let expectation = Expectation::AnswerUntil(end);
        let base = Item { me, to, kind: Kind::Prompt, due: first, because, text: text.to_string(), topic, qty: None,
            expectation: Some(expectation), open: vec![OpenRole { topic, slot: Slot::Answer, expectation }] };
        self.push(base.clone());
        self.push(Item { kind: Kind::Close, due: end, ..base });
    }

    /// As `asked`, for a question that waits for a count of `topic`'s good ("How many bags of flour?"). When the
    /// pair already has an open question, this one joins it as a second role (one text, one deadline) and the
    /// first is not dropped; the roles then compete for a bare count (`bind_quantity`).
    pub fn asked_quantity(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, text: &str, topic: Option<Concept>, waits: (u64, u64)) {
        let pair = |i: &Item| i.me == me && i.to == to && i.expectation.is_some();
        if !self.items.iter().any(pair) {
            self.asked(me, to, now, because, text, topic, waits);
            for i in self.items.iter_mut().filter(|i| pair(i)) {
                for r in &mut i.open {
                    r.slot = Slot::Quantity;
                }
            }
            return;
        }
        for i in self.items.iter_mut().filter(|i| pair(i)) {
            let Some(expectation) = i.expectation else { continue };
            if !i.open.iter().any(|r| r.topic == topic && r.slot == Slot::Quantity) {
                i.open.push(OpenRole { topic, slot: Slot::Quantity, expectation });
            }
        }
    }

    /// A bare count ("Five bags.") from `speaker`, which `named` good (if the line names one) it is for, and its `unit`.
    /// One open quantity role: the count is bound to it and the role closed (no purchase is made here). A named good
    /// picks its own role among several. Two or more goods open and none named: nothing is bound and the caller asks
    /// [`WHICH_PRODUCT`]. The order of the roles is the order of asking, so no hashing and no clock decide it.
    pub fn bind_quantity(&mut self, me: PersonId, speaker: PersonId, qty: u32, unit: Option<Concept>, named: Option<Concept>) -> QuantityBinding {
        let pair = |i: &Item| i.me == me && i.to == speaker && i.expectation.is_some();
        let mut goods: Vec<Option<Concept>> = Vec::new();
        for i in self.items.iter().filter(|i| pair(i)) {
            for r in i.open.iter().filter(|r| r.slot == Slot::Quantity) {
                if !goods.contains(&r.topic) {
                    goods.push(r.topic);
                }
            }
        }
        let topic = match (goods.as_slice(), named) {
            ([], _) => return QuantityBinding::NoRole,
            // a count that names another good than the one waiting is not its answer
            ([only], Some(n)) if only.is_some() && *only != Some(n) => return QuantityBinding::NoRole,
            ([only], _) => *only,
            (_, Some(n)) if goods.contains(&Some(n)) => Some(n),
            _ => return QuantityBinding::Tie(goods.clone()),
        };
        for i in self.items.iter_mut().filter(|i| pair(i)) {
            i.open.retain(|r| !(r.slot == Slot::Quantity && r.topic == topic));
            if let Some(first) = i.open.first() {
                i.topic = first.topic;
            }
        }
        self.items.retain(|i| !(pair(i) && i.open.is_empty()));
        self.bound.retain(|b| !(b.me == me && b.to == speaker && b.topic == topic));
        self.bound.push(BoundQuantity { me, to: speaker, topic, qty, unit });
        if self.bound.len() > BOUND_MAX {
            self.bound.remove(0);
        }
        QuantityBinding::Bound { topic, qty, unit }
    }

    /// The selected resident heard this player turn. Other pairs keep their questions.
    pub fn heard_by(&mut self, me: PersonId, speaker: PersonId, asks: bool, now: GameTime) {
        self.heard_on(me, speaker, asks, None, now);
    }

    /// As `heard_by`, with the thing the line is about: a question about the very thing just asked is the answer's
    /// kin and closes the expectation, so the topic is not returned to ("Anyway, about the bread, ...").
    pub fn heard_on(&mut self, me: PersonId, speaker: PersonId, asks: bool, topic: Option<Concept>, now: GameTime) {
        self.heard_on_with_understanding(me, speaker, true, asks, topic, now);
    }

    /// Like `heard_on`, but an unclear line cannot settle or retarget an open question.
    pub(crate) fn heard_on_with_understanding(
        &mut self, me: PersonId, speaker: PersonId, understood: bool, asks: bool, topic: Option<Concept>, now: GameTime,
    ) {
        self.heard_line(me, speaker, Heard { understood, asks, replies: false, topic }, now);
    }

    /// A line of `speaker` is heard by `me`: it closes only the open roles it answers (`Heard::closes`). A question
    /// left with a role still open goes on as before (prompt, closing, one return); one with none left is done.
    pub(crate) fn heard_line(&mut self, me: PersonId, speaker: PersonId, heard: Heard, now: GameTime) {
        let mut back = None;
        self.items.retain_mut(|i| {
            if i.to != speaker || i.me != me {
                return true;
            }
            let Some(expectation) = i.expectation else { return i.kind != Kind::After };
            if i.open.is_empty() {
                i.open.push(OpenRole { topic: i.topic, slot: Slot::Answer, expectation });
            }
            let before = i.open.len();
            let mut at = 0;
            i.open.retain(|r| {
                at += 1;
                !heard.closes(r, at - 1)
            });
            if i.open.is_empty() {
                return false;
            }
            if i.open.len() < before {
                i.topic = i.open[0].topic;
            }
            match expectation {
                // Further interruptions never extend the original return.
                Expectation::ReturnUntil(end) => now < end,
                Expectation::AnswerUntil(end) => {
                    // The closing survives a delivered prompt. Only it can schedule
                    // a return, and only while the original question is open.
                    if i.kind == Kind::Close && now < end {
                        let until = Expectation::ReturnUntil(now.plus(RUN_GAP));
                        let mut open = i.open.clone();
                        for r in &mut open {
                            r.expectation = until;
                        }
                        back = Some(Item { kind: Kind::Return, due: now.plus(RETURN_AFTER), expectation: Some(until), open, ..i.clone() });
                    }
                    false
                }
            }
        });
        if let Some(item) = back {
            self.push(item);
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
    pub fn plan_stock(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, concept: Concept, qty: u32, rest: String, seed: u64, gossip: u8) -> bool {
        if self.shared_stock(me, to, concept, qty, now.day()) {
            return false;
        }
        self.plan_after(Item { me, to, kind: Kind::After, due: now, because, text: rest, topic: Some(concept), qty: Some(qty), expectation: None, open: Vec::new() }, seed, gossip)
    }

    fn plan_after(&mut self, mut after: Item, seed: u64, gossip: u8) -> bool {
        let same_pair = |i: &Item| i.me == after.me && i.to == after.to && i.kind == Kind::After;
        if self.items.iter().any(|i| same_pair(i) && i.topic == after.topic && i.qty == after.qty) {
            return false;
        }
        let who = u64::from(after.me.0);
        if draw_below(seed, stream::TALK, who, SALT ^ after.because, 0, 100) >= u32::from(gossip) {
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
        self.bound.retain(|b| (b.me, b.to) != (me, to));
    }

    /// `me` has left the talk with `to` and does not take it up until `until`.
    pub fn walk_on(&mut self, me: PersonId, to: PersonId, until: GameTime, why: Leaving) {
        self.walked.retain(|w| !(w.me == me && w.to == to));
        let parting = if matches!(why, Leaving::Busy | Leaving::Work | Leaving::Bored) {
            Parting::CanDefer
        } else { Parting::Done };
        self.walked.push(Departure { me, to, until, parting });
        self.end(me, to);
    }

    pub fn decline_once(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64) {
        self.acknowledge(me, to, now, because, Kind::Decline);
    }

    pub fn part_once(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, thanks: bool) {
        self.acknowledge(me, to, now, because, Kind::Parting { thanks });
    }

    fn acknowledge(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, kind: Kind) {
        let Some(w) = self.walked.iter_mut().find(|w| w.me == me && w.to == to && now < w.until) else { return };
        w.parting = match (w.parting, kind) {
            (Parting::CanDefer, Kind::Decline) => Parting::CourtesyOnly,
            (Parting::CanDefer | Parting::CourtesyOnly, Kind::Parting { .. }) => Parting::Done,
            _ => return,
        };
        self.push(Item { me, to, kind, due: now.plus(1), because, text: String::new(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    /// Whether `me` has left the talk with `to` and is not answering yet.
    pub fn walking(&self, me: PersonId, to: PersonId, now: GameTime) -> bool {
        self.walked.iter().any(|w| w.me == me && w.to == to && now < w.until)
    }

    /// Forgets what has run out.
    pub fn tidy(&mut self, now: GameTime) {
        self.walked.retain(|w| now < w.until);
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

    /// Feeds what is kept into a hash, in order.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.is_empty() {
            return;
        }
        h.u8(0x4F).u64(self.items.len() as u64);
        for i in &self.items {
            h.u32(i.me.0).u32(i.to.0).bytes(format!("{:?}", i.kind).as_bytes()).u64(i.due.0).u64(i.because).bytes(i.text.as_bytes());
            if let Some(Expectation::AnswerUntil(end) | Expectation::ReturnUntil(end)) = i.expectation {
                // Kind distinguishes return from answer. Topic can settle either
                // even though a question carries no stock count.
                h.u8(0x45).u64(end.0);
                if let Some(topic) = i.topic {
                    h.u8(1).u32(topic as u32);
                } else {
                    h.u8(0);
                }
                // Only a set that is more than the one topic above changes the digest.
                if i.open.len() > 1 || i.open.iter().any(|r| r.slot == Slot::Quantity) {
                    h.u8(0x52).u64(i.open.len() as u64);
                    for r in &i.open {
                        h.u8(r.slot as u8);
                        if let Some(topic) = r.topic {
                            h.u8(1).u32(topic as u32);
                        } else {
                            h.u8(0);
                        }
                    }
                }
            }
            if let Some(qty) = i.qty {
                h.u8(0x51).u32(qty);
                if let Some(topic) = i.topic {
                    h.u32(topic as u32);
                }
            }
        }
        for r in &self.runs {
            h.u32(r.me.0).u32(r.to.0).u32(r.conv).u32(r.n).u64(r.last.0);
        }
        for w in &self.walked {
            h.u32(w.me.0).u32(w.to.0).u64(w.until.0).u8(w.parting as u8);
        }
        for w in &self.woken {
            h.u32(w.0 .0).u64(w.1 .0);
        }
        for s in &self.shared_stock {
            h.u8(0x53).u32(s.me.0).u32(s.to.0).u32(s.concept as u32).u32(s.qty).u64(s.day);
        }
        for n in &self.needs {
            h.u8(0x4E).u32(n.0 .0).u32(n.1 .0).u64(n.2);
        }
        for b in &self.bound {
            h.u8(0x42).u32(b.me.0).u32(b.to.0).u32(b.qty);
            h.u32(b.topic.map_or(u32::MAX, |c| c as u32)).u32(b.unit.map_or(u32::MAX, |c| c as u32));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: PersonId = PersonId(1);
    const YOU: PersonId = PersonId(9);

    fn t(s: u64) -> GameTime {
        GameTime(1000 + s)
    }

    #[test]
    fn a_busy_floor_cannot_resurrect_a_prompt_or_a_closed_topic() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Bread?", None, (20, 40));
        let prompt = x.take_due(t(20)).remove(0);
        x.put_back(prompt, t(60));
        assert_eq!(x.items().len(), 1);
        x.heard_by(ME, YOU, true, t(60));
        assert!(x.is_empty());

        x.asked(ME, YOU, t(0), 6, "Bread?", None, (20, 40));
        let due = x.take_due(t(60));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].kind, Kind::Close);
        x.put_back(due[0].clone(), t(60 + RUN_GAP));
        assert!(x.is_empty());
    }

    #[test]
    fn a_return_keeps_its_source_and_expires_or_settles_on_the_original_topic() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Bread?", Some(Concept::Bread), (20, 40));
        x.heard_on(ME, YOU, true, Some(Concept::Milk), t(1));
        assert_eq!(x.items()[0].because, 5);
        let mut delayed = x.clone();
        x.heard_on(ME, YOU, false, Some(Concept::Milk), t(2));
        x.heard_on(YOU, ME, true, Some(Concept::Bread), t(2));
        assert_eq!(x.items().len(), 1);
        x.heard_on(ME, YOU, true, Some(Concept::Bread), t(3));
        assert!(x.is_empty());
        delayed.heard_by(ME, YOU, true, t(8));
        assert!(delayed.take_due(t(1 + RUN_GAP)).is_empty());
    }

    #[test]
    fn replay_digest_detects_question_topic_and_original_deadline_after_deferral() {
        let digest = |topic, wait| {
            let mut x = Turns::default();
            x.asked(ME, YOU, t(0), 5, "Which?", topic, (20, wait));
            let close = x.take_due(t(80)).remove(0);
            x.put_back(close, t(100));
            let mut h = Hash64::new();
            x.hash_into(&mut h);
            h.finish()
        };
        let bread = digest(Some(Concept::Bread), 40);
        assert_eq!(bread, digest(Some(Concept::Bread), 40));
        assert_ne!(bread, digest(Some(Concept::Milk), 40));
        assert_ne!(bread, digest(Some(Concept::Bread), 41));
    }

    #[test]
    fn a_question_unanswered_is_prompted_then_closed_in_that_order() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "What do you need?", None, (20, 40));
        assert!(!x.due(t(19)) && x.due(t(20)));
        let first = x.take_due(t(20));
        assert_eq!(first.iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Prompt]);
        assert!(!x.due(t(59)) && x.due(t(60)));
        assert_eq!(x.take_due(t(60))[0].kind, Kind::Close);
        assert!(x.is_empty());
    }

    #[test]
    fn an_answer_settles_the_question_and_a_question_back_cuts_it_off_once() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
        x.heard_on(ME, YOU, false, Some(Concept::Bread), t(5));
        assert!(x.is_empty(), "answered");
        x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
        x.heard_by(ME, YOU, true, t(5));
        assert_eq!(x.items().len(), 1);
        assert_eq!(x.items()[0].kind, Kind::Return);
        assert_eq!(x.items()[0].due, t(5 + RETURN_AFTER));
        x.heard_by(ME, YOU, true, t(8));
        assert_eq!(x.items().len(), 1, "a topic is returned to once: the next line does not make another return");
        // Also when the prompt has been said already and only the closing is left.
        let mut y = Turns::default();
        y.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
        y.take_due(t(20));
        y.heard_by(ME, YOU, true, t(30));
        assert_eq!(y.items().iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Return]);
        let back = x.take_due(t(100));
        assert_eq!(back[0].text, "Do you want bread?");
        assert!(x.is_empty());
    }

    #[test]
    fn a_line_of_another_does_not_settle_what_is_owed_to_you() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Well?", None, (20, 40));
        x.heard_by(ME, PersonId(3), false, t(5));
        assert_eq!(x.items().len(), 2);
    }

    #[test]
    fn a_run_of_replies_counts_and_starts_over_after_a_quiet_gap_or_another_talk() {
        let mut x = Turns::default();
        assert_eq!([x.replied(ME, YOU, 1, t(0)), x.replied(ME, YOU, 1, t(10)), x.replied(ME, YOU, 1, t(20))], [1, 2, 3]);
        assert_eq!(x.replied(ME, YOU, 2, t(30)), 1, "another talk");
        assert_eq!(x.replied(ME, YOU, 2, t(30 + RUN_GAP + 1)), 1, "after a gap");
    }

    #[test]
    fn leaving_cancels_the_old_question_only_for_the_departing_pair() {
        let mut x = Turns::default();
        for who in [ME, PersonId(8)] {
            x.asked(who, YOU, t(0), 1, "Bread?", None, (10, 30));
            x.heard_by(who, YOU, true, t(1));
        }
        x.walk_on(ME, YOU, t(3), Leaving::Work);
        x.heard_by(ME, YOU, true, t(4));
        assert_eq!(x.items().len(), 1);
        assert_eq!((x.items()[0].me, x.items()[0].kind), (PersonId(8), Kind::Return));
    }

    #[test]
    fn a_resident_who_left_does_not_take_the_talk_up_for_a_while() {
        let mut x = Turns::default();
        x.walk_on(ME, YOU, t(WALKED_FOR), Leaving::Work);
        assert!(x.walking(ME, YOU, t(10)) && !x.walking(ME, YOU, t(WALKED_FOR)) && !x.walking(YOU, ME, t(10)));
        x.tidy(t(WALKED_FOR));
        assert!(x.is_empty());
    }

    #[test]
    fn only_a_soft_departure_allows_one_refusal_without_resetting_the_clock() {
        for why in [Leaving::Work, Leaving::Busy, Leaving::Bored, Leaving::Grudge, Leaving::Late, Leaving::Hunger] {
            let mut turns = Turns::default();
            turns.walk_on(ME, YOU, t(60), why);
            turns.decline_once(ME, PersonId(8), t(1), 1);
            turns.decline_once(ME, YOU, t(10), 2);
            turns.decline_once(ME, YOU, t(11), 3);
            let due = turns.take_due(t(12));
            if matches!(why, Leaving::Work | Leaving::Busy | Leaving::Bored) {
                assert_eq!(due.len(), 1);
                assert_eq!((due[0].kind, due[0].because), (Kind::Decline, 2));
            } else {
                assert!(due.is_empty());
            }
            assert!(turns.walking(ME, YOU, t(59)));
            assert!(!turns.walking(ME, YOU, t(60)));
        }
    }

    #[test]
    fn a_farewell_is_final_even_before_a_late_invitation() {
        let mut turns = Turns::default();
        turns.walk_on(ME, YOU, t(60), Leaving::Work);
        turns.part_once(ME, YOU, t(1), 1, false);
        turns.decline_once(ME, YOU, t(2), 2);
        let due = turns.take_due(t(3));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].kind, Kind::Parting { thanks: false });
        assert!(!turns.walking(ME, YOU, t(60)));
    }

    #[test]
    fn one_courtesy_can_follow_a_deferral_but_never_restart_the_conversation() {
        let mut turns = Turns::default();
        turns.walk_on(ME, YOU, t(60), Leaving::Busy);
        turns.decline_once(ME, YOU, t(1), 1);
        assert_eq!(turns.take_due(t(3))[0].kind, Kind::Decline);
        turns.decline_once(ME, YOU, t(4), 2);
        turns.part_once(ME, YOU, t(5), 3, true);
        turns.part_once(ME, YOU, t(6), 4, false);
        let due = turns.take_due(t(10));
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].kind, Kind::Parting { thanks: true });
        assert!(!turns.walking(ME, YOU, t(60)));
    }

    #[test]
    fn a_woken_resident_answers_once_a_night() {
        let mut x = Turns::default();
        x.woke(ME, YOU, t(0), 7);
        x.woke(ME, YOU, t(1), 8);
        assert_eq!(x.items().len(), 1);
        assert!(x.owes());
        let i = x.take_due(t(WOKEN_AFTER)).remove(0);
        assert_eq!((i.kind, i.because), (Kind::Woken, 7));
        assert!(!x.was_woken(ME, t(5)));
        x.note_woken(ME, t(5));
        assert!(x.was_woken(ME, t(60)) && !x.was_woken(ME, t(5 + WOKEN_GAP)));
    }

    #[test]
    fn a_pending_afterthought_is_queued_once_and_only_by_the_talkative() {
        let mut x = Turns::default();
        assert!(!x.plan_stock(ME, YOU, t(0), 1, Concept::Bread, 5, "Oh, and I have 5 loaves.".into(), 1, 0), "a silent one adds nothing");
        assert!(x.plan_stock(ME, YOU, t(0), 1, Concept::Bread, 5, "Oh, and I have 5 loaves.".into(), 1, 100));
        assert!(!x.plan_stock(ME, YOU, t(1), 2, Concept::Bread, 5, "Oh, and I have 5 loaves.".into(), 1, 100), "not twice");
        let i = &x.items()[0];
        assert!((t(AFTER_MIN)..=t(AFTER_MIN + AFTER_SPREAD)).contains(&i.due));
        // The other speaking first takes it back.
        x.heard_by(ME, YOU, false, t(2));
        assert!(x.is_empty() || x.items().iter().all(|i| i.kind != Kind::After));
    }

    #[test]
    fn an_interrupted_count_is_unshared_and_only_the_latest_delivered_count_suppresses() {
        let mut x = Turns::default();
        let bread = Concept::Bread;
        let day = t(0).day();
        let plan = |x: &mut Turns, qty| x.plan_stock(ME, YOU, t(0), 1, bread, qty, "More bread.".into(), 1, 100);
        assert!(plan(&mut x, 5));
        assert!(!plan(&mut x, 5));
        assert!(!x.shared_stock(ME, YOU, bread, 5, day));
        x.heard_by(ME, YOU, false, t(1));
        assert!(x.is_empty());
        assert!(plan(&mut x, 5));
        assert!(plan(&mut x, 3));
        assert_eq!(x.items().iter().map(|i| i.qty).collect::<Vec<_>>(), vec![Some(3)]);
        x.take_due(t(20));
        x.note_stock(ME, YOU, bread, 3, day);
        assert!(!plan(&mut x, 3));
        assert!(plan(&mut x, 5));
        x.note_stock(ME, YOU, bread, 5, day);
        assert!(!x.shared_stock(ME, YOU, bread, 3, day));
        assert!(x.shared_stock(ME, YOU, bread, 5, day));
        assert!(!x.shared_stock(ME, YOU, bread, 5, day + 1));
        assert!(!x.shared_stock(ME, PersonId(8), bread, 5, day));
    }

    #[test]
    fn only_the_hearing_residents_question_changes_and_an_answer_cancels_the_return() {
        let mut x = Turns::default();
        let other = PersonId(3);
        x.asked(ME, YOU, t(0), 1, "Well?", None, (20, 40));
        x.asked(other, YOU, t(0), 2, "Well?", None, (20, 40));
        x.heard_by(ME, YOU, true, t(1));
        assert_eq!(x.items().iter().filter(|i| i.me == other).count(), 2);
        assert_eq!(x.items().iter().find(|i| i.me == ME).unwrap().kind, Kind::Return);
        x.heard_by(ME, YOU, true, t(2));
        assert_eq!(x.items().iter().filter(|i| i.me == ME).count(), 1);
        x.heard_by(ME, YOU, false, t(3));
        assert!(x.items().iter().all(|i| i.me == other));
        assert_eq!(x.items().len(), 2);
    }

    #[test]
    fn a_state_kept_is_hashed_and_nothing_is_not() {
        let mut a = Hash64::new();
        let mut x = Turns::default();
        x.hash_into(&mut a);
        assert_eq!(a.finish(), Hash64::new().finish());
        x.walk_on(ME, YOU, t(5), Leaving::Work);
        let mut b = Hash64::new();
        x.hash_into(&mut b);
        assert_ne!(b.finish(), Hash64::new().finish());
    }

    #[test]
    fn low_listening_waits_for_turn_three_and_leaves_bored_or_busy() {
        let mut world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        world.people[0].character = world::Character::MID;
        let mut sim = sim::Sim::new(world);
        let hours_until_noon = (12 + 24 - sim.now().hour()) % 24;
        sim.advance(hours_until_noon * 3600);
        let h = kernel::Unit::HALF;
        let persona = overmind::Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
        let mut living = crate::living::Living::seed(sim.world(), 1);
        living.set_hunger(PersonId(0), 0);
        let projects = crate::project::Projects::new();
        let g = Ground {
            sim: &sim,
            soc: &soc,
            living: Some(&living),
            projects: &projects,
            stands: crate::speech::resident_stands(&sim),
            quote: None, requests: &[],
        };
        let me = PersonId(0);
        let to = PersonId(16);
        assert_eq!(leaving_with_listening(me, to, &g, 1, Some(20)), None);
        assert_eq!(leaving_with_listening(me, to, &g, 2, Some(20)), None);
        let third = leaving_with_listening(me, to, &g, 3, Some(20));
        let busy = sim.bodies()[0].activity == Activity::Work;
        assert_eq!(third, Some(if busy { Leaving::Busy } else { Leaving::Bored }));
        assert_eq!(destination(sim.world(), me, Leaving::Busy), Some(sim.world().people[0].work));
        assert_eq!(destination(sim.world(), me, Leaving::Bored), None);
    }

    #[test]
    fn a_question_about_the_thing_just_asked_is_not_returned_to() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
        x.heard_on(ME, YOU, true, Some(Concept::Bread), t(5));
        assert!(x.items().is_empty(), "the question about the bread closes the expectation");
        x.asked(ME, YOU, t(10), 6, "Do you want bread?", Some(Concept::Bread), (20, 40));
        x.heard_on(ME, YOU, true, Some(Concept::Milk), t(15));
        assert_eq!(x.items().iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Return], "another topic is returned to");
    }

    #[test]
    fn a_flour_question_stays_open_after_a_digression_and_a_bare_count_fills_it_without_a_purchase() {
        let mut x = Turns::default();
        x.asked_quantity(ME, YOU, t(0), 5, "How many bags of flour?", Some(Concept::Flour), (20, 40));
        // A question about another thing (the age or the name) cuts it off once; the flour role is kept.
        x.heard_on(ME, YOU, true, Some(Concept::Name), t(5));
        assert_eq!(x.items().len(), 1);
        assert_eq!(x.items()[0].kind, Kind::Return);
        assert_eq!(x.items()[0].open.len(), 1);
        assert_eq!((x.items()[0].open[0].topic, x.items()[0].open[0].slot), (Some(Concept::Flour), Slot::Quantity));
        // A statement with no topic closes no role that has one.
        x.heard_on(ME, YOU, false, None, t(6));
        assert_eq!(x.items().len(), 1);
        // "Five bags.": the count and its unit go to the flour role, which is then closed.
        assert_eq!(
            x.bind_quantity(ME, YOU, 5, Some(Concept::Bag), None),
            QuantityBinding::Bound { topic: Some(Concept::Flour), qty: 5, unit: Some(Concept::Bag) }
        );
        assert!(x.items().is_empty());
        assert_eq!(x.bound(), &[BoundQuantity { me: ME, to: YOU, topic: Some(Concept::Flour), qty: 5, unit: Some(Concept::Bag) }]);
        assert_eq!(x.bind_quantity(ME, YOU, 5, Some(Concept::Bag), None), QuantityBinding::NoRole);
        x.ask_which(ME, YOU, t(7), 9);
        x.ask_which(ME, YOU, t(8), 10);
        let due = x.take_due(t(7 + WOKEN_AFTER));
        assert_eq!((due.len(), due[0].kind, due[0].text.as_str()), (1, Kind::Which, WHICH_PRODUCT));
    }

    #[test]
    fn a_line_closes_only_the_roles_it_answers() {
        let mut x = Turns::default();
        x.asked_quantity(ME, YOU, t(0), 5, "How many bags of flour?", Some(Concept::Flour), (20, 40));
        x.asked_quantity(ME, YOU, t(1), 6, "How many loaves?", Some(Concept::Bread), (20, 40));
        assert!(x.items().iter().all(|i| i.open.len() == 2), "two roles under one deadline, not one pair expectation");
        x.heard_on(ME, YOU, false, Some(Concept::Bread), t(5));
        assert!(x.items().iter().all(|i| i.open.len() == 1 && i.open[0].topic == Some(Concept::Flour)));
        assert!(x.items().iter().all(|i| i.topic == Some(Concept::Flour)));
        x.heard_on(ME, YOU, false, Some(Concept::Flour), t(6));
        assert!(x.items().is_empty());
    }

    #[test]
    fn two_goods_waiting_for_a_count_tie_and_bind_nothing() {
        let mut x = Turns::default();
        x.asked_quantity(ME, YOU, t(0), 5, "How many bags of flour?", Some(Concept::Flour), (20, 40));
        x.asked_quantity(ME, YOU, t(1), 6, "How many loaves?", Some(Concept::Bread), (20, 40));
        let before = x.items().to_vec();
        assert_eq!(
            x.bind_quantity(ME, YOU, 5, Some(Concept::Bag), None),
            QuantityBinding::Tie(vec![Some(Concept::Flour), Some(Concept::Bread)])
        );
        assert_eq!(x.items(), &before[..], "nothing bound, nothing closed");
        // Naming the good picks its role and leaves the other one open.
        assert_eq!(
            x.bind_quantity(ME, YOU, 2, None, Some(Concept::Bread)),
            QuantityBinding::Bound { topic: Some(Concept::Bread), qty: 2, unit: None }
        );
        assert!(x.items().iter().all(|i| i.open.len() == 1 && i.open[0].topic == Some(Concept::Flour)));
        // Another pair is untouched.
        assert_eq!(x.bind_quantity(ME, PersonId(3), 1, None, None), QuantityBinding::NoRole);
    }

    #[test]
    fn a_bare_yes_or_no_answers_the_oldest_role_only() {
        let mut x = Turns::default();
        x.asked_quantity(ME, YOU, t(0), 5, "Flour?", Some(Concept::Flour), (20, 40));
        x.asked_quantity(ME, YOU, t(1), 6, "Bread?", Some(Concept::Bread), (20, 40));
        x.heard_line(ME, YOU, Heard { understood: true, asks: false, replies: true, topic: None }, t(5));
        assert!(x.items().iter().all(|i| i.open.len() == 1 && i.open[0].topic == Some(Concept::Bread)));
        x.heard_line(ME, YOU, Heard { understood: false, asks: false, replies: true, topic: None }, t(6));
        assert_eq!(x.items().len(), 1, "an unclear line closes nothing; the open Bread role is kept in its return");
        assert_eq!(x.items()[0].open.len(), 1);
    }
}
