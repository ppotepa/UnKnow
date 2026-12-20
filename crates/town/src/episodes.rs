//! Memory of conversations (packet OB, docs/overmind.md#talk-and-answers; the switch `Organic.episodes`).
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
//! (`lingua::english::lead`, `Say`); nothing here words a line itself.
//!
//! The state is kept and hashed only while the switch is on (`speech.rs` calls in only then), and
//! no rule draws a number or reads the clock: the time is the game's.
use std::collections::BTreeMap;

use kernel::{draw_below, stream, GameTime, Hash64, PersonId, PlaceId};
use lingua::english::lead::{self, Asked, Known};
use lingua::english::reference::Mention;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Concept, Time};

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
    /// Last delivered answer and whether it already carried a reminder.
    shared: Option<(u64, bool)>,
    quotes: Vec<Quote>,
    left: bool,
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
    shared: Option<(u64, bool)>,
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
            list.push(Episode { with: d.with, start: d.start, end: d.last, place: d.place, topics: d.topics, asked: d.asked, promises: d.promises, quotes: d.quotes, ending });
            if list.len() > PER_PAIR {
                list.remove(0);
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
                age < FORGET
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
                self.drafts.push(Draft { conv, me, with, start: now, last: now, place: None, topics: Vec::new(), asked: Vec::new(), promises: Vec::new(), closed: false, refused: false, haggled: 0, replies: 0, shared: None, quotes: Vec::new(), left: false });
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
                self.drafts.push(Draft { conv: t.conv, me: t.me, with: t.other, start: t.now, last: t.now, place: t.place, topics: Vec::new(), asked: Vec::new(), promises: Vec::new(), closed: false, refused: false, haggled: 0, replies: 0, shared: None, quotes: Vec::new(), left: false });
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
                Act::Greet if first => {
                    let prior = self.done.get_mut(&(t.me.0, t.other.0));
                    if let Some(e) = prior.and_then(|l| l.last_mut().map(|e| (e.end, e))).map(|x| x.1) {
                        let since = t.now.since(e.end);
                        let how = if day_of(t.now) != day_of(e.end) || since > GameTime::DAY / 2 { Known::Warm } else if since <= GameTime::HOUR { Known::Again } else { Known::Soon };
                        text = lead::greeting_known(how, t.name, v);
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
                        if let Some(how) = how {
                            text = lead::asked_before(how, &bare, v);
                        }
                    }
                }
                _ => {}
            }
        }
        let d = &mut self.drafts[at];
        let mut reminded = text != bare;
        if let Some((_, previous)) = d.shared.filter(|(key, _)| Some(*key) == t.reply && d.with == t.other && !t.corrected) {
            text = lead::asked_before(if previous { Asked::LikeSaid } else { Asked::AsSaid }, &bare, v);
            reminded = !previous;
        }
        d.last = t.now;
        d.replies += 1;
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
        (text, PendingAnswer { conv: t.conv, me: t.me, shared: t.reply.map(|key| (key, reminded)), question })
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
            }
        }
        h.u64(self.drafts.len() as u64);
        for d in &self.drafts {
            h.u32(d.conv).u32(d.me.0).u32(d.with.0).u64(d.start.0).u64(d.last.0).u8(u8::from(d.closed)).u8(u8::from(d.refused)).u8(d.haggled).u32(d.replies).u8(u8::from(d.left));
            feed(h, &d.topics, &d.asked, &d.promises);
            if let Some((key, reminded)) = d.shared {
                h.u8(0x56).u64(key).u8(u8::from(reminded));
            }
            feed_quotes(h, &d.quotes);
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
    let engine = lingua::english::Engine;
    let cx = lingua::english::LanguageContext::everything();
    let plan = Say::new(Act::Promise, p.pred).agent(Np::Speaker).thing(Np::Bare(p.thing)).plan();
    let words = lingua::english::LanguageEngine::realize(&engine, &plan, &cx).text;
    lead::promise_recalled(p.by_other, &words)
}

