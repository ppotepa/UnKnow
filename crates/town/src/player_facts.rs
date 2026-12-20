//! Memory of the player (masterplan 4S7): what the player says of themself (a name, where they come
//! from, a trade, a need, a promise) is kept per listener, with the teller, and passes between
//! villagers as hearsay; a villager who knows nothing of the player asks one open question.
//!
//! The claims are not `know::Held`: a `Held` is a `Claim`, whose view is a frame of twenty deed
//! verbs, and none of them says a name, a trade or a home ("I am a smith" is refused by
//! `Claim::try_from_message` as an unknown concept, as is a promise). So the town keeps them here, as
//! `Fact`s with the same fields a `Held` has (evidence, confidence, teller, hops, the day acquired).
//! A need is also kept as a `Held` by `hear.rs`, as before.
//!
//! What was said is kept as said: a fact told by the player has evidence `Told` and a confidence
//! below certainty, and is never entered as a truth of the world. Passed on, it is `Hearsay`, a
//! teller and a hop more, and three fifths of the teller's confidence less eight points a hop.
//! Nothing here is floating point or reads the clock.
use std::collections::BTreeMap;

use kernel::{GameTime, Hash64, PersonId};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Det, Reading, SpeechPlan, Time, Wh};
use world::Evidence;

/// The kinds of thing the player says of themself.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    Name,
    Origin,
    Trade,
    Need,
    Promise,
    /// "I am new here", "I just arrived" (decision 307).
    Arrival,
    /// "I am tired", "I feel sick": replaces the last state and lapses after a day.
    State,
    /// "I'm here to trade", "I came to find work", "I'm looking for X".
    Purpose,
    /// "My brother lives here", "I have a wife".
    Kin,
    /// "I'm a friend of Mira", "Mira sent me".
    Friend,
    /// "I am thirty years old".
    Age,
    /// "I can build", "I know how to bake".
    Skill,
    /// "I will leave tomorrow", "I plan to stay".
    Plan,
}

/// Whether a new fact of this kind replaces the held one of the same kind (name, trade, origin, age, state)
/// instead of adding to it (decision 307). Filled by card H4.
pub fn replaces(kind: Kind) -> bool {
    let _ = kind;
    todo!("H4")
}

/// What a line said, before it is kept.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Said {
    pub kind: Kind,
    /// The verb of a promise.
    pub pred: Option<Concept>,
    /// The trade, the thing needed or promised.
    pub concept: Option<Concept>,
    /// The name or the place said.
    pub text: String,
    /// When a promise is to be kept ("tomorrow").
    pub time: Time,
}

impl Said {
    fn same(&self, o: &Said) -> bool {
        self.kind == o.kind && self.pred == o.pred && self.concept == o.concept && self.text == o.text
    }
}

/// One thing held about a person, with how it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub said: Said,
    /// 0 to 100.
    pub percent: u8,
    pub evidence: Evidence,
    /// Who told it to the holder.
    pub teller: PersonId,
    /// 1 told by the one it is about, 2 and more passed on.
    pub hops: u8,
    pub acquired: GameTime,
    /// Said aloud to the one it is about.
    pub voiced: bool,
}

/// The open question a villager has put.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    pub day: u32,
    pub kind: Kind,
    pub at: GameTime,
}

/// What a line chosen for saying will do when it is said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pending {
    /// Pass fact `index` of the speaker about `subject` to a listener.
    Gossip { to: PersonId, subject: PersonId, index: usize, plan: SpeechPlan },
    /// Say fact `index` about `subject` to `subject`.
    Voice { subject: PersonId, index: usize, plan: SpeechPlan },
    /// Ask `subject` an open question.
    Ask { subject: PersonId, kind: Kind, plan: SpeechPlan },
}

impl Pending {
    fn plan(&self) -> &SpeechPlan {
        match self {
            Pending::Gossip { plan, .. } | Pending::Voice { plan, .. } | Pending::Ask { plan, .. } => plan,
        }
    }
}

/// Every resident's facts about each person who is not a resident, and what is waiting to be said.
#[derive(Clone, Debug, Default)]
pub struct PlayerFacts {
    held: BTreeMap<(u32, u32), Vec<Fact>>,
    asked: BTreeMap<(u32, u32), Asked>,
    pending: BTreeMap<u32, Vec<Pending>>,
}

