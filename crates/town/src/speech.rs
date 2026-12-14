//! The living chat: anyone says a line of free English into space; it reaches
//! each listener by distance, rooms and attention; each listener analyses only
//! what they heard with their own vocabulary and context, decides from what
//! they know whether and how to answer, plans the meaning, and speaks it after
//! a deadline in game time as a new line that others can hear.
//!
//! Free text is perception, never a command: nothing typed changes the world.
//! Only a reply's deed does, and only through the ledger or the handling rules.

use std::collections::BTreeMap;

use kernel::{draw_below, stream, GameTime, Hash64, PersonId};
use know::context::{Context, RefKind};
use lingua::english::{
    Act, Analysis, Arg, Concept, Content, Engine, LanguageContext, LanguageEngine, Referent, SpeechPlan, Utterance,
};
use overmind::Society;
use sim::Sim;
use world::things::{At, Owner, ThingId};
use world::Pos;

use crate::handle::{self, Stand};
use crate::living::Living;
use crate::project::Projects;
use crate::minds::{LineKind, Minds, SpeakFeatures};
use crate::reply::{self, Deed};

/// How far a line carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Volume {
    Whisper,
    Say,
    Call,
}

/// One line said by someone.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Utter {
    pub id: u64,
    pub speaker: PersonId,
    pub from: Stand,
    pub text: String,
    pub volume: Volume,
    pub to: Option<PersonId>,
}

/// What became of a line for one listener.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    OutOfRange,
    Heard,
    Understood,
    Attentive,
    Responding,
    Ignored,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Delivery {
    pub listener: PersonId,
    pub reach: Reach,
    /// What reached them; at the edge of hearing some words become "...".
    pub heard: String,
}

/// One line and what became of it for each listener, kept for reading only (research
/// mode). In no hash; nothing in the town reads it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Seen {
    pub id: u64,
    pub speaker: PersonId,
    pub text: String,
    pub deliveries: Vec<Delivery>,
}

/// A reply, spoken.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Spoken {
    pub utter: Utter,
    pub plan: SpeechPlan,
    /// The id of the line answered.
    pub because: u64,
}

/// A price quoted and not yet taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Quote {
    pub me: PersonId,
    pub asker: PersonId,
    pub thing: ThingId,
    pub qty: u16,
    pub coins: u32,
}

/// What a listener may look at: the world as it is, never changed through this.
pub struct Ground<'a> {
    pub sim: &'a Sim,
    pub soc: &'a Society,
    pub living: Option<&'a Living>,
    pub projects: &'a Projects,
    /// Every body, residents first, then visitors.
    pub stands: Vec<Stand>,
    /// The price now open between the two who talk, if any.
    pub quote: Option<Quote>,
}

/// The same, where a reply's deed must change the world.
pub struct GroundMut<'a> {
    pub sim: &'a Sim,
    pub soc: &'a Society,
    pub living: Option<&'a mut Living>,
    pub projects: &'a Projects,
    pub stands: Vec<Stand>,
    pub minds: Option<&'a mut crate::minds::Minds>,
}

impl GroundMut<'_> {
    pub fn ground(&self) -> Ground<'_> {
        Ground {
            sim: self.sim,
            soc: self.soc,
            living: self.living.as_deref(),
            projects: self.projects,
            stands: self.stands.clone(),
            quote: None,
        }
    }
}

impl Ground<'_> {
    fn with_quote(&self, quote: Option<Quote>) -> Ground<'_> {
        Ground {
            sim: self.sim,
            soc: self.soc,
            living: self.living,
            projects: self.projects,
            stands: self.stands.clone(),
            quote,
        }
    }

    fn name(&self, who: PersonId) -> Option<String> {
        self.sim.world().people.get(who.index()).map(|p| p.name.clone())
    }

    fn resident(&self, who: PersonId) -> bool {
        who.index() < self.sim.bodies().len()
    }
}

/// The stands of the townsfolk, from their bodies.
pub fn resident_stands(sim: &Sim) -> Vec<Stand> {
    sim.bodies()
        .iter()
        .enumerate()
        .map(|(i, b)| Stand {
            who: PersonId(i as u32),
            place: b.inside,
            tile: Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)),
        })
        .collect()
}

const SAY_TILES: i32 = 6;
const CALL_TILES: i32 = 14;
/// Silence for this long ends a conversation.
const STALE: u64 = 10 * GameTime::MINUTE;
const HISTORY: usize = 64;
/// Lines kept for reading (`Chat::recent`).
const SEEN: usize = 8;
/// A concept understood this many times is learnt (twice as many, said).
const LEARN: u8 = 3;
const SALT: u64 = 0x4348_4154;

fn tiles(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

/// How far, for hearing, a line travels to a listener; `None` when it does not
/// reach. Indoors a line is heard in the whole room and by nobody outside it.
pub fn hearing(from: &Stand, to: &Stand, v: Volume, addressed: bool) -> Option<i32> {
    if from.place != to.place {
        return None;
    }
    let d = tiles(from.tile, to.tile);
    match v {
        Volume::Whisper => (addressed && d <= 1).then_some(d),
        Volume::Say | Volume::Call if from.place.is_some() => Some(0),
        Volume::Say => (d <= SAY_TILES).then_some(d),
        Volume::Call => (d <= CALL_TILES).then_some(d),
    }
}

fn blur(text: &str, eff: i32, v: Volume, seed: u64, id: u64, who: PersonId) -> (String, bool) {
    let edge = match v {
        Volume::Whisper => return (text.to_string(), false),
        Volume::Say => SAY_TILES - 2,
        Volume::Call => CALL_TILES - 2,
    };
    if eff <= edge {
        return (text.to_string(), false);
    }
    let p = ((eff - edge) * 40) as u32;
    let mut lost = false;
    let words: Vec<&str> = text
        .split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            if draw_below(seed, stream::TALK, id, SALT ^ (u64::from(who.0) << 16) ^ i as u64, 0, 100) < p {
                lost = true;
                "..."
            } else {
                w
            }
        })
        .collect();
    (words.join(" "), lost)
}

fn names_in(text: &str, name: &str) -> bool {
    let first = name.split_whitespace().next().unwrap_or("").to_lowercase();
    !first.is_empty() && text.split(|c: char| !c.is_alphanumeric()).any(|w| w.to_lowercase() == first)
}

/// What a person understands and says.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Vocab {
    knows: Vec<Concept>,
    says: Vec<Concept>,
    heard: Vec<(Concept, u8)>,
}

/// Words outside everyday talk, which a trade or a curious mind adds.
fn rare(c: Concept) -> bool {
    use Concept::*;
    matches!(
        c,
        Mayor | Baker | Smith | Builder | Guard | Trader | Cart | Roof | Wall | Rope | Salt | Candle | Letter | Wheat
            | Fish | Egg | Milk | Apple | River | Bridge | Stone | Field | Farm | Workshop | Week | Evening | Fire
            | Cut | Make | Saw | Hammer | Bag | Basket | Knife | Plank | Meet | Open
    )
}

fn trade_words(trade: &str) -> &'static [Concept] {
    use Concept::*;
    match trade {
        "smith" => &[Smith, Hammer, Saw, Make, Cut, Stone, Fire, Workshop, Knife],
        "carpenter" => &[Saw, Hammer, Plank, Builder, Workshop, Wall, Roof, Make, Cut, Rope],
        "farmer" => &[Farm, Field, Wheat, Cart, Milk, Egg, Apple, Rope],
        "cook" | "host" => &[Salt, Milk, Egg, Fish, Apple, Candle, Fire, Wheat, Baker],
        "keeper" | "clerk" => &[Shop, Letter, Bag, Basket, Candle, Rope, Trader, Knife, Salt, Week],
        "warden" | "forester" => &[Guard, Rope, Knife, Fire, Cut, Stone],
        _ => &[],
    }
}

fn start_vocab(who: PersonId, g: &Ground) -> Vocab {
    let seed = g.sim.world().params.seed;
    let person = g.sim.world().people.get(who.index());
    let openness = person.map_or(50, |p| u32::from(p.temperament.openness.0) * 100 / 65_535);
    let mut knows = Vec::new();
    let mut says = Vec::new();
    for &c in &Concept::ALL {
        let core = !rare(c);
        let trade = person.is_some_and(|p| trade_words(&p.trade).contains(&c));
        let roll = |salt: u64| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ salt ^ ((c as u64) << 8), 0, 100);
        let extra = person.is_none() || roll(1) < 15 + openness / 4;
        if core || trade || extra {
            knows.push(c);
            if core || trade || roll(2) < 60 {
                says.push(c);
            }
        }
    }
    Vocab { knows, says, heard: Vec::new() }
}

struct Member {
    who: PersonId,
    engagement: u8,
    last: GameTime,
}

