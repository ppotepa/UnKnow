//! The people of a town as the Overmind sees them, and one exchange of a talk
//! from the move to the operations carried out.

use crate::affect::{self, Affect, AffectStore, Appraisal, Social};
use crate::apply::{apply, Book, Done, Note};
use crate::op::Op;
use crate::said::{bears_on, claim_of, clashes};
use crate::past::{past, web, Roots};
use crate::town::{impression, Town};
use crate::trade::Deal;
use crate::Policy;
use kernel::{chance, draw, draw_below, stream, GameTime, Hash64, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{Held, Minds};
use talk::{contest, read, weigh, Act, Move, Outcome, Reading, Standing, Talk, Tone, Weight};
use world::items::{stock_for, wanted_by, Holdings};
use world::{kind_code, About, Attribute, Evidence, Frame, Mode, Relation, Sheet, Temperament, Tension, Verb, World};

/// What does not change about a person during a talk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Persona {
    pub sheet: Sheet,
    pub temperament: Temperament,
}

/// Everything one mind faces at one moment, built by the engine.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Situation {
    /// The mind that decides.
    pub me: PersonId,
    pub sheet: Sheet,
    pub temperament: Temperament,
    pub tension: Tension,
    /// How I stand toward the speaker. For a stranger, the town's view as my temperament takes it.
    pub toward: Relation,
    /// False when I never met the speaker.
    pub met: bool,
    /// The town's view of the speaker, from -50 to 50.
    pub view: i8,
    /// The move I face. Its actor is the speaker.
    pub mv: Move,
    pub reading: Reading,
    pub weight: Weight,
    pub outcome: Outcome,
    /// The person the move is about, if any, and how I stand toward them.
    pub about: Option<(PersonId, Relation)>,
    /// What I believe that bears on the move, strongest first. For a question
    /// without a topic: what I could tell that the speaker does not hold.
    pub bears: Vec<Held>,
    /// The locality's mood.
    pub mood: Tension,
    /// Others who heard the move.
    pub earshot: Vec<PersonId>,
    /// True when I only overheard it.
    pub overheard: bool,
    /// What reached me of the move's topic: the whole of it, or less of it
    /// when I overheard it from the edge of earshot.
    pub heard: Option<Frame>,
    /// Where the talk takes place, and the day.
    pub place: PlaceId,
    pub today: u32,
    /// The bargain on the table, when the move is an offer to trade.
    pub deal: Option<Deal>,
    /// How many of the deal's item I hold, whether my trade has a use for it, and my coins.
    pub stock: u16,
    pub wants: bool,
    pub purse: u32,
    /// How high the speaker stands in the town, 0 to 100.
    pub rank: u8,
    /// True when the speaker kept me waiting past my ease before this move (packet LIVE).
    pub kept: bool,
}

/// What the engine tells the Overmind about the moment of one exchange.
pub struct Moment<'a> {
    pub now: GameTime,
    pub seed: u64,
    pub mood: Tension,
    pub place: PlaceId,
    /// Everybody's tension, indexed by person; operations change it here.
    pub tension: &'a mut [Tension],
    /// People near enough that they might hear, with their distance in steps.
    pub near: &'a [(PersonId, u32)],
    /// The bargain the move puts on the table, if it is an offer to trade.
    pub deal: Option<Deal>,
}

/// What one exchange came to.
#[derive(Clone, Debug)]
pub struct Exchange {
    /// The move that was made.
    pub mv: Move,
    /// How the move read and weighed, as the situations were built from them.
    pub reading: Reading,
    pub weight: Weight,
    /// Who overheard, in the order of `heard`.
    pub earshot: Vec<PersonId>,
    pub outcome: Outcome,
    /// The listener's operations as carried out.
    pub done: Vec<Done>,
    /// Each overhearer's operations.
    pub heard: Vec<(PersonId, Vec<Done>)>,
    /// The speaker's own operations: how the answer sat with them.
    pub own: Vec<Done>,
    /// True when the talk is over.
    pub ended: bool,
    /// Every decision of the exchange as `record` wants it: the listener, each
    /// overhearer, then the speaker, with the operations chosen.
    pub log: Vec<(Situation, Vec<Op>)>,
}