/// A trade a person can say they have.
pub fn is_trade(c: Concept) -> bool {
    matches!(c, Concept::Baker | Concept::Smith | Concept::Farmer | Concept::Builder | Concept::Guard | Concept::Trader | Concept::Mayor | Concept::Cook)
}

/// What a reading says of its speaker, kind by kind. A line may say several. `name` is the name
/// the line gives, from the chat's own reading of it.
pub fn read(r: &Reading, name: Option<String>) -> Vec<Said> {
    let mut out = Vec::new();
    if let Some(n) = name {
        out.push(Said { kind: Kind::Name, pred: None, concept: None, text: n, time: Time::None });
    }
    let Some(c) = r.utt.content.as_ref() else { return out };
    let place = |a: &Arg| match a {
        Arg::Name(n) if place_ok(n) => Some(n.trim().to_string()),
        _ => None,
    };
    match (r.utt.act, c.pred) {
        (Act::Assert, Concept::Be) if c.agent == Arg::Speaker && !c.neg => {
            if let Arg::Thing { concept, .. } = &c.thing {
                if is_trade(*concept) {
                    out.push(Said { kind: Kind::Trade, pred: None, concept: Some(*concept), text: String::new(), time: Time::None });
                }
            }
        }
        // "My home is X".
        (Act::Assert, Concept::Be) if matches!(c.agent, Arg::Thing { concept: Concept::Home, .. }) && c.owner == Arg::Speaker && !c.neg => {
            if let Some(p) = place(&c.thing) {
                out.push(Said { kind: Kind::Origin, pred: None, concept: None, text: p, time: Time::None });
            }
        }
        // "I come from X", "I live in X".
        (Act::Assert, Concept::Come | Concept::Live) if c.agent == Arg::Speaker && !c.neg => {
            if let Some(p) = place(&c.place) {
                out.push(Said { kind: Kind::Origin, pred: None, concept: None, text: p, time: Time::None });
            }
        }
        (Act::Assert, Concept::Need) if c.agent == Arg::Speaker && !c.neg => {
            if let Arg::Thing { concept, .. } = &c.thing {
                out.push(Said { kind: Kind::Need, pred: None, concept: Some(*concept), text: String::new(), time: Time::None });
            }
        }
        (Act::Promise, pred) if c.agent == Arg::Speaker && !c.neg => {
            if let Arg::Thing { concept, .. } = &c.thing {
                out.push(Said { kind: Kind::Promise, pred: Some(pred), concept: Some(*concept), text: String::new(), time: c.time.clone() });
            }
        }
        _ => {}
    }
    out
}

fn place_ok(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n.chars().count() <= 24 && n.chars().all(|ch| ch.is_alphabetic() || matches!(ch, '\'' | '-' | ' '))
}

fn pct(p: i32) -> i32 {
    p.clamp(0, 100)
}

impl PlayerFacts {
    /// What `listener` holds of `subject`.
    pub fn of(&self, listener: PersonId, subject: PersonId) -> &[Fact] {
        self.held.get(&(listener.0, subject.0)).map_or(&[], Vec::as_slice)
    }

    /// Every subject `listener` holds something of.
    pub fn subjects(&self, listener: PersonId) -> Vec<PersonId> {
        let mut v: Vec<PersonId> = self.held.range((listener.0, 0)..=(listener.0, u32::MAX)).map(|(&(_, s), _)| PersonId(s)).collect();
        v.dedup();
        v
    }

    /// The open question last put to `subject` by `who`.
    pub fn asked(&self, who: PersonId, subject: PersonId) -> Option<Asked> {
        self.asked.get(&(who.0, subject.0)).copied()
    }

    /// A fact told by `subject` to `listener`: first-hand, 70 percent, moved by trust (-100 to 100) as a telling is
    /// in `hear.rs`. Told again, it is the same fact and is not doubled; it is renewed.
    pub fn keep(&mut self, listener: PersonId, subject: PersonId, said: Said, trust: i8, now: GameTime) {
        let t = i32::from(trust);
        let factor = if t >= 0 { 100 + 30 * t / 100 } else { 100 + 50 * t / 100 };
        let percent = pct(70 * factor / 100).clamp(5, 95) as u8;
        let fact = Fact { said, percent, evidence: Evidence::Told, teller: subject, hops: 1, acquired: now, voiced: false };
        self.put(listener, subject, fact);
        if let Some(a) = self.asked.get(&(listener.0, subject.0)) {
            let _ = a;
        }
    }