struct Conv {
    id: u32,
    members: Vec<Member>,
    ctx: Context,
    refs: Vec<Referent>,
    last: Option<Utterance>,
    last_at: GameTime,
    closed: bool,
    /// The newest line of each speaker here.
    newest: Vec<(PersonId, u64)>,
    quote: Option<Quote>,
}

struct Pending {
    conv: u32,
    me: PersonId,
    speaker: PersonId,
    because: u64,
    due: GameTime,
    volume: Volume,
    heard: Analysis,
    /// The willingness points the net added when the reply was decided.
    bias: i8,
    /// The speak decision the reply's outcome is credited to.
    decision: Option<u64>,
}

/// A reply spoken, watched for two minutes: does the one answered go on?
struct Watch {
    me: PersonId,
    speaker: PersonId,
    decision: u64,
    at: GameTime,
}

/// How long after a reply the answered speaker's next line counts as going on.
const FOLLOW_UP: u64 = 2 * GameTime::MINUTE;

struct Loan {
    thing: ThingId,
    lender: PersonId,
    borrower: PersonId,
    due_day: u32,
    /// The lender's decision to lend, when the lender has a mind.
    decision: Option<u64>,
}

struct Promised {
    id: u32,
    me: PersonId,
    speaker: PersonId,
    kind: Option<world::things::Kind>,
    due_day: u32,
    mark: usize,
    /// The decision of `me` that accepted the promise, when `me` has a mind.
    decision: Option<u64>,
}

/// What the chat has counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub lines: u32,
    pub replies: u32,
    pub cancelled: u32,
    pub sales: u32,
    pub loans: u32,
    pub loans_returned: u32,
    pub loans_overdue: u32,
    pub promises: u32,
    pub promises_kept: u32,
    pub promises_broken: u32,
    pub supports: u32,
    pub learnt: u32,
}

pub struct Chat {
    used: bool,
    next_id: u64,
    next_conv: u32,
    convs: Vec<Conv>,
    pending: Vec<Pending>,
    watches: Vec<Watch>,
    history: Vec<(u64, PersonId, GameTime)>,
    vocab: BTreeMap<u32, Vocab>,
    loans: Vec<Loan>,
    promised: Vec<Promised>,
    supports: Vec<(u32, PersonId)>,
    counters: Counters,
    visitors: Vec<Stand>,
    outbox: Vec<(Spoken, Vec<Delivery>)>,
    next_promise: u32,
    /// The last few lines with their deliveries, for reading only.
    seen: Vec<Seen>,
}

impl Default for Chat {
    fn default() -> Self {
        Chat::new()
    }
}

impl Chat {
    pub fn new() -> Chat {
        Chat {
            used: false,
            next_id: 1,
            next_conv: 1,
            convs: Vec::new(),
            pending: Vec::new(),
            watches: Vec::new(),
            history: Vec::new(),
            vocab: BTreeMap::new(),
            loans: Vec::new(),
            promised: Vec::new(),
            supports: Vec::new(),
            counters: Counters::default(),
            visitors: Vec::new(),
            outbox: Vec::new(),
            next_promise: 1,
            seen: Vec::new(),
        }
    }

    pub fn used(&self) -> bool {
        self.used
    }

    pub fn counters(&self) -> Counters {
        self.counters
    }

    /// Who `who` is talking with now, the most engaged of them.
    pub fn engaged(&self, who: PersonId) -> Option<PersonId> {
        self.convs
            .iter()
            .filter(|c| !c.closed)
            .filter(|c| c.members.iter().any(|m| m.who == who && m.engagement > 0))
            .flat_map(|c| c.members.iter().filter(|m| m.who != who && m.engagement > 0))
            .max_by_key(|m| (m.engagement, std::cmp::Reverse(m.who.0)))
            .map(|m| m.who)
    }

    /// A fresh id for a line.
    pub fn fresh_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn set_visitors(&mut self, v: Vec<Stand>) {
        self.visitors = v;
    }

    pub fn visitors(&self) -> &[Stand] {
        &self.visitors
    }

    /// The last few lines said, oldest first, with what became of each for every listener.
    /// Read-only: no decision of the town reads it.
    pub fn recent(&self) -> &[Seen] {
        &self.seen
    }

    /// Replies spoken since the last call, with who heard them.
    pub fn take_outbox(&mut self) -> Vec<(Spoken, Vec<Delivery>)> {
        std::mem::take(&mut self.outbox)
    }

    /// Teaches a person words, for a scenario or a test.
    pub fn set_vocab(&mut self, who: PersonId, knows: &[Concept], says: &[Concept]) {
        let norm = |v: &[Concept]| {
            let mut v = v.to_vec();
            v.sort();
            v.dedup();
            v
        };
        self.vocab.insert(who.0, Vocab { knows: norm(knows), says: norm(says), heard: Vec::new() });
    }

    /// What a person understands and says, as it stands now.
    pub fn words(&mut self, who: PersonId, g: &Ground) -> (Vec<Concept>, Vec<Concept>) {
        let v = self.vocab_of(who, g);
        (v.knows.clone(), v.says.clone())
    }

    fn vocab_of(&mut self, who: PersonId, g: &Ground) -> &mut Vocab {
        self.vocab.entry(who.0).or_insert_with(|| start_vocab(who, g))
    }

    fn conv_of(&self, a: PersonId, b: PersonId) -> Option<usize> {
        self.convs.iter().position(|c| c.members.iter().any(|m| m.who == a) && c.members.iter().any(|m| m.who == b))
    }

    fn lang(&mut self, listener: PersonId, speaker: PersonId, g: &Ground) -> LanguageContext {
        let (knows, says) = {
            let v = self.vocab_of(listener, g);
            (v.knows.clone(), v.says.clone())
        };
        let (refs, last) = match self.conv_of(listener, speaker) {
            Some(i) => (self.convs[i].refs.clone(), self.convs[i].last.clone()),
            None => (Vec::new(), None),
        };
        LanguageContext { knows, says, referents: refs, last, speaker_name: g.name(speaker), addressee_name: g.name(listener), daypart: Some(daypart(g.sim.now())) }
    }

    fn expire(&mut self, now: GameTime) {
        let pending = &self.pending;
        self.convs.retain(|c| now.since(c.last_at) <= STALE || pending.iter().any(|p| p.conv == c.id));
    }

    fn note_history(&mut self, u: &Utter, now: GameTime) {
        self.history.push((u.id, u.speaker, now));
        if self.history.len() > HISTORY {
            self.history.remove(0);
        }
    }

    /// A line is said. Returns, for every other body, what became of it.
    pub fn say(&mut self, u: Utter, now: GameTime, g: &Ground) -> Vec<Delivery> {
        self.say_with(u, now, g, None)
    }

    /// As `say`, with the minds of the residents: the one who would answer lets their own mind
    /// weigh whether to, and how fast.
    pub fn say_with(&mut self, u: Utter, now: GameTime, g: &Ground, minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.used = true;
        self.next_id = self.next_id.max(u.id + 1);
        self.route(u, now, g, true, minds)
    }