impl Exchange {
    /// `reply`, the topic as a claim.
    pub fn reply_claim(&self) -> Option<(Act, Tone, Option<Claim>)> {
        self.reply().map(|(act, tone, topic)| (act, tone, topic.as_ref().map(claim_of)))
    }

    /// The listener's answer: the first `Say` carried out.
    pub fn reply(&self) -> Option<(Act, Tone, Option<Frame>)> {
        self.done.iter().find_map(|d| match d.op {
            Op::Say { act, tone, topic } => Some((act, tone, topic)),
            _ => None,
        })
    }
}

/// Whether a person `steps` away with these Senses catches what was said. Always within one step.
pub fn hears(seed: u64, who: PersonId, steps: u32, senses: u8, salt: u64) -> bool {
    let p = (50 + senses as i32 * 8 - steps as i32 * 12).clamp(0, 95);
    steps <= 1 || chance(seed, stream::TALK, who.0 as u64, 0x4845_4152, salt, Unit::from_percent(p as u8))
}

/// The people of one town: who they are, what they believe, and the town's talk.
#[derive(Clone, Debug)]
pub struct Society {
    pub people: Vec<Persona>,
    pub minds: Minds,
    pub town: Town,
    /// What each person holds.
    pub goods: Vec<Holdings>,
    /// Each person's health, 0 to 100.
    pub health: Vec<u8>,
    /// Each person's trade, which decides what they sell and buy; empty for none.
    pub trades: Vec<String>,
    /// The town's common store: what people gave to it.
    pub common: Holdings,
    /// Feelings and the side fields of relations, when the affect model is on; `None` keeps
    /// the society exactly as it was (see `affect`).
    pub affect: Option<AffectStore>,
    /// How many of each item `apply` made from nothing (the spoils of a take) and used up (food and
    /// potions), counted since the start. Read by checks of the totals; never hashed or saved.
    pub flow: Flow,
}

/// What `apply` made and used up, per item (see `Society::flow`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Flow {
    /// Indexed by `Item as usize`.
    pub made: [u64; 10],
    pub used: [u64; 10],
}

impl Society {
    /// A society with no past.
    pub fn new(people: Vec<Persona>) -> Society {
        let n = people.len();
        Society { people, minds: Minds::new(n), town: Town::new(), goods: vec![Holdings::default(); n], health: vec![100; n], trades: vec![String::new(); n], common: Holdings::default(), affect: None, flow: Flow::default() }
    }

    /// What `apply` may change, with everybody's tension from the engine.
    pub fn book<'a>(&'a mut self, tension: &'a mut [Tension]) -> Book<'a> {
        Book { minds: &mut self.minds, town: &mut self.town, tension, goods: &mut self.goods, health: &mut self.health, people: &mut self.people, common: &mut self.common, affect: self.affect.as_mut() }
    }

