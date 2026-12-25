//! Memory of conversations (packet OB, docs/dialogs/organic.md; the switch `Organic.episodes`).
//!
//! When a conversation ends, each resident who spoke in it keeps an [`Episode`] of it: with whom,
//! the day and time, the place, the topics (the `mentions` of the talk), the questions it was asked
//! and whether it answered, what was promised by either side, and how it ended. A pair keeps a
//! bounded list (the oldest goes first) and an episode fades by the days that pass as the
//! episodes of `know` do: first the topics blur, then the questions, and in the end it is gone.
//!
//! What a resident does with them when the same two meet again: the greeting knows the person, a
//! question asked before is known as asked before, an open promise of the other is recalled once,
//! and the topics of the last episode are given back to the reader when the talk reopens within
//! the day, so that "the cheaper one" still resolves. The words come from the composer
//! (`Hearing::greeting_known` and its kin, `Say`); nothing here words a line itself.
//!
//! The state is kept and hashed only while the switch is on (`speech.rs` calls in only then), and
//! no rule draws a number or reads the clock: the time is the game's.
use std::collections::BTreeMap;

use kernel::{draw_below, stream, GameTime, Hash64, PersonId, PlaceId};
use lingua::response::{Asked, Known};
use lingua::mentions::Mention;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Time;

use crate::speech::Quote;

/// Episodes kept for one pair.
pub const PER_PAIR: usize = 6;
/// Days after which the topics of an episode blur, the questions blur, and the whole episode is gone.
const BLUR_TOPICS: u64 = 3;
const BLUR_ASKED: u64 = 7;
const FORGET: u64 = 30;
/// Questions and promises one talk keeps.
const CAP: usize = 6;

/// How a conversation ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    /// One of them took leave.
    Farewell,
    /// The talk went quiet and was dropped.
    WalkedAway,
    /// The last thing the resident said was a refusal.
    Refused,
    /// A refusal after the price was called too much.
    Quarrel,
    /// The resident ended the talk itself, with a reason (packet OC).
    Left,
}

/// A question asked of the resident.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ask {
    /// The words of the question, lowercased ([`ask_key`]).
    pub key: u64,
    /// The answer said ([`text_key`]).
    pub answer: u64,
    /// Whether it was answered, not put back, refused or asked about again.
    pub answered: bool,
}

/// What one of the two said it would do.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Promise {
    /// The other one promised (else the resident).
    pub by_other: bool,
    pub pred: Concept,
    pub thing: Concept,
    pub time: Time,
    /// Said again at a meeting; not said twice.
    pub recalled: bool,
}

/// One talk, as one resident keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Episode {
    pub with: PersonId,
    pub start: GameTime,
    pub end: GameTime,
    pub place: Option<PlaceId>,
    pub topics: Vec<Mention>,
    pub asked: Vec<Ask>,
    pub promises: Vec<Promise>,
    /// The prices quoted and not taken when it ended.
    pub quotes: Vec<Quote>,
    pub ending: Ending,
    /// Something was promised and still owed when it ended.
    pub owing: bool,
}

impl Episode {
    /// A talk with a promise, a debt or a quarrel in it: kept past thirty days and past the count of a pair.
    fn grave(&self) -> bool {
        self.owing || !self.promises.is_empty() || self.ending == Ending::Quarrel
    }
}

/// A talk that is going on, as the resident keeps it so far.
#[derive(Clone, Debug)]
struct Draft {
    conv: u32,
    me: PersonId,
    with: PersonId,
    start: GameTime,
    last: GameTime,
    place: Option<PlaceId>,
    topics: Vec<Mention>,
    asked: Vec<Ask>,
    promises: Vec<Promise>,
    closed: bool,
    refused: bool,
    haggled: u8,
    replies: u32,
    /// Last delivered answer.
    shared: Option<Shared>,
    quotes: Vec<Quote>,
    left: bool,
    owing: bool,
}

