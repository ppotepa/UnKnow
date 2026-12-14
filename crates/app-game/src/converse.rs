//! A talk with one person, seen from the player's side: the composer that
//! builds a move (act, topic, tone), one exchange through the Overmind, and
//! the words of both sides.

use crate::game::Game;
use kernel::rng::stream;
use kernel::{draw, PersonId, PlaceId, Unit};
use overmind::{Deal, Moment, Op, Policy, Rules, Situation};
use world::items::Item as Thing;
use platform::Key;
use talk::{Act, Move, Talk, Tone};
use world::{Attribute, Claim, DeedKind, Feeling, Tension, World};

/// Where the composer stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Group,
    Act,
    Topic,
    Tone,
    /// The talk ended; the next key closes it.
    Over,
    /// Trade: the keeper's wares and the player's things to sell.
    Wares,
    /// Trade: how much to pay or ask.
    Bid,
}

/// The five rows of the player's menu and the acts under each.
pub const GROUPS: [(&str, &[Act]); 5] = [
    ("Ask", &[Act::Ask]),
    ("Tell", &[Act::Tell, Act::Gossip, Act::Warn]),
    ("Regard", &[Act::Praise, Act::Tease, Act::Insult, Act::Apologise, Act::Console]),
    ("Press", &[Act::Insist, Act::Threaten]),
    ("Leave", &[Act::TakeLeave]),
];

const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];

/// One open talk.
pub struct Conversation {
    pub who: PersonId,
    pub talk: Talk,
    pub stage: Stage,
    pub cursor: usize,
    pub group: usize,
    pub act: Act,
    pub topic: Option<Claim>,
    /// The player's last line and the person's last line.
    pub said: String,
    pub line: String,
    /// Who overheard the last exchange.
    pub overheard: Vec<PersonId>,
    /// True for a trade rather than a talk.
    pub trade: bool,
    /// The bargain being put together.
    pub deal: Option<Deal>,
    /// True while the move being composed asks who people listen to.
    pub town: bool,
    /// The act the last move was answered with.
    pub reply: Option<Act>,
}

/// One row of the menu: what is shown and what it stands for.
pub struct Item {
    pub label: String,
    pub pick: Pick,
}

#[derive(Clone, Copy)]
pub enum Pick {
    Group(usize),
    Act(Act),
    Topic(Option<Claim>),
    Tone(Tone),
    Close,
    /// An item to buy (false) or sell (true).
    Ware(Thing, bool),
    /// A sum of coins; true when it is a haggle that wants a tone.
    Bid(u32, bool),
    /// A row that only informs.
    Nothing,
    /// Ask who people listen to here.
    Town,
}

pub fn tone_name(t: Tone) -> &'static str {
    match t {
        Tone::Plain => "plain",
        Tone::Warm => "warm",
        Tone::Firm => "firm",
        Tone::Sly => "sly",
    }
}

/// The names `phrase` needs, read from the world; the player is "the stranger".
pub struct Names<'a> {
    pub world: &'a World,
    pub player: PersonId,
}

impl phrase::Names for Names<'_> {
    fn person(&self, id: PersonId) -> &str {
        match self.world.people.get(id.index()) {
            Some(p) => &p.name,
            None if id == self.player => "the stranger",
            None => "someone",
        }
    }

    fn place(&self, id: PlaceId) -> &str {
        self.world.places.get(id.index()).map_or("somewhere", |p| p.name.as_str())
    }

    fn incident(&self, what: u8) -> &str {
        ["a fright", "a quarrel", "a theft", "a boar in the fields"][(what % world::social::incident::COUNT) as usize]
    }
}

impl Names<'_> {
    /// A first name, or "you" for the player, for menus.
    pub fn short(&self, id: PersonId) -> String {
        if id == self.player {
            return "you".to_string();
        }
        let name = phrase::Names::person(self, id);
        name.split(' ').next().unwrap_or(name).to_string()
    }

    /// A claim in a few words, for a menu row.
    pub fn label(&self, c: &Claim) -> String {
        match *c {
            Claim::Did { who, what, to, place, .. } => {
                let verb = match what {
                    DeedKind::Beating => "beat",
                    DeedKind::Theft => "stole from",
                    DeedKind::Rescue => "rescued",
                    DeedKind::Gift => "gave to",
                    DeedKind::BrokenPromise => "broke faith with",
                    DeedKind::Insult => "insulted",
                    DeedKind::Lie => "lied to",
                    DeedKind::Hunt => "killed the boar",
                };
                match to {
                    Some(t) => format!("{} {} {}", self.short(who), verb, self.short(t)),
                    None => format!("{} {} at {}", self.short(who), verb, phrase::Names::place(self, place)),
                }
            }
            Claim::Feels { who, feeling, toward } => {
                let verb = match feeling {
                    Feeling::Liking => "likes",
                    Feeling::Trust => "trusts",
                    Feeling::Contempt => "scorns",
                    Feeling::Fear => "fears",
                };
                format!("{} {} {}", self.short(who), verb, self.short(toward))
            }
            Claim::Happened { what, place, .. } => format!("{} at {}", phrase::Names::incident(self, what), phrase::Names::place(self, place)),
            Claim::Owes { who, to } => format!("{} owes {}", self.short(who), self.short(to)),
        }
    }
}