    /// The people of a generated world, the player last, with a past drawn
    /// from the seed and the town's talk gathered from it.
    pub fn from_world(world: &World, player: Persona, now: GameTime) -> Society {
        let mut people: Vec<Persona> = world.people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect();
        people.push(player);
        let mut s = Society::new(people);
        let kinds: Vec<u8> = world.people.iter().map(|p| kind_code(&p.trade)).collect();
        s.minds.set_kinds(&kinds);
        let roots: Vec<Roots> = world.people.iter().map(|p| Roots { home: p.home, work: p.work }).collect();
        past(&roots, &mut s.minds, world.params.seed, now);
        let trades: Vec<&str> = world.people.iter().map(|p| p.trade.as_str()).collect();
        let temps: Vec<Temperament> = world.people.iter().map(|p| p.temperament).collect();
        web(&roots, &trades, &temps, &mut s.minds, world.params.seed, now);
        s.town = Town::gather(&s.minds, s.people.len());
        for (i, p) in world.people.iter().enumerate() {
            let held = &mut s.goods[i];
            held.coins = 10 + draw_below(world.params.seed, stream::TALK, i as u64, 0x434F_494E, 0, 31);
            for &(item, n) in stock_for(&p.trade) {
                held.add(item, n);
            }
            s.trades[i] = p.trade.clone();
        }
        s
    }

    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u64(self.minds.hash()).u64(self.town.hash());
        self.common.hash_into(&mut h);
        for (i, held) in self.goods.iter().enumerate() {
            held.hash_into(&mut h);
            h.u8(self.health[i]).bytes(&self.people[i].sheet.skills).bytes(&self.people[i].sheet.practice);
        }
        if let Some(a) = &self.affect {
            h.bytes(b"affect");
            a.hash_into(&mut h);
        }
        h.finish()
    }

    // ---- affect (packet E1); everything here does nothing while `affect` is `None` ----

    /// Turns the affect model on: everyone starts at the rest of their temperament.
    pub fn enable_affect(&mut self) {
        if self.affect.is_none() {
            let temps: Vec<Temperament> = self.people.iter().map(|p| p.temperament).collect();
            self.affect = Some(AffectStore::new(&temps));
        }
    }

    /// True when the affect model is on.
    pub fn affect_on(&self) -> bool {
        self.affect.is_some()
    }

    /// The full state of a person, assembled from `tension` (which `sim` holds) and their feelings.
    pub fn affect_of(&self, who: PersonId, tension: Tension) -> Option<Affect> {
        let f = self.affect.as_ref()?.feelings.get(who.index())?;
        Some(Affect::assemble(tension, f))
    }

    /// How `me` holds `other`, assembled from the town's relation and the side store.
    pub fn relation_view(&self, me: PersonId, other: PersonId) -> Option<affect::Relation> {
        Some(self.affect.as_ref()?.view(&self.minds, me, other))
    }

    /// Tells the affect store the game time, which dates the events that come without one.
    /// Does nothing while the affect model is off.
    pub fn set_clock(&mut self, now: kernel::GameTime) {
        if let Some(a) = self.affect.as_mut() {
            a.set_clock(now);
        }
    }

    /// Replaces a person's feelings, as a controlled change.
    pub fn set_feelings(&mut self, who: PersonId, f: affect::Feelings) {
        if let Some(slot) = self.affect.as_mut().and_then(|a| a.feelings.get_mut(who.index())) {
            *slot = f;
        }
    }

    /// One appraisal for `who`; returns the tension to store (unchanged while affect is off).
    pub fn feel(&mut self, who: PersonId, a: &Appraisal, toward: Option<PersonId>, tension: Tension) -> Tension {
        let Some(store) = self.affect.as_mut() else { return tension };
        let Some(p) = self.people.get(who.index()) else { return tension };
        let mut t = tension;
        store.feel(&mut self.minds, &p.temperament, who, a, toward, &mut t);
        t
    }

    /// A social act done to `who` by `by`; returns the tension to store.
    pub fn feel_social(&mut self, who: PersonId, social: Social, by: Option<PersonId>, intensity: Unit, tension: Tension) -> Tension {
        self.feel(who, &affect::social_appraisal(social, by, intensity), by, tension)
    }

    /// Lets `minutes` pass for one person's feelings. Tension recovers in `sim` by itself.
    pub fn recover_feelings(&mut self, who: PersonId, minutes: u32) {
        let (Some(store), Some(p)) = (self.affect.as_mut(), self.people.get(who.index())) else { return };
        if let Some(f) = store.feelings.get_mut(who.index()) {
            f.recover(minutes, &p.temperament);
        }
        store.recover_relations(who, minutes);
    }

    /// True when a person's feelings are not at the rest of their temperament, or the fear,
    /// hostility or dependency they hold toward someone has not faded.
    pub fn stirred(&self, who: PersonId) -> bool {
        match (self.affect.as_ref().and_then(|a| a.feelings.get(who.index())), self.people.get(who.index())) {
            (Some(f), Some(p)) => *f != affect::Feelings::rest(&p.temperament) || self.affect.as_ref().is_some_and(|a| a.relations_stirred(who)),
            _ => false,
        }
    }

    /// 0 to 100, how ready the person is to talk; `None` while affect is off.
    pub fn willing_to_talk(&self, who: PersonId, tension: Tension) -> Option<u8> {
        self.affect_of(who, tension).map(|a| a.willing_to_talk())
    }

    /// 0 to 100, how long the person bears a talk; `None` while affect is off.
    pub fn patience(&self, who: PersonId, tension: Tension) -> Option<u8> {
        self.affect_of(who, tension).map(|a| a.patience())
    }

    /// 0 to 100, how little it takes the person to cut in; `None` while affect is off.
    pub fn interrupt_threshold(&self, who: PersonId, tension: Tension) -> Option<u8> {
        self.affect_of(who, tension).map(|a| a.interrupt_threshold())
    }

    /// How `me` stands toward `other`, and whether they ever met.
    pub fn standing(&self, me: PersonId, other: PersonId) -> (Relation, bool) {
        let r = self.minds.relation(me, other);
        if r.familiarity > 0 {
            (r, true)
        } else {
            (impression(self.town.view(other), &self.people[me.index()].temperament), false)
        }
    }

    /// True when a frame of a deed is false as far as the engine knows: nobody
    /// holds it as their own doing or undergoing.
    pub fn known_false(&self, claim: &Frame) -> bool {
        self.known_false_claim(&claim_of(claim))
    }

    /// `known_false` of a claim: read from its view.
    pub fn known_false_claim(&self, claim: &Claim) -> bool {
        let f = claim.view();
        f.is_deed() && (0..self.people.len()).all(|i| self.minds.held(PersonId(i as u32), claim).is_none_or(|b| b.evidence != Evidence::Own))
    }

    /// The person a claim is about, seen from `me`: for "how do I feel about X", X.
    fn about(me: PersonId, topic: Option<&Claim>) -> Option<PersonId> {
        let c = topic?.view();
        if c.verb == Verb::Feel && c.doer() == Some(me) {
            c.done_to()
        } else {
            c.subject()
        }
    }

    /// What `me` believes that bears on the move. A belief is converted to a claim only when
    /// the views leave it open: the cheap tests of the views come first.
    fn bears(&self, me: PersonId, mv: &Move, topic: Option<&Claim>, about: Option<PersonId>) -> Vec<Held> {
        let mine = self.minds.held_of(me);
        let mut list: Vec<Held> = match topic {
            None if mv.act == Act::Ask => mine.iter().filter(|b| self.minds.held(mv.actor, &b.claim).is_none()).cloned().collect(),
            None => Vec::new(),
            Some(t) => {
                let tv = t.view();
                mine.iter()
                    .filter(|b| {
                        let h = b.claim.view();
                        self.minds.fits(h, tv) || h.belies(tv) || about.is_some_and(|p| h.involves(p)) || (may_meet(h, tv) && bears_on(&self.minds, &b.claim, t, about))
                    })
                    .cloned()
                    .collect()
            }
        };
        // Strongest first; ties by claim so that the order is fixed (a claim orders by its view).
        list.sort_by(|a, b| b.confidence.cmp(&a.confidence).then(a.claim.cmp(&b.claim)));
        list.truncate(6);
        list
    }

    /// Builds the situation of `me` facing a move that was weighed.
    pub fn situation(&self, me: PersonId, mv: Move, reading: Reading, weight: Weight, outcome: Outcome, m: &Moment) -> Situation {
        let topic = mv.topic.clone();
        self.situation_of(me, &mv, topic.as_ref(), reading, weight, outcome, m)
    }

    #[allow(clippy::too_many_arguments)]
    /// `situation` with the topic already a claim, converted once by the caller.
    fn situation_of(&self, me: PersonId, mv: &Move, topic: Option<&Claim>, reading: Reading, weight: Weight, outcome: Outcome, m: &Moment) -> Situation {
        let (toward, met) = self.standing(me, mv.actor);
        let about_who = Society::about(mv.target, topic);
        let persona = self.people[me.index()];
        let held = self.goods[me.index()];
        let item = m.deal.map(|d| d.item);
        Situation {
            me,
            sheet: persona.sheet,
            temperament: persona.temperament,
            tension: m.tension[me.index()],
            toward,
            met,
            view: self.town.view(mv.actor),
            mv: mv.clone(),
            reading,
            weight,
            outcome,
            about: about_who.map(|p| (p, self.minds.relation(me, p))),
            bears: self.bears(me, mv, topic, about_who),
            mood: m.mood,
            earshot: Vec::new(),
            overheard: me != mv.target,
            heard: mv.topic.as_ref().map(|c| *c.view()),
            place: m.place,
            today: m.now.day() as u32,
            deal: m.deal,
            stock: item.map_or(0, |i| held.count(i)),
            wants: item.is_some_and(|i| wanted_by(&self.trades[me.index()], i)),
            purse: held.coins,
            rank: self.standing_of(mv.actor),
            kept: false,
        }
    }

    /// One exchange: read, weigh, contest, decide, apply; then the same for each
    /// overhearer. The talk records it. A move the talk does not admit changes nothing.
    pub fn exchange(&mut self, policy: &mut dyn Policy, talk: &mut Talk, mv: Move, m: &mut Moment) -> Option<Exchange> {
        self.exchange_kept(policy, talk, mv, m, false)
    }

    /// `exchange`, where `kept` says the one addressed was kept waiting past their ease
    /// before the move (packet LIVE); only their own situation carries it.
    pub fn exchange_kept(&mut self, policy: &mut dyn Policy, talk: &mut Talk, mv: Move, m: &mut Moment, kept: bool) -> Option<Exchange> {
        if mv.actor.index() >= self.people.len() || mv.target.index() >= self.people.len() || m.tension.len() < self.people.len() {
            return None;
        }
        if !talk.admits(&mv) {
            return None;
        }
        let salt = m.now.0.wrapping_mul(16).wrapping_add(talk.exchanges() as u64);
        let earshot: Vec<PersonId> = m
            .near
            .iter()
            .filter(|(p, steps)| *p != mv.actor && *p != mv.target && hears(m.seed, *p, *steps, self.sense(*p), salt))
            .map(|(p, _)| *p)
            .collect();
        let topic = mv.topic.clone();
        let topic_false = topic.as_ref().is_some_and(|c| self.known_false_claim(c));
        let reading = read(&mv, topic_false, earshot.len().min(255) as u8);
        let (relation, _) = self.standing(mv.target, mv.actor);
        let standing = Standing {
            relation,
            tension: m.tension[mv.target.index()],
            temperament: self.people[mv.target.index()].temperament,
            mood: m.mood.level(),
            pushed: talk.pushed(mv.topic.as_ref()),
            contradicts: topic.as_ref().is_some_and(|t| self.minds.held_of(mv.target).iter().any(|b| may_meet(b.claim.view(), t.view()) && clashes(&b.claim, t))),
        };
        let speaker = self.people[mv.actor.index()].sheet;
        let listener = self.people[mv.target.index()].sheet;
        let weight = weigh(&mv, &reading, &speaker, m.tension[mv.actor.index()], &listener, &standing);
        let roll = draw(m.seed, stream::TALK, mv.actor.0 as u64, mv.target.0 as u64, salt) as u16;
        let outcome = contest(weight, roll, speaker.attribute(Attribute::Fortune));

        if let Some(store) = self.affect.as_mut() {
            store.set_clock(m.now);
        }
        if self.affect.is_some() {
            self.feel_move(&mv, standing.contradicts, reading.honest, &earshot, m);
        }
        let mut s = self.situation_of(mv.target, &mv, topic.as_ref(), reading, weight, outcome, m);
        s.kept = kept;
        s.earshot = earshot.clone();
        let mut log = Vec::new();
        let done = self.decide_and_apply(policy, &s, m, &mut log);
        let mut heard = Vec::new();
        for &p in &earshot {
            let mut o = self.situation_of(p, &mv, topic.as_ref(), reading, weight, outcome, m);
            o.earshot = earshot.clone();
            let steps = m.near.iter().find(|n| n.0 == p).map_or(0, |n| n.1);
            o.heard = topic.as_ref().map(|t| self.caught(t, p, steps, m, salt));
            heard.push((p, self.decide_and_apply(policy, &o, m, &mut log)));
        }
        let mut own = self.situation_of(mv.actor, &mv, topic.as_ref(), reading, weight, outcome, m);
        own.overheard = false;
        let reply = done.iter().find_map(|d| match (d.op, d.note) {
            (Op::Say { act, .. }, Note::Done) => Some(act),
            _ => None,
        });
        let ops = policy.react(&own, reply);
        let done_own = self.carried(&ops, &own, m);
        log.push((own, ops));
        let own = done_own;
        let changed = done.iter().any(|d| d.changed());
        talk.note(&mv, outcome, changed);
        let ended = talk.over() || done.iter().any(|d| d.op == Op::End && d.note != Note::Dropped);
        Some(Exchange { mv, reading, weight, earshot, outcome, done, heard, own, ended, log })
    }

    /// How a move lands, when the affect model is on: the one it is made to feels an insult, a
    /// threat, a lie they can tell is one, or praise; those in earshot feel the harsh ones at
    /// a quarter of the weight.
    fn feel_move(&mut self, mv: &Move, contradicts: bool, honest: bool, earshot: &[PersonId], m: &mut Moment) {
        let social = match mv.act {
            Act::Insult => Social::Insult,
            Act::Threaten => Social::Threat,
            Act::Praise => Social::Praise,
            Act::Tell | Act::Gossip | Act::Confirm if !honest && contradicts => Social::Lie,
            _ => return,
        };
        let i = mv.target.index();
        m.tension[i] = self.feel_social(mv.target, social, Some(mv.actor), Unit::from_percent(60), m.tension[i]);
        if social != Social::Praise {
            for &p in earshot {
                m.tension[p.index()] = self.feel_social(p, social, Some(mv.actor), Unit::from_percent(15), m.tension[p.index()]);
            }
        }
    }

    /// Carries out operations a person decides alone, outside any talk, such as using an item.
    pub fn alone(&mut self, who: PersonId, ops: &[Op], m: &mut Moment) -> Vec<Done> {
        let mv = Move { actor: who, target: who, act: Act::Give, tone: Tone::Plain, topic: None };
        let s = self.situation(who, mv.clone(), read(&mv, false, 0), Weight { power: 0, resistance: 0 }, Outcome::Yields, m);
        self.carried(ops, &s, m)
    }

    /// `apply`, then the tally of what it made and used up.
    fn carried(&mut self, ops: &[Op], s: &Situation, m: &mut Moment) -> Vec<Done> {
        let done = apply(ops, s, &mut self.book(m.tension), m.now);
        for d in &done {
            match (d.op, d.note) {
                (Op::Take { item, n, .. }, Note::Done | Note::Clamped) => self.flow.made[item as usize] += u64::from(n),
                (Op::Use { item, .. }, Note::Done) if matches!(item.kind(), world::items::Kind::Food | world::items::Kind::Potion) => self.flow.used[item as usize] += 1,
                _ => {}
            }
        }
        done
    }

    fn decide_and_apply(&mut self, policy: &mut dyn Policy, s: &Situation, m: &mut Moment, log: &mut Vec<(Situation, Vec<Op>)>) -> Vec<Done> {
        let ops = policy.decide(s);
        let done = self.carried(&ops, s, m);
        log.push((s.clone(), ops));
        done
    }

    fn sense(&self, p: PersonId) -> u8 {
        self.people[p.index()].sheet.attribute(Attribute::Senses)
    }

    /// What an overhearer `steps` away caught of a claim: all of it within a
    /// clear distance that sharp senses lengthen, less of it beyond. `heard` stays a frame.
    fn caught(&self, c: &Claim, who: PersonId, steps: u32, m: &Moment, salt: u64) -> Frame {
        let senses = self.sense(who);
        let clear = 2 + senses as u32 / 3;
        *self.minds.muffled_claim(c, steps.saturating_sub(clear), senses, know::Draw { seed: m.seed, who, salt }, m.now.day() as u32).view()
    }
}