/// The last answer the listener heard: what it said, whether it already carried a reminder, and the question it
/// answered (none for a line that asked nothing).
#[derive(Clone, Copy, Debug)]
struct Shared {
    reply: u64,
    reminded: bool,
    asked: Option<(u64, bool)>,
}

/// Whether the same answer may be led by a reminder, by the questions of the two lines (key, and whether it is a
/// yes-or-no question). Two different questions are not one question asked again; a yes-or-no question after an open
/// one only checks what was told. A line that asks nothing has no question to differ by.
fn same_matter(before: Option<(u64, bool)>, now: Option<(u64, bool)>) -> bool {
    match (before, now) {
        (Some((a, was_check)), Some((b, check))) => a == b || check && !was_check,
        _ => true,
    }
}

/// Whether the text begins with a lead-in of its own, so that no reminder is put before it.
fn led(text: &str) -> bool {
    const FILLERS: [&str; 2] = ["Well, ", "Say, "];
    let tongue = crate::speech::default_tongue();
    // Each wording of each lead-in, as it stands before an empty answer.
    let reminder = [Asked::AsSaid, Asked::LikeSaid, Asked::Yesterday, Asked::Before]
        .into_iter()
        .any(|how| (0..6).any(|v| text.starts_with(tongue.asked_before(how, "", v).trim_end())));
    reminder || FILLERS.iter().any(|lead| text.starts_with(lead))
}

/// The line said, with what is needed to remember and use it.
pub struct Turn<'a> {
    pub conv: u32,
    pub me: PersonId,
    pub other: PersonId,
    pub now: GameTime,
    pub place: Option<PlaceId>,
    /// The world's seed, and the switch `Organic.intent`: with the switch off every wording is the first (packet H2).
    pub seed: u64,
    pub intent: bool,
    /// What the other said, as words.
    pub line: &'a str,
    /// The act of what the other said, and a promise in it.
    pub heard: Option<Act>,
    pub heard_promise: Option<(Concept, Concept, Time)>,
    /// The plan of what the resident says, and a promise in it.
    pub said: Act,
    pub said_promise: Option<(Concept, Concept, Time)>,
    /// The turn is one plain line of the plan (not a repair, not several parts).
    pub plain: bool,
    /// The mentions of the talk with this line's own.
    pub mentions: Vec<Mention>,
    pub closed: bool,
    pub haggled: u8,
    /// A promise of the other to this resident is still waiting to be kept.
    pub open_promise: bool,
    /// The other said the last answer was to another question: this one was not given before.
    pub corrected: bool,
    /// The other says they are glad to meet the resident: the courtesy is answered in kind, not with "You again."
    pub met: bool,
    /// The resident holds a grudge against the other: a first greeting is "You again."
    pub cold: bool,
    /// The name the resident calls the other by.
    pub name: Option<&'a str>,
    /// The key of the question by its meaning (`meaning_key`), when the memory is on; else the words are the key.
    pub key: Option<u64>,
    /// Message and wording of a substantive player-facing answer, before any reminder.
    pub reply: Option<u64>,
    /// The line, as the resident words it.
    pub text: String,
}

/// What the listener can learn from the line just worded.
pub struct PendingAnswer {
    conv: u32,
    me: PersonId,
    shared: Option<Shared>,
    question: Option<Ask>,
}

/// What the residents remember of their talks.
#[derive(Clone, Debug, Default)]
pub struct Episodes {
    done: BTreeMap<(u32, u32), Vec<Episode>>,
    drafts: Vec<Draft>,
    faded: u64,
}

/// The key of a question: its words, lowercased and stripped of punctuation.
pub fn ask_key(line: &str) -> u64 {
    let mut h = Hash64::new();
    for w in line.split_whitespace() {
        let w: String = w.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
        if !w.is_empty() {
            h.bytes(w.as_bytes()).u8(b' ');
        }
    }
    h.finish()
}

