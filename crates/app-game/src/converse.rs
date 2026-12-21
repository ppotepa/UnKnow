//! A talk with one person, seen from the player's side: the composer that
//! builds a move (act, topic, tone), one exchange through the Overmind, and
//! the words of both sides.

use town::item_words::ItemWords;
use crate::game::Game;
use kernel::rng::stream;
use kernel::{draw, PersonId, PlaceId, Unit};
use overmind::{Deal, Moment, Op, Policy, Rules, Situation};
use world::items::Item as Stuff;
use platform::Key;
use talk::{Act, Move, Talk, Tone};
use crate::{claims, reads};
use know::claim::Claim;
use world::{Attribute, Feeling, Tension, World};
#[cfg(test)]
use world::Gist;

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
    /// A request: the terms offered to its author, or their counter to accept.
    Terms,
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
    /// The request being taken up, by its id.
    pub request: Option<u32>,
    /// Set for the group conversation panel; ordinary talks leave this empty.
    pub group_id: Option<u32>,
    /// The participant selected as the player's addressee.
    pub group_target: Option<PersonId>,
    /// Claim staged for a group utterance.
    pub group_claim: Option<Claim>,
    /// The haggle over the bargain on the table, started by the first offer below the asking price.
    /// The bridge from a typed line reads it too.
    pub haggle: Option<overmind::Haggle>,
    /// The other lines of the lot and the goods given in part payment (`trade_screen.rs`).
    pub cart: Cart,
}

/// What the trade window sets beside the deal's own item: more lines of the same lot (the deal's
/// item and count are the line being edited), the player's goods given in part payment, and whether
/// a click on one of the player's things ticks it for that.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cart {
    /// The other lines of the lot, all bought or all sold as the deal is; at most `LOT_LINES - 1`.
    pub lines: Vec<(Stuff, u16)>,
    /// The player's goods offered as part payment (barter).
    pub swap: Vec<(Stuff, u16)>,
    /// A click on the player's things ticks them for the swap instead of choosing them to sell.
    pub barter: bool,
    /// Whether the lines of the cart are the player's to sell.
    pub selling: bool,
    /// The coins the lot was put to the keeper for, kept for the tone that follows.
    pub total: Option<u32>,
}

/// One row of the menu: what is shown and what it stands for.
pub struct Item {
    pub label: String,
    pub pick: Pick,
}

#[derive(Clone)]
pub enum Pick {
    Group(usize),
    Act(Act),
    Topic(Option<Claim>),
    Tone(Tone),
    Close,
    /// An item to buy (false) or sell (true).
    Ware(Stuff, bool),
    /// A sum of coins; true when it is a haggle that wants a tone.
    Bid(u32, bool),
    /// A row that only informs.
    Nothing,
    /// Ask who people listen to here.
    Town,
    /// Take up a request this person answers for, by its id.
    Request(u32),
    /// Offer to do the request for this many coins.
    TakeUp(u16),
    /// Accept the sum the other side countered with.
    Accept,
    Listen,
    JoinGroup,
    GroupTarget(PersonId),
    GroupClaim(Claim),
    SharePrivate,
    SharePublic,
    LeaveGroup,
}

pub fn tone_name(t: Tone) -> &'static str {
    match t {
        Tone::Plain => "plain",
        Tone::Warm => "warm",
        Tone::Firm => "firm",
        Tone::Sly => "sly",
    }
}

/// How the names of `Names` read: in full for speech, short for menus, as
/// tokens and place ids for the chronicle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Speech,
    Menu,
    Log,
    /// What the player's own mind holds: names only as far as they are known.
    Mind,
}

/// The game's one set of names for what frames refer to: people, places,
/// kinds of people (trades), beasts, items and feelings. In speech the player
/// is "the stranger"; in menus and the chronicle, "you".
pub struct Names<'a> {
    pub world: &'a World,
    pub player: PersonId,
    pub style: Style,
    /// The chronicle's short names, for `Style::Log`.
    pub log: Option<&'a crate::journal::Journal>,
    /// What the player knows of people; when set, menus and the player's mind use only known names.
    pub known: Option<&'a crate::known::Known>,
}