impl Game {
    pub fn names(&self) -> Names<'_> {
        Names { world: self.sim.world(), player: self.player }
    }

    /// Opens a talk with a person: the player greets them and they answer.
    pub fn begin_talk(&mut self, who: PersonId) {
        self.open(who, false);
    }

    /// Opens a trade with a keeper: a greeting first, then the wares.
    pub fn begin_trade(&mut self, who: PersonId) {
        self.open(who, true);
    }

    fn open(&mut self, who: PersonId, trade: bool) {
        self.held = [false; 4];
        self.conv = Some(Conversation {
            who,
            talk: Talk::new(),
            stage: Stage::Group,
            cursor: 0,
            group: 0,
            act: Act::Greet,
            topic: None,
            said: String::new(),
            line: String::new(),
            overheard: Vec::new(),
            trade,
            deal: None,
            town: false,
            reply: None,
        });
        self.make_move(Act::Greet, Tone::Plain, None);
    }

    /// People where the player is, outdoors or in the same room, within five
    /// steps of the player, who might overhear, with their distance.
    pub fn near_player(&self, except: PersonId) -> Vec<(PersonId, u32)> {
        let here = self.player_tile();
        (0..self.player.0)
            .map(PersonId)
            .filter(|&p| p != except && self.with_player(p))
            .map(|p| (p, self.tile_of(p).steps_to(here)))
            .filter(|&(_, steps)| steps <= 5)
            .collect()
    }

    /// The place nearest to the player, where a talk is said to happen.
    pub fn place_here(&self) -> PlaceId {
        if let Some(p) = self.room_place() {
            return p;
        }
        let here = self.player_tile();
        let places = &self.sim.world().places;
        places.iter().min_by_key(|p| (p.entry.steps_to(here), p.id.0)).map_or(PlaceId(0), |p| p.id)
    }

    /// The player makes a move in the open talk. False when the talk does not admit it.
    pub fn make_move(&mut self, act: Act, tone: Tone, topic: Option<Claim>) -> bool {
        let Some(who) = self.conv.as_ref().map(|c| c.who) else { return false };
        let near = self.near_player(who);
        self.exchange_with(Move { actor: self.player, target: who, act, tone, topic }, &near, None)
    }

    /// The player puts a bargain to the keeper of the open trade.
    pub fn make_offer(&mut self, deal: Deal, tone: Tone) -> bool {
        let Some(who) = self.conv.as_ref().map(|c| c.who) else { return false };
        let near = self.near_player(who);
        let meat = |g: &Game| g.soc.goods[g.player.index()].count(Thing::Meat);
        let before = meat(self);
        let made = self.exchange_with(Move { actor: self.player, target: who, act: Act::Offer, tone, topic: None }, &near, Some(deal));
        if deal.seller == self.player && meat(self) < before {
            self.sold_meat(who);
        }
        made
    }

    /// One exchange with a given set of people near. Tension moves back into the simulation.
    pub fn exchange_with(&mut self, mv: Move, near: &[(PersonId, u32)], deal: Option<Deal>) -> bool {
        let Some(mut conv) = self.conv.take() else { return false };
        let n = self.sim.bodies().len();
        let mut tension: Vec<Tension> = (0..n as u32).map(|i| self.sim.tension(PersonId(i))).collect();
        tension.push(self.player_tension);
        let before = tension.clone();
        let mut moment = Moment {
            now: self.sim.now(),
            seed: self.sim.world().params.seed,
            mood: self.sim.mood(),
            place: self.place_here(),
            tension: &mut tension,
            near,
            deal,
        };
        let mut policy = Recorder { names: Names { world: self.sim.world(), player: self.player }, out: self.records.as_mut() };
        let Some(ex) = self.soc.exchange(&mut policy, &mut conv.talk, mv, &mut moment) else {
            conv.said = "(You already asked that.)".to_string();
            self.conv = Some(conv);
            return false;
        };
        for i in 0..n {
            if tension[i] != before[i] {
                self.sim.set_tension(PersonId(i as u32), tension[i]);
            }
        }
        self.player_tension = tension[n];
        self.record(&ex);
        self.jot_exchange(&ex, deal);
        conv.said = match deal {
            // The player asks for what they buy and offers what they sell.
            Some(d) => format!("You: {}", self.trade_words(mv.actor, if d.buyer == mv.actor { Act::Request } else { Act::Offer }, mv.tone, &d)),
            None if mv.act == Act::Greet => String::new(),
            None => self.player_line(&mv),
        };
        conv.line = match (ex.reply(), deal) {
            (Some((act, tone, _)), Some(d)) => self.trade_words(mv.target, act, tone, &d),
            (Some((act, tone, claim)), None) => self.words(mv.target, mv.actor, act, tone, claim, about_of(&mv)),
            (None, _) => "...".to_string(),
        };
        conv.reply = ex.reply().map(|r| r.0);
        conv.overheard = ex.heard.iter().map(|(p, _)| *p).collect();
        for &p in &conv.overheard {
            self.marks.retain(|m| m.0 != p);
            self.marks.push((p, self.age + MARK_FRAMES));
        }
        conv.stage = match (ex.ended, conv.trade) {
            (true, _) => Stage::Over,
            (false, true) => Stage::Wares,
            (false, false) => Stage::Group,
        };
        conv.cursor = 0;
        self.conv = Some(conv);
        true
    }

    /// Writes every operation carried out to the log, in its spelling.
    fn record(&mut self, ex: &overmind::Exchange) {
        let names = self.names();
        let name = |p: PersonId| names.short(p).to_lowercase();
        let mut lines = Vec::new();
        for d in &ex.done {
            lines.push(d.spell(&name));
        }
        for d in &ex.own {
            lines.push(format!("  self: {}", d.spell(&name)));
        }
        for (_, list) in &ex.heard {
            for d in list {
                lines.push(format!("  heard: {}", d.spell(&name)));
            }
        }
        self.log.extend(lines);
    }

    /// The player's move in words.
    fn player_line(&self, mv: &Move) -> String {
        let (claim, about) = match mv.topic {
            Some(Claim::Feels { who, toward, .. }) if who == mv.target => (None, Some(toward)),
            other => (other, None),
        };
        format!("You: {}", self.words(mv.actor, mv.target, mv.act, mv.tone, claim, about))
    }

    /// One line from `speaker` to `listener` through `phrase`.
    pub fn words(&self, speaker: PersonId, listener: PersonId, act: Act, tone: Tone, claim: Option<Claim>, about: Option<PersonId>) -> String {
        let belief = claim.and_then(|c| self.soc.minds.holds(speaker, &c).copied());
        let frame = phrase::Frame {
            act,
            tone,
            claim,
            evidence: belief.map(|b| b.evidence),
            source: belief.and_then(|b| b.teller),
            confidence: belief.map_or(Unit::ONE, |b| b.confidence),
            about: if claim.is_none() { about } else { None },
        };
        let sheet = self.soc.people[speaker.index()].sheet;
        let tension = if speaker == self.player { self.player_tension } else { self.sim.tension(speaker) };
        let who = phrase::Speaker { id: speaker, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension };
        let exchanges = self.conv.as_ref().map_or(0, |c| c.talk.exchanges() as u64);
        let seed = draw(self.sim.world().params.seed, stream::VOICE, speaker.0 as u64, exchanges, self.sim.now().0);
        phrase::say(&frame, &who, listener, self.sim.now().day() as u32, &self.names(), seed)
    }

    /// The rows the composer offers at its current stage.
    pub fn menu(&self) -> Vec<Item> {
        let Some(c) = &self.conv else { return Vec::new() };
        match c.stage {
            Stage::Group => GROUPS.iter().enumerate().map(|(i, g)| Item { label: g.0.to_string(), pick: Pick::Group(i) }).collect(),
            Stage::Act => GROUPS[c.group].1.iter().map(|&a| Item { label: a.name().to_string(), pick: Pick::Act(a) }).collect(),
            Stage::Topic => self.topics(c.who, c.act),
            Stage::Tone => TONES.iter().map(|&t| Item { label: tone_name(t).to_string(), pick: Pick::Tone(t) }).collect(),
            Stage::Over => vec![Item { label: "close".to_string(), pick: Pick::Close }],
            Stage::Wares => self.wares(c.who),
            Stage::Bid => c.deal.map_or(Vec::new(), |d| self.bids(&d)),
        }
    }

    /// Topics for an act, from what the player's own mind holds.
    fn topics(&self, who: PersonId, act: Act) -> Vec<Item> {
        let names = self.names();
        let mine = self.soc.minds.beliefs(self.player);
        let mut items = Vec::new();
        match act {
            Act::Ask | Act::Insist => {
                items.push(Item { label: "what is new".to_string(), pick: Pick::Topic(None) });
                if act == Act::Ask {
                    items.push(Item { label: "who do people heed?".to_string(), pick: Pick::Town });
                }
                for p in self.known_people() {
                    if p != who {
                        let claim = Claim::Feels { who, feeling: Feeling::Liking, toward: p };
                        items.push(Item { label: format!("about {}", names.short(p)), pick: Pick::Topic(Some(claim)) });
                    }
                }
                for b in mine.iter().filter(|b| matches!(b.claim, Claim::Did { .. } | Claim::Happened { .. })) {
                    items.push(Item { label: format!("is it true: {}", names.label(&b.claim)), pick: Pick::Topic(Some(b.claim)) });
                }
            }
            Act::Tell | Act::Gossip | Act::Warn => {
                for b in mine {
                    items.push(Item { label: names.label(&b.claim), pick: Pick::Topic(Some(b.claim)) });
                }
                // A claim of one's own kill can be made whether it is true or not.
                let boast = self.hunt_claim();
                if act == Act::Tell && self.soc.minds.holds(self.player, &boast).is_none() && self.sim.world().lair.is_some() {
                    items.push(Item { label: "I killed the boar".to_string(), pick: Pick::Topic(Some(boast)) });
                }
                if items.is_empty() {
                    items.push(Item { label: "(nothing yet)".to_string(), pick: Pick::Topic(None) });
                }
            }
            _ => items.push(Item { label: "-".to_string(), pick: Pick::Topic(None) }),
        }
        items
    }

    /// People the player has met or holds a belief about, in id order.
    pub fn known_people(&self) -> Vec<PersonId> {
        let mut out: Vec<PersonId> = (0..self.sim.bodies().len() as u32)
            .map(PersonId)
            .filter(|&p| self.soc.minds.relation(self.player, p).familiarity > 0)
            .collect();
        for b in self.soc.minds.beliefs(self.player) {
            let named = match b.claim {
                Claim::Did { who, to, .. } => vec![Some(who), to],
                Claim::Feels { who, toward, .. } => vec![Some(who), Some(toward)],
                Claim::Owes { who, to } => vec![Some(who), Some(to)],
                Claim::Happened { .. } => vec![],
            };
            out.extend(named.into_iter().flatten().filter(|p| *p != self.player));
        }
        out.sort();
        out.dedup();
        out
    }

    /// A key while a talk is open.
    pub fn talk_key(&mut self, key: Key) {
        let rows = self.menu();
        let Some(c) = self.conv.as_mut() else { return };
        match key {
            Key::Up => c.cursor = (c.cursor + rows.len() - 1) % rows.len().max(1),
            Key::Down => c.cursor = (c.cursor + 1) % rows.len().max(1),
            Key::Cancel => self.back(),
            Key::Confirm => {
                if let Some(row) = rows.get(c.cursor) {
                    let pick = row.pick;
                    self.choose(pick);
                }
            }
            _ => {}
        }
    }

    /// One step back in the composer; at the top it takes leave, and after the end it closes.
    fn back(&mut self) {
        let Some(c) = self.conv.as_mut() else { return };
        c.cursor = 0;
        match c.stage {
            Stage::Group | Stage::Wares => {
                self.make_move(Act::TakeLeave, Tone::Plain, None);
            }
            Stage::Bid => c.stage = Stage::Wares,
            Stage::Tone if c.trade => c.stage = Stage::Bid,
            Stage::Over => self.conv = None,
            Stage::Act => c.stage = Stage::Group,
            Stage::Topic if GROUPS[c.group].1.len() > 1 => c.stage = Stage::Act,
            Stage::Topic => c.stage = Stage::Group,
            Stage::Tone => c.stage = Stage::Topic,
        }
    }

    fn choose(&mut self, pick: Pick) {
        let Some(c) = self.conv.as_mut() else { return };
        c.cursor = 0;
        match pick {
            Pick::Close => self.conv = None,
            Pick::Group(g) => {
                c.group = g;
                let acts = GROUPS[g].1;
                if acts == [Act::TakeLeave] {
                    self.make_move(Act::TakeLeave, Tone::Plain, None);
                } else if acts.len() == 1 {
                    self.choose(Pick::Act(acts[0]));
                } else {
                    c.stage = Stage::Act;
                }
            }
            Pick::Act(a) => {
                c.act = a;
                c.stage = Stage::Topic;
                let who = c.who;
                let topics = self.topics(who, a);
                if topics.len() == 1 {
                    self.choose(topics[0].pick);
                }
            }
            Pick::Topic(t) => {
                c.topic = t;
                c.stage = Stage::Tone;
            }
            Pick::Town => {
                c.topic = None;
                c.town = true;
                c.stage = Stage::Tone;
            }
            Pick::Nothing => {}
            Pick::Ware(item, selling) => {
                let who = c.who;
                let deal = self.deal_for(who, item, selling);
                if let Some(c) = self.conv.as_mut() {
                    c.deal = Some(deal);
                    c.stage = Stage::Bid;
                }
            }
            Pick::Bid(coins, haggle) => {
                let Some(deal) = c.deal.as_mut() else { return };
                deal.coins = coins;
                if haggle {
                    c.stage = Stage::Tone;
                } else {
                    let deal = *deal;
                    self.make_offer(deal, Tone::Plain);
                }
            }
            Pick::Tone(t) if c.trade => {
                if let Some(deal) = c.deal {
                    self.make_offer(deal, t);
                }
            }
            Pick::Tone(t) => {
                let (act, topic, town) = (c.act, c.topic, std::mem::take(&mut c.town));
                if !self.make_move(act, t, topic) {
                    if let Some(c) = self.conv.as_mut() {
                        c.stage = Stage::Group;
                    }
                } else if town {
                    self.answer_town();
                }
            }
        }
    }
}

