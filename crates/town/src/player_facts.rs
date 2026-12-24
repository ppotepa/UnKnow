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
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Quality, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, Reading, SpeechPlan};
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
    /// A deed of the speaker that is over, with any verb ("I killed a wolf", "I gave Hera the bread"): the clause in
    /// `text`, so that a question of it is answered from it. It is not passed on as a fact of the visitor: a deed
    /// travels as a `Held` claim (`hear.rs`).
    Deed,
    /// A clause told of someone or something of the speaker's ("My brother lives in the capital."), whole in `text`.
    About,
}

/// Whether a new fact of this kind replaces the held one of the same kind (name, trade, origin, age, state)
/// instead of adding to it (decision 307).
pub fn replaces(kind: Kind) -> bool {
    matches!(kind, Kind::Name | Kind::Trade | Kind::Origin | Kind::Age | Kind::State)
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
    matches!(c, Concept::Baker | Concept::Smith | Concept::Farmer | Concept::Builder | Concept::Guard | Concept::Trader | Concept::Mayor | Concept::Cook
        | Concept::Miller | Concept::Soldier | Concept::Hunter)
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
        // "I just arrived." has no time word: arriving itself is the news
        (Act::Assert, Concept::Come | Concept::Arrive) if speaker && (matches!(c.place, Arg::None) || thing_is(&c.place, &[Concept::Town])) && (c.time != Time::None || c.pred == Concept::Arrive) => {
            out.push(plain(Kind::Arrival, String::new()));
        }
        // "I came by the road", "I came over the mountains", "I've come a long way", "I came from the east road":
        // an arrival by a road or the mountains (K1), not an origin.
        (Act::Assert, Concept::Come) if speaker && (thing_is(&c.thing, &[Concept::Road]) || thing_is(&c.place, &[Concept::Road, Concept::Mountains]) || c.quality == Some(Quality::Long)) => {
            // The way come is the last word on where from: the mountains are named, a road or a long way are not.
            let hills = thing_is(&c.place, &[Concept::Mountains]).then_some(Concept::Mountains);
            // The clause is kept with it, so that the way is said back as told ("You came by the east road.").
            out.push(Said { pred: Some(Concept::Come), concept: hills, ..plain(Kind::Arrival, clause::kept(r)) });
        }
        // "I am tired", "I am hungry", "I am cold": a state, which lapses after a day.
        (Act::Assert, Concept::Be) if speaker && c.qty.is_none() && c.quality.is_some_and(|q| state_word(q).is_some()) => {
            if let Some(w) = c.quality.and_then(state_word) {
                out.push(plain(Kind::State, w.to_string()));
            }
        }
        // Thirst has a concept of its own and no quality in the words of a clause.
        (Act::Assert, Concept::Be) if speaker && !c.neg && says_now(c) && thirsty(c) => out.push(plain(Kind::State, "thirsty".to_string())),
        // "I am well": the message says it as "good"; a good smith is no state.
        (Act::Assert, Concept::Be) if speaker && c.qty.is_none() && c.thing == Arg::None && c.quality == Some(Quality::Good) => {
            out.push(plain(Kind::State, "well".to_string()));
        }
        // "I'm not well": a state the nearest word of which is "sick" (K1).
        (Act::Assert, Concept::Be) if c.agent == Arg::Speaker && c.neg && c.thing == Arg::None && matches!(c.quality, Some(Quality::Well | Quality::Good)) => {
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
        (Act::Assert, Concept::Leave | Concept::Stay | Concept::Go) if speaker && c.frame.as_ref().is_none_or(|f| f.tense != Some(lingua::mcl::Tense::Past)) => {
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
        // Only a trade of now: "I was a smith", "I used to be a smith" is a former trade, and replaces nothing held.
        (Act::Assert, Concept::Be) if c.agent == Arg::Speaker && !c.neg && says_now(c) => {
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
                out.push(Said { kind: Kind::Origin, pred: (c.pred == Concept::Live).then_some(Concept::Live), concept: None, text: p, time: Time::None });
            }
        }
        // "I build houses": the trade of building, which is the builder (K1). The worldgraph table has no English
        // word for its carpenter, so the builder is the nearest trade a visitor can name.
        (Act::Assert, Concept::Build) if speaker && says_now(c) && thing_is(&c.thing, &[Concept::Home]) => {
            out.push(Said { kind: Kind::Trade, pred: None, concept: Some(Concept::Builder), text: String::new(), time: Time::None });
        }
        (Act::Assert, Concept::Need) if c.agent == Arg::Speaker && !c.neg => {
            if let Arg::Thing { concept, .. } = &c.thing {
                // "I need work." and "I need a job." are one need
                let concept = if *concept == Concept::Job { Concept::Work } else { *concept };
                out.push(Said { kind: Kind::Need, pred: None, concept: Some(concept), text: String::new(), time: Time::None });
            }
        }
        (Act::Promise, pred) if c.agent == Arg::Speaker && !c.neg => {
            if let Arg::Thing { concept, .. } = &c.thing {
                out.push(Said { kind: Kind::Promise, pred: Some(pred), concept: Some(*concept), text: String::new(), time: c.time.clone() });
            }
        }
        // "I can sell bread": a skill, the verb put in `pred`.
        (Act::Assert, pred) if speaker && pred != Concept::Be && c.frame.as_ref().is_some_and(|f| matches!(f.modality, lingua::mcl::Modality::Can)) => {
            out.push(Said { kind: Kind::Skill, pred: Some(pred), concept: None, text: String::new(), time: Time::None });
        }
        // the offer of a craft keeps no "can": "I can sell bread" is an offer to sell, and a skill too
        (Act::Offer, pred) if speaker && !c.neg && !matches!(pred, Concept::Be | Concept::Have | Concept::Do | Concept::Give | Concept::Lend
            | Concept::HelpV | Concept::Bring | Concept::Pay | Concept::Tell) => {
            out.push(Said { kind: Kind::Skill, pred: Some(pred), concept: None, text: String::new(), time: Time::None });
        }
        _ => {}
    }
    // What no arm above holds of the work or the origin is kept from the message, so an older fact is not given for it.
    if !out.iter().any(|s| s.kind == Kind::Trade) {
        out.extend(clause::work(r));
    }
    // A road, the mountains or a long way is a way come by (K1), and says nothing of where from.
    let way = c.pred == Concept::Come && (thing_is(&c.thing, &[Concept::Road]) || thing_is(&c.place, &[Concept::Road, Concept::Mountains]) || c.quality == Some(Quality::Long));
    if !way && !out.iter().any(|s| s.kind == Kind::Origin) {
        out.extend(clause::origin(r));
    }
    out.extend(clause::deed(r));
    out.extend(clause::about(r));
    out
}