impl world::Namer for Names<'_> {
    fn person(&self, id: PersonId) -> String {
        if let (Style::Log, Some(j)) = (self.style, self.log) {
            return j.name(id);
        }
        if let Some(k) = self.known.filter(|k| matches!(self.style, Style::Menu | Style::Mind) && !k.named(id)) {
            if self.world.people.get(id.index()).is_some() {
                return k.describe(self.world, id);
            }
        }
        let full = match self.world.people.get(id.index()) {
            Some(p) => p.name.as_str(),
            None if id == self.player && self.style == Style::Speech => "the stranger",
            None if id == self.player => "you",
            None => "someone",
        };
        match self.style {
            Style::Speech => full.to_string(),
            Style::Mind => full.split(' ').next().unwrap_or(full).to_string(),
            _ => full.split(' ').next().unwrap_or(full).to_lowercase(),
        }
    }

    fn place(&self, id: PlaceId) -> String {
        match self.style {
            Style::Log => format!("p{}", id.0),
            _ => self.world.places.get(id.index()).map_or("somewhere".to_string(), |p| p.name.clone()),
        }
    }

    fn kind(&self, k: u8) -> String {
        world::kind_word(k).to_string()
    }

    fn beast(&self, b: u8) -> String {
        world::beast::word(b).to_string()
    }

    fn item(&self, i: u8) -> String {
        Stuff::ALL.get(i as usize).map_or("thing", |t| t.name()).to_string()
    }

    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().to_string()
    }
}

impl Names<'_> {
    /// How the player may call someone met: the first name once the face is
    /// tied to it, else what can be seen of them ("a stranger", "a smith").
    pub fn seen(&self, id: PersonId) -> String {
        match self.known {
            Some(k) if id != self.player => k.short_label(self.world, id),
            _ => self.short(id),
        }
    }

    /// A first name, or "you" for the player, for menus.
    pub fn short(&self, id: PersonId) -> String {
        if id == self.player {
            return "you".to_string();
        }
        let name = world::Namer::person(self, id);
        name.split(' ').next().unwrap_or(&name).to_string()
    }

    /// A frame in a few words, for a menu row: the plain sentence with short
    /// names and no closing mark.
    #[cfg(test)]
    pub fn label(&self, c: &Gist, today: u32) -> String {
        self.label_claim(&overmind::claim_of(c), today)
    }

    /// `label`, on a claim.
    pub fn label_claim(&self, c: &Claim, today: u32) -> String {
        let short = Names { style: Style::Menu, ..*self };
        let line = phrase::plain(c, today, &short);
        line.trim_end_matches(['.', '?']).to_string()
    }
}