    fn put(&mut self, holder: PersonId, subject: PersonId, fact: Fact) {
        let list = self.held.entry((holder.0, subject.0)).or_default();
        match list.iter_mut().find(|f| f.said.same(&fact.said)) {
            // What was told first-hand outranks what was passed on; the same said again renews it.
            Some(old) if old.evidence == Evidence::Told && fact.evidence != Evidence::Told => {}
            Some(old) => {
                let voiced = old.voiced;
                *old = Fact { voiced, ..fact };
            }
            None => list.push(fact),
        }
    }

    /// `from` passes fact `index` about `subject` to `to`, as hearsay. None when `to` holds it already or it is too thin.
    pub fn pass_on(&mut self, from: PersonId, to: PersonId, subject: PersonId, index: usize, now: GameTime) -> Option<Fact> {
        let f = self.of(from, subject).get(index)?.clone();
        if f.hops >= 3 || f.percent < 20 || self.of(to, subject).iter().any(|g| g.said.same(&f.said)) {
            return None;
        }
        let percent = (i32::from(f.percent) * 3 / 5 - 8 * (i32::from(f.hops) - 1)).clamp(5, 95) as u8;
        let heard = Fact { said: f.said, percent, evidence: Evidence::Hearsay, teller: from, hops: f.hops + 1, acquired: now, voiced: false };
        self.put(to, subject, heard.clone());
        Some(heard)
    }

    /// What `who` could say to `listener` about `subject` that `listener` does not hold and `who` holds with 30 percent or more:
    /// the freshest first (the newest acquired, then the first kept).
    pub fn to_pass(&self, who: PersonId, listener: PersonId, subject: PersonId, now: GameTime) -> Option<usize> {
        let mine = self.of(who, subject);
        let theirs = self.of(listener, subject);
        mine.iter()
            .enumerate()
            .filter(|(_, f)| f.percent >= 30 && f.hops < 3 && now.since(f.acquired) <= 2 * GameTime::DAY && f.teller != listener)
            .filter(|(_, f)| !theirs.iter().any(|g| g.said.same(&f.said)))
            .max_by_key(|(i, f)| (f.acquired, std::cmp::Reverse(*i)))
            .map(|(i, _)| i)
    }

    /// A passed-on fact of `who` not yet said to `subject`: what a villager says back to the player.
    pub fn to_voice(&self, who: PersonId, subject: PersonId) -> Option<usize> {
        self.of(who, subject).iter().position(|f| f.evidence == Evidence::Hearsay && !f.voiced && f.percent >= 20)
    }

    /// Whether `who` may ask `subject` an open question now: nothing held of `subject`, none asked today.
    pub fn may_ask(&self, who: PersonId, subject: PersonId, day: u32) -> bool {
        self.of(who, subject).is_empty() && self.asked(who, subject).is_none_or(|a| a.day < day)
    }

    /// A line `who` could say now, kept until it is said or the candidates are made again.
    pub fn set_pending(&mut self, who: PersonId, p: Pending) {
        self.pending.entry(who.0).or_default().push(p);
    }

    /// Forgets the lines `who` could have said: they are made again.
    pub fn clear_pending(&mut self, who: PersonId) {
        self.pending.remove(&who.0);
    }

    /// The pending line of `who` when `plan` is the line being said.
    pub fn take_pending(&mut self, who: PersonId, plan: &SpeechPlan) -> Option<Pending> {
        let list = self.pending.get_mut(&who.0)?;
        let at = list.iter().position(|p| p.plan() == plan)?;
        let p = list.swap_remove(at);
        self.pending.remove(&who.0);
        Some(p)
    }

    /// What follows the saying of a pending line: a gossip is heard, a voiced fact is marked, a question is noted.
    pub fn said(&mut self, who: PersonId, p: &Pending, now: GameTime) {
        match p {
            Pending::Gossip { to, subject, index, .. } => {
                self.pass_on(who, *to, *subject, *index, now);
            }
            Pending::Voice { subject, index, .. } => {
                if let Some(f) = self.held.get_mut(&(who.0, subject.0)).and_then(|l| l.get_mut(*index)) {
                    f.voiced = true;
                }
            }
            Pending::Ask { subject, kind, .. } => {
                self.asked.insert((who.0, subject.0), Asked { day: now.day() as u32, kind: *kind, at: now });
            }
        }
    }