/// False only when no rule of `covers` or `clashes` can hold between a held claim and a topic:
/// both need the same verb, except the rival incidents, which need two incident verbs, and
/// every rival rule needs two facts. The test of `bears_on` is run on the claims only past it.
fn may_meet(h: &Frame, t: &Frame) -> bool {
    let incident = |v: Verb| matches!(v, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin);
    h.verb == t.verb || (h.mode == Mode::Fact && t.mode == Mode::Fact && incident(h.verb) && incident(t.verb))
}

#[cfg(test)]
impl Society {
    /// Runs the affect part of a move as `exchange` does, for tests.
    pub(crate) fn feel_move_for_test(&mut self, mv: &Move, reading: &Reading, mut m: Moment) {
        if self.affect.is_some() {
            self.feel_move(mv, false, reading.honest, &[], &mut m);
        }
    }
}

#[cfg(test)]
mod bears_tests {
    use super::*;
    use know::fx::{Belief, FrameForms};

    /// The frame form of `bears` before 3S2d, kept as the oracle.
    fn old_bears(s: &Society, me: PersonId, mv: &Move, about: Option<PersonId>) -> Vec<Belief> {
        let mine = s.minds.beliefs(me);
        let mut list: Vec<Belief> = match mv.topic.as_ref().map(|c| *c.view()) {
            None if mv.act == Act::Ask => mine.iter().filter(|b| s.minds.holds(mv.actor, &b.claim).is_none()).copied().collect(),
            None => Vec::new(),
            Some(t) => mine
                .iter()
                .filter(|b| s.minds.fits(&b.claim, &t) || t.covers(&b.claim) || know::contradicts(&b.claim, &t) || b.claim.belies(&t) || about.is_some_and(|p| b.claim.involves(p)))
                .copied()
                .collect(),
        };
        list.sort_by(|a, b| b.confidence.cmp(&a.confidence).then(a.claim.cmp(&b.claim)));
        list.truncate(6);
        list
    }

