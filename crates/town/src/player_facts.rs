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
use lingua::english::{Act, Arg, Certainty, Concept, Det, Quality, Reading, SpeechPlan, Time, Wh};
use lingua::mcl::Modality;
use world::Evidence;

/// The kinds of thing the player says of themself. A kind's code in the hash is its position here: append, never renumber.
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
    /// "I like fish", "I don't like fish": the thing in `concept`, and "not" in `text` when it is denied (K1, decision 307).
    Like,
}

/// Whether a new fact of this kind replaces the held one of the same kind (name, trade, origin, age, state)
/// instead of adding to it (decision 307).
pub fn replaces(kind: Kind) -> bool {
    matches!(kind, Kind::Name | Kind::Trade | Kind::Origin | Kind::Age | Kind::State)
}

/// The states a person can say they are, with the quality each is said as. A fact of kind `State` keeps the word.
const STATES: &[(&str, Quality)] = &[
    ("tired", Quality::Tired),
    ("hungry", Quality::Hungry),
    ("cold", Quality::Cold),
    ("sick", Quality::Ill),
    ("sad", Quality::Sad),
    ("angry", Quality::Angry),
    ("poor", Quality::Poor),
    ("scared", Quality::Afraid),
    ("fine", Quality::Fine),
    ("well", Quality::Well),
    ("busy", Quality::Busy),
    ("ready", Quality::Ready),
    ("old", Quality::Old),
    ("young", Quality::Young),
];

/// The landmarks and regions a visitor can say they are from, with the word each is kept in (K1).
const PLACE_WORDS: &[(Concept, &str)] = &[
    (Concept::North, "north"),
    (Concept::South, "south"),
    (Concept::East, "east"),
    (Concept::West, "west"),
    (Concept::Coast, "coast"),
    (Concept::River, "river"),
    (Concept::Forest, "forest"),
    (Concept::Mountains, "mountains"),
    (Concept::Sea, "sea"),
    (Concept::Town, "town"),
];

/// The place a line names: a place name, or one of `PLACE_WORDS` ("the north", "the coast"), as the word it is kept in.
fn place_word(a: &Arg) -> Option<String> {
    match a {
        Arg::Name(n) if place_ok(n) => Some(n.trim().to_string()),
        Arg::Thing { concept, .. } => PLACE_WORDS.iter().find(|(c, _)| c == concept).map(|(_, w)| (*w).to_string()),
        _ => None,
    }
}

fn state_word(q: Quality) -> Option<&'static str> {
    STATES.iter().find(|(_, s)| *s == q).map(|(w, _)| *w)
}

fn state_quality(word: &str) -> Option<Quality> {
    STATES.iter().find(|(w, _)| *w == word).map(|(_, q)| *q)
}

/// The relatives a person can say they have.
const KIN: &[Concept] = &[Concept::Child, Concept::Brother, Concept::Spouse, Concept::Sibling];

fn kin_of(a: &Arg) -> Option<Concept> {
    match a {
        Arg::Thing { concept, .. } if KIN.contains(concept) => Some(*concept),
        _ => None,
    }
}

/// A fact of a kind that carries only its text.
fn plain(kind: Kind, text: String) -> Said {
    Said { kind, pred: None, concept: None, text, time: Time::None }
}

/// A name, place or person said of a person, when the line gives one.
fn name_of(a: &Arg) -> Option<String> {
    match a {
        Arg::Name(n) if !n.trim().is_empty() => Some(n.trim().to_string()),
        _ => None,
    }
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
    /// The name a visitor gave before the one now held, and when it was replaced: the reply remarks on it on the
    /// line that replaced it ("Anna? I thought you were Tomas."). Not hashed: it only words the reply of that line.
    superseded: BTreeMap<(u32, u32), (String, GameTime)>,
}