impl Game {
    /// The player asked who people listen to here. Unless the person turned
    /// the question away, their line becomes their view of it: the two who
    /// stand highest, the office holder, and whether they doubt the first.
    pub fn answer_town(&mut self) {
        let Some(c) = &self.conv else { return };
        let who = c.who;
        if matches!(c.reply, None | Some(Act::Refuse | Act::Dismiss | Act::TakeLeave | Act::Insult | Act::Threaten)) {
            return;
        }
        let ranked: Vec<PersonId> = self.soc.ranked().into_iter().filter(|&p| p != self.player).collect();
        let Some(&first) = ranked.first() else { return };
        let heed = phrase::Heed { first, second: ranked.get(1).copied(), office: self.soc.office(), doubt: first != who && self.soc.minds.relation(who, first).trust < 0 };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, who.0 as u64, 0x4845_4544, self.sim.now().0);
        let line = phrase::heed(&heed, who, &self.names(), seed);
        if let Some(c) = self.conv.as_mut() {
            c.said = "You: Who do people listen to here?".to_string();
            c.line = line;
        }
    }
}

/// A policy that decides by the rules and writes each decision down as
/// `overmind::record` gives it, when the session records.
struct Recorder<'a> {
    names: Names<'a>,
    out: Option<&'a mut Vec<String>>,
}

impl Recorder<'_> {
    fn write(&mut self, s: &Situation, ops: &[Op]) {
        let names = &self.names;
        if let Some(out) = self.out.as_mut() {
            out.push(overmind::record(s, ops, &|p| names.short(p).to_lowercase()));
        }
    }
}

impl Policy for Recorder<'_> {
    fn decide(&mut self, s: &Situation) -> Vec<Op> {
        let ops = Rules.decide(s);
        self.write(s, &ops);
        ops
    }

    fn react(&mut self, s: &Situation, reply: Option<Act>) -> Vec<Op> {
        let ops = Rules.react(s, reply);
        self.write(s, &ops);
        ops
    }
}

/// Frames an overhearer's mark stays up.
pub const MARK_FRAMES: u64 = 240;

/// The person a move asks about.
fn about_of(mv: &Move) -> Option<PersonId> {
    match mv.topic? {
        Claim::Feels { who, toward, .. } if who == mv.target => Some(toward),
        c => c.subject(),
    }
}