    /// The facts and questions, in the order of their keys.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.held.is_empty() && self.asked.is_empty() {
            return;
        }
        h.u8(0x50).u64(self.held.len() as u64);
        for (&(a, b), list) in &self.held {
            h.u32(a).u32(b).u64(list.len() as u64);
            for f in list {
                h.u8(f.said.kind as u8).u8(f.percent).u8(f.evidence as u8).u32(f.teller.0).u8(f.hops).u64(f.acquired.0).u8(u8::from(f.voiced));
                for byte in format!("{:?}{:?}{}{:?}", f.said.pred, f.said.concept, f.said.text, f.said.time).bytes() {
                    h.u8(byte);
                }
            }
        }
        h.u64(self.asked.len() as u64);
        for (&(a, b), q) in &self.asked {
            h.u32(a).u32(b).u32(q.day).u8(q.kind as u8);
        }
    }
}

/// The noun group of a person the line is about.
fn who_np(who: &Arg) -> Np {
    match who {
        Arg::Speaker => Np::Speaker,
        Arg::Addressee => Np::Addressee,
        Arg::Name(n) => Np::Name(n.clone()),
        Arg::Thing { concept, det, referent } => Np::Det(*concept, *det, *referent),
        _ => Np::Unknown,
    }
}

/// A fact as a clause about `who`: "you are a smith", "Ada needs work", "your home is Oakfield", said as
/// heard. `to_them` says the one spoken to is the one it is about. Made with `Say` (6L5: the line has its own message).
pub fn heard_plan(f: &Said, who: &Arg, to_them: bool) -> Option<SpeechPlan> {
    let who = who_np(who);
    let said = |event: Concept| Say::new(Act::Assert, event).certainty(Certainty::Heard);
    let s = match f.kind {
        Kind::Name => said(Concept::Name).owner(who).thing(Np::Name(f.text.clone())),
        Kind::Origin => said(Concept::Be).agent(Np::Det(Concept::Home, if to_them { Det::Your } else { Det::His }, None)).owner(who).thing(Np::Name(f.text.clone())),
        Kind::Trade => said(Concept::Be).agent(who).thing(Np::A(f.concept?)),
        Kind::Need => said(Concept::Need).agent(who).thing(Np::Bare(f.concept?)),
        Kind::Promise => said(f.pred?).agent(who).thing(Np::Bare(f.concept?)).time(f.time.clone()),
    };
    Some(s.plan())
}