/// The key of a question by its meaning: the canonical bytes of the message read, with its time and tense left out,
/// so that the same question in other words, or asked another day, is the same. None for a line the reader made no
/// event of (the words are then the key).
pub fn meaning_key(m: &lingua::mcl::Message) -> Option<u64> {
    use lingua::mcl::{Node, Role};
    let mut m = m.clone();
    match m.nodes.first_mut() {
        Some(Node::Ev { roles, attrs, .. }) => {
            roles.retain(|(r, _)| !matches!(r, Role::Time | Role::Until));
            attrs.tense = None;
            attrs.aspect = None;
        }
        _ => return None,
    }
    let mut h = Hash64::new();
    h.bytes(&m.to_bytes());
    Some(h.finish())
}

/// The key of a text said.
pub fn text_key(text: &str) -> u64 {
    let mut h = Hash64::new();
    h.bytes(text.as_bytes());
    h.finish()
}

/// The wording a resident picks for its talks with one other (packet H2): a pure draw of the seed, the pair and the
/// count of talks they had before, so that the same seed gives the same words. 0 unless the switch is on.
fn wording(seed: u64, on: bool, me: PersonId, other: PersonId, count: usize) -> u8 {
    if !on {
        return 0;
    }
    draw_below(seed, stream::TALK, u64::from(me.0), WORDING_SALT ^ u64::from(other.0) ^ count as u64, 0, 12) as u8
}

const WORDING_SALT: u64 = 0x3A7D_2E19;

fn day_of(t: GameTime) -> u64 {
    t.day()
}

impl Episodes {
    /// Whether `me` has a talk with `other` behind them: a kept episode, or a closed talk not yet settled.
    pub(crate) fn talked_before(&self, me: PersonId, other: PersonId) -> bool {
        self.done.get(&(me.0, other.0)).is_some_and(|l| !l.is_empty())
            || self.drafts.iter().any(|d| d.closed && d.me == me && d.with == other)
    }

    /// The episodes `me` keeps of `with`, oldest first.
    pub fn of(&self, me: PersonId, with: PersonId) -> &[Episode] {
        self.done.get(&(me.0, with.0)).map_or(&[], Vec::as_slice)
    }

    /// Nothing is kept at all.
    pub fn is_empty(&self) -> bool {
        self.done.is_empty() && self.drafts.is_empty()
    }

    /// Talks that are going on and not yet an episode.
    pub fn going(&self) -> usize {
        self.drafts.len()
    }

    /// Ends the talks that are no longer among `live` (conversation id, closed) and fades the old episodes.
    pub fn settle(&mut self, live: &[(u32, bool)], now: GameTime) {
        let mut gone = Vec::new();
        self.drafts.retain(|d| match live.iter().find(|l| l.0 == d.conv) {
            Some(&(_, closed)) if !closed && !d.closed => true,
            Some(&(_, closed)) if closed && !d.closed => {
                // closed in the conversation: it ends now
                let mut d = d.clone();
                d.closed = true;
                gone.push(d);
                false
            }
            _ => {
                gone.push(d.clone());
                false
            }
        });
        for d in gone {
            let ending = if d.left {
                Ending::Left
            } else if d.refused {
                if d.haggled > 0 {
                    Ending::Quarrel
                } else {
                    Ending::Refused
                }
            } else if d.closed {
                Ending::Farewell
            } else {
                Ending::WalkedAway
            };
            let list = self.done.entry((d.me.0, d.with.0)).or_default();
            list.push(Episode { with: d.with, start: d.start, end: d.last, place: d.place, topics: d.topics, asked: d.asked, promises: d.promises, quotes: d.quotes, ending, owing: d.owing });
            // The light talks make room first; the newest stays.
            if list.len() > PER_PAIR {
                if let Some(i) = list[..list.len() - 1].iter().position(|e| !e.grave()) {
                    list.remove(i);
                }
            }
        }
        self.fade(day_of(now));
    }

    /// Old episodes blur by the day: the topics, then the questions, then all of it.
    fn fade(&mut self, today: u64) {
        if today <= self.faded {
            return;
        }
        self.faded = today;
        for list in self.done.values_mut() {
            list.retain_mut(|e| {
                let age = today.saturating_sub(day_of(e.end));
                if age >= BLUR_TOPICS {
                    e.topics.clear();
                }
                if age >= BLUR_ASKED {
                    e.asked.clear();
                }
                age < FORGET || e.grave()
            });
        }
        self.done.retain(|_, l| !l.is_empty());
    }