fn thirsty(c: &lingua::speech_plan::Content) -> bool {
    use lingua::mcl::{legend, Ent, Node};
    c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(|m| m.nodes.iter()
        .any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Thirsty")))
}

/// Whether a clause speaks of the time of the line: no time said, or now or today, and no frame that puts it in the past or
/// the future. The typed `time` and `frame` say it, never the words.
fn says_now(c: &Content) -> bool {
    use lingua::mcl::Tense;
    matches!(c.time, Time::None | Time::Now | Time::Today) && c.frame.as_ref().is_none_or(|f| matches!(f.tense, None | Some(Tense::Now)))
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

/// Whether a fact is the visitor's last word on where they are from: an origin, or the way they came.
pub fn of_origin(f: &Fact) -> bool {
    f.said.kind == Kind::Origin || (f.said.kind == Kind::Arrival && f.said.pred == Some(Concept::Come))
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
            .filter(|(_, f)| !matches!(f.said.kind, Kind::Deed | Kind::About) && f.percent >= 30 && f.hops < 3 && now.since(f.acquired) <= 2 * GameTime::DAY && f.teller != listener && !lapsed(f, now))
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
        self.of(who, subject).iter().all(|f| matches!(f.said.kind, Kind::Deed | Kind::About)) && self.asked(who, subject).is_none_or(|a| a.day < day)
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

mod clause;
mod heard;
mod plans;
mod words;
use words::{kin_of, place_word, state_quality, state_word, PLACE_WORDS};
#[cfg(test)]
mod tests;
#[cfg(test)]
mod recall_tests;

pub use clause::{coming_from, message as clause_message, origin_np, said_back};
pub use plans::{heard_plan, question_plan};
pub use heard::about_told;
