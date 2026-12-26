//! Questions asked and lines heard, kept as items of the turns.

use super::*;
use crate::basis::Basis;
use crate::trace::{reply_kind, ReplyKind};
use lingua::marks::Certainty;
use lingua::speech_plan::SpeechPlan;

impl Turns {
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

    /// The player `to` is typing a line: each question of a resident to it that is yet to be prompted or closed
    /// is put off, so that its prompt comes no sooner than `PROMPT_MIN` after this moment. The two lines keep
    /// their distance and the deadline of the question moves with them.
    pub fn typing(&mut self, to: PersonId, now: GameTime) {
        let floor = now.plus(PROMPT_MIN);
        let pair = |i: &Item| i.to == to && matches!(i.kind, Kind::Prompt | Kind::Close) && i.expectation.is_some();
        // A resident with a prompt still owed moves both lines by what the prompt falls short of; one that has
        // prompted already moves its closing alone.
        for me in self.items.iter().filter(|i| pair(i)).map(|i| i.me).collect::<Vec<_>>() {
            let first = self.items.iter().filter(|i| i.me == me && pair(i)).map(|i| i.due).min();
            let Some(first) = first.filter(|&f| f < floor) else { continue };
            let by = floor.since(first);
            for i in self.items.iter_mut().filter(|i| i.me == me && pair(i)) {
                i.shift(by);
            }
        }
    }

    /// The question just asked only asked what the listener meant: a later line has moved on from it.
    pub fn meant(&mut self, me: PersonId, to: PersonId) {
        for i in self.items.iter_mut().filter(|i| i.me == me && i.to == to && i.expectation.is_some()) {
            for r in &mut i.open {
                r.slot = Slot::Meaning;
            }
        }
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
        self.asking.retain(|&pair| pair != (me, speaker));
        if heard.asks {
            self.asking.push((me, speaker));
        }
        self.items.retain_mut(|i| {
            if i.to != speaker || i.me != me {
                return true;
            }
            let Some(expectation) = i.expectation else {
                return i.kind != Kind::After && !(heard.asks && i.kind == Kind::Leave(Leaving::Hunger));
            };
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
                    if i.kind == Kind::Close && now < end && i.open.iter().all(|r| r.slot != Slot::Meaning) {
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
}

/// Whether the return to an open matter ("Anyway, ...") may follow a reply: it is the reply's own move. Never with a
/// question or another move of the resident's own in the same reply, never after a miss, and never after a question of
/// the visitor's that was answered with "I don't know".
pub(crate) fn return_fits(said: &[(&SpeechPlan, Basis)], missed: bool, line_asked: bool) -> bool {
    !missed && said.iter().all(|&(plan, basis)| {
        !matches!(plan.utt.act, Act::AskIf | Act::AskWh(_) | Act::Clarify)
            && !matches!(basis, Basis::Inferred("bond" | "need"))
            && !matches!(reply_kind(plan, basis), ReplyKind::NotFollowed | ReplyKind::WordNotUnderstood)
            && !(line_asked && plan.certainty == Certainty::DontKnow)
    })
}

impl Turns {
    /// The return `me` owed `to` is not said.
    pub(crate) fn drop_return(&mut self, me: PersonId, to: PersonId) {
        self.items.retain(|i| !(i.me == me && i.to == to && i.kind == Kind::Return));
    }
}