    /// The topics of the last talk of the pair when it ended within a day of `now`.
    pub fn recent_topics(&self, me: PersonId, with: PersonId, now: GameTime) -> Option<&[Mention]> {
        let e = self.of(me, with).last()?;
        (now.since(e.end) <= GameTime::DAY && !e.topics.is_empty()).then_some(e.topics.as_slice())
    }

    /// The prices quoted and not taken when the last talk of the pair ended within a day of `now`.
    pub fn recent_quotes(&self, me: PersonId, with: PersonId, now: GameTime) -> Option<&[Quote]> {
        let e = self.of(me, with).last()?;
        (now.since(e.end) <= GameTime::DAY && !e.quotes.is_empty()).then_some(e.quotes.as_slice())
    }

    /// The talk `conv` is going on and `me` has heard the other in it, whether or not it has spoken yet:
    /// a talk in which the resident never speaks still leaves an episode (packet OC).
    pub fn heard(&mut self, conv: u32, me: PersonId, with: PersonId, now: GameTime, topics: &[Mention]) {
        let at = match self.drafts.iter().position(|d| d.conv == conv && d.me == me) {
            Some(i) => i,
            None => {
                self.drafts.push(Draft { conv, me, with, start: now, last: now, place: None, topics: Vec::new(), asked: Vec::new(), promises: Vec::new(), closed: false, refused: false, haggled: 0, replies: 0, shared: None, quotes: Vec::new(), left: false, owing: false });
                self.drafts.len() - 1
            }
        };
        let d = &mut self.drafts[at];
        if d.replies == 0 && d.topics != topics {
            d.topics = topics.to_vec();
        }
        d.last = d.last.max(now);
    }

    /// The prices open in the talk `conv` as `me` holds them.
    pub fn keep_quotes(&mut self, conv: u32, me: PersonId, open: &[Quote]) {
        if let Some(d) = self.drafts.iter_mut().find(|d| d.conv == conv && d.me == me) {
            d.quotes = open.to_vec();
        }
    }

    /// `me` ended the talk `conv` itself, with a reason: told apart from the other walking away.
    pub fn left(&mut self, conv: u32, me: PersonId) {
        if let Some(d) = self.drafts.iter_mut().find(|d| d.conv == conv && d.me == me) {
            d.left = true;
        }
    }