/// A promise a line makes of its speaker: the verb, the thing and the time ("I will bring bread tomorrow").
pub fn promise_in(u: &lingua::english::Utterance) -> Option<(Concept, Concept, Time)> {
    let c = u.content.as_ref()?;
    if u.act != Act::Promise || c.agent != lingua::english::Arg::Speaker || c.neg {
        return None;
    }
    match &c.thing {
        lingua::english::Arg::Thing { concept, .. } => Some((c.pred, *concept, c.time.clone())),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: PersonId = PersonId(1);
    const YOU: PersonId = PersonId(2);

    fn turn<'a>(conv: u32, now: u64, heard: Act, said: Act, line: &'a str, text: &str) -> Turn<'a> {
        Turn { conv, me: ME, other: YOU, now: GameTime(now), place: None, seed: 0, intent: false, line, heard: Some(heard), heard_promise: None, said, said_promise: None, plain: true, mentions: Vec::new(), closed: false, haggled: 0, open_promise: false, corrected: false, name: None, key: None, reply: None, text: text.to_string() }
    }

    fn day(n: u64) -> u64 {
        n * GameTime::DAY
    }

    #[test]
    fn a_pair_keeps_a_bounded_list_and_the_oldest_goes() {
        let mut e = Episodes::default();
        for i in 0..(PER_PAIR as u32 + 3) {
            e.turn(turn(i, u64::from(i) * 10, Act::Greet, Act::Greet, "hello", "Hello."));
            e.settle(&[], GameTime(u64::from(i) * 10 + 5));
        }
        assert_eq!(e.of(ME, YOU).len(), PER_PAIR);
        assert_eq!(e.of(ME, YOU)[0].start, GameTime(30));
        assert!(e.of(YOU, ME).is_empty(), "the other side keeps its own");
    }

    #[test]
    fn an_episode_fades_by_the_day_topics_first_then_questions_then_all() {
        let mut e = Episodes::default();
        e.turn(Turn { mentions: vec![Mention { kind: lingua::english::reference::Kind::Thing, concept: Concept::Bread, name: None, id: None, coins: Some(2), plural: false, said: None }], ..turn(1, 100, Act::AskWh(lingua::english::Wh::HowMuch), Act::Assert, "how much is the bread", "The bread costs 2 coins.") });
        e.settle(&[], GameTime(200));
        assert!(e.recent_topics(ME, YOU, GameTime(300)).is_some(), "within the day");
        assert!(e.recent_topics(ME, YOU, GameTime(day(1) + 300)).is_none(), "not after the day");
        e.settle(&[], GameTime(day(4)));
        assert!(e.of(ME, YOU)[0].topics.is_empty() && e.of(ME, YOU)[0].asked.len() == 1);
        e.settle(&[], GameTime(day(8)));
        assert!(e.of(ME, YOU)[0].asked.is_empty());
        e.settle(&[], GameTime(day(31)));
        assert!(e.of(ME, YOU).is_empty() && e.is_empty());
    }

    #[test]
    fn a_missed_reminder_does_not_replace_the_last_shared_answer() {
        let mut e = Episodes::default();
        let line = "I won't lend you the hammer.";
        let reply = |at, input| Turn { reply: Some(12), ..turn(1, at, Act::Request, Act::Refuse, input, line) };
        assert_eq!(e.turn(reply(10, "Lend me the hammer.")), line);
        assert_eq!(e.turn(reply(20, "I need a hammer.")), format!("As I said, {line}"));
        let (words, pending) = e.word(reply(30, "May I borrow it?"));
        assert_eq!(words, format!("Like I said, {line}"));
        e.delivered(pending, false);
        assert_eq!(e.turn(reply(40, "Lend me the hammer.")), words);
    }

    #[test]
    fn a_missed_answer_does_not_make_the_next_one_a_reminder() {
        let mut e = Episodes::default();
        let prices = |at| turn(1, at, Act::AskWh(lingua::english::Wh::HowMuch), Act::Assert, "How much?", "It costs 2 coins.");
        let (_, pending) = e.word(prices(10));
        e.delivered(pending, false);
        assert_eq!(e.turn(prices(20)), "It costs 2 coins.");
        let (_, pending) = e.word(Turn { text: "It costs 3 coins.".into(), ..prices(30) });
        e.delivered(pending, false);
        assert_eq!(e.turn(prices(40)), "As I said, it costs 2 coins.");
    }

    #[test]
    fn a_question_answered_the_same_is_as_said_and_a_changed_answer_is_not() {
        let mut e = Episodes::default();
        let ask = Act::AskWh(lingua::english::Wh::HowMuch);
        let a = e.turn(turn(1, 10, ask, Act::Assert, "How much is the bread?", "The bread costs 2 coins."));
        assert_eq!(a, "The bread costs 2 coins.");
        let b = e.turn(turn(1, 20, ask, Act::Assert, "how much is the BREAD", "The bread costs 2 coins."));
        assert_eq!(b, "As I said, the bread costs 2 coins.");
        let c = e.turn(turn(1, 30, ask, Act::Assert, "How much is the bread?", "The bread costs 3 coins."));
        assert_eq!(c, "The bread costs 3 coins.", "a new answer is not as said");
        let d = e.turn(Turn { plain: false, ..turn(1, 40, ask, Act::Assert, "How much is the bread?", "What is bread?") });
        assert_eq!(d, "What is bread?", "a repair is left as it is");
    }

    #[test]
    fn a_refusal_ends_the_talk_as_refused_or_a_quarrel() {
        let mut e = Episodes::default();
        e.turn(turn(1, 10, Act::Request, Act::Refuse, "give me bread", "No."));
        e.turn(Turn { haggled: 2, ..turn(2, 20, Act::Request, Act::Refuse, "give me bread", "No.") });
        e.settle(&[], GameTime(100));
        let ends: Vec<Ending> = e.of(ME, YOU).iter().map(|x| x.ending).collect();
        assert_eq!(ends, vec![Ending::Refused, Ending::Quarrel]);
    }

    #[test]
    fn a_talk_the_resident_ended_is_left_and_one_it_never_spoke_in_is_kept() {
        let mut e = Episodes::default();
        e.turn(turn(1, 10, Act::Greet, Act::Greet, "hello", "Hello."));
        e.left(1, ME);
        e.heard(2, ME, PersonId(3), GameTime(20), &[]);
        e.settle(&[], GameTime(100));
        assert_eq!(e.of(ME, YOU)[0].ending, Ending::Left);
        assert_eq!(e.of(ME, PersonId(3))[0].ending, Ending::WalkedAway);
        assert!(e.of(ME, PersonId(3))[0].asked.is_empty());
    }
}