impl Game {
    /// Names for speech.
    pub fn names(&self) -> Names<'_> {
        Names { world: self.sim.world(), player: self.player, style: Style::Speech, log: None, known: None }
    }

    /// Names as the player's own mind has them: only what the player knows.
    pub fn mind_names(&self) -> Names<'_> {
        Names { style: Style::Mind, known: Some(&self.known), ..self.names() }
    }

    /// Names for the chronicle and the record of decisions.
    pub fn log_names(&self) -> Names<'_> {
        Names { world: self.sim.world(), player: self.player, style: Style::Log, log: Some(&self.journal), known: None }
    }

    /// Opens a talk with a person: the player greets them and they answer.
    ///
    /// In organic speech there is one speech path: the box to type in opens, addressed to the
    /// person, and what the player types goes out through `Life::say`. No topic composer.
    pub fn begin_talk(&mut self, who: PersonId) {
        if self.typed_talk() {
            self.open_line_to(who);
            return;
        }
        self.open(who, false);
    }

    /// Opens a trade with a keeper: a greeting first, then the wares.
    pub fn begin_trade(&mut self, who: PersonId) {
        self.open(who, true);
    }

    /// Opens a talk by the menu even in organic speech: the first menu lists the requests the person
    /// answers for (the mouse's "ask for work").
    pub(crate) fn begin_menu_talk(&mut self, who: PersonId) {
        self.open(who, false);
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
            request: None,
            group_id: None,
            group_target: None,
            group_claim: None,
            haggle: None,
            cart: Cart::default(),
        });
        self.make_move_claim(Act::Greet, Tone::Plain, None);
        self.after_greeting(who);
        // The one greeted stops, turns to the player and waits (packet LIVE). A trade waits
        // as it always has.
        if !trade && self.conv.as_ref().is_some_and(|c| c.who == who && c.stage != Stage::Over) {
            let (player, at) = (self.player, self.spot());
            let mut cx = town::Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.hold_talk(who, player, at, &mut cx);
        }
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
    #[cfg(test)]
    pub fn make_move(&mut self, act: Act, tone: Tone, topic: Option<Gist>) -> bool {
        self.make_move_claim(act, tone, topic.as_ref().map(overmind::claim_of).as_ref())
    }

    /// `make_move`, the topic a claim.
    pub fn make_move_claim(&mut self, act: Act, tone: Tone, topic: Option<&Claim>) -> bool {
        let Some(who) = self.conv.as_ref().map(|c| c.who) else { return false };
        let near = self.near_player(who);
        self.exchange_with(Move::new(self.player, who, act, tone, topic), &near, None)
    }

    /// The player puts a bargain to the keeper of the open trade.
    pub fn make_offer(&mut self, deal: Deal, tone: Tone) -> bool {
        let Some(who) = self.conv.as_ref().map(|c| c.who) else { return false };
        let near = self.near_player(who);
        let meat = |g: &Game| g.soc.goods[g.player.index()].count(Stuff::Meat);
        let before = meat(self);
        let bought = deal.buyer == self.player && self.diary.iter().all(|l| !l.starts_with("Your first purchase"));
        let made = self.exchange_with(Move::new(self.player, who, Act::Offer, tone, None), &near, Some(deal));
        if made && bought && self.soc.goods[self.player.index()].count(deal.item) > 0 {
            let coins = if deal.coins == 1 { "1 coin".to_string() } else { format!("{} coins", deal.coins) };
            self.diary.push(format!("Your first purchase: {} for {coins}.", deal.item.count_words(deal.count)));
        }
        if deal.seller == self.player && meat(self) < before {
            self.sold_meat(who);
        }
        made
    }

    /// One exchange with a given set of people near. Tension moves back into the simulation.
    pub fn exchange_with(&mut self, mv: Move, near: &[(PersonId, u32)], deal: Option<Deal>) -> bool {
        let Some(mut conv) = self.conv.take() else { return false };
        // One kept waiting past their ease may brush the line off (packet LIVE).
        let kept = mv.actor == self.player && self.life.kept_waiting(mv.target);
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
        let mut policy = Recorder { names: Names { world: self.sim.world(), player: self.player, style: Style::Menu, log: None, known: None }, out: self.records.as_mut() };
        let Some(ex) = self.soc.exchange_kept(&mut policy, &mut conv.talk, mv.clone(), &mut moment, kept) else {
            conv.said = "(You already asked that.)".to_string();
            self.conv = Some(conv);
            return false;
        };
        // Coins that moved in the exchange are entries of the ledger before anything else reads them.
        self.life.one_purse(&mut self.soc);
        // A trade the exchange carried out is kept for the keeper's and the customer's memory of it.
        let keeper = if mv.actor == self.player { mv.target } else { mv.actor };
        self.life.record_exchange(self.sim.now().day() as u32, keeper, &ex);
        for i in 0..n {
            if tension[i] != before[i] {
                self.sim.set_tension(PersonId(i as u32), tension[i]);
            }
        }
        self.player_tension = tension[n];
        self.record(&ex);
        self.jot_exchange(&ex, deal);
        if mv.actor == self.player && self.life.waiting().is_some_and(|w| w.who == mv.target) {
            self.life.talk_said(self.sim.now());
        }
        // What was said may have let someone know a request was done.
        self.town_settle();
        conv.said = match deal {
            // The player asks for what they buy and offers what they sell.
            Some(d) => format!("You: {}", self.trade_words(mv.actor, if d.buyer == mv.actor { Act::Request } else { Act::Offer }, mv.tone, &d)),
            None if mv.act == Act::Greet => String::new(),
            None => self.player_line(&mv),
        };
        let reply = ex.reply();
        conv.line = match (&reply, deal) {
            (Some((act, tone, _)), Some(d)) => self.trade_words(mv.target, *act, *tone, &d),
            (Some((act, tone, claim)), None) => self.words_claim(mv.target, mv.actor, *act, *tone, claim.as_ref(), about_of(&mv)),
            (None, _) => "...".to_string(),
        };
        if let (None, Some((act, _, claim))) = (deal, &reply) {
            let act = *act;
            let how = crate::known::How::Told(mv.target);
            if let Some(claim) = claim {
                self.hear_spoken_of(claim, mv.target, mv.actor, how, act == Act::Introduce);
                let source = self.soc.minds.held(mv.target, claim).and_then(|h| h.teller);
                if let Some(source) = source.filter(|&p| p != mv.target) {
                    self.hear_name(source, how, false);
                }
            } else if let Some(about) = about_of(&mv).filter(|&p| p != mv.target && p != mv.actor) {
                if matches!(act, Act::Introduce | Act::Ask | Act::DontKnow | Act::Gossip | Act::Warn | Act::Vouch | Act::Praise | Act::Tease | Act::Insult) {
                    self.hear_name(about, how, act == Act::Introduce);
                }
            } else if act == Act::Introduce {
                self.known.introduce(mv.target, how, self.sim.now().day() as u32);
            }
        }
        let who = mv.target;
        if let Some(said) = conv.said.strip_prefix("You: ").filter(|s| !s.is_empty()) {
            self.note_line_claim(crate::lines::Thread::Person(who), crate::lines::Source::Said, Some(self.player), said.to_string(), mv.claim());
        }
        self.note_line_claim(crate::lines::Thread::Person(who), crate::lines::Source::Heard, Some(who), conv.line.clone(), reply.as_ref().and_then(|r| r.2.as_ref()));
        conv.reply = reply.as_ref().map(|r| r.0);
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
        let names = Names { style: Style::Menu, ..self.names() };
        let mut lines = Vec::new();
        for d in &ex.done {
            lines.push(d.spell(&names));
        }
        for d in &ex.own {
            lines.push(format!("  self: {}", d.spell(&names)));
        }
        for (_, list) in &ex.heard {
            for d in list {
                lines.push(format!("  heard: {}", d.spell(&names)));
            }
        }
        self.log.extend(lines);
    }

    /// The player's move in words.
    fn player_line(&self, mv: &Move) -> String {
        let (claim, about) = match mv.claim() {
            Some(c) if reads::feeling_of(c, mv.target) => (None, reads::done_to(c)),
            other => (other, None),
        };
        format!("You: {}", self.words_claim(mv.actor, mv.target, mv.act, mv.tone, claim, about))
    }

    /// One line from `speaker` to `listener` through `phrase`.
    #[cfg(test)]
    pub fn words(&self, speaker: PersonId, listener: PersonId, act: Act, tone: Tone, claim: Option<Gist>, about: Option<PersonId>) -> String {
        self.words_claim(speaker, listener, act, tone, claim.as_ref().map(overmind::claim_of).as_ref(), about)
    }

    /// `words`, the claim a claim.
    pub fn words_claim(&self, speaker: PersonId, listener: PersonId, act: Act, tone: Tone, claim: Option<&Claim>, about: Option<PersonId>) -> String {
        let belief = claim.and_then(|c| self.soc.minds.held(speaker, c));
        let said = phrase::Utterance {
            act,
            tone,
            claim: None,
            evidence: belief.as_ref().map(|h| h.evidence),
            source: belief.as_ref().and_then(|h| h.teller),
            confidence: belief.as_ref().map_or(Unit::ONE, |h| h.confidence),
            about: if claim.is_none() { about } else { None },
        };
        let frame = match claim {
            Some(c) => said.with_claim(c),
            None => said,
        };
        let sheet = self.soc.people[speaker.index()].sheet;
        let tension = if speaker == self.player { self.player_tension } else { self.sim.tension(speaker) };
        let who = phrase::Speaker { id: speaker, wits: sheet.attribute(Attribute::Wits), warmth: sheet.attribute(Attribute::Warmth), tension };
        let exchanges = self.conv.as_ref().map_or(0, |c| c.talk.exchanges() as u64);
        let seed = draw(self.sim.world().params.seed, stream::VOICE, speaker.0 as u64, exchanges, self.sim.now().0);
        phrase::say(&frame, &who, listener, self.sim.now().day() as u32, &self.names(), seed)
    }
}