    /// Notes one line said and gives back what is said: the same text, or one that knows the other.
    pub fn word(&mut self, t: Turn) -> (String, PendingAnswer) {
        let today = day_of(t.now);
        let at = match self.drafts.iter().position(|d| d.conv == t.conv && d.me == t.me) {
            Some(i) => i,
            None => {
                self.drafts.push(Draft { conv: t.conv, me: t.me, with: t.other, start: t.now, last: t.now, place: t.place, topics: Vec::new(), asked: Vec::new(), promises: Vec::new(), closed: false, refused: false, haggled: 0, replies: 0, shared: None, quotes: Vec::new(), left: false, owing: false });
                self.drafts.len() - 1
            }
        };
        let first = self.drafts[at].replies == 0;
        if first {
            self.drafts[at].place = t.place;
        }
        let bare = t.text.clone();
        let v = wording(t.seed, t.intent, t.me, t.other, self.of(t.me, t.other).len());
        let mut text = t.text;
        let asking = matches!(t.heard, Some(Act::AskWh(_) | Act::AskIf));
        if t.plain {
            match t.said {
                Act::Greet if first && !t.met => {
                    // the last talk of the two: one that is settled, or one that was closed and is not settled yet
                    let settled = self.done.get(&(t.me.0, t.other.0)).and_then(|l| l.last()).map(|e| e.end);
                    let closed = self.drafts.iter().filter(|d| d.conv != t.conv && d.closed && d.me == t.me && d.with == t.other).map(|d| d.last).max();
                    if let Some(end) = closed.max(settled) {
                        let since = t.now.since(end);
                        let how = if t.cold { Known::Again } else if day_of(t.now) != day_of(end) || since > GameTime::DAY / 2 { Known::Warm } else if since <= GameTime::HOUR { Known::Again } else { Known::Soon };
                        text = crate::speech::default_tongue().greeting_known(how, if t.cold { None } else { t.name }, if t.cold { 0 } else { v });
                    }
                    if t.open_promise {
                        if let Some(list) = self.done.get_mut(&(t.me.0, t.other.0)) {
                            let found = list.iter_mut().rev().take(3).flat_map(|e| e.promises.iter_mut()).find(|p| p.by_other && !p.recalled);
                            if let Some(p) = found {
                                p.recalled = true;
                                if let Some(s) = promise_said(p) {
                                    text = format!("{text} {s}");
                                }
                            }
                        }
                    }
                }
                // A question put back is no answer given before: it is never led by "As I said".
                Act::Greet | Act::Farewell | Act::Clarify | Act::AskIf | Act::AskWh(_) => {}
                _ if asking && !t.corrected => {
                    let key = t.key.unwrap_or_else(|| ask_key(t.line));
                    let answer = text_key(&bare);
                    let here = self.drafts[at].asked.iter().find(|a| a.key == key && a.answered).copied().map(|a| (today, a));
                    let there = || {
                        self.of(t.me, t.other).iter().rev().find_map(|e| e.asked.iter().find(|a| a.key == key && a.answered).map(|a| (day_of(e.end), *a)))
                    };
                    if let Some((day, a)) = here.or_else(there) {
                        let how = if day == today {
                            (a.answer == answer).then_some(Asked::AsSaid)
                        } else if today == day + 1 {
                            Some(Asked::Yesterday)
                        } else {
                            Some(Asked::Before)
                        };
                        if let Some(how) = how.filter(|_| !led(&bare)) {
                            text = crate::speech::default_tongue().asked_before(how, &bare, v);
                        }
                    }
                }
                _ => {}
            }
        }
        let d = &mut self.drafts[at];
        let mut reminded = text != bare;
        let now_asked = asking.then(|| (t.key.unwrap_or_else(|| ask_key(t.line)), t.heard == Some(Act::AskIf)));
        if let Some(previous) = d.shared.filter(|s| Some(s.reply) == t.reply && d.with == t.other && !t.corrected && same_matter(s.asked, now_asked) && !led(&bare)) {
            text = crate::speech::default_tongue().asked_before(if previous.reminded { Asked::LikeSaid } else { Asked::AsSaid }, &bare, v);
            reminded = !previous.reminded;
        }
        d.last = t.now;
        d.replies += 1;
        d.owing |= t.open_promise;
        d.topics = t.mentions;
        d.closed |= t.closed;
        d.haggled = t.haggled;
        d.refused = t.said == Act::Refuse;
        let question = (t.plain && asking && !matches!(t.said, Act::Greet | Act::Farewell)).then(|| {
            let key = t.key.unwrap_or_else(|| ask_key(t.line));
            let answered = !matches!(t.said, Act::Clarify | Act::Refuse | Act::AskIf | Act::AskWh(_));
            Ask { key, answer: text_key(&bare), answered }
        });
        for (by_other, p) in [(true, t.heard_promise), (false, t.said_promise)] {
            if let Some((pred, thing, time)) = p {
                if !d.promises.iter().any(|x| x.by_other == by_other && x.pred == pred && x.thing == thing) {
                    d.promises.push(Promise { by_other, pred, thing, time, recalled: false });
                    if d.promises.len() > CAP {
                        d.promises.remove(0);
                    }
                }
            }
        }
        (text, PendingAnswer { conv: t.conv, me: t.me, shared: t.reply.map(|reply| Shared { reply, reminded, asked: now_asked }), question })
    }

