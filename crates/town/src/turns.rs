//! Turns (packet OC, docs/dialogs/organic.md; the switch `Organic.turns`).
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
}

#[derive(Clone, Copy, Debug)]
struct Run {
    me: PersonId,
    to: PersonId,
    conv: u32,
    n: u32,
    last: GameTime,
}

/// What the residents still owe in turns.
#[derive(Clone, Debug, Default)]
pub struct Turns {
    items: Vec<Item>,
    runs: Vec<Run>,
    walked: Vec<(PersonId, PersonId, GameTime)>,
    woken: Vec<(PersonId, GameTime)>,
    said_more: Vec<(PersonId, PersonId, Concept, u64)>,
    /// Residents who said a leave-taking and whose body has not been sent yet (drained the same tick).
    gone: Vec<(PersonId, Leaving)>,
}

/// The act of a line, read without a context: whether the other asks something.
pub fn act_of(text: &str) -> Option<Act> {
    Engine.analyze(text, &LanguageContext::everything()).readings.first().map(|r| r.utt.act)
}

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
    if n >= 2 && reply::willing_toward(me, to, g) < GRUDGE {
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
    }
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

/// What more `me` holds on the topic of the answer it just gave, if anything: the stock of the thing
/// whose price it named, as it holds it (`reply::own_things`, the stock the price was asked of), said as the composer words it.
pub fn more(me: PersonId, said: &lingua::english::Utterance, g: &Ground) -> Option<(Concept, String)> {
    let c = said.content.as_ref()?;
    if said.act != Act::Assert || c.pred != Concept::Cost {
        return None;
    }
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let kind = reply::kind_for(concept, me, g, true)?;
    let n: u32 = reply::own_things(g, me, kind).iter().map(|m| u32::from(m.1)).sum();
    if n == 0 {
        return None;
    }
    let plan = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).qty(n).plan();
    let words = Engine.realize(&plan, &LanguageContext::everything()).text;
    Some((concept, lead::afterthought(&words)))
}

/// A plan for the lines that are no answer to anything: the text says it, the plan only names the act.
pub fn plan_of(kind: Kind) -> lingua::english::SpeechPlan {
    Say::bare(match kind {
        Kind::Prompt | Kind::Return => Act::AskIf,
        Kind::Close => Act::Exclaim,
        Kind::After => Act::Assert,
        Kind::Leave(_) => Act::Farewell,
        Kind::Woken => Act::Refuse,
    })
    .plan()
}