/// A trade a person can say they have: the trades of the world's table (`worldgraph::TRADES`), read as their English
/// concepts, the newcomer excepted (a newcomer is an arrival, decision 307). Where the table reads no concept at all,
/// the fixed list of eight trades it replaced.
pub fn is_trade(c: Concept) -> bool {
    let table: Vec<Concept> = worldgraph::TRADES.iter().filter_map(|t| crate::concepts::eng_of_trade(t)).collect();
    // The old eight stay trades a visitor can name even where the table words them otherwise.
    matches!(c, Concept::Baker | Concept::Smith | Concept::Farmer | Concept::Builder | Concept::Guard | Concept::Trader | Concept::Mayor | Concept::Cook)
        || (c != Concept::Newcomer && table.contains(&c))
}

/// What a reading says of its speaker, kind by kind. A line may say several. `name` is the name
/// the line gives, from the chat's own reading of it.
pub fn read(r: &Reading, name: Option<String>) -> Vec<Said> {
    let mut out = Vec::new();
    if let Some(n) = name {
        out.push(Said { kind: Kind::Name, pred: None, concept: None, text: n, time: Time::None });
    }
    let Some(c) = r.utt.content.as_ref() else { return out };
    let place = place_word;
    let speaker = c.agent == Arg::Speaker && !c.neg;
    // The arms that take a narrow reading come first: a match takes the first arm that fits, and the arms
    // after them say nothing more of the same clause.
    match (r.utt.act, c.pred) {
        // "I am new here", "I am new", "I am a stranger": an arrival (decision 307).
        (Act::Assert, Concept::Be) if speaker && (c.quality == Some(Quality::New) || thing_is(&c.thing, &[Concept::Stranger, Concept::Newcomer])) => {
            out.push(plain(Kind::Arrival, String::new()));
        }
        // "I came today", "I arrived today": an arrival when no place is given.
        (Act::Assert, Concept::Come | Concept::Arrive) if speaker && matches!(c.place, Arg::None) && c.time != Time::None => {
            out.push(plain(Kind::Arrival, String::new()));
        }
        // "I came by the road", "I came over the mountains", "I've come a long way", "I came from the east road":
        // an arrival by a road or the mountains (K1), not an origin.
        (Act::Assert, Concept::Come) if speaker && (thing_is(&c.thing, &[Concept::Road]) || thing_is(&c.place, &[Concept::Road, Concept::Mountains]) || c.quality == Some(Quality::Long)) => {
            out.push(plain(Kind::Arrival, String::new()));
        }
        // "I am tired", "I am hungry", "I am cold": a state, which lapses after a day.
        (Act::Assert, Concept::Be) if speaker && c.qty.is_none() && c.quality.is_some_and(|q| state_word(q).is_some()) => {
            if let Some(w) = c.quality.and_then(state_word) {
                out.push(plain(Kind::State, w.to_string()));
            }
        }
        // "I'm not well": a state the nearest word of which is "sick" (K1).
        (Act::Assert, Concept::Be) if c.agent == Arg::Speaker && c.neg && c.quality == Some(Quality::Well) => {
            out.push(plain(Kind::State, "sick".to_string()));
        }
        // "I am 47 years old" as a bare number of the speaker.
        (Act::Assert, Concept::Be) if speaker && c.thing == Arg::None && c.qty.is_some() => {
            if let Some(n) = c.qty {
                out.push(plain(Kind::Age, n.to_string()));
            }
        }
        // "I have 47 years": the years of the speaker.
        // "I have 47 years", "I am 47 years old"
        (Act::Assert, Concept::Have | Concept::Be) if speaker && thing_is(&c.thing, &[Concept::Year]) && c.qty.is_some() => {
            if let Some(n) = c.qty {
                out.push(plain(Kind::Age, n.to_string()));
            }
        }
        // "I am a friend of Mira".
        (Act::Assert, Concept::Be) if speaker && thing_is(&c.thing, &[Concept::Friend]) => {
            if let Some(n) = [&c.patient, &c.owner, &c.place].into_iter().find_map(name_of) {
                out.push(Said { kind: Kind::Friend, pred: None, concept: Some(Concept::Friend), text: n, time: Time::None });
            }
        }
        // "I know Mira".
        (Act::Assert, Concept::Know) if speaker && matches!(c.patient, Arg::Name(_)) => {
            if let Some(n) = name_of(&c.patient) {
                out.push(Said { kind: Kind::Friend, pred: None, concept: Some(Concept::Know), text: n, time: Time::None });
            }
        }
        // "I am Mira's brother": kin of the speaker, the name of the one they are kin to in `text`.
        (Act::Assert, Concept::Be) if speaker && kin_of(&c.thing).is_some() && matches!(c.owner, Arg::Name(_)) => {
            if let (Some(k), Some(n)) = (kin_of(&c.thing), name_of(&c.owner)) {
                out.push(Said { kind: Kind::Kin, pred: None, concept: Some(k), text: n, time: Time::None });
            }
        }
        // "I am looking for work", "I'm looking for Mira": the purpose of the visit; "I'm looking for my brother": a kin.
        (Act::Assert, Concept::Look | Concept::Find) if speaker => match &c.thing {
            Arg::Thing { concept, .. } => out.push(Said { kind: Kind::Purpose, pred: None, concept: Some(*concept), text: String::new(), time: Time::None }),
            Arg::Name(n) if place_ok(n) => out.push(plain(Kind::Purpose, n.trim().to_string())),
            _ => {
                if let Some(k) = kin_of(&c.patient) {
                    out.push(Said { kind: Kind::Purpose, pred: None, concept: Some(k), text: String::new(), time: Time::None });
                }
            }
        },
        // "I want to settle here", "I want to live here": the purpose of settling.
        (Act::Assert, Concept::Want) if speaker && thing_is(&c.thing, &[Concept::Live]) => {
            out.push(Said { kind: Kind::Purpose, pred: None, concept: Some(Concept::Live), text: String::new(), time: Time::None });
        }
        // "I like fish", "I don't like fish": the liking, with "not" in `text` when it is denied.
        (Act::Assert, Concept::Like) if c.agent == Arg::Speaker => {
            if let Arg::Thing { concept, .. } = &c.thing {
                out.push(Said { kind: Kind::Like, pred: Some(Concept::Like), concept: Some(*concept), text: if c.neg { "not".to_string() } else { String::new() }, time: Time::None });
            }
        }
        // "I have a child", "I have a spouse": kin of the speaker.
        // the reader puts a person had in the patient ("I have a child"), a thing in the thing
        (Act::Assert, Concept::Have) if speaker && kin_of(&c.patient).or_else(|| kin_of(&c.thing)).is_some() => {
            if let Some(k) = kin_of(&c.patient).or_else(|| kin_of(&c.thing)) {
                out.push(Said { kind: Kind::Kin, pred: None, concept: Some(k), text: String::new(), time: Time::None });
            }
        }
        // "My brother lives here": kin of the speaker, who is the owner of the one who lives.
        (Act::Assert, Concept::Live) if c.owner == Arg::Speaker && !c.neg && kin_of(&c.agent).is_some() => {
            if let Some(k) = kin_of(&c.agent) {
                out.push(Said { kind: Kind::Kin, pred: None, concept: Some(k), text: String::new(), time: Time::None });
            }
        }
        // "I'm on my way to Varn": a plan to go (K1). It comes before the origin readings of "to be".
        (Act::Assert, Concept::Be) if speaker && c.owner == Arg::Speaker && thing_is(&c.place, &[Concept::Road]) => {
            out.push(Said { kind: Kind::Plan, pred: Some(Concept::Go), concept: None, text: String::new(), time: Time::None });
        }
        // "I'm going to the shop", "I will go to the mill", "I will leave tomorrow": a plan of the speaker.
        (Act::Assert, Concept::Leave | Concept::Stay | Concept::Go) if speaker => {
            out.push(Said { kind: Kind::Plan, pred: Some(c.pred), concept: None, text: String::new(), time: c.time.clone() });
        }
        (Act::Promise, Concept::Leave | Concept::Stay | Concept::Go) if speaker && !matches!(c.thing, Arg::Thing { .. }) => {
            out.push(Said { kind: Kind::Plan, pred: Some(c.pred), concept: None, text: String::new(), time: c.time.clone() });
        }
        // "I'm from Varn", "I am from Ostrel": the place named after "from" (K1). "I am Mira" is a name, not this.
        (Act::Assert, Concept::Be) if speaker && c.thing == Arg::None && matches!(c.patient, Arg::Name(_)) => {
            if let Some(p) = place(&c.patient) {
                out.push(Said { kind: Kind::Origin, pred: None, concept: None, text: p, time: Time::None });
            }
        }
        // "I'm from the north", "I'm from the coast": a place of the world, in the place (K1).
        (Act::Assert, Concept::Be) if speaker && c.thing == Arg::None && matches!(c.place, Arg::Thing { .. }) => {
            if let Some(p) = place(&c.place) {
                out.push(Said { kind: Kind::Origin, pred: None, concept: None, text: p, time: Time::None });
            }
        }
        // "My family is from Varn": the family's place is the speaker's origin (K1).
        (Act::Assert, Concept::Be) if c.agent == Arg::Unknown && c.owner == Arg::Speaker && !c.neg && matches!(c.patient, Arg::Name(_)) => {
            if let Some(p) = place(&c.patient) {
                out.push(Said { kind: Kind::Origin, pred: None, concept: None, text: p, time: Time::None });
            }
        }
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
        // "I come from X", "I live in X", "I grew up by the river".
        (Act::Assert, Concept::Come | Concept::Live) if c.agent == Arg::Speaker && !c.neg => {
            if let Some(p) = place(&c.place) {
                out.push(Said { kind: Kind::Origin, pred: None, concept: None, text: p, time: Time::None });
            }
        }
        // "I build houses": the trade of building, which is the builder (K1). The worldgraph table has no English
        // word for its carpenter, so the builder is the nearest trade a visitor can name.
        (Act::Assert, Concept::Build) if speaker && thing_is(&c.thing, &[Concept::Home]) => {
            out.push(Said { kind: Kind::Trade, pred: None, concept: Some(Concept::Builder), text: String::new(), time: Time::None });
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
        // "I can sell bread": a skill, the verb put in `pred`.
        (Act::Assert, pred) if speaker && pred != Concept::Be && c.frame.as_ref().is_some_and(|f| matches!(f.modality, Modality::Can)) => {
            out.push(Said { kind: Kind::Skill, pred: Some(pred), concept: None, text: String::new(), time: Time::None });
        }
        // the offer of a craft keeps no "can": "I can sell bread" is an offer to sell, and a skill too
        (Act::Offer, pred) if speaker && !c.neg && !matches!(pred, Concept::Be | Concept::Have | Concept::Do | Concept::Give | Concept::Lend
            | Concept::HelpV | Concept::Bring | Concept::Pay | Concept::Tell) => {
            out.push(Said { kind: Kind::Skill, pred: Some(pred), concept: None, text: String::new(), time: Time::None });
        }
        _ => {}
    }
    out
}

/// Whether a line's thing is one of `concepts`.
fn thing_is(a: &Arg, concepts: &[Concept]) -> bool {
    matches!(a, Arg::Thing { concept, .. } if concepts.contains(concept))
}

fn place_ok(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n.chars().count() <= 24 && n.chars().all(|ch| ch.is_alphabetic() || matches!(ch, '\'' | '-' | ' '))
}

fn pct(p: i32) -> i32 {
    p.clamp(0, 100)
}

/// A state held for longer than a game day has lapsed: it is no longer held (decision 307).
fn lapsed(f: &Fact, now: GameTime) -> bool {
    f.said.kind == Kind::State && now.since(f.acquired) > GameTime::DAY
}

impl PlayerFacts {
    /// What `listener` holds of `subject`.
    pub fn of(&self, listener: PersonId, subject: PersonId) -> &[Fact] {
        self.held.get(&(listener.0, subject.0)).map_or(&[], Vec::as_slice)
    }

    /// The name `subject` gave before, when the line heard at `at` replaced it (decision 307).
    pub fn superseded_name(&self, listener: PersonId, subject: PersonId, at: GameTime) -> Option<&str> {
        self.superseded.get(&(listener.0, subject.0)).filter(|(_, when)| *when == at).map(|(name, _)| name.as_str())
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
        if replaces(fact.said.kind) {
            self.replace(listener, subject, fact);
        } else {
            self.put(listener, subject, fact);
        }
        if let Some(a) = self.asked.get(&(listener.0, subject.0)) {
            let _ = a;
        }
    }

    /// A fact that replaces the held one of its kind (decision 307): the older facts of that kind are dropped, and a
    /// mark that the same said was voiced stays with it.
    fn replace(&mut self, holder: PersonId, subject: PersonId, fact: Fact) {
        let list = self.held.entry((holder.0, subject.0)).or_default();
        let voiced = list.iter().any(|f| f.said.same(&fact.said) && f.voiced);
        if fact.said.kind == Kind::Name {
            if let Some(old) = list.iter().filter(|f| f.said.kind == Kind::Name && f.said.text != fact.said.text).max_by_key(|f| f.acquired) {
                self.superseded.insert((holder.0, subject.0), (old.said.text.clone(), fact.acquired));
            }
        }
        let list = self.held.entry((holder.0, subject.0)).or_default();
        list.retain(|f| f.said.kind != fact.said.kind);
        list.push(Fact { voiced, ..fact });
    }

    /// What `listener` holds of `subject` at `now`: the facts that have not lapsed.
    pub fn held_at(&self, listener: PersonId, subject: PersonId, now: GameTime) -> Vec<&Fact> {
        self.of(listener, subject).iter().filter(|f| !lapsed(f, now)).collect()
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
        let theirs = self.held_at(listener, subject, now);
        mine.iter()
            .enumerate()
            .filter(|(_, f)| f.percent >= 30 && f.hops < 3 && now.since(f.acquired) <= 2 * GameTime::DAY && f.teller != listener && !lapsed(f, now))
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
        Kind::Arrival => said(Concept::Be).agent(who).quality(Quality::New),
        Kind::State => said(Concept::Be).agent(who).quality(state_quality(&f.text)?),
        Kind::Purpose => said(Concept::Look).agent(who).thing(match f.concept {
            Some(c) => Np::Bare(c),
            None => Np::Name(f.text.clone()),
        }),
        Kind::Kin => said(Concept::Have).agent(who).thing(Np::A(f.concept?)),
        Kind::Friend => said(Concept::Know).agent(who).patient(Np::Name(f.text.clone())),
        // As `age_plan` words the speaker's years: "has 47 years", with the number.
        Kind::Age => said(Concept::Have).agent(who).thing(Np::Bare(Concept::Year)).qty(f.text.parse().ok()?),
        Kind::Skill => said(f.pred?).agent(who).verb_group(None, None, Modality::Can),
        Kind::Plan => said(f.pred?).agent(who).time(f.time.clone()),
        Kind::Like => said(Concept::Like).agent(who).thing(Np::Bare(f.concept?)).negated(f.text == "not"),
    };
    Some(s.plan())
}

/// The open question for a kind: "What do you do?", "Where do you live?", "What do you need?", "What are you
/// looking for?", "How old are you?".
pub fn question_plan(kind: Kind) -> Option<SpeechPlan> {
    if kind == Kind::Age {
        return Some(Say::new(Act::AskWh(Wh::HowMany), Concept::Have).agent(Np::Addressee).thing(Np::Bare(Concept::Year)).plan());
    }
    let (pred, wh) = match kind {
        Kind::Trade => (Concept::Do, Wh::What),
        Kind::Origin => (Concept::Live, Wh::Where),
        Kind::Need => (Concept::Need, Wh::What),
        // "Why did you come?" is not built: the wording has no role for a why-question (`fix_question`).
        Kind::Purpose => (Concept::Look, Wh::What),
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
        // What the reader does not read: a fragment, and a question. ("I am from Oakfield." is read as an origin now, K1.)
        for t in ["A smith.", "Oakfield.", "Where are you from?"] {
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
        // A trade replaces the trade held (decision 307): the last one said is the one held, as said.
        let trades: Vec<_> = t.held(host).iter().filter_map(|f| f.said.concept).collect();
        assert_eq!(trades, vec![Concept::Farmer], "the last trade said, as said, not as true");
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

    /// Each new kind is read from two wordings (decision 307); the first wording of each is in the lingua corpus.
    #[test]
    fn the_reader_reads_the_new_kinds() {
        let cases: [(&str, Kind); 14] = [
            ("I am new.", Kind::Arrival),
            ("I am new here.", Kind::Arrival),
            ("I am tired.", Kind::State),
            ("I am cold.", Kind::State),
            ("I am looking for work.", Kind::Need),
            ("I'm looking for work.", Kind::Need),
            ("I have a child.", Kind::Kin),
            ("I have a spouse.", Kind::Kin),
            ("I can sell bread.", Kind::Skill),
            ("I'm going to the shop.", Kind::Plan),
            ("I will go to the mill.", Kind::Plan),
            ("I know Mira.", Kind::Friend),
            ("I am 47 years old.", Kind::Age),
            ("I have 47 years.", Kind::Age),
        ];
        for (text, kind) in cases {
            let v = read_of(text);
            assert!(v.iter().any(|s| s.kind == kind), "{text}: {v:?}");
        }
        assert_eq!(read_of("I am tired.").iter().find(|s| s.kind == Kind::State).map(|s| s.text.clone()), Some("tired".to_string()));
        let work = read_of("I'm looking for work.");
        // the reader gives "looking for work" as the need of work (the older answers about work rest on it)
        assert_eq!(work.iter().find(|s| s.kind == Kind::Need).and_then(|s| s.concept), Some(Concept::Work));
        let child = read_of("I have a child.");
        assert_eq!(child.iter().find(|s| s.kind == Kind::Kin).and_then(|s| s.concept), Some(Concept::Child));
        let skill = read_of("I can sell bread.");
        assert_eq!(skill.iter().find(|s| s.kind == Kind::Skill).and_then(|s| s.pred), Some(Concept::Sell));
        let mill = read_of("I will go to the mill.");
        assert_eq!(mill.iter().find(|s| s.kind == Kind::Plan).and_then(|s| s.pred), Some(Concept::Go));
    }

    /// The lines of K1's card that the reader reads now (decision 307): each gives its fact, kind and word.
    #[test]
    fn the_reader_reads_the_card_lines() {
        let origin = |t: &str, text: &str| {
            let v = read_of(t);
            assert!(v.iter().any(|s| s.kind == Kind::Origin && s.text == text), "{t}: {v:?}");
        };
        origin("I'm from Varn.", "Varn");
        origin("I am from the north.", "north");
        origin("I come from the south.", "south");
        origin("I'm from the coast.", "coast");
        origin("I am from Ostrel.", "Ostrel");
        origin("I'm from the next town.", "town");
        origin("My family is from Varn.", "Varn");
        origin("I came here from the north with my cart.", "north");
        origin("I grew up by the river.", "river");
        origin("I lived in the forest.", "forest");
        for t in ["I came over the mountains.", "I've come a long way.", "I came by the road.", "I came from the east road."] {
            let v = read_of(t);
            assert!(v.iter().any(|s| s.kind == Kind::Arrival), "{t}: {v:?}");
            assert!(v.iter().all(|s| s.kind != Kind::Origin), "{t}: {v:?}");
        }
        let purpose = |t: &str, concept: Concept| {
            let v = read_of(t);
            assert!(v.iter().any(|s| s.kind == Kind::Purpose && s.concept == Some(concept)), "{t}: {v:?}");
        };
        purpose("I'm looking for my brother.", Concept::Brother);
        purpose("I want to settle here.", Concept::Live);
        purpose("I want to live here.", Concept::Live);
        let road = read_of("I'm on my way to Varn.");
        assert_eq!(road.iter().find(|s| s.kind == Kind::Plan).and_then(|s| s.pred), Some(Concept::Go), "{road:?}");
        assert!(road.iter().all(|s| s.kind != Kind::Origin), "{road:?}");
        let state = |t: &str, word: &str| {
            let v = read_of(t);
            assert!(v.iter().any(|s| s.kind == Kind::State && s.text == word), "{t}: {v:?}");
        };
        state("I'm fine.", "fine");
        state("I am well, thank you.", "well");
        state("I'm not well.", "sick");
        state("I'm sad.", "sad");
        state("I am angry.", "angry");
        state("I'm busy.", "busy");
        state("I am ready.", "ready");
        state("I am old.", "old");
        state("I'm young.", "young");
        let kin = read_of("I am Mira's brother.");
        assert!(kin.iter().any(|s| s.kind == Kind::Kin && s.concept == Some(Concept::Brother) && s.text == "Mira"), "{kin:?}");
        let like = read_of("I don't like fish.");
        assert!(like.iter().any(|s| s.kind == Kind::Like && s.pred == Some(Concept::Like) && s.concept == Some(Concept::Fish) && s.text == "not"), "{like:?}");
        assert_eq!(read_of("I'm twenty.").iter().find(|s| s.kind == Kind::Age).map(|s| s.text.clone()), Some("20".to_string()));
        assert!(read_of("I build houses.").iter().any(|s| s.kind == Kind::Trade && s.concept == Some(Concept::Builder)));
        // a name is not an origin, and a place where the visitor is ("at the mill") is not one either
        assert!(read_of("I am Mira.").iter().all(|s| s.kind != Kind::Origin));
        assert!(read_of("I am at the mill.").iter().all(|s| s.kind != Kind::Origin));
    }

    #[test]
    fn a_name_or_a_trade_replaces_the_one_held_and_a_state_lapses_after_a_day() {
        let (l, s) = (PersonId(1), PersonId(2));
        let said = |kind: Kind, text: &str| Said { kind, pred: None, concept: None, text: text.to_string(), time: Time::None };
        let mut f = PlayerFacts::default();
        let t0 = GameTime(GameTime::DAY * 3);
        f.keep(l, s, said(Kind::Name, "Ada"), 0, t0);
        f.keep(l, s, said(Kind::Name, "Bea"), 0, t0);
        let names: Vec<String> = f.of(l, s).iter().filter(|x| x.said.kind == Kind::Name).map(|x| x.said.text.clone()).collect();
        assert_eq!(names, vec!["Bea".to_string()], "a second name replaces the first");
        // A state lasts a day, and a new state replaces the one held.
        f.keep(l, s, said(Kind::State, "tired"), 0, t0);
        assert_eq!(f.held_at(l, s, t0.plus(GameTime::DAY)).len(), 2, "a day is not over");
        assert_eq!(f.held_at(l, s, t0.plus(GameTime::DAY + 1)).iter().filter(|x| x.said.kind == Kind::State).count(), 0, "lapsed after a day");
        f.keep(l, s, said(Kind::State, "hungry"), 0, t0);
        let states: Vec<String> = f.of(l, s).iter().filter(|x| x.said.kind == Kind::State).map(|x| x.said.text.clone()).collect();
        assert_eq!(states, vec!["hungry".to_string()], "a new state replaces the held one");
    }

    #[test]
    fn a_trade_is_a_trade_of_the_worlds_table() {
        assert!(is_trade(Concept::Baker));
        assert!(is_trade(Concept::Weaver), "a trade of the table, not one of the old eight");
        assert!(!is_trade(Concept::Newcomer), "a newcomer is an arrival");
        assert!(!is_trade(Concept::Friend));
    }
}