    /// Called after routing. A missed answer remains part of the speaker's history only.
    pub fn delivered(&mut self, pending: PendingAnswer, received: bool) {
        let Some(d) = self.drafts.iter_mut().find(|d| d.conv == pending.conv && d.me == pending.me) else { return };
        if received && pending.shared.is_some() {
            d.shared = pending.shared;
        }
        if let Some(mut ask) = pending.question {
            ask.answered &= received;
            if !ask.answered && d.asked.iter().any(|a| a.key == ask.key && a.answered) {
                return;
            }
            d.asked.retain(|a| a.key != ask.key);
            d.asked.push(ask);
            if d.asked.len() > CAP {
                d.asked.remove(0);
            }
        }
    }

    #[cfg(test)]
    fn turn(&mut self, t: Turn) -> String {
        let (text, pending) = self.word(t);
        self.delivered(pending, true);
        text
    }

    /// Feeds what is kept into a hash, in the order of the keys.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.is_empty() {
            return;
        }
        h.u8(0x45).u64(self.done.len() as u64).u64(self.faded);
        for (&(a, b), list) in &self.done {
            h.u32(a).u32(b).u64(list.len() as u64);
            for e in list {
                h.u64(e.start.0).u64(e.end.0).u32(e.place.map_or(u32::MAX, |p| p.0)).u8(e.ending as u8);
                feed(h, &e.topics, &e.asked, &e.promises);
                feed_quotes(h, &e.quotes);
                if e.owing {
                    h.u8(0x0E);
                }
            }
        }
        h.u64(self.drafts.len() as u64);
        for d in &self.drafts {
            h.u32(d.conv).u32(d.me.0).u32(d.with.0).u64(d.start.0).u64(d.last.0).u8(u8::from(d.closed)).u8(u8::from(d.refused)).u8(d.haggled).u32(d.replies).u8(u8::from(d.left));
            feed(h, &d.topics, &d.asked, &d.promises);
            if let Some(s) = d.shared {
                h.u8(0x56).u64(s.reply).u8(u8::from(s.reminded));
                if let Some((key, check)) = s.asked {
                    h.u8(0x57).u64(key).u8(u8::from(check));
                }
            }
            feed_quotes(h, &d.quotes);
            if d.owing {
                h.u8(0x0E);
            }
        }
    }
}

fn feed_quotes(h: &mut Hash64, quotes: &[Quote]) {
    h.u64(quotes.len() as u64);
    for q in quotes {
        h.u32(q.me.0).u32(q.asker.0).u32(q.thing.0).u32(u32::from(q.qty)).u32(q.coins);
    }
}

fn feed(h: &mut Hash64, topics: &[Mention], asked: &[Ask], promises: &[Promise]) {
    h.u64(topics.len() as u64);
    for m in topics {
        h.bytes(format!("{m:?}").as_bytes());
    }
    for a in asked {
        h.u64(a.key).u64(a.answer).u8(u8::from(a.answered));
    }
    for p in promises {
        h.u8(u8::from(p.by_other)).u8(u8::from(p.recalled)).bytes(format!("{:?}{:?}{:?}", p.pred, p.thing, p.time).as_bytes());
    }
}

/// "You said you would bring bread.": the composer words the promise as the one who made it would, and the lead
/// turns it to the recalling.
pub fn promise_said(p: &Promise) -> Option<String> {
    let tongue = crate::speech::default_tongue();
    let cx = lingua::speech_plan::LanguageContext::everything();
    let plan = tongue.say_plan(&Say::new(Act::Promise, p.pred).agent(Np::Speaker).thing(Np::Bare(p.thing)));
    let words = tongue.realize(&plan, &cx).text;
    tongue.promise_recalled(p.by_other, &words)
}

/// A promise a line makes of its speaker: the verb, the thing and the time ("I will bring bread tomorrow").
pub fn promise_in(u: &lingua::speech_plan::Utterance) -> Option<(Concept, Concept, Time)> {
    let c = u.content.as_ref()?;
    if u.act != Act::Promise || c.agent != lingua::say::Arg::Speaker || c.neg {
        return None;
    }
    match &c.thing {
        lingua::say::Arg::Thing { concept, .. } => Some((c.pred, *concept, c.time.clone())),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