/// The open question for a kind: "What do you do?", "Where do you live?", "What do you need?".
pub fn question_plan(kind: Kind) -> Option<SpeechPlan> {
    let (pred, wh) = match kind {
        Kind::Trade => (Concept::Do, Wh::What),
        Kind::Origin => (Concept::Live, Wh::Where),
        Kind::Need => (Concept::Need, Wh::What),
        _ => return None,
    };
    let s = Say::new(Act::AskWh(wh), pred).agent(Np::Addressee);
    Some(match kind {
        Kind::Origin => s.place(Np::Asked),
        _ => s.thing(Np::Asked),
    }
    .plan())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handle::Stand;
    use crate::organic::SpeechTarget;
    use crate::speech::{Spoken, Utter, Volume};
    use crate::{Board, Ctx, Life};
    use kernel::{PlaceId, Unit};
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;

    struct Town {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
        host: PersonId,
        player: PersonId,
    }

    /// A town of `seed` with the inn's host at work and the player at the host's counter, organic speech.
    fn counter(seed: u64) -> Town {
        let h = Unit::HALF;
        let persona = Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
        let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
        let player = PersonId(world.people.len() as u32);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        for _ in 0..(24 * 60) {
            if sim.bodies()[host.index()].inside == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        let mut t = Town { sim, soc, board, life, host, player };
        t.stand_by(host);
        t
    }

    impl Town {
        /// The player two tiles from `who`, where `who` stands now.
        fn stand_by(&mut self, who: PersonId) {
            let at = crate::speech::resident_stands(&self.sim)[who.index()];
            self.life.set_visitors(vec![Stand { who: self.player, place: at.place, tile: world::Pos::new(at.tile.x + 2, at.tile.y) }], 0);
        }

        /// Lets `seconds` pass and returns what was said, with the speaker and the one it was said to.
        fn pass(&mut self, seconds: u32) -> Vec<Spoken> {
            let mut out = Vec::new();
            for _ in 0..seconds {
                self.sim.advance(1);
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                self.life.tick(&mut cx);
                out.extend(self.life.take_speech().into_iter().map(|s| s.0));
            }
            out
        }

        /// The player says `text` to `to`, and what is said to the player within the wait.
        fn say_to(&mut self, to: PersonId, text: &str) -> Vec<Spoken> {
            let id = self.life.chat.fresh_id();
            let from = self.life.chat().visitors()[0];
            let u = Utter { id, speaker: self.player, from, text: text.to_string(), volume: Volume::Say, to: Some(to) };
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.say(u, &mut cx);
            let player = self.player;
            self.pass(14).into_iter().filter(|s| s.utter.to == Some(player)).collect()
        }

        /// What was said to the player, by whom, among the last emissions.
        fn to_player(&self) -> Vec<(u32, String)> {
            let me = self.player;
            self.life.chat().emissions().iter().filter(|e| e.target == SpeechTarget::Person(me)).map(|e| (e.speaker.0, e.surface.clone())).collect()
        }

        fn held(&self, who: PersonId) -> Vec<Fact> {
            self.life.chat().facts().of(who, self.player).to_vec()
        }
    }

    fn read_of(text: &str) -> Vec<Said> {
        let a = Engine.analyze(text, &LanguageContext::everything());
        read(a.readings.first().expect("a reading"), None)
    }

    #[test]
    fn the_reader_reads_each_kind() {
        let one = |t: &str| {
            let v = read_of(t);
            assert_eq!(v.len(), 1, "{t}: {v:?}");
            v[0].clone()
        };
        assert_eq!((one("I am a smith.").kind, one("I am a smith.").concept), (Kind::Trade, Some(Concept::Smith)));
        assert_eq!(one("I come from Oakfield.").text, "Oakfield");
        assert_eq!(one("I live in Oakfield.").kind, Kind::Origin);
        assert_eq!(one("My home is Oakfield.").kind, Kind::Origin);
        assert_eq!((one("I need work.").kind, one("I need work.").concept), (Kind::Need, Some(Concept::Work)));
        let p = one("I promise to bring bread tomorrow.");
        assert_eq!((p.kind, p.pred, p.concept, p.time), (Kind::Promise, Some(Concept::Bring), Some(Concept::Bread), Time::Tomorrow));
        // What the reader does not read: a fragment, and "from" after "to be".
        for t in ["A smith.", "Oakfield.", "I am from Oakfield.", "Where are you from?"] {
            let a = Engine.analyze(t, &LanguageContext::everything());
            assert!(a.readings.first().is_none_or(|r| read(r, None).is_empty()), "{t}");
        }
    }

    #[test]
    fn a_claim_told_to_a_villager_is_held() {
        let mut t = counter(1);
        let host = t.host;
        for line in ["My name is Ada.", "I am a baker.", "I come from Oakfield.", "I need work.", "I promise to bring bread tomorrow."] {
            t.say_to(host, line);
        }
        let kinds: Vec<Kind> = t.held(host).iter().map(|f| f.said.kind).collect();
        for k in [Kind::Name, Kind::Trade, Kind::Origin, Kind::Need, Kind::Promise] {
            assert!(kinds.contains(&k), "{k:?} in {kinds:?}");
        }
        // Kept as said: told by the player, not certain, and the player is the teller.
        for f in t.held(host) {
            assert_eq!((f.evidence, f.teller, f.hops), (Evidence::Told, t.player, 1), "{f:?}");
            assert!(f.percent < 95, "{f:?}");
        }
        // A need is also a `Held`, as before.
        assert!(t.soc.minds.held_of(host).iter().any(|h| h.claim.gist().verb == "Need"), "the need is a held claim too");
    }

    #[test]
    fn a_false_claim_is_kept_as_said() {
        let mut t = counter(1);
        let host = t.host;
        t.say_to(host, "I am a baker.");
        t.say_to(host, "I am a farmer.");
        let trades: Vec<_> = t.held(host).iter().filter_map(|f| f.said.concept).collect();
        assert_eq!(trades, vec![Concept::Baker, Concept::Farmer], "both as said, neither as true");
        assert!(t.held(host).iter().all(|f| f.evidence == Evidence::Told && f.percent < 95));
    }

    #[test]
    fn hearsay_is_discounted_and_carries_the_teller() {
        let mut t = counter(1);
        let (a, b) = (t.host, PersonId((t.host.0 + 1) % 16));
        t.say_to(a, "I am a baker.");
        let told = t.held(a)[0].clone();
        let now = t.sim.now();
        let got = t.life.chat.facts_mut().pass_on(a, b, t.player, 0, now).expect("passed on");
        assert_eq!((got.evidence, got.teller, got.hops), (Evidence::Hearsay, a, 2));
        assert!(got.percent < told.percent, "{} < {}", got.percent, told.percent);
        // Told again, it is not doubled; a hop further it is thinner still.
        assert!(t.life.chat.facts_mut().pass_on(a, b, t.player, 0, now).is_none());
        let c = PersonId((b.0 + 1) % 16);
        let third = t.life.chat.facts_mut().pass_on(b, c, t.player, 0, now).expect("and on");
        assert_eq!(third.hops, 3);
        assert!(third.percent < got.percent);
        assert!(t.life.chat.facts_mut().pass_on(c, a, t.player, 0, now).is_none(), "a third hand is the last");
    }

    /// Two townsmen standing near each other, and the one they are standing by is `a`.
    fn pair_near(t: &mut Town, idle: bool) -> (PersonId, PersonId) {
        for _ in 0..(48 * 60) {
            let st = crate::speech::resident_stands(&t.sim);
            for a in 0..16usize {
                for b in 0..16usize {
                    if a != b && (!idle || t.sim.bodies()[a].activity != world::Activity::Work) && st[a].place.is_some() && st[a].place == st[b].place {
                        let d = (st[a].tile.x - st[b].tile.x).abs().max((st[a].tile.y - st[b].tile.y).abs());
                        if d <= 3 {
                            return (PersonId(a as u32), PersonId(b as u32));
                        }
                    }
                }
            }
            t.sim.advance(60);
        }
        panic!("no two townsmen near each other");
    }

    /// Tells `a` that the player is a farmer and lets `a` and `b`, who like each other, pass the hour; the lines said.
    fn told_to_a_and_passed_to_b(t: &mut Town) -> (PersonId, PersonId, Vec<Spoken>) {
        let (a, b) = pair_near(t, false);
        t.soc.minds.adjust(a, b, 40, 30, 10);
        t.soc.minds.adjust(b, a, 40, 30, 10);
        t.stand_by(a);
        t.say_to(a, "I am a farmer.");
        let mut lines = Vec::new();
        for _ in 0..180 {
            lines.extend(t.pass(20));
        }
        (a, b, lines)
    }

    #[test]
    fn what_a_villager_was_told_is_passed_to_another_as_heard() {
        let mut t = counter(1);
        let (a, b, _) = told_to_a_and_passed_to_b(&mut t);
        assert_eq!(t.held(a)[0].evidence, Evidence::Told);
        let got: Vec<Fact> = t.held(b).into_iter().filter(|f| f.said.kind == Kind::Trade).collect();
        assert_eq!(got.len(), 1, "B holds it once: {got:?}");
        assert_eq!((got[0].evidence, got[0].teller, got[0].hops), (Evidence::Hearsay, a, 2));
        assert!(got[0].percent < t.held(a)[0].percent);
    }

    #[test]
    fn a_claim_made_to_one_villager_is_heard_back_from_another() {
        let mut t = counter(1);
        let (a, b, _) = told_to_a_and_passed_to_b(&mut t);
        let heard = t.to_player();
        eprintln!("PROBE the player told villager {} \"I am a farmer.\"; to the player, said: {heard:?} (villager {} was told by {})", a.0, b.0, a.0);
        let back: Vec<_> = heard.iter().filter(|(who, l)| *who == b.0 && l.contains("heard") && l.contains("farmer")).collect();
        assert_eq!(back.len(), 1, "B says it back once, as heard: {heard:?}");
        assert!(t.held(b).iter().any(|f| f.voiced), "marked said");
        // Not said again.
        t.pass(1200);
        let again = t.to_player().iter().filter(|(who, l)| *who == b.0 && l.contains("farmer")).count();
        assert_eq!(again, 1);
    }

    #[test]
    fn a_villager_who_knows_nothing_asks_one_open_question_a_day() {
        let mut t = counter(1);
        let (a, _) = pair_near(&mut t, true);
        t.stand_by(a);
        t.pass(3 * 3600);
        let day = t.sim.now().day();
        let asked: Vec<_> = t.to_player().into_iter().filter(|(who, l)| *who == a.0 && l.ends_with('?')).collect();
        eprintln!("PROBE open question of villager {}: {asked:?}", a.0);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(t.life.chat().facts().asked(a, t.player).map(|q| q.day), Some(day as u32));
    }
}