    fn route(&mut self, u: Utter, now: GameTime, g: &Ground, may_answer: bool, mut minds: Option<&mut Minds>) -> Vec<Delivery> {
        self.expire(now);
        if may_answer {
            self.follow_up(&u, now, minds.as_deref_mut());
        }
        self.counters.lines += 1;
        self.note_history(&u, now);
        let seed = g.sim.world().params.seed;
        let everything = LanguageContext::everything();
        let mut out: Vec<Delivery> = Vec::new();
        let mut heard_by: Vec<(PersonId, Delivery, Option<Analysis>)> = Vec::new();
        for s in g.stands.iter().filter(|s| s.who != u.speaker) {
            let addressed = u.to == Some(s.who);
            let Some(eff) = hearing(&u.from, s, u.volume, addressed) else {
                out.push(Delivery { listener: s.who, reach: Reach::OutOfRange, heard: String::new() });
                continue;
            };
            let (text, blurred) = blur(&u.text, eff, u.volume, seed, u.id, s.who);
            let named = g.name(s.who).is_some_and(|n| names_in(&u.text, &n));
            let engaged = self.conv_of(s.who, u.speaker).is_some_and(|i| {
                !self.convs[i].closed && self.convs[i].members.iter().any(|m| m.who == s.who && m.engagement > 0)
            });
            let attention = addressed || named || engaged;
            if !g.resident(s.who) {
                let reach = if blurred {
                    Reach::Heard
                } else if addressed {
                    Reach::Attentive
                } else {
                    Reach::Understood
                };
                out.push(Delivery { listener: s.who, reach, heard: text });
                continue;
            }
            let willing = reply::willing(s.who, g);
            let unwilling = (!attention && willing < 20) || willing < 10;
            if reply::asleep(g, s.who) || unwilling {
                out.push(Delivery { listener: s.who, reach: Reach::Ignored, heard: text });
                continue;
            }
            let cx = self.lang(s.who, u.speaker, g);
            let a = Engine.analyze(&text, &cx);
            let clear = a.readings.first().is_some_and(|r| r.confidence >= 50)
                && a.unknown.is_empty()
                && a.unsupported.is_none();
            if attention && !blurred {
                self.learn(s.who, &u.text, &cx, &everything);
            }
            let reach = match (clear, attention) {
                (true, true) => Reach::Attentive,
                (true, false) => Reach::Understood,
                _ => Reach::Heard,
            };
            heard_by.push((s.who, Delivery { listener: s.who, reach, heard: text }, Some(a)));
        }
        // Only one listener answers: the addressee, else one named, else the most engaged.
        let chosen = if !may_answer {
            None
        } else if let Some(to) = u.to {
            heard_by.iter().position(|h| h.0 == to)
        } else {
            let named = heard_by.iter().position(|h| g.name(h.0).is_some_and(|n| names_in(&u.text, &n)));
            named.or_else(|| {
                heard_by
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| {
                        let c = &self.convs[self.conv_of(h.0, u.speaker)?];
                        let e = c.members.iter().find(|m| m.who == h.0)?.engagement;
                        (!c.closed && e > 0).then_some((e, std::cmp::Reverse(h.0 .0), i))
                    })
                    .max()
                    .map(|x| x.2)
            })
            .or_else(|| {
                // Nobody addressed, nobody engaged: the nearest who understood a greeting, or a question or
                // request in the second person, notices it and answers; the rest are bystanders.
                heard_by
                    .iter()
                    .enumerate()
                    .filter_map(|(i, h)| {
                        let r = h.2.as_ref()?.readings.first()?;
                        if !matches!(h.1.reach, Reach::Understood | Reach::Attentive) {
                            return None;
                        }
                        let second = r.utt.content.as_ref().is_some_and(|c| {
                            [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Addressee)
                        });
                        let ok = match r.utt.act {
                            Act::Greet => true,
                            Act::AskIf | Act::AskWh(_) | Act::Request => second,
                            _ => false,
                        };
                        let s = g.stands.iter().find(|s| s.who == h.0)?;
                        ok.then_some((std::cmp::Reverse(tiles(u.from.tile, s.tile)), reply::willing(h.0, g), std::cmp::Reverse(h.0 .0), i))
                    })
                    .max()
                    .map(|x| x.3)
            })
        };
        if let Some(i) = chosen {
            let me = heard_by[i].0;
            let analysis = heard_by[i].2.clone().unwrap_or_else(|| Engine.analyze(&u.text, &everything));
            if self.engage(me, &u, now, g, analysis, minds) {
                heard_by[i].1.reach = Reach::Responding;
            }
        }
        out.extend(heard_by.into_iter().map(|h| h.1));
        out.sort_by_key(|d| d.listener.0);
        self.seen.push(Seen { id: u.id, speaker: u.speaker, text: u.text.clone(), deliveries: out.clone() });
        if self.seen.len() > SEEN {
            self.seen.remove(0);
        }
        out
    }

    /// Counts the concepts a listener who paid attention would have read had
    /// they known the word; at the third hearing it is theirs.
    fn learn(&mut self, who: PersonId, text: &str, cx: &LanguageContext, everything: &LanguageContext) {
        let full = Engine.analyze(
            text,
            &LanguageContext {
                referents: cx.referents.clone(),
                last: cx.last.clone(),
                speaker_name: cx.speaker_name.clone(),
                addressee_name: cx.addressee_name.clone(),
                ..everything.clone()
            },
        );
        let Some(r) = full.readings.first().filter(|r| r.confidence >= 50) else { return };
        let mut used = Vec::new();
        if let Some(c) = &r.utt.content {
            concepts_of(c, &mut used);
        }
        let Some(v) = self.vocab.get_mut(&who.0) else { return };
        for c in used {
            if v.knows.binary_search(&c).is_ok() && v.says.binary_search(&c).is_ok() {
                continue;
            }
            let n = match v.heard.iter_mut().find(|h| h.0 == c) {
                Some(h) => {
                    h.1 = h.1.saturating_add(1);
                    h.1
                }
                None => {
                    v.heard.push((c, 1));
                    1
                }
            };
            if n == LEARN {
                if let Err(at) = v.knows.binary_search(&c) {
                    v.knows.insert(at, c);
                    self.counters.learnt += 1;
                }
            }
            if n == 2 * LEARN {
                if let Err(at) = v.says.binary_search(&c) {
                    v.says.insert(at, c);
                }
            }
        }
    }

    /// `me` is the one who answers: join the conversation, plan the reply and
    /// set its deadline. False when they choose silence.
    fn engage(&mut self, me: PersonId, u: &Utter, now: GameTime, g: &Ground, analysis: Analysis, minds: Option<&mut Minds>) -> bool {
        let since = self.conv_of(me, u.speaker).filter(|&i| !self.convs[i].closed).map(|i| now.since(self.convs[i].last_at).min(u64::from(u32::MAX)) as u32);
        let at = match self.conv_of(me, u.speaker) {
            Some(i) if !self.convs[i].closed => i,
            _ => {
                self.convs.retain(|c| {
                    !(c.members.iter().any(|m| m.who == me) && c.members.iter().any(|m| m.who == u.speaker))
                });
                let id = self.next_conv;
                self.next_conv += 1;
                self.convs.push(Conv {
                    id,
                    members: vec![
                        Member { who: u.speaker, engagement: 0, last: now },
                        Member { who: me, engagement: 0, last: now },
                    ],
                    ctx: Context::new(id),
                    refs: Vec::new(),
                    last: None,
                    last_at: now,
                    closed: false,
                    newest: Vec::new(),
                    quote: None,
                });
                self.convs.len() - 1
            }
        };
        let conv = &mut self.convs[at];
        for m in &mut conv.members {
            m.engagement = 100;
            m.last = now;
        }
        conv.last_at = now;
        conv.ctx.next_turn(u.speaker);
        match conv.newest.iter_mut().find(|n| n.0 == u.speaker) {
            Some(n) => n.1 = u.id,
            None => conv.newest.push((u.speaker, u.id)),
        }
        let reading = analysis.readings.first().map(|r| r.utt.clone());
        let farewell = reading.as_ref().is_some_and(|r| r.act == Act::Farewell);
        let mut ctx = conv.ctx.clone();
        let g2 = g.with_quote(conv.quote);
        // The mind of the one who would answer weighs whether to, and how fast.
        let (speak, decision) = match minds {
            Some(m) => {
                let act = reading.as_ref().map(|r| r.act);
                let kind = match act {
                    Some(Act::Greet) => LineKind::Greeting,
                    Some(Act::AskIf | Act::AskWh(_)) => LineKind::Question,
                    Some(Act::Request | Act::Offer | Act::Propose) => LineKind::Request,
                    _ => LineKind::Other,
                };
                let feel = g.soc.affect_of(me, g.sim.tension(me));
                let f = SpeakFeatures {
                    willing: reply::willing(me, g),
                    familiarity: g.soc.minds.relation(me, u.speaker).familiarity,
                    addressed: u.to == Some(me),
                    kind,
                    arousal: feel.map_or(0, |a| (a.arousal.0.clamp(0, 65_536) * 100 / 65_536) as u8),
                    hunger: g.living.map_or(0, |l| l.hunger(me)).min(100),
                    work_pressing: reply::pledged(me, g),
                    since_secs: since,
                };
                m.speak_decision(me, &f, now.day() as u32)
            }
            None => (Default::default(), None),
        };
        let planned = reply::respond(me, &analysis, &mut ctx, &g2, now, speak.score);
        let conv = &mut self.convs[at];
        conv.last = reading;
        let cid = conv.id;
        // A newer line of the same speaker replaces any reply still waiting.
        if farewell {
            conv.closed = true;
        }
        self.pending.retain(|p| p.conv != cid);
        match planned {
            None => false,
            Some((_, _, latency)) => {
                self.pending.push(Pending {
                    conv: cid,
                    me,
                    speaker: u.speaker,
                    because: u.id,
                    due: now.plus((i64::from(latency) + i64::from(speak.delay_secs)).max(0) as u64),
                    volume: u.volume,
                    heard: analysis,
                    bias: speak.score,
                    decision,
                });
                true
            }
        }
    }

    /// The speaker of a line goes on within two minutes of a reply to them: the answering
    /// decision of the one who replied is credited +1 (once: the id is the decision's own).
    fn follow_up(&mut self, u: &Utter, now: GameTime, minds: Option<&mut Minds>) {
        let Some(m) = minds else { return };
        let (hit, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches)
            .into_iter()
            .partition(|w| w.speaker == u.speaker && now.since(w.at) <= FOLLOW_UP);
        self.watches = keep;
        for w in hit {
            let id = crate::minds::outcome_id(crate::minds::SPEAK_RESULT | w.decision << 8, w.me, w.speaker, now.day() as u32);
            m.observe(w.me, w.decision, id, kernel::fx::Fx::ONE, now.day() as u32);
        }
    }

    /// Replies whose two minutes have passed without a follow-up: when the one answered is no
    /// longer within hearing the answer was left unheard, which counts -1 to the decision;
    /// otherwise the talk simply ended and nothing is credited.
    fn settle_watches(&mut self, now: GameTime, gm: &mut GroundMut) {
        let (over, keep): (Vec<Watch>, Vec<Watch>) = std::mem::take(&mut self.watches).into_iter().partition(|w| now.since(w.at) > FOLLOW_UP);
        self.watches = keep;
        for w in over {
            let (me_at, from_at) = {
                let g = gm.ground();
                (g.stands.iter().find(|s| s.who == w.me).copied(), g.stands.iter().find(|s| s.who == w.speaker).copied())
            };
            let near = matches!((me_at, from_at), (Some(a), Some(b)) if hearing(&a, &b, Volume::Say, true).is_some());
            if near {
                continue;
            }
            if let Some(m) = gm.minds.as_deref_mut() {
                let id = crate::minds::outcome_id(crate::minds::SPEAK_RESULT | w.decision << 8, w.me, w.speaker, now.day() as u32);
                m.observe(w.me, w.decision, id, -kernel::fx::Fx::ONE, now.day() as u32);
            }
        }
    }

    /// Whether a reply is waiting for its deadline.
    pub fn waiting(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Whether any reply or promise could be due.
    pub fn due(&self, now: GameTime) -> bool {
        self.pending.iter().any(|p| p.due <= now) || !self.promised.is_empty() || !self.loans.is_empty()
    }

    /// Spoken replies whose time has come; each is reconsidered against the
    /// world as it is now, and cancelled if what it rested on has changed.
    pub fn tick(&mut self, now: GameTime, gm: &mut GroundMut) -> Vec<(Spoken, Vec<Delivery>)> {
        if !self.used {
            return Vec::new();
        }
        self.expire(now);
        self.settle_days(now, gm);
        self.settle_watches(now, gm);
        let (mut taken, keep): (Vec<Pending>, Vec<Pending>) =
            std::mem::take(&mut self.pending).into_iter().partition(|p| p.due <= now);
        self.pending = keep;
        taken.sort_by_key(|p| (p.due, p.because));
        let mut spoken = Vec::new();
        for p in taken {
            if let Some(out) = self.speak(p, now, gm) {
                spoken.push(out);
            }
        }
        self.outbox.extend(spoken.iter().cloned());
        spoken
    }

    fn speak(&mut self, p: Pending, now: GameTime, gm: &mut GroundMut) -> Option<(Spoken, Vec<Delivery>)> {
        let Some(ci) = self.convs.iter().position(|c| c.id == p.conv) else {
            self.counters.cancelled += 1;
            return None;
        };
        let (planned, from) = {
            let g = gm.ground();
            let me_at = g.stands.iter().find(|s| s.who == p.me).copied();
            let from_at = g.stands.iter().find(|s| s.who == p.speaker).copied();
            let in_range = matches!((me_at, from_at), (Some(m), Some(f)) if hearing(&f, &m, p.volume, true).is_some());
            let newest = self.convs[ci].newest.iter().find(|n| n.0 == p.speaker).map(|n| n.1);
            if !in_range || newest != Some(p.because) {
                self.counters.cancelled += 1;
                return None;
            }
            let mut ctx = self.convs[ci].ctx.clone();
            let g2 = g.with_quote(self.convs[ci].quote);
            let planned = reply::respond(p.me, &p.heard, &mut ctx, &g2, now, p.bias);
            self.convs[ci].ctx = ctx;
            (planned, me_at?)
        };
        let Some((mut plan, deed, _)) = planned else {
            self.counters.cancelled += 1;
            return None;
        };
        if let Some(d) = &deed {
            if !self.apply(d, p.me, p.speaker, gm) {
                plan = SpeechPlan { utt: Utterance { act: Act::Apologize, content: None, cue: None }, ..plan };
            }
        }
        let mut cx = {
            let g = gm.ground();
            self.lang(p.me, p.speaker, &g)
        };
        cx.speaker_name = gm.ground().name(p.me);
        cx.addressee_name = gm.ground().name(p.speaker);
        let text = Engine.realize(&plan, &cx).text;
        if text.trim().is_empty() {
            self.counters.cancelled += 1;
            return None;
        }
        let id = self.fresh_id();
        let line = Utter { id, speaker: p.me, from, text, volume: p.volume, to: Some(p.speaker) };
        // Remember what was said, for "it" and for the next line.
        let conv = &mut self.convs[ci];
        conv.ctx.next_turn(p.me);
        conv.last = Some(plan.utt.clone());
        conv.last_at = now;
        conv.quote = quote_of(&plan, p.me, p.speaker);
        if let Some(c) = &plan.utt.content {
            for a in [&c.thing, &c.agent] {
                if let Arg::Thing { concept, referent: Some(r), .. } = a {
                    conv.ctx.mention(RefKind::Thing(*r));
                    conv.refs.retain(|x| x.id != *r);
                    conv.refs.push(Referent { id: *r, concept: *concept, person: false, name: None });
                    if conv.refs.len() > 6 {
                        conv.refs.remove(0);
                    }
                }
            }
        }
        if matches!(deed, Some(Deed::Leave)) {
            conv.closed = true;
        }
        let g = gm.ground();
        let deliveries = self.route(line.clone(), now, &g, false, None);
        if let Some(decision) = p.decision {
            self.watches.push(Watch { me: p.me, speaker: p.speaker, decision, at: now });
        }
        self.counters.replies += 1;
        Some((Spoken { utter: line, plan, because: p.because }, deliveries))
    }

    /// Does a reply's deed, through the ledger or the handling rules.
    fn apply(&mut self, d: &Deed, me: PersonId, asker: PersonId, gm: &mut GroundMut) -> bool {
        match d {
            Deed::Leave => true,
            Deed::Support(pr) => {
                self.supports.push((pr.0, me));
                self.counters.supports += 1;
                true
            }
            Deed::Sell { thing, qty, coins } => {
                let Some(l) = gm.living.as_deref_mut() else { return false };
                let place_goods = l.things.get(*thing).is_some_and(|t| matches!(t.owner, world::things::Owner::Place(_)));
                let ok = if place_goods {
                    reply::sell_from_place(l, gm.sim.world(), &gm.stands, *thing, *qty, me, asker, *coins, self.next_id as u32)
                } else {
                    {
                        let seller = reply::seller_of_stock(l, *thing, me);
                        l.ledger.sell(&mut l.things, *thing, *qty, seller, asker, *coins, self.next_id as u32).is_ok()
                    }
                };
                self.counters.sales += ok as u32;
                ok
            }
            Deed::Lend { thing, until_day } => {
                let others: Vec<Stand> = gm.stands.iter().filter(|s| s.who != me).copied().collect();
                let mine = gm.stands.iter().find(|s| s.who == me).copied();
                let (Some(mine), Some(l)) = (mine, gm.living.as_deref_mut()) else { return false };
                let ok = handle::act(&mut l.things, &mine, &others, &handle::Deed::Give(*thing, asker)).is_ok();
                if ok {
                    let today = gm.sim.now().day() as u32;
                    let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Offer, 50, today, *until_day + 2));
                    self.loans.push(Loan { thing: *thing, lender: me, borrower: asker, due_day: *until_day, decision });
                    self.counters.loans += 1;
                }
                ok
            }
            Deed::Promise { what, due_day } => {
                let kind = match &what.thing {
                    Arg::Thing { concept, .. } => reply::kind_of(*concept),
                    _ => None,
                };
                let mark = gm.living.as_deref().map_or(0, |l| l.ledger.entries().len());
                let id = self.next_promise;
                self.next_promise += 1;
                let today = gm.sim.now().day() as u32;
                let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Request, 60, today, *due_day + 2));
                self.promised.push(Promised { id, me, speaker: asker, kind, due_day: *due_day, mark, decision });
                self.counters.promises += 1;
                true
            }
        }
    }

    /// Loans and promises whose day has passed are settled.
    fn settle_days(&mut self, now: GameTime, gm: &mut GroundMut) {
        let today = now.day() as u32;
        for l in std::mem::take(&mut self.loans) {
            if l.due_day >= today {
                self.loans.push(l);
                continue;
            }
            let back = gm.living.as_deref().and_then(|v| v.things.get(l.thing)).is_some_and(|t| t.at == At::Held(l.lender));
            if back {
                self.counters.loans_returned += 1;
            } else {
                self.counters.loans_overdue += 1;
            }
            // The lender sees whether the thing came back: that is theirs to learn from.
            if let (Some(m), Some(d)) = (gm.minds.as_deref_mut(), l.decision) {
                let value = if back { kernel::Fx::ONE } else { -kernel::Fx::ONE };
                let id = crate::minds::outcome_id(crate::minds::LOAN_RESULT | u64::from(l.thing.0) << 8, l.lender, l.borrower, l.due_day);
                m.observe(l.lender, d, id, value, today);
            }
        }
        for p in std::mem::take(&mut self.promised) {
            if p.due_day >= today {
                self.promised.push(p);
                continue;
            }
            let kept = gm.living.as_deref().is_some_and(|l| {
                l.ledger.entries().iter().skip(p.mark).any(|e| match e {
                    crate::ledger::Entry::Moved { id, from: Owner::Person(f), to: Owner::Person(t), .. } => {
                        *f == p.speaker
                            && *t == p.me
                            && l.things.get(*id).is_some_and(|x| p.kind.is_none_or(|k| x.kind == k))
                    }
                    _ => false,
                })
            });
            if kept {
                self.counters.promises_kept += 1;
            } else {
                self.counters.promises_broken += 1;
            }
            // Only the one the goods were promised to sees whether they came.
            if let (Some(m), Some(d)) = (gm.minds.as_deref_mut(), p.decision) {
                let value = if kept { kernel::Fx::ONE } else { -kernel::Fx::ONE };
                let id = crate::minds::outcome_id(crate::minds::PROMISE_RESULT, p.me, p.speaker, p.due_day);
                m.observe(p.me, d, id, value, today);
            }
        }
    }

    /// Who pledged to which project in talk.
    pub fn supports(&self) -> &[(u32, PersonId)] {
        &self.supports
    }

    /// Feeds everything the chat holds into a hash.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u64(self.next_id).u32(self.next_conv).u64(self.convs.len() as u64);
        for c in &self.convs {
            h.u32(c.id).u64(c.last_at.0).u8(c.closed as u8);
            c.ctx.digest(h);
            for m in &c.members {
                h.u32(m.who.0).u8(m.engagement).u64(m.last.0);
            }
            for n in &c.newest {
                h.u32(n.0 .0).u64(n.1);
            }
            for r in &c.refs {
                h.u32(r.id).u16(r.concept as u16);
            }
            if let Some(q) = &c.quote {
                h.u8(1).u32(q.thing.0).u16(q.qty).u32(q.coins);
            }
        }
        h.u64(self.pending.len() as u64);
        for p in &self.pending {
            h.u32(p.conv).u32(p.me.0).u32(p.speaker.0).u64(p.because).u64(p.due.0);
        }
        for w in &self.watches {
            h.u32(w.me.0).u32(w.speaker.0).u64(w.decision).u64(w.at.0);
        }
        for (id, who, at) in &self.history {
            h.u64(*id).u32(who.0).u64(at.0);
        }
        h.u64(self.vocab.len() as u64);
        for (who, v) in &self.vocab {
            h.u32(*who).u64(v.knows.len() as u64).u64(v.says.len() as u64);
            for c in &v.knows {
                h.u16(*c as u16);
            }
            for c in &v.says {
                h.u16(*c as u16);
            }
            for (c, n) in &v.heard {
                h.u16(*c as u16).u8(*n);
            }
        }
        for l in &self.loans {
            h.u32(l.thing.0).u32(l.lender.0).u32(l.borrower.0).u32(l.due_day);
            if let Some(d) = l.decision {
                h.u64(d);
            }
        }
        for p in &self.promised {
            h.u32(p.id).u32(p.me.0).u32(p.speaker.0).u32(p.due_day).u64(p.mark as u64);
            if let Some(d) = p.decision {
                h.u64(d);
            }
        }
        for (pr, who) in &self.supports {
            h.u32(*pr).u32(who.0);
        }
        let c = &self.counters;
        for n in [
            c.lines, c.replies, c.cancelled, c.sales, c.loans, c.loans_returned, c.loans_overdue, c.promises,
            c.promises_kept, c.promises_broken, c.supports, c.learnt,
        ] {
            h.u32(n);
        }
    }
}