impl Turns {
    /// Nothing is owed or kept.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.runs.is_empty() && self.walked.is_empty() && self.woken.is_empty() && self.said_more.is_empty()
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
        self.items.iter().any(|i| i.kind == Kind::Woken)
    }

    fn push(&mut self, i: Item) {
        self.items.push(i);
        if self.items.len() > ITEMS_MAX {
            self.items.remove(0);
        }
    }

    /// A resident asked a question of someone who is not a resident: it will prompt and close it.
    pub fn asked(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, text: &str, topic: Option<Concept>, waits: (u64, u64)) {
        self.items.retain(|i| !(i.me == me && i.to == to && matches!(i.kind, Kind::Prompt | Kind::Close | Kind::Return)));
        let first = now.plus(waits.0);
        let base = Item { me, to, kind: Kind::Prompt, due: first, because, text: text.to_string(), topic };
        self.push(base.clone());
        self.push(Item { kind: Kind::Close, due: first.plus(waits.1), ..base });
    }

    /// `speaker` said a line (to `to`, if anyone): what was owed to it is settled. A line that asks
    /// something instead of answering cuts the resident's question off, and it is returned to once.
    pub fn heard(&mut self, speaker: PersonId, asks: bool, now: GameTime) {
        let mut back: Vec<Item> = Vec::new();
        self.items.retain(|i| {
            if i.to != speaker || !matches!(i.kind, Kind::Prompt | Kind::Close | Kind::After) {
                return true;
            }
            // The question may already have been prompted; either way it is returned to once.
            if asks && i.kind != Kind::After && !back.iter().any(|b| b.me == i.me) {
                back.push(Item { kind: Kind::Return, due: now.plus(RETURN_AFTER), ..i.clone() });
            }
            false
        });
        for b in back {
            self.push(b);
        }
    }

    /// A line was said to a sleeping resident: it will answer, once, curtly.
    pub fn woke(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64) {
        if self.items.iter().any(|i| i.me == me && i.kind == Kind::Woken) {
            return;
        }
        self.push(Item { me, to, kind: Kind::Woken, due: now.plus(WOKEN_AFTER), because, text: String::new(), topic: None });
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

    /// `me` added a line on `concept` to `to`: not again today.
    pub fn note_more(&mut self, me: PersonId, to: PersonId, concept: Concept, day: u64) {
        self.said_more.retain(|m| m.3 == day);
        self.said_more.push((me, to, concept, day));
    }

    /// Whether `me` has added a line on `concept` to `to` today.
    pub fn said_more(&self, me: PersonId, to: PersonId, concept: Concept, day: u64) -> bool {
        self.said_more.iter().any(|m| *m == (me, to, concept, day))
    }

    /// Plans an afterthought of `me` to `to` a few seconds after its answer: `rest` is what it adds,
    /// and whether it does is a draw by how talkative it is (`gossip`, 0 to 100).
    pub fn plan_more(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64, concept: Concept, rest: String, seed: u64, gossip: u8) -> bool {
        if self.said_more(me, to, concept, now.day()) {
            return false;
        }
        if draw_below(seed, stream::TALK, u64::from(me.0), SALT ^ because, 0, 100) >= u32::from(gossip) {
            return false;
        }
        let wait = AFTER_MIN + u64::from(draw_below(seed, stream::TALK, u64::from(me.0), SALT ^ 0x41 ^ because, 1, AFTER_SPREAD as u32));
        self.items.retain(|i| !(i.me == me && i.to == to && i.kind == Kind::After));
        self.note_more(me, to, concept, now.day());
        self.push(Item { me, to, kind: Kind::After, due: now.plus(wait), because, text: rest, topic: Some(concept) });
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
        self.push(Item { me, to, kind: Kind::Leave(why), due: now.plus(WOKEN_AFTER), because, text: String::new(), topic: None });
    }

    /// `me` said a leave-taking for `why`: its body is to go to work or to food.
    pub fn note_gone(&mut self, me: PersonId, why: Leaving) {
        self.gone.push((me, why));
    }

    /// The residents to send on their way, once.
    pub fn take_gone(&mut self) -> Vec<(PersonId, Leaving)> {
        std::mem::take(&mut self.gone)
    }

    /// `me` has left the talk with `to` and does not take it up until `until`.
    pub fn walk_on(&mut self, me: PersonId, to: PersonId, until: GameTime) {
        self.walked.retain(|w| !(w.0 == me && w.1 == to));
        self.walked.push((me, to, until));
        self.runs.retain(|r| !(r.me == me && r.to == to));
    }

    /// Whether `me` has left the talk with `to` and is not answering yet.
    pub fn walking(&self, me: PersonId, to: PersonId, now: GameTime) -> bool {
        self.walked.iter().any(|&(a, b, until)| a == me && b == to && now < until)
    }

    /// Forgets what has run out.
    pub fn tidy(&mut self, now: GameTime) {
        self.walked.retain(|w| now < w.2);
        self.woken.retain(|w| now.since(w.1) < WOKEN_GAP);
    }

    /// Takes the lines whose time has come, in the order of their time.
    pub fn take_due(&mut self, now: GameTime) -> Vec<Item> {
        let (mut due, keep): (Vec<Item>, Vec<Item>) = std::mem::take(&mut self.items).into_iter().partition(|i| i.due <= now);
        self.items = keep;
        due.sort_by_key(|i| (i.due, i.me.0, i.to.0));
        due
    }

    /// Puts a line back, due later (the floor is held by another).
    pub fn put_back(&mut self, mut i: Item, until: GameTime) {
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
        }
        for r in &self.runs {
            h.u32(r.me.0).u32(r.to.0).u32(r.conv).u32(r.n).u64(r.last.0);
        }
        for w in &self.walked {
            h.u32(w.0 .0).u32(w.1 .0).u64(w.2 .0);
        }
        for w in &self.woken {
            h.u32(w.0 .0).u64(w.1 .0);
        }
        for m in &self.said_more {
            h.u32(m.0 .0).u32(m.1 .0).bytes(format!("{:?}", m.2).as_bytes()).u64(m.3);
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
        x.heard(YOU, false, t(5));
        assert!(x.is_empty(), "answered");
        x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
        x.heard(YOU, true, t(5));
        assert_eq!(x.items().len(), 1);
        assert_eq!(x.items()[0].kind, Kind::Return);
        assert_eq!(x.items()[0].due, t(5 + RETURN_AFTER));
        x.heard(YOU, true, t(8));
        assert_eq!(x.items().len(), 1, "a topic is returned to once: the next line does not make another return");
        // Also when the prompt has been said already and only the closing is left.
        let mut y = Turns::default();
        y.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
        y.take_due(t(20));
        y.heard(YOU, true, t(30));
        assert_eq!(y.items().iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Return]);
        let back = x.take_due(t(100));
        assert_eq!(back[0].text, "Do you want bread?");
        assert!(x.is_empty());
    }

    #[test]
    fn a_line_of_another_does_not_settle_what_is_owed_to_you() {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Well?", None, (20, 40));
        x.heard(PersonId(3), false, t(5));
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
    fn a_resident_who_left_does_not_take_the_talk_up_for_a_while() {
        let mut x = Turns::default();
        x.walk_on(ME, YOU, t(WALKED_FOR));
        assert!(x.walking(ME, YOU, t(10)) && !x.walking(ME, YOU, t(WALKED_FOR)) && !x.walking(YOU, ME, t(10)));
        x.tidy(t(WALKED_FOR));
        assert!(x.is_empty());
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
    fn an_afterthought_is_made_once_a_day_for_a_topic_and_only_by_the_talkative() {
        let mut x = Turns::default();
        assert!(!x.plan_more(ME, YOU, t(0), 1, Concept::Bread, "Oh, and I have 5 loaves.".into(), 1, 0), "a silent one adds nothing");
        assert!(x.plan_more(ME, YOU, t(0), 1, Concept::Bread, "Oh, and I have 5 loaves.".into(), 1, 100));
        assert!(!x.plan_more(ME, YOU, t(1), 2, Concept::Bread, "Oh, and I have 5 loaves.".into(), 1, 100), "not twice");
        let i = &x.items()[0];
        assert!((t(AFTER_MIN)..=t(AFTER_MIN + AFTER_SPREAD)).contains(&i.due));
        // The other speaking first takes it back.
        x.heard(YOU, false, t(2));
        assert!(x.is_empty() || x.items().iter().all(|i| i.kind != Kind::After));
    }

    #[test]
    fn a_state_kept_is_hashed_and_nothing_is_not() {
        let mut a = Hash64::new();
        let mut x = Turns::default();
        x.hash_into(&mut a);
        assert_eq!(a.finish(), Hash64::new().finish());
        x.walk_on(ME, YOU, t(5));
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
            quote: None,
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
}