    #[test]
    fn bears_is_the_frame_function_for_every_person_and_topic() {
        let (mut lists, mut nonempty) = (0usize, 0usize);
        for seed in [1u64, 2, 3] {
            let w = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
            let player = Persona { sheet: w.people[0].sheet, temperament: w.people[0].temperament };
            let s = Society::from_world(&w, player, GameTime(40 * GameTime::DAY + 12 * GameTime::HOUR));
            let n = s.people.len() as u32;
            let mut topics: Vec<Frame> = Vec::new();
            for i in 0..n {
                topics.extend(s.minds.held_of(PersonId(i)).iter().map(|b| *b.claim.view()));
            }
            topics.sort();
            topics.dedup();
            let step = (topics.len() / 40).max(1);
            for me in (0..n).map(PersonId) {
                let actor = PersonId((me.0 + 1) % n);
                for t in std::iter::once(None).chain(topics.iter().step_by(step).map(|t| Some(*t))) {
                    let mv = Move { actor, target: me, act: Act::Ask, tone: Tone::Plain, topic: t.as_ref().map(Claim::from_frame) };
                    let tc = t.as_ref().map(claim_of);
                    let about = Society::about(me, tc.as_ref());
                    let want = old_bears(&s, me, &mv, about);
                    assert_eq!(s.bears(me, &mv, tc.as_ref(), about).iter().map(Belief::from).collect::<Vec<_>>(), want, "{me:?} {t:?}");
                    lists += 1;
                    nonempty += usize::from(!want.is_empty());
                }
            }
        }
        assert!(nonempty > 100, "{nonempty} of {lists}");
    }
}