fn concepts_of(c: &Content, out: &mut Vec<Concept>) {
    out.push(c.pred);
    for a in [&c.agent, &c.patient, &c.thing, &c.owner, &c.place] {
        if let Arg::Thing { concept, .. } = a {
            out.push(*concept);
        }
    }
    if let Some(r) = &c.reason {
        concepts_of(r, out);
    }
}

/// The price a plan quotes, as an open offer between two.
fn quote_of(plan: &SpeechPlan, me: PersonId, asker: PersonId) -> Option<Quote> {
    let c = plan.utt.content.as_ref()?;
    if plan.utt.act != Act::Assert || c.pred != Concept::Cost || c.neg {
        return None;
    }
    let Arg::Thing { referent: Some(id), .. } = c.thing else { return None };
    Some(Quote { me, asker, thing: ThingId(id), qty: c.qty.unwrap_or(1).min(u32::from(u16::MAX)) as u16, coins: c.coins? })
}

/// The part of the day a greeting or a farewell is worded for.
fn daypart(now: GameTime) -> lingua::english::Daypart {
    use lingua::english::Daypart;
    match (now.0 % GameTime::DAY) / GameTime::HOUR {
        5..=10 => Daypart::Morning,
        11..=16 => Daypart::Day,
        17..=20 => Daypart::Evening,
        _ => Daypart::Night,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_daypart_follows_the_clock() {
        use super::{daypart, GameTime};
        use lingua::english::Daypart;
        let at = |h: u64| GameTime(h * GameTime::HOUR);
        assert_eq!(daypart(at(6)), Daypart::Morning);
        assert_eq!(daypart(at(12)), Daypart::Day);
        assert_eq!(daypart(at(18)), Daypart::Evening);
        assert_eq!(daypart(at(23)), Daypart::Night);
        assert_eq!(daypart(at(2)), Daypart::Night);
    }

    use super::*;
    use crate::{Board, Ctx, Life};
    use kernel::Unit;
    use lingua::english::Certainty;
    use overmind::Persona;
    use world::things::Kind;
    use world::{Params, PlaceKind, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona {
            sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
            temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        }
    }

    struct Fix {
        sim: Sim,
        soc: Society,
        board: Board,
        life: Life,
        inn: kernel::PlaceId,
        host: PersonId,
        visitor: PersonId,
    }

    impl Fix {
        fn new() -> Fix {
            Fix::seeded(7)
        }

        fn seeded(seed: u64) -> Fix {
            let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
            let board = Board::on_square(&world);
            let jobs: Vec<kernel::PlaceId> = world.people.iter().map(|p| p.work).collect();
            let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
            let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
            let visitor = PersonId(world.people.len() as u32);
            let mut sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let mut life = Life::new(&sim, &mut soc);
            life.set_living(&sim);
            // Wait until the host is at work in the inn.
            for _ in 0..(24 * 60) {
                if sim.bodies()[host.index()].inside == Some(inn) {
                    break;
                }
                sim.advance(60);
            }
            assert_eq!(sim.bodies()[host.index()].inside, Some(inn), "the host reaches the inn");
            let mut f = Fix { sim, soc, board, life, inn, host, visitor };
            f.place_visitor(Some(inn), None);
            f
        }

        fn host_stand(&self) -> Stand {
            speech_stand(&self.sim, self.host)
        }

        /// The visitor stands at a place, by default where the host stands.
        fn place_visitor(&mut self, place: Option<kernel::PlaceId>, tile: Option<Pos>) {
            let tile = tile.unwrap_or(self.host_stand().tile);
            self.life.set_visitors(vec![Stand { who: self.visitor, place, tile }], 50);
        }

        fn visitor_stand(&self) -> Stand {
            self.life.chat().visitors()[0]
        }

        fn say(&mut self, text: &str, volume: Volume, to: Option<PersonId>) -> Vec<Delivery> {
            let id = self.life.chat.fresh_id();
            let u = Utter { id, speaker: self.visitor, from: self.visitor_stand(), text: text.to_string(), volume, to };
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.say(u, &mut cx)
        }

        /// Lets game seconds pass, a second at a time, and returns the replies spoken.
        fn wait(&mut self, seconds: u32) -> Vec<Spoken> {
            let mut out = Vec::new();
            for _ in 0..seconds {
                self.sim.advance(1);
                let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
                self.life.tick(&mut cx);
                out.extend(self.life.take_speech().into_iter().map(|s| s.0));
            }
            out
        }

        fn ask_host(&mut self, text: &str) -> (Vec<Delivery>, Vec<Spoken>) {
            let to = Some(self.host);
            let d = self.say(text, Volume::Say, to);
            let s = self.wait(12);
            println!("{text:?} -> {:?}", s.iter().map(|x| (x.plan.utt.act, x.utter.text.clone())).collect::<Vec<_>>());
            (d, s)
        }

        fn things(&mut self) -> &mut crate::living::Living {
            self.life.living.as_mut().expect("living")
        }
    }

    const EIGHT: [&str; 8] = [
        "Good day.",
        "What is your name?",
        "Do you have wood?",
        "How much is the wood?",
        "Can I borrow an axe?",
        "Good day.",
        "How much is the bread?",
        "Thank you.",
    ];

    /// The eight lines said to the host in turn, one in two addressed; what came of each (the
    /// seconds until the reply, and its act), and the hash of the town afterwards.
    fn eight_lines(seed: u64, cfg: Option<crate::minds::Config>, affect: bool) -> (Vec<Option<(u32, Act)>>, u64, Fix) {
        let mut f = Fix::seeded(seed);
        if affect {
            f.life.set_affect(true, &mut f.soc);
        }
        if let Some(cfg) = cfg {
            let n = f.sim.world().people.len();
            f.life.set_minds(crate::minds::Minds::new(cfg, seed, n));
        }
        let mut out = Vec::new();
        for (i, text) in EIGHT.iter().enumerate() {
            let to = (i % 2 == 0).then_some(f.host);
            f.say(text, Volume::Say, to);
            let mut got = None;
            for sec in 1..=12u32 {
                let s = f.wait(1);
                if let Some(x) = s.first() {
                    got = Some((sec, x.plan.utt.act));
                    break;
                }
            }
            f.wait(30);
            out.push(got);
        }
        let h = f.life.hash();
        (out, h, f)
    }

    fn cfg(mode: crate::minds::Mode, mask: mind::Mask) -> crate::minds::Config {
        crate::minds::Config { mode, profile: mind::Profile::P64, learner: mind::Learner::Off, mask, net_max: 20 }
    }

    /// The eight lines on seeds 1 to 3 without a mind, taken before the speak decision existed.
    const BASELINE: [u64; 3] = [0x373d45cbfdc288ae, 0xb5415e3fe389c811, 0x11083e613cfbfa79];

    #[test]
    fn rules_and_no_minds_keep_the_eight_lines() {
        use crate::minds::Mode;
        for seed in 1..=3u64 {
            let (plain, h, _) = eight_lines(seed, None, true);
            assert_eq!(h, BASELINE[seed as usize - 1], "seed {seed}: the hash is as before");
            assert!(plain.iter().all(|r| r.is_some()), "{plain:?}");
            let (rules, _, f) = eight_lines(seed, Some(cfg(Mode::Rules, mind::Mask::none())), true);
            assert_eq!(rules, plain, "seed {seed}: Rules mode answers as before");
            assert!(f.life.minds().is_some_and(|m| m.last_speak().is_none()));
            // Compare records what the net would do and changes no answer or delay.
            let (cmp, _, f) = eight_lines(seed, Some(cfg(Mode::Compare, mind::Mask::none())), true);
            assert_eq!(cmp, plain, "seed {seed}: Compare mode changes nothing");
            assert!(f.life.minds().is_some_and(|m| m.last_speak().is_some_and(|n| !n.applied && n.fin == n.rule)));
        }
    }

    /// Lines whose answer or delay changed from the rules', over seeds 1 to 3, and how many
    /// lines there were; and the same count of speak decisions the net moved at all.
    fn share(mode: crate::minds::Mode, mask: mind::Mask) -> (u32, u32, u32) {
        let (mut changed, mut lines, mut moved) = (0, 0, 0);
        for seed in 1..=3u64 {
            let (plain, _, _) = eight_lines(seed, None, true);
            let (net, _, f) = eight_lines(seed, Some(cfg(mode, mask)), true);
            lines += plain.len() as u32;
            changed += plain.iter().zip(&net).filter(|(a, b)| a != b).count() as u32;
            let note = f.life.minds().and_then(|m| m.last_speak().copied());
            println!("seed {seed} last speak decision {note:?}");
            moved += u32::from(note.is_some_and(|n| n.net != 0 || n.delay != 0));
        }
        (changed, lines, moved)
    }

    #[test]
    fn the_net_moves_whether_and_how_fast_a_resident_answers() {
        use crate::minds::Mode;
        use mind::{Mask, Module};
        let full = share(Mode::Net, Mask::none());
        let no_exec = share(Mode::Net, Mask::none().off(Module::Executive));
        let no_social = share(Mode::Net, Mask::none().off(Module::Social));
        println!("SHARE net {full:?}; executive off {no_exec:?}; social off {no_social:?}");
        assert!(full.0 > 0, "some decisions differ from the rules: {full:?}");
        assert_eq!(no_exec.0, 0, "with the readout off the net adds nothing: {no_exec:?}");
        assert_ne!(full.0, no_exec.0);
        assert_eq!(share(Mode::Net, Mask::none()), full, "deterministic");
    }

    #[test]
    fn a_follow_up_within_two_minutes_credits_the_answer() {
        use crate::minds::Mode;
        let mut c = cfg(Mode::Net, mind::Mask::none());
        c.learner = mind::Learner::Bandit { rate: kernel::Fx(1 << 14) };
        let (_, _, f) = eight_lines(1, Some(c), true);
        let host = f.host;
        let st = f.life.minds().and_then(|m| m.state(host)).expect("the host has a mind");
        // Seven of the eight lines were followed by the next within two minutes, each crediting the reply before it.
        assert!(st.credited().len() >= 5, "credited {}", st.credited().len());
    }

    fn speech_stand(sim: &Sim, who: PersonId) -> Stand {
        resident_stands(sim)[who.index()]
    }

    fn content(s: &Spoken) -> &Content {
        s.plan.utt.content.as_ref().expect("a plan with content")
    }

    fn only(spoken: Vec<Spoken>) -> Spoken {
        assert_eq!(spoken.len(), 1, "exactly one reply: {spoken:?}");
        spoken.into_iter().next().unwrap()
    }

    #[test]
    fn speech_into_empty_space_gets_no_answer_and_whisper_is_private() {
        let mut f = Fix::new();
        f.sim.advance(2 * 3600);
        // Nobody is addressed and nobody is engaged: nothing answers.
        f.place_visitor(None, Some(Pos::new(0, 0)));
        let d = f.say("Hello, is anyone here?", Volume::Call, None);
        assert!(d.iter().all(|d| d.reach != Reach::Responding));
        assert!(f.wait(30).is_empty());
        // Outdoors, by hand: two near, a third far.
        let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
            .collect();
        let (a, b) = (awake[0], awake[1]);
        let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
            .map(|i| Stand { who: PersonId(i), place: None, tile: Pos::new(80 + i as i32 * 20, 80) })
            .collect();
        stands[a.index()].tile = Pos::new(11, 10);
        stands[b.index()].tile = Pos::new(12, 10);
        let me = Stand { who: f.visitor, place: None, tile: Pos::new(10, 10) };
        stands.push(me);
        let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living(), projects: f.life.projects(), stands, quote: None };
        let mut chat = Chat::new();
        let line = |chat: &mut Chat, v| Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Good morning".into(), volume: v, to: Some(a) };
        let u = line(&mut chat, Volume::Say);
        let say = chat.say(u, f.sim.now(), &g);
        let reach = |d: &[Delivery], who| d.iter().find(|d| d.listener == who).unwrap().reach;
        assert_eq!(reach(&say, a), Reach::Responding);
        assert!(matches!(reach(&say, b), Reach::Understood | Reach::Heard));
        let u = line(&mut chat, Volume::Whisper);
        let whisper = chat.say(u, f.sim.now(), &g);
        assert_ne!(reach(&whisper, a), Reach::OutOfRange);
        assert_eq!(reach(&whisper, b), Reach::OutOfRange);
        assert!(whisper.iter().find(|d| d.listener == b).unwrap().heard.is_empty());
    }

    #[test]
    fn the_eight_lines_at_the_inn_get_grounded_answers() {
        let mut f = Fix::new();
        let host = f.host;
        let name = f.sim.world().people[host.index()].name.to_lowercase();

        // 1. A greeting is greeted back.
        let (d, s) = f.ask_host("Hello \u{1F642}");
        assert_eq!(d.iter().find(|d| d.listener == host).unwrap().reach, Reach::Responding);
        assert_eq!(only(s).plan.utt.act, Act::Greet);
        assert_eq!(f.life.chat().engaged(f.visitor), Some(host));

        // 2. A name is told, or deflected; nothing else.
        let (_, s) = f.ask_host("What's your name?");
        let s = only(s);
        match s.plan.utt.act {
            Act::Assert => assert!(s.utter.text.to_lowercase().contains(first_word(&name)), "{}", s.utter.text),
            act => assert_eq!(act, Act::Refuse),
        }

        // 3. Whose notebook: only an owner or their household says.
        let book = {
            let l = f.things();
            l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Notebook)).expect("a notebook")
        };
        let stranger = (0..f.sim.world().people.len() as u32)
            .map(PersonId)
            .find(|&p| p != host && f.sim.world().people[p.index()].home != f.sim.world().people[host.index()].home)
            .unwrap();
        f.things().things.set_owner(book, Owner::Person(stranger)).unwrap();
        let other = f.sim.world().people[stranger.index()].name.to_lowercase();
        let (_, s) = f.ask_host("Whose notebook is on this table?");
        let s = only(s);
        assert_eq!(s.plan.certainty, Certainty::DontKnow, "{}", s.utter.text);
        assert!(!s.utter.text.to_lowercase().contains(first_word(&other)));
        f.things().things.set_owner(book, Owner::Person(host)).unwrap();
        let (_, s) = f.ask_host("Whose notebook is on this table?");
        let s = only(s);
        assert_eq!(s.plan.certainty, Certainty::Sure);
        assert_eq!(content(&s).agent, Arg::Speaker);

        // 4. Stock and price; the price is what the keeper asks for the real stock.
        let stock = f.stock_of(host, Kind::Loaf);
        assert!(stock > 0, "the host sells bread");
        let (_, s) = f.ask_host("Do you have bread?");
        let s = only(s);
        assert!(!content(&s).neg);
        assert_eq!(content(&s).qty, Some(stock));
        let said = s.utter.text.to_lowercase();
        assert!(!said.contains("just so you know") && !said.starts_with("well,"), "{said}");
        let (_, s) = f.ask_host("How much is it?");
        let s = only(s);
        let want = overmind::ask(
            world::items::Item::Bread,
            1,
            stock as u16,
            f.soc.minds.relation(host, f.visitor),
            f.sim.tension(host),
        )
        .unwrap();
        assert_eq!(content(&s).coins, Some(want));
        // Taking it moves goods and coins together.
        let vis = f.visitor;
        let before = f.things().ledger.coins(crate::ledger::Account::Person(vis));
        let (_, s) = f.ask_host("I'll take it");
        assert_eq!(only(s).plan.utt.act, Act::Accept);
        let (visitor, host_id) = (f.visitor, f.host);
        let l = f.things();
        assert_eq!(l.ledger.coins(crate::ledger::Account::Person(visitor)), before - want);
        assert!(l.things.held_by(visitor).iter().any(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)));
        assert!(l.things.check().is_ok());
        // The loaf that changed hands is the buyer's own, and the sale is in the ledger.
        let loaf = l.things.held_by(visitor).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
        assert_eq!(l.things.get(loaf).unwrap().owner, Owner::Person(visitor));
        assert!(l.ledger.entries().iter().any(|e| matches!(e, crate::ledger::Entry::Moved { id, to: Owner::Person(t), .. } if *id == loaf && *t == visitor)));
        let _ = host_id;

        // 5. A loan: a stranger is refused, a trusted friend is lent the axe.
        let axe = {
            let l = f.things();
            let axe = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Axe)).expect("an axe");
            l.things.move_to(axe, At::Held(host)).unwrap();
            l.things.set_owner(axe, Owner::Person(host)).unwrap();
            axe
        };
        f.place_visitor(Some(f.inn), None);
        let (_, s) = f.ask_host("Can I borrow your axe until tomorrow?");
        assert_eq!(only(s).plan.utt.act, Act::Refuse);
        assert_eq!(f.things().things.get(axe).unwrap().at, At::Held(host));
        f.soc.minds.adjust(host, f.visitor, 60, 40, 40);
        let (_, s) = f.ask_host("Can I borrow your axe until tomorrow?");
        assert_eq!(only(s).plan.utt.act, Act::Accept);
        let vis = f.visitor;
        assert_eq!(f.things().things.get(axe).unwrap().at, At::Held(vis));
        assert_eq!(f.life.chat().counters().loans, 1);

        // 6. A road: agreement is a pledge to a real project; otherwise a reason.
        let (_, s) = f.ask_host("Why don't we build a road through the forest?");
        let s = only(s);
        if s.plan.utt.act == Act::Accept {
            assert!(!f.life.chat().supports().is_empty());
        } else {
            assert!(f.life.chat().supports().is_empty());
            assert_eq!(s.plan.utt.act, Act::Assert, "an opinion, not an offer: {}", s.utter.text);
            let said = s.utter.text.to_lowercase();
            assert!(said.contains("because") && !said.contains("shall i"), "an opinion with its reason: {said}");
        }

        // 7. A promise is accepted and remembered with its day.
        let (_, s) = f.ask_host("I can bring wood tomorrow.");
        assert_eq!(only(s).plan.utt.act, Act::Thank);
        assert_eq!(f.life.chat().counters().promises, 1);

        // 8. A farewell is answered and the talk is over at once.
        let to = Some(f.host);
        f.say("Goodbye.", Volume::Say, to);
        assert_eq!(f.life.chat().engaged(f.visitor), None);
        assert_eq!(f.life.chat().engaged(f.host), None);
        assert_eq!(only(f.wait(12)).plan.utt.act, Act::Farewell);
    }

    #[test]
    fn a_question_that_parses_is_answered_and_only_nonsense_is_not_understood() {
        let mut f = Fix::new();
        let (_, s) = f.ask_host("How goes the road?");
        let s = only(s);
        assert_ne!(s.plan.utt.act, Act::Clarify, "{}", s.utter.text);
        assert_eq!(s.utter.text, "I don't know of a road.");
        let (_, s) = f.ask_host("Qzx blorf wibble?");
        assert_eq!(only(s).plan.utt.act, Act::Clarify);
    }

    #[test]
    fn a_resident_quotes_and_sells_the_places_stock_only_while_working_there_inside() {
        use crate::ledger::Account;
        let mut f = Fix::new();
        let (host, inn, visitor) = (f.host, f.inn, f.visitor);
        // The counter's loaves belong to the place itself.
        let loaf = {
            let l = f.things();
            let loaf = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf && matches!(l.things.root(i), At::Room(p, _) if p == inn))).unwrap();
            l.things.set_owner(loaf, Owner::Place(inn)).unwrap();
            loaf
        };
        let qty = f.things().things.get(loaf).unwrap().qty;
        let mut stands = resident_stands(&f.sim);
        stands.push(Stand { who: visitor, place: Some(inn), tile: stands[host.index()].tile });
        let stock = |f: &mut Fix, stands: &[Stand], who: PersonId| {
            let g = Ground { sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects, stands: stands.to_vec(), quote: None };
            crate::reply::own_things(&g, who, Kind::Loaf).iter().map(|m| u32::from(m.1)).sum::<u32>()
        };
        // The host works at the inn and stands in it: the stock is quotable.
        let mut here = stands.clone();
        here[host.index()].place = Some(inn);
        assert_eq!(stock(&mut f, &here, host), u32::from(qty));
        // Outdoors, or standing in another room, the same host quotes none of it.
        let mut away = here.clone();
        away[host.index()].place = None;
        assert_eq!(stock(&mut f, &away, host), 0);
        // Someone who works elsewhere, standing in the inn, quotes none of it either.
        let other = (0..f.sim.world().people.len() as u32).map(PersonId).find(|&p| f.sim.world().people[p.index()].work != inn).unwrap();
        let mut guest = here.clone();
        guest[other.index()].place = Some(inn);
        assert_eq!(stock(&mut f, &guest, other), 0);
        // A sale outside refuses and changes nothing; inside it moves the goods and pays the place.
        let world = f.sim.world().clone();
        let coins = f.things().ledger.coins(Account::Person(visitor));
        {
            let l = f.life.living.as_mut().unwrap();
            assert!(!crate::reply::sell_from_place(l, &world, &away, loaf, 1, host, visitor, 2, 0));
            assert_eq!((l.things.get(loaf).unwrap().qty, l.ledger.coins(Account::Place(inn))), (qty, 0));
            assert!(crate::reply::sell_from_place(l, &world, &here, loaf, 1, host, visitor, 2, 0));
            assert_eq!(l.ledger.coins(Account::Place(inn)), 2);
            assert_eq!(l.ledger.coins(Account::Person(visitor)), coins - 2);
            assert_eq!(l.things.get(loaf).unwrap().qty, qty - 1);
            assert!(l.things.held_by(visitor).iter().any(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf && t.owner == Owner::Person(visitor))));
            l.reconcile().unwrap();
        }
    }

    fn first_word(s: &str) -> &str {
        s.split_whitespace().next().unwrap_or("")
    }

    impl Fix {
        fn stock_of(&mut self, who: PersonId, kind: Kind) -> u32 {
            let l = self.things();
            l.things
                .ids()
                .into_iter()
                .filter_map(|i| l.things.get(i))
                .filter(|t| t.kind == kind && (t.at == At::Held(who) || t.owner == Owner::Person(who)))
                .map(|t| u32::from(t.qty))
                .sum()
        }

        /// Settles the days of the chat as if `days` more had passed.
        fn later(&mut self, days: u64) {
            let now = self.sim.now().plus(days * GameTime::DAY);
            let mut gm = GroundMut {
                sim: &self.sim,
                soc: &self.soc,
                living: self.life.living.as_mut(),
                projects: &self.life.projects,
                stands: Vec::new(),
                minds: self.life.minds.as_mut(),
            };
            self.life.chat.tick(now, &mut gm);
        }
    }

    #[test]
    fn a_promise_is_kept_or_broken_by_what_was_handed_over() {
        for keep in [true, false] {
            let mut f = Fix::new();
            let (host, visitor) = (f.host, f.visitor);
            let (_, s) = f.ask_host("I can bring wood tomorrow.");
            assert_eq!(only(s).plan.utt.act, Act::Thank);
            if keep {
                let l = f.things();
                let wood = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
                l.ledger.sell(&mut l.things, wood, 2, visitor, host, 0, 0).expect("a gift through the ledger");
            }
            f.later(3);
            let c = f.life.chat().counters();
            assert_eq!((c.promises_kept, c.promises_broken), if keep { (1, 0) } else { (0, 1) });
        }
    }

    /// A promise of wood, kept or not, with the host's mind on: the host's state afterwards,
    /// and the state of someone who was not in it, before and after.
    fn promise_run(keep: bool, mode: crate::minds::Mode, learner: mind::Learner) -> (mind::MindState, mind::MindState, mind::MindState, mind::MindState) {
        let mut f = Fix::new();
        let (host, visitor) = (f.host, f.visitor);
        let cfg = crate::minds::Config { mode, profile: mind::Profile::P64, learner, mask: mind::Mask::none(), net_max: 20 };
        f.life.set_minds(crate::minds::Minds::new(cfg, 7, f.sim.world().people.len()));
        let bystander = PersonId((host.0 + 1) % 16);
        if let Some(m) = f.life.minds.as_mut() {
            m.stir(host);
            m.stir(bystander);
        }
        let snap = |f: &Fix, who: PersonId| f.life.minds().and_then(|m| m.state(who).cloned()).unwrap_or_else(|| mind::MindState::new(&mind::Topology::build(mind::Profile::P64, 7), 7, mind::MindId(0)));
        let (host0, by0) = (snap(&f, host), snap(&f, bystander));
        let (_, s) = f.ask_host("I can bring wood tomorrow.");
        assert_eq!(only(s).plan.utt.act, Act::Thank);
        if keep {
            let l = f.things();
            let wood = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
            l.ledger.sell(&mut l.things, wood, 2, visitor, host, 0, 0).expect("a gift through the ledger");
        }
        f.later(3);
        f.later(6);
        (host0, snap(&f, host), by0, snap(&f, bystander))
    }

    #[test]
    fn a_kept_promise_teaches_plus_one_to_the_one_promised_and_a_broken_one_minus_one() {
        let bandit = mind::Learner::Bandit { rate: kernel::Fx(1 << 14) };
        let (h0, kept, b0, by) = promise_run(true, crate::minds::Mode::Net, bandit);
        assert_eq!(kept.updates(), h0.updates() + 1, "credited once, though settled twice");
        assert_ne!(kept.deltas(), h0.deltas());
        assert_eq!(by, b0, "nobody else learns from it");
        let (_, broken, _, _) = promise_run(false, crate::minds::Mode::Net, bandit);
        assert_eq!(broken.updates(), kept.updates());
        assert_ne!(broken.deltas(), kept.deltas(), "the other sign moves the other way");
        // Learner off, and no minds (Rules): nothing moves.
        let (h0, off, _, _) = promise_run(true, crate::minds::Mode::Net, mind::Learner::Off);
        assert_eq!(off.deltas(), h0.deltas());
        let (h0, rules, _, _) = promise_run(true, crate::minds::Mode::Rules, bandit);
        assert_eq!(rules.deltas(), h0.deltas());
    }

    #[test]
    fn a_pending_reply_is_cancelled_when_the_asker_walks_away() {
        let mut f = Fix::new();
        let to = Some(f.host);
        let d = f.say("Do you have bread?", Volume::Say, to);
        assert_eq!(d.iter().find(|d| d.listener == f.host).unwrap().reach, Reach::Responding);
        // Out of the door before the answer is due.
        f.place_visitor(None, Some(Pos::new(0, 0)));
        assert!(f.wait(15).is_empty());
        assert_eq!(f.life.chat().counters().cancelled, 1);
        assert_eq!(f.life.chat().counters().replies, 0);
    }

    #[test]
    fn a_newer_line_replaces_the_reply_not_yet_spoken() {
        let mut f = Fix::new();
        let to = Some(f.host);
        f.say("Do you have bread?", Volume::Say, to);
        f.say("Hello", Volume::Say, to);
        let s = only(f.wait(12));
        assert_eq!(s.plan.utt.act, Act::Greet);
    }

    #[test]
    fn two_listeners_with_different_words_understand_one_line_differently() {
        let mut f = Fix::new();
        f.sim.advance(2 * 3600);
        let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
            .collect();
        let (a, b) = (awake[0], awake[1]);
        let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
            .map(|i| Stand { who: PersonId(i), place: None, tile: Pos::new(80 + i as i32 * 20, 80) })
            .collect();
        stands[a.index()].tile = Pos::new(11, 10);
        stands[b.index()].tile = Pos::new(12, 10);
        let me = Stand { who: f.visitor, place: None, tile: Pos::new(10, 10) };
        stands.push(me);
        let all: Vec<Concept> = Concept::ALL.to_vec();
        let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Axe).collect();
        let mut chat = Chat::new();
        chat.set_vocab(a, &all, &all);
        chat.set_vocab(b, &without, &without);
        let mut replies = Vec::new();
        for who in [a, b] {
            let g = Ground { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None };
            let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Can I borrow your axe until tomorrow?".into(), volume: Volume::Say, to: Some(who) };
            let d = chat.say(u, f.sim.now(), &g);
            let mine = d.iter().find(|d| d.listener == who).unwrap();
            assert_eq!(mine.reach, Reach::Responding);
            let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, living: None, projects: f.life.projects(), stands: stands.clone(), minds: None };
            let out = chat.tick(f.sim.now().plus(30), &mut gm);
            replies.push(out.into_iter().next().expect("a reply").0);
        }
        // One reads a loan request and answers about the axe; the other asks what was meant.
        assert_ne!(replies[0].plan.utt.act, Act::Clarify);
        assert_eq!(replies[1].plan.utt.act, Act::Clarify);
    }

    #[test]
    fn a_word_heard_understood_three_times_is_learnt() {
        let mut f = Fix::new();
        let host = f.host;
        let all: Vec<Concept> = Concept::ALL.to_vec();
        let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Axe).collect();
        f.life.chat.set_vocab(host, &without, &without);
        for _ in 0..3 {
            f.ask_host("Do you have an axe?");
        }
        let v = f.life.chat.vocab.get(&host.0).unwrap();
        assert!(v.knows.contains(&Concept::Axe));
        assert!(!v.says.contains(&Concept::Axe));
        assert_eq!(f.life.chat().counters().learnt, 1);
    }


    #[test]
    fn an_unaddressed_greeting_or_second_person_question_is_noticed_a_statement_is_not() {
        let mut f = Fix::new();
        let d = f.say("It is a fine day.", Volume::Say, None);
        assert!(d.iter().all(|d| d.reach != Reach::Responding));
        let d = f.say("Hello \u{1F642}", Volume::Say, None);
        assert_eq!(d.iter().filter(|d| d.reach == Reach::Responding).count(), 1);
        assert_eq!(only(f.wait(12)).plan.utt.act, Act::Greet);
        assert_eq!(f.life.chat().engaged(f.visitor), Some(f.host));
    }
    #[test]
    fn the_same_script_gives_the_same_hash_and_silence_changes_nothing() {
        let run = || {
            let mut f = Fix::new();
            f.ask_host("Hello");
            f.ask_host("Do you have bread?");
            f.ask_host("How much is it?");
            f.ask_host("Goodbye.");
            f.life.hash()
        };
        assert_eq!(run(), run());
        let quiet = Fix::new();
        assert!(!quiet.life.chat().used());
        let mut loud = Fix::new();
        loud.ask_host("Hello");
        assert_ne!(quiet.life.hash(), loud.life.hash());
    }
}