mod menu;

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
        for named in [Some(heed.first), heed.second, heed.office].into_iter().flatten().filter(|&p| p != who) {
            self.hear_name(named, crate::known::How::Told(who), false);
        }
        if let Some(c) = self.conv.as_mut() {
            c.said = "You: Who do people listen to here?".to_string();
            c.line = line.clone();
        }
        // The answer replaces the reply in the talk, so it is a line of the thread too.
        self.note_line_claim(crate::lines::Thread::Person(who), crate::lines::Source::Heard, Some(who), line, None);
    }
}

/// A policy that decides by the rules and writes each decision down as
/// `overmind::record` gives it, when the session records.
struct Recorder<'a> {
    names: Names<'a>,
    out: Option<&'a mut Vec<String>>,
}

impl Recorder<'_> {
    fn write(&mut self, s: &Situation, ops: &[Op], phase: overmind::RecordPhase) {
        let names = &self.names;
        if let Some(out) = self.out.as_mut() {
            out.push(overmind::record_phase(s, names, ops, phase));
        }
    }
}

impl Policy for Recorder<'_> {
    fn decide(&mut self, s: &Situation) -> Vec<Op> {
        let ops = Rules.decide(s);
        self.write(s, &ops, overmind::RecordPhase::Decide);
        ops
    }

    fn react(&mut self, s: &Situation, reply: Option<Act>) -> Vec<Op> {
        let ops = Rules.react(s, reply);
        self.write(s, &ops, overmind::RecordPhase::React(reply));
        ops
    }
}

/// Frames an overhearer's mark stays up.
pub const MARK_FRAMES: u64 = 240;

mod live;

#[cfg(test)]
#[path = "live_tests.rs"]
mod live_tests;

/// The person a move asks about.
fn about_of(mv: &Move) -> Option<PersonId> {
    let c = mv.claim()?;
    if reads::feeling_of(c, mv.target) {
        reads::done_to(c)
    } else {
        reads::subject(c)
    }
}

#[cfg(test)]
mod claim_tests;
