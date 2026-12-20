//! A villager's memory of events, in one format (docs/lingua.md section 19, FOUNDATION decision 58; the switch
//! `Organic.memory`).
//!
//! A record ([`Mem`]) holds what happened as an MCL message with the world's ids, how it is known (done by me, done
//! to me, seen, heard, told), when (the game day and the first and last minute of the day), how often, and how
//! vividly it was laid down (strength from the holder's [`Profile`], clarity from the attention at that moment).
//! Its fingerprint hashes the kind, the day and the key roles, so that a repeat updates the record instead of adding
//! one. Every record has one line of text (`UK-MEM-1|...`), and a person's records one file (`UK-MEMFILE-1|...`).
//!
//! Its sources include a sale (`Trade`), a line of talk (`Talk` and, for the line heard, `Move`), a person
//! in sight (`Sight`) and a witnessed or performed action (`Deed`). Nothing here draws a number,
//! reads the clock or iterates a hash map; the time is the game's.
use std::collections::{BTreeMap, BTreeSet};

use kernel::{EventId, GameTime, Hash64, PersonId, PlaceId, Unit};
use lingua::mcl::{Act, Aspect, Attrs, Certainty, Ent, Message, Node, NodeId, Role, Source, Tense};
use world::Attribute;

/// What a record is about.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    /// A person seen (`See`).
    Sight,
    /// A talk with a person (`Talk`).
    Talk,
    /// A line of a talk: a question, a telling, a promise, an offer (`Ask`, `Tell`, `Say`, `Promise`, `Offer`).
    Move,
    /// A sale, gift, loan or payment (`Sell`, `Buy`, `Give`, `Lend`, `Pay`).
    Trade,
    /// A harmful or kind deed.
    Deed,
    /// A state of a place or a thing.
    State,
    /// Records of a kind folded into one.
    Summary,
    /// Something the holder decided toward a person (a refusal, a choice), with the reason (`Mem::why`).
    Decision,
}

impl Kind {
    /// Every kind, in the order of `Kind as usize`.
    pub const ALL: [Kind; 8] = [Kind::Sight, Kind::Talk, Kind::Move, Kind::Trade, Kind::Deed, Kind::State, Kind::Summary, Kind::Decision];
    const NAMES: [&'static str; 8] = ["sight", "talk", "move", "trade", "deed", "state", "summary", "decision"];

    /// The name in the text form.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// The kind of a name.
    pub fn parse(s: &str) -> Option<Kind> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

/// How a record is known.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Ev {
    /// Done by me.
    Did,
    /// Done to me.
    Got,
    /// Seen.
    Saw,
    /// Heard said.
    Heard,
    /// Told to me by `from`.
    Told,
}

impl Ev {
    const ALL: [Ev; 5] = [Ev::Did, Ev::Got, Ev::Saw, Ev::Heard, Ev::Told];
    const NAMES: [&'static str; 5] = ["did", "got", "saw", "heard", "told"];

    /// The name in the text form.
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// The way of a name.
    pub fn parse(s: &str) -> Option<Ev> {
        Self::NAMES.iter().position(|n| *n == s).map(|i| Self::ALL[i])
    }
}

/// One record of a memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Mem {
    pub kind: Kind,
    /// The fingerprint ([`fingerprint`]).
    pub fp: u64,
    /// The game day.
    pub day: u32,
    /// The first and the last minute of the day it happened (0 to 1439).
    pub first: u16,
    pub last: u16,
    /// How many times it happened within the record.
    pub n: u16,
    /// How vivid it was laid down, 0 to 255 (the holder's gain for the kind; decay comes later).
    pub strength: u8,
    /// The attention when it was laid down, 0 to 100.
    pub clarity: u8,
    pub ev: Ev,
    /// The teller, for `Told`.
    pub from: Option<PersonId>,
    /// What it means, with the world's ids.
    pub msg: Message,
    /// The reason of a decision, as a message with the world's ids; none for every other record.
    pub why: Option<Message>,
}

/// The mark of the first version of the line format.
const LINE_TAG: &str = "UK-MEM-1";
/// The mark of the second version: a record with a reason (`...|from|<bytes of the message>|message|reason`).
const LINE_TAG_2: &str = "UK-MEM-2";
/// The mark of the first version of the file format.
const FILE_TAG: &str = "UK-MEMFILE-1";
/// Where a sight outdoors is placed in a key.
const OUTDOORS: u32 = 0xFFFF_FFFF;

fn hhmm(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

fn minute_of(s: &str) -> Result<u16, String> {
    let (h, m) = s.split_once(':').ok_or_else(|| format!("bad time {s:?}"))?;
    let (h, m): (u16, u16) = (h.parse().map_err(|_| format!("bad time {s:?}"))?, m.parse().map_err(|_| format!("bad time {s:?}"))?);
    if h > 23 || m > 59 {
        return Err(format!("bad time {s:?}"));
    }
    Ok(h * 60 + m)
}

impl Mem {
    /// `UK-MEM-1|kind|fp(16 lowercase hex)|day|HH:MM|HH:MM|n|str|clar|ev|from or -|mcl text`. A record with a reason is
    /// `UK-MEM-2|...|from or -|<bytes of the mcl text>|mcl text|reason text`: the reason comes last, and the length tells
    /// where the message ends, as the message holds ` | ` itself.
    pub fn line(&self) -> String {
        let head = |tag: &str| {
            format!(
                "{tag}|{}|{:016x}|{}|{}|{}|{}|{}|{}|{}|{}",
                self.kind.name(),
                self.fp,
                self.day,
                hhmm(self.first),
                hhmm(self.last),
                self.n,
                self.strength,
                self.clarity,
                self.ev.name(),
                self.from.map_or("-".to_string(), |p| p.0.to_string()),
            )
        };
        let text = self.msg.spell();
        match &self.why {
            None => format!("{}|{text}", head(LINE_TAG)),
            Some(why) => format!("{}|{}|{text}|{}", head(LINE_TAG_2), text.len(), why.spell()),
        }
    }

    /// The record of a line. The message comes last and may hold ` | `, so only the first eleven fields are split; a
    /// line with a reason (`UK-MEM-2`) gives the length of the message first.
    pub fn parse_line(line: &str) -> Result<Mem, String> {
        let f: Vec<&str> = line.trim_end_matches(['\r', '\n']).splitn(12, '|').collect();
        if f.len() != 12 || (f[0] != LINE_TAG && f[0] != LINE_TAG_2) {
            return Err(format!("not a {LINE_TAG} line: {line:?}"));
        }
        let num = |s: &str, what: &str| -> Result<u64, String> { s.parse().map_err(|_| format!("bad {what} {s:?}")) };
        let (first, last) = (minute_of(f[4])?, minute_of(f[5])?);
        let from = match f[10] {
            "-" => None,
            s => Some(PersonId(u32::try_from(num(s, "teller")?).map_err(|_| format!("bad teller {s:?}"))?)),
        };
        let (msg, why) = if f[0] == LINE_TAG {
            (Message::parse(f[11]).map_err(|e| format!("bad message: {e:?}"))?, None)
        } else {
            let (len, rest) = f[11].split_once('|').ok_or_else(|| format!("no message length in {line:?}"))?;
            let len = usize::try_from(num(len, "message length")?).map_err(|_| format!("bad message length {len:?}"))?;
            let text = rest.get(..len).ok_or_else(|| format!("bad message length {len}"))?;
            let reason = rest[len..].strip_prefix('|').ok_or_else(|| format!("no reason after the message in {line:?}"))?;
            (
                Message::parse(text).map_err(|e| format!("bad message: {e:?}"))?,
                Some(Message::parse(reason).map_err(|e| format!("bad reason: {e:?}"))?),
            )
        };
        Ok(Mem {
            kind: Kind::parse(f[1]).ok_or_else(|| format!("bad kind {:?}", f[1]))?,
            fp: u64::from_str_radix(f[2], 16).map_err(|_| format!("bad fingerprint {:?}", f[2]))?,
            day: u32::try_from(num(f[3], "day")?).map_err(|_| format!("bad day {:?}", f[3]))?,
            first,
            last,
            n: u16::try_from(num(f[6], "count")?).map_err(|_| format!("bad count {:?}", f[6]))?,
            strength: u8::try_from(num(f[7], "strength")?).map_err(|_| format!("bad strength {:?}", f[7]))?,
            clarity: u8::try_from(num(f[8], "clarity")?).map_err(|_| format!("bad clarity {:?}", f[8]))?,
            ev: Ev::parse(f[9]).ok_or_else(|| format!("bad way {:?}", f[9]))?,
            from,
            msg,
            why,
        })
    }
}

/// The fingerprint: a hash of the kind's name, the day (0 for a summary, which has none) and the key bytes.
pub fn fingerprint(kind: Kind, day: u32, key: &[u8]) -> u64 {
    let mut h = Hash64::new();
    h.bytes(kind.name().as_bytes()).u32(if kind == Kind::Summary { 0 } else { day }).bytes(key);
    h.finish()
}

/// What a person notices and keeps, from the sheet, the character, the temperament and the trade. Per kind
/// (index = `Kind as usize`) the gain of strength and the share of the normal decay time it keeps; and the radius
/// of the sight outdoors. All whole numbers: `Senses`, `Wits` are the attributes 1 to 10, the traits are 0 to 100
/// (a temperament's unit is taken as a percent).
///
/// ```text
/// sight_tiles = 3 + Senses / 2
/// gain[k]     = clamp(128 + extra[k], 40, 255)
///   extra[Talk], extra[Sight] = sociability / 4 + gossip / 4
///   extra[Trade]              = 40 if the trade is keeper, trader, clerk, host or baker, + ambition / 5
///   extra[Deed]               = neuroticism / 3 + suspicion / 4 + empathy / 5
///   extra[Move], extra[Decision] = curiosity / 4
///   extra[State], extra[Summary] = 0
/// keep[k]     = 60 + Wits * 8   (percent of the normal decay time, the same for every kind)
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Profile {
    pub sight_tiles: u8,
    pub gain: [u8; 8],
    pub keep: [u8; 8],
}

impl Profile {
    /// A person with no sheet of their own in the town (a visitor): the base gain and the middle of the attributes.
    pub fn plain() -> Profile {
        Profile { sight_tiles: 5, gain: [128; 8], keep: [100; 8] }
    }

    /// The profile of a person.
    pub fn of(p: &world::Person) -> Profile {
        let attr = |a: Attribute| u32::from(p.sheet.attributes[a as usize]);
        let pct = |u: Unit| u32::from(u.0) * 100 / 65535;
        let c = &p.character;
        let (soc, neuro) = (pct(p.temperament.sociability), pct(p.temperament.neuroticism));
        let keeper = matches!(p.trade.as_str(), "keeper" | "trader" | "clerk" | "host" | "baker");
        let mut extra = [0u32; 8];
        extra[Kind::Talk as usize] = soc / 4 + u32::from(c.gossip) / 4;
        extra[Kind::Sight as usize] = extra[Kind::Talk as usize];
        extra[Kind::Trade as usize] = if keeper { 40 } else { 0 } + u32::from(c.ambition) / 5;
        extra[Kind::Deed as usize] = neuro / 3 + u32::from(c.suspicion) / 4 + u32::from(c.empathy) / 5;
        extra[Kind::Move as usize] = u32::from(c.curiosity) / 4;
        extra[Kind::Decision as usize] = extra[Kind::Move as usize];
        let mut gain = [0u8; 8];
        for (g, e) in gain.iter_mut().zip(extra) {
            *g = (128 + e).clamp(40, 255) as u8;
        }
        let keep = (60 + attr(Attribute::Wits) * 8) as u8;
        Profile { sight_tiles: (3 + attr(Attribute::Senses) / 2) as u8, gain, keep: [keep; 8] }
    }
}

/// When it happened: the game day and the minute of the day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct When {
    pub day: u32,
    pub minute: u16,
}

fn record(kind: Kind, key: &[u8], when: When, n: u16, clarity: u8, ev: Ev, p: &Profile, msg: Message) -> Mem {
    Mem {
        kind,
        fp: fingerprint(kind, when.day, key),
        day: when.day,
        first: when.minute,
        last: when.minute,
        n,
        strength: p.gain[kind as usize],
        clarity: clarity.min(100),
        ev,
        from: None,
        msg,
        why: None,
    }
}

/// The message of a text, or None when the text is not a valid message (never expected of what is built here).
fn parsed(text: &str) -> Option<Message> {
    Message::parse(text).ok().filter(|m| m.validate().is_ok())
}

/// A sale: `Sell(agent: seller, theme: the item with its count, recipient: buyer, amount: coins)`. The seller keeps
/// it as `did`, the buyer as `got`. The message is built from MCL text (the gist cannot carry an amount). An item
/// the legend does not know is a plain `Thing`.
pub fn trade(holder: PersonId, other: PersonId, sold_by_holder: bool, item: &str, qty: u16, coins: u32, when: When, p: &Profile) -> Option<Mem> {
    let (seller, buyer) = if sold_by_holder { (holder, other) } else { (other, holder) };
    let text = |item: &str| {
        format!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done | n1 En P{} | n2 En D {item} x{qty} | n3 En P{} | n4 Nu {coins}c",
            seller.0, buyer.0
        )
    };
    let msg = parsed(&text(item)).or_else(|| parsed(&text("Thing")))?;
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(item.as_bytes());
    let ev = if sold_by_holder { Ev::Did } else { Ev::Got };
    Some(record(Kind::Trade, &key, when, 1, 100, ev, p, msg))
}

/// A successful handover only. The lender and borrower see the same event
/// from opposite sides. A loan and a sale cannot share a daily total.
pub fn loan(holder: PersonId, other: PersonId, lent: bool, item: &str, when: When, p: &Profile) -> Option<Mem> {
    let (lender, borrower) = if lent { (holder, other) } else { (other, holder) };
    let msg = parsed(&format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Lend agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En P{} | n2 En D {item} x1 | n3 En P{}",
        lender.0, borrower.0
    ))?;
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(b"\0Lend\0");
    key.extend_from_slice(item.as_bytes());
    let ev = if lent { Ev::Did } else { Ev::Got };
    Some(record(Kind::Trade, &key, when, 1, 100, ev, p, msg))
}

/// A notice posted: `Post(agent: holder, theme: a notice)`, kept by the one who posted or backed it as `did`.
pub fn posted(holder: PersonId, when: When, p: &Profile) -> Option<Mem> {
    let msg = parsed(&format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Post agent:n1 theme:n2 t:past a:done | n1 En P{} | n2 En D Notice x1",
        holder.0
    ))?;
    Some(record(Kind::Deed, b"\0Post\0Notice", when, 1, 100, Ev::Did, p, msg))
}

/// What a talk was about, when it is known: a kind of thing (a legend name) or a person.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topic {
    Thing(&'static str),
    Person(PersonId),
}

/// The topic a heard message is about, if it has a real one: the node of its topic role, else its theme when that is
/// a thing (not a time, a quality, a person, a feeling or an event). `None` when the line says nothing of the kind.
pub fn topic_of(m: &Message) -> Option<Topic> {
    use lingua::mcl::legend::{self, Class};
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let thing = |c: lingua::mcl::Concept| {
        let class = legend::get(c)?.class;
        (!matches!(class, Class::Event | Class::Time | Class::Quality | Class::Person | Class::Feeling)).then(|| legend::name_of(c))
    };
    let node = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(id.0 as usize));
    match node(Role::Topic) {
        Some(Node::En(Ent::Desc { concept, .. })) => return thing(*concept).map(Topic::Thing),
        Some(Node::En(Ent::Person(id))) => return Some(Topic::Person(PersonId(*id))),
        _ => {}
    }
    match node(Role::Theme) {
        Some(Node::En(Ent::Desc { concept, .. })) => thing(*concept).map(Topic::Thing),
        _ => None,
    }
}

/// Whether a talk's message has a topic role.
fn has_topic(m: &Message) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, _)| *r == Role::Topic))
}

/// A talk with `other`: `Talk(agent: holder, recipient: other)`, with a topic role only when the talk had a real
/// topic (never a blurred node).
pub fn talk(holder: PersonId, other: PersonId, topic: Option<Topic>, when: When, p: &Profile) -> Option<Mem> {
    let (role, node) = match topic {
        Some(Topic::Thing(name)) => (" topic:n3", format!(" | n3 En D {name}")),
        Some(Topic::Person(who)) => (" topic:n3", format!(" | n3 En P{}", who.0)),
        None => ("", String::new()),
    };
    let text = format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2{role} t:past a:done | n1 En P{} | n2 En P{}{node}",
        holder.0, other.0
    );
    Some(record(Kind::Talk, &other.0.to_le_bytes(), when, 1, 100, Ev::Did, p, parsed(&text)?))
}

/// A line the holder heard from `speaker`, as the reader made a message of it. The message is given the two as its
/// speaker and addressee; one the text form cannot carry back is not kept.
pub fn heard(holder: PersonId, speaker: PersonId, heard: &Message, clarity: u8, when: When, p: &Profile) -> Option<Mem> {
    let mut msg = heard.clone();
    msg.speaker = Ent::Person(speaker.0);
    msg.addressee = Ent::Person(holder.0);
    let msg = msg.canonical();
    let back = Message::parse(&msg.spell()).ok()?;
    if back != msg {
        return None;
    }
    let mut key = speaker.0.to_le_bytes().to_vec();
    key.extend_from_slice(&holder.0.to_le_bytes());
    key.extend_from_slice(&msg.to_bytes());
    Some(record(Kind::Move, &key, when, 1, clarity, Ev::Heard, p, msg))
}

/// A message with its speaker and addressee, and the nodes that stand for them, bound to the world's ids, in the
/// canonical form; none when the text form cannot carry it back.
pub(crate) fn bound(m: &Message, speaker: PersonId, addressee: PersonId) -> Option<Message> {
    let mut msg = m.clone();
    msg.speaker = Ent::Person(speaker.0);
    msg.addressee = Ent::Person(addressee.0);
    for node in &mut msg.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Person(speaker.0),
                Ent::Addressee => *e = Ent::Person(addressee.0),
                _ => {}
            }
        }
    }
    let msg = msg.canonical();
    let back = Message::parse(&msg.spell()).ok()?;
    (back == msg).then_some(msg)
}

/// A line the holder said to `listener`, as the meaning the speech made of it (a `Move` the holder did). A line that
/// states no event (a greeting, thanks) is not kept; one the text form cannot carry back is not kept either.
pub fn said(holder: PersonId, listener: PersonId, said: &Message, when: When, p: &Profile) -> Option<Mem> {
    if !matches!(said.nodes.first(), Some(Node::Ev { .. })) {
        return None;
    }
    let msg = bound(said, holder, listener)?;
    let mut key = b"said\0".to_vec();
    key.extend_from_slice(&listener.0.to_le_bytes());
    key.extend_from_slice(&holder.0.to_le_bytes());
    key.extend_from_slice(&msg.to_bytes());
    Some(record(Kind::Move, &key, when, 1, 100, Ev::Did, p, msg))
}

/// What the holder decided toward `other` and why: `decided` is the meaning of the part that was said (a refusal, a
/// choice), `why` the reason as a message. Both are kept with the world's ids; one the text form cannot carry back is
/// not kept at all.
pub fn decision(holder: PersonId, other: PersonId, decided: &Message, why: &Message, when: When, p: &Profile) -> Option<Mem> {
    let msg = bound(decided, holder, other)?;
    let why = bound(why, holder, other)?;
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(&msg.to_bytes());
    let mut mem = record(Kind::Decision, &key, when, 1, 100, Ev::Did, p, msg);
    mem.why = Some(why);
    Some(mem)
}

/// `other` in sight of the holder: `See(agent: holder, theme: other, place: where `other` is)`, no place outdoors.
/// `arrival` is whether `other` was out of sight a minute ago (a repeat adds one to `n` only then).
pub fn sight(holder: PersonId, other: PersonId, place: Option<PlaceId>, distance: i32, arrival: bool, when: When, p: &Profile) -> Option<Mem> {
    let (role, node) = match place {
        Some(l) => (" place:n3", format!(" | n3 En L{}", l.0)),
        None => ("", String::new()),
    };
    let text = format!(
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:Saw | n0 Ev See agent:n1 theme:n2{role} t:past a:done | n1 En P{} | n2 En P{}{node}",
        holder.0, other.0
    );
    let mut key = other.0.to_le_bytes().to_vec();
    key.extend_from_slice(&place.map_or(OUTDOORS, |l| l.0).to_le_bytes());
    let clarity = (100 - 10 * distance.clamp(0, 100)).clamp(30, 100) as u8;
    Some(record(Kind::Sight, &key, when, u16::from(arrival), clarity, Ev::Saw, p, parsed(&text)?))
}

/// The count of the theme and the coins of a sale's message.
pub fn amounts(m: &Message) -> (u16, u32) {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return (0, 0) };
    let (mut count, mut coins) = (0, 0);
    for (role, id) in roles {
        match (role, m.nodes.get(id.0 as usize)) {
            (Role::Theme, Some(Node::En(Ent::Desc { count: c, .. }))) => count = c.unwrap_or(1),
            (Role::Amount, Some(Node::Nu { n, coins: true })) => coins = *n,
            _ => {}
        }
    }
    (count, coins)
}

/// A sale's message with the quantity and the coins of another added.
fn trade_sum(old: &Message, new: &Message) -> Message {
    let (add_count, add_coins) = amounts(new);
    let mut m = old.clone();
    let Some(Node::Ev { roles, .. }) = m.nodes.first().cloned() else { return m };
    for (role, id) in roles {
        match (role, m.nodes.get_mut(id.0 as usize)) {
            (Role::Theme, Some(Node::En(Ent::Desc { count, .. }))) => *count = Some(count.unwrap_or(1).saturating_add(add_count)),
            (Role::Amount, Some(Node::Nu { n, coins: true })) => *n = n.saturating_add(add_coins),
            _ => {}
        }
    }
    m.canonical()
}

/// What each person keeps, by fingerprint.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    by: BTreeMap<u32, BTreeMap<u64, Mem>>,
    /// Who is in whose sight in this pass of the sight and in the one before: `(holder, other)`.
    seen_now: BTreeSet<(u32, u32)>,
    seen_before: BTreeSet<(u32, u32)>,
    pass: Option<u64>,
}

impl Memory {
    /// Keep a bounded record of places actually reached, using the simulation
    /// instant even when a driver drains several happenings at once.
    pub(crate) fn note_arrival(&mut self, who: PersonId, place: PlaceId, at: GameTime, profile: &Profile) {
        const KEEP_ARRIVALS: usize = 32;
        let Some(concept) = lingua::mcl::legend::concept("Arrive") else { return };
        let when = When { day: at.day() as u32, minute: (at.second_of_day() / 60) as u16 };
        let mut key = *b"arrival\0\0\0\0\0\0\0\0\0\0\0\0";
        key[7..15].copy_from_slice(&at.0.to_le_bytes());
        key[15..].copy_from_slice(&place.0.to_le_bytes());
        let msg = Message {
            act: Act::Assert,
            speaker: Ent::Person(who.0),
            addressee: Ent::Addressee,
            certainty: Certainty::Sure,
            source: Source::Did,
            nodes: vec![
                Node::Ev {
                    concept,
                    roles: vec![(Role::Agent, NodeId(1)), (Role::Goal, NodeId(2)), (Role::Time, NodeId(3))],
                    attrs: Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE },
                },
                Node::En(Ent::Person(who.0)),
                Node::En(Ent::Place(place.0)),
                Node::Nu { n: when.day, coins: false },
            ],
            names: Vec::new(),
        };
        debug_assert!(msg.validate().is_ok());
        let mem = record(Kind::Deed, &key, when, 1, 100, Ev::Did, profile, msg);
        let mine = self.by.entry(who.0).or_default();
        if mine.contains_key(&mem.fp) {
            return;
        }
        mine.insert(mem.fp, mem);

        let arrivals = mine.values().filter(|m| {
            m.kind == Kind::Deed && m.ev == Ev::Did && root(&m.msg).is_some_and(|(verb, _)| verb == concept)
        });
        if arrivals.clone().count() <= KEEP_ARRIVALS {
            return;
        }
        if let Some(oldest) = arrivals.min_by_key(|m| (m.day, m.last, m.fp)).map(|m| m.fp) {
            mine.remove(&oldest);
        }
    }

    /// What `who` did with its own hands in the day's pass of the town: `verb` (a legend name) of `qty` of `item`.
    /// One record for each verb and thing of a day. The pass gives no hour of the work itself, only its own, so a
    /// question about the hour has the day for an answer. The newest are kept.
    pub(crate) fn note_work(&mut self, who: PersonId, verb: &str, item: &str, qty: u16, when: When, profile: &Profile) {
        const KEEP_WORK: usize = 32;
        let text = format!(
            "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {verb} agent:n1 theme:n2 t:past a:done | n1 En P{} | n2 En D {item} x{qty}",
            who.0
        );
        let Some(msg) = parsed(&text) else { return };
        let mut key = b"work\0".to_vec();
        key.extend_from_slice(verb.as_bytes());
        key.push(0);
        key.extend_from_slice(item.as_bytes());
        let mem = record(Kind::Deed, &key, when, 1, 100, Ev::Did, profile, msg);
        let mine = self.by.entry(who.0).or_default();
        mine.entry(mem.fp).or_insert(mem);
        let worked = mine.values().filter(|m| own_work(m));
        if worked.clone().count() <= KEEP_WORK {
            return;
        }
        if let Some(oldest) = worked.min_by_key(|m| (m.day, m.last, m.fp)).map(|m| m.fp) {
            mine.remove(&oldest);
        }
    }

    /// A known occurrence contributes at most one direct record per participant or observer.
    pub(crate) fn note_deed(&mut self, who: PersonId, id: EventId, when: When, profile: &Profile, ev: Ev, msg: Message) {
        debug_assert!(matches!(ev, Ev::Did | Ev::Got | Ev::Saw));
        let mut key = *b"event\0\0\0\0";
        key[5..].copy_from_slice(&id.0.to_le_bytes());
        let mem = record(Kind::Deed, &key, when, 1, 100, ev, profile, msg);
        self.by.entry(who.0).or_default().entry(mem.fp).or_insert(mem);
    }

    pub fn new() -> Memory {
        Memory::default()
    }

    /// Notes a record for `who`. A new fingerprint stores it (`n` at least 1). A repeat sets `last`, adds to `n`
    /// (saturating) and keeps the higher clarity; a trade adds the quantity and the coins, a talk or a move takes the
    /// newer message.
    pub fn note(&mut self, who: PersonId, mut m: Mem) {
        let mine = self.by.entry(who.0).or_default();
        // Existing files use the undirected day/item key. Keep it for the first
        // direction, and separate a reverse transaction instead of adding it.
        if m.kind == Kind::Trade && mine.get(&m.fp).is_some_and(|e| e.ev != m.ev) {
            let mut key = b"\0reverse\0".to_vec();
            key.extend_from_slice(&m.fp.to_le_bytes());
            m.fp = fingerprint(Kind::Trade, m.day, &key);
        }
        match mine.get_mut(&m.fp) {
            None => {
                let mut m = m;
                m.n = m.n.max(1);
                mine.insert(m.fp, m);
            }
            Some(e) => {
                let was = e.last;
                e.last = e.last.max(m.last);
                e.n = e.n.saturating_add(m.n);
                e.clarity = e.clarity.max(m.clarity);
                match e.kind {
                    Kind::Trade => e.msg = trade_sum(&e.msg, &m.msg),
                    // A talk takes a newer topic, never an older one delivered late: a topic from an earlier minute does
                    // not replace one from a later minute (a tie goes to the one noted last, as always). A line without
                    // a topic keeps the topic already held. The record keeps no minute for its topic alone, so `was` is the newest
                    // minute of any talk with the person: a topic older than a later bare talk is also kept out
                    // (a limit, not a change of format).
                    Kind::Talk if !has_topic(&e.msg) || (has_topic(&m.msg) && m.last >= was) => e.msg = m.msg,
                    Kind::Move => e.msg = m.msg,
                    Kind::Decision => {
                        e.msg = m.msg;
                        e.why = m.why;
                    }
                    _ => {}
                }
            }
        }
    }

    /// The records a cue admits that no soft cue misses, newest first (the day, then the last minute; the lower
    /// fingerprint breaks ties). What a question about "who" is answered from.
    pub fn matching(&self, who: PersonId, cue: &Cue) -> Vec<&Mem> {
        let mut found: Vec<&Mem> = self.by.get(&who.0).map_or(Vec::new(), |m| m.values().filter(|m| cue.admits(m) && cue.misses(m) == 0).collect());
        found.sort_by(|a, b| (b.day, b.last, a.fp).cmp(&(a.day, a.last, b.fp)));
        found
    }

    /// The records of a person, in the order of the fingerprints.
    pub fn of(&self, who: PersonId) -> Vec<&Mem> {
        self.by.get(&who.0).map_or(Vec::new(), |m| m.values().collect())
    }

    /// The people with any record, ascending.
    pub fn people(&self) -> Vec<PersonId> {
        self.by.iter().filter(|(_, m)| !m.is_empty()).map(|(w, _)| PersonId(*w)).collect()
    }

    /// Whether the pass of the sight of this minute is still to be done.
    pub fn pass_due(&self, minute: u64) -> bool {
        self.pass != Some(minute)
    }

    /// Starts the pass of the sight of a minute; false when that minute was done already.
    pub fn begin_pass(&mut self, minute: u64) -> bool {
        if self.pass == Some(minute) {
            return false;
        }
        self.pass = Some(minute);
        true
    }

    /// Says `other` is in the holder's sight now; true when it was not a minute ago (an arrival).
    pub fn saw(&mut self, holder: PersonId, other: PersonId) -> bool {
        self.seen_now.insert((holder.0, other.0));
        !self.seen_before.contains(&(holder.0, other.0))
    }

    /// Ends the pass: those in sight now are those out of the next pass's arrivals.
    pub fn end_pass(&mut self) {
        self.seen_before = std::mem::take(&mut self.seen_now);
    }

    /// `UK-MEMFILE-1|id|name|day`, then one line per record, in the order of the fingerprints.
    pub fn file(&self, who: PersonId, name: &str, day: u32) -> String {
        let mut out = format!("{FILE_TAG}|{}|{}|{day}\n", who.0, name.replace(['|', '\n'], " "));
        for m in self.of(who) {
            out.push_str(&m.line());
            out.push('\n');
        }
        out
    }

    /// Replaces the records of the person a file is of; the file is read whole before anything changes.
    pub fn load(&mut self, text: &str) -> Result<PersonId, String> {
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().ok_or("empty file")?.splitn(4, '|').collect();
        if head.len() != 4 || head[0] != FILE_TAG {
            return Err(format!("not a {FILE_TAG} file"));
        }
        let who = PersonId(head[1].parse().map_err(|_| format!("bad id {:?}", head[1]))?);
        let mut mine = BTreeMap::new();
        for (n, line) in lines.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let m = Mem::parse_line(line).map_err(|e| format!("line {}: {e}", n + 2))?;
            mine.insert(m.fp, m);
        }
        self.by.insert(who.0, mine);
        Ok(who)
    }

    /// Feeds every record into a hash.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u64(self.by.len() as u64);
        for (who, mine) in &self.by {
            h.u32(*who).u64(mine.len() as u64);
            for m in mine.values() {
                h.u64(m.fp).u32(m.day).u16(m.first).u16(m.last).u16(m.n).u8(m.strength).u8(m.clarity).u8(m.kind as u8).u8(m.ev as u8);
                h.u32(m.from.map_or(u32::MAX, |p| p.0));
                h.bytes(&m.msg.to_bytes());
                if let Some(why) = &m.why {
                    h.bytes(&why.to_bytes());
                }
            }
        }
    }

    /// The tidying of a night (docs/lingua.md 22.16): among the records of `who` two days old or more, those of one kind,
    /// one way of knowing, one other person, one event and one place, on three or more days, become one `Summary` that
    /// says it as a habit ("you come every morning"), its `n` the number of records that repeat. A source record more than seven days
    /// old of such a group is dropped. A group that has its summary already only raises its count. Returns the summaries
    /// made. The order is that of the fingerprints, so the same records give the same result.
    pub fn consolidate(&mut self, who: PersonId, today: u32, p: &Profile) -> u32 {
        let Some(mine) = self.by.get_mut(&who.0) else { return 0 };
        let mut groups: BTreeMap<(u8, u8, u32, u16, u32), Vec<u64>> = BTreeMap::new();
        for m in mine.values() {
            if !matches!(m.kind, Kind::Sight | Kind::Talk | Kind::Trade | Kind::Deed) || today.saturating_sub(m.day) < 2 {
                continue;
            }
            let event = root(&m.msg).map_or(u16::MAX, |(c, _)| c.0);
            let key = (m.kind as u8, m.ev as u8, other_of(&m.msg, who.0), event, place_of(&m.msg).unwrap_or(OUTDOORS));
            groups.entry(key).or_default().push(m.fp);
        }
        let mut made = 0;
        for (key, fps) in groups {
            if fps.len() < 3 {
                continue;
            }
            let summary = {
                let sources: Vec<&Mem> = fps.iter().filter_map(|fp| mine.get(fp)).collect();
                let Some(newest) = sources.iter().copied().max_by_key(|m| (m.day, m.last, m.fp)) else { continue };
                let Some(msg) = habit_of(&newest.msg) else { continue };
                let mut bytes = b"habit\0".to_vec();
                bytes.extend_from_slice(&[key.0, key.1]);
                bytes.extend_from_slice(&key.2.to_le_bytes());
                bytes.extend_from_slice(&key.3.to_le_bytes());
                bytes.extend_from_slice(&key.4.to_le_bytes());
                Mem {
                    kind: Kind::Summary,
                    fp: fingerprint(Kind::Summary, 0, &bytes),
                    day: newest.day,
                    first: newest.first,
                    last: newest.last,
                    n: u16::try_from(sources.len()).unwrap_or(u16::MAX),
                    strength: p.gain[Kind::Summary as usize],
                    clarity: sources.iter().map(|m| m.clarity).max().unwrap_or(100),
                    ev: newest.ev,
                    from: None,
                    msg,
                    why: None,
                }
            };
            let old: Vec<u64> = fps.iter().copied().filter(|fp| mine.get(fp).is_some_and(|m| today.saturating_sub(m.day) > 7)).collect();
            match mine.get_mut(&summary.fp) {
                Some(e) => {
                    e.n = e.n.max(summary.n);
                    if (summary.day, summary.last) > (e.day, e.last) {
                        e.day = summary.day;
                        e.first = summary.first;
                        e.last = summary.last;
                    }
                }
                None => {
                    mine.insert(summary.fp, summary);
                    made += 1;
                }
            }
            for fp in old {
                mine.remove(&fp);
            }
        }
        made
    }
}

/// The first other person a message names, in a node or as its speaker or addressee; `u32::MAX` when there is none.
fn other_of(m: &Message, who: u32) -> u32 {
    let person = |e: &Ent| match e {
        Ent::Person(p) if *p != who => Some(*p),
        _ => None,
    };
    m.nodes.iter().find_map(|n| match n {
        Node::En(e) => person(e),
        _ => None,
    }).or_else(|| person(&m.speaker)).or_else(|| person(&m.addressee)).unwrap_or(u32::MAX)
}

/// A message said as a habit: the same event with the aspect `Habit` and no day of its own.
fn habit_of(m: &Message) -> Option<Message> {
    let mut msg = m.clone();
    let Some(Node::Ev { roles, attrs, .. }) = msg.nodes.first_mut() else { return None };
    roles.retain(|(r, _)| *r != Role::Time);
    attrs.aspect = Some(Aspect::Habit);
    let msg = msg.canonical();
    msg.validate().ok()?;
    (Message::parse(&msg.spell()).ok()? == msg).then_some(msg)
}

/// What a question asks of a memory (docs/lingua.md 18.4). Hard cues drop a record; each soft cue a record misses
/// moves it four steps away (at most twelve).
#[derive(Clone, Default, Debug)]
pub struct Cue {
    /// Prefer this fingerprint only among otherwise equally strong matches.
    pub preferred: Option<u64>,
    /// An explicit number of goods or coins constrains a daily trade total.
    pub quantity: Option<u16>,
    pub coins: Option<u32>,
    /// The kinds of record to look in; empty is any kind.
    pub kinds: Vec<Kind>,
    /// The legend name the record's message must have as its event. For a `Move` record, whose message is the line
    /// that was said, `Ask` means a question, `Tell` a statement and `Say` any line.
    pub verb: Option<&'static str>,
    /// A person the record's message must name (in any role, or as its speaker or addressee).
    pub other: Option<PersonId>,
    /// A talk by this holder to this interlocutor. A person in Topic cannot qualify.
    pub talk_pair: Option<(PersonId, PersonId)>,
    /// Concept names the record's message should hold (soft).
    pub mentions: Vec<&'static str>,
    /// The record's place should be one of these (soft); empty is any.
    pub places: Vec<PlaceId>,
    /// The inclusive range of days the record must lie in (hard).
    pub days: Option<(u32, u32)>,
    /// The part of the day the record should overlap (soft).
    pub minutes: Option<(u16, u16)>,
    /// Only records that began before this moment (hard).
    pub before: Option<When>,
    /// How the record must be known (hard): for example `Did` for what the holder did.
    pub ev: Option<Ev>,
}

/// What a recall found: the best record, how sure the holder is, and how many records passed the hard cues.
#[derive(Clone, Debug)]
pub struct Recalled {
    pub mem: Option<Mem>,
    pub confidence: u8,
    pub found: u16,
    /// How many soft cues the best record misses (0 when it met them all).
    pub miss: u8,
}

/// The weights of a match by its distance (docs/lingua.md 18.4).
const WEIGHT: [u64; 13] = [1892, 1833, 1669, 1428, 1147, 866, 614, 409, 256, 150, 83, 43, 21];
/// The decay table: minutes of age and the strength left (Q8).
const DECAY_AT: [u64; 11] = [0, 60, 120, 180, 360, 720, 1440, 2880, 4320, 8640, 12960];
const DECAY_TO: [u64; 11] = [256, 252, 249, 246, 236, 217, 183, 131, 94, 35, 13];
/// Where the decay falls to nothing, in minutes (432 hours).
const DECAY_END: u64 = 25920;

/// The strength left (Q8, 256 is all) of a memory `age` minutes old, for one who keeps `keep` percent of the normal time.
pub fn decay(age: u64, keep: u64) -> u64 {
    let t = age * 100 / keep.max(1);
    let last = DECAY_AT.len() - 1;
    if t >= DECAY_END {
        return 0;
    }
    if t >= DECAY_AT[last] {
        return DECAY_TO[last] * (DECAY_END - t) / (DECAY_END - DECAY_AT[last]);
    }
    let i = DECAY_AT.iter().rposition(|a| *a <= t).unwrap_or(0);
    let (t0, t1, d0, d1) = (DECAY_AT[i], DECAY_AT[i + 1], DECAY_TO[i], DECAY_TO[i + 1]);
    d0 - (d0 - d1) * (t - t0) / (t1 - t0)
}

fn root(m: &Message) -> Option<(lingua::mcl::Concept, &Vec<(Role, lingua::mcl::NodeId)>)> {
    match m.nodes.first() {
        Some(Node::Ev { concept, roles, .. }) => Some((*concept, roles)),
        _ => None,
    }
}

/// The verbs of `Memory::note_work`.
pub(crate) const WORK: [&str; 3] = ["Make", "Cut", "Eat"];

/// Whether a record is of the holder's own work or meal.
pub(crate) fn own_work(m: &Mem) -> bool {
    m.kind == Kind::Deed && m.ev == Ev::Did
        && root(&m.msg).is_some_and(|(verb, _)| WORK.contains(&lingua::mcl::legend::name_of(verb)))
}

/// The verb and the kind of thing of a record of own work; none for any other record.
pub(crate) fn work_of(m: &Mem) -> Option<(&'static str, world::things::Kind)> {
    if !own_work(m) {
        return None;
    }
    let (verb, roles) = root(&m.msg)?;
    let (_, theme) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
    let Node::En(Ent::Desc { concept, .. }) = m.msg.nodes.get(usize::from(theme.0))? else { return None };
    let kind = crate::reply::GOODS.into_iter().find(|&k| crate::reply::concept_of(k).is_some_and(|c| c.mcl() == *concept))?;
    Some((lingua::mcl::legend::name_of(verb), kind))
}

/// Whether a message names a person, in a node or as its speaker or addressee.
fn names_person(m: &Message, id: u32) -> bool {
    m.speaker == Ent::Person(id) || m.addressee == Ent::Person(id) || m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == id))
}

/// Whether a message holds a description of a concept.
fn holds_concept(m: &Message, c: lingua::mcl::Concept) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if *concept == c))
}

/// The place a message puts its event in.
pub fn place_of(m: &Message) -> Option<u32> {
    let (_, roles) = root(m)?;
    roles.iter().find(|(r, _)| *r == Role::Place).and_then(|(_, id)| match m.nodes.get(id.0 as usize) {
        Some(Node::En(Ent::Place(l))) => Some(*l),
        _ => None,
    })
}

impl Cue {
    /// Whether a record passes the hard cues.
    fn admits(&self, m: &Mem) -> bool {
        if !self.kinds.is_empty() && !self.kinds.contains(&m.kind) {
            return false;
        }
        if self.ev.is_some_and(|e| e != m.ev) {
            return false;
        }
        if self.quantity.is_some() || self.coins.is_some() {
            let (quantity, coins) = amounts(&m.msg);
            if m.kind != Kind::Trade || self.quantity.is_some_and(|n| n != quantity)
                || self.coins.is_some_and(|n| n != coins) {
                return false;
            }
        }
        if self.days.is_some_and(|(lo, hi)| m.day < lo || m.day > hi) {
            return false;
        }
        if self.before.is_some_and(|b| (m.day, m.first) >= (b.day, b.minute)) {
            return false;
        }
        if let Some(who) = self.other {
            if !names_person(&m.msg, who.0) {
                return false;
            }
        }
        if let Some((holder, other)) = self.talk_pair {
            let Some((verb, roles)) = root(&m.msg) else { return false };
            let has = |role, who: PersonId| roles.iter().any(|(r, id)| *r == role &&
                matches!(m.msg.nodes.get(id.0 as usize), Some(Node::En(Ent::Person(p))) if *p == who.0));
            if m.kind != Kind::Talk || lingua::mcl::legend::name_of(verb) != "Talk"
                || !has(Role::Agent, holder) || !has(Role::Recipient, other) {
                return false;
            }
        }
        if let Some(verb) = self.verb {
            let is_line = m.kind == Kind::Move;
            let ok = if is_line {
                use lingua::mcl::Act;
                match verb {
                    // A request is something asked too: "What did I ask you?" after "Can I buy some bread?".
                    "Ask" => matches!(m.msg.act, Act::AskIf | Act::AskWh | Act::Request),
                    "Tell" => m.msg.act == Act::Assert,
                    _ => true,
                }
            } else {
                root(&m.msg).is_some_and(|(c, _)| lingua::mcl::legend::name_of(c) == verb)
            };
            if !ok {
                return false;
            }
        }
        true
    }

    /// How many soft cues a record misses.
    pub fn misses(&self, m: &Mem) -> u8 {
        let mut n = 0;
        if !self.mentions.is_empty() {
            let all = self.mentions.iter().all(|name| lingua::mcl::legend::concept(name).is_some_and(|c| holds_concept(&m.msg, c)));
            n += u8::from(!all);
        }
        if !self.places.is_empty() {
            let at = place_of(&m.msg);
            n += u8::from(!at.is_some_and(|l| self.places.iter().any(|p| p.0 == l)));
        }
        if let Some((lo, hi)) = self.minutes {
            n += u8::from(m.first > hi || m.last < lo);
        }
        n
    }
}

impl Memory {
    /// What `who` recalls of a cue at `now`: every record that passes the hard cues weighs its strength (from the
    /// holder's vividness, decayed by age at the holder's `keep`) by how far it is from the soft cues, against a fixed
    /// weight for "nothing comes to mind". Ties favour a specified exchange, then the lower fingerprint.
    pub fn recall(&self, who: PersonId, cue: &Cue, now: When, p: &Profile) -> Recalled {
        let none = Recalled { mem: None, confidence: 0, found: 0, miss: 0 };
        let Some(mine) = self.by.get(&who.0) else { return none };
        let at = |day: u32, minute: u16| u64::from(day) * 1440 + u64::from(minute);
        let (mut sum, mut found) = (0u64, 0u16);
        let mut best: Option<(u64, u8, &Mem)> = None;
        for m in mine.values().filter(|m| cue.admits(m)) {
            found = found.saturating_add(1);
            let miss = cue.misses(m);
            let age = at(now.day, now.minute).saturating_sub(at(m.day, m.last));
            let eff = u64::from(m.strength) * decay(age, u64::from(p.keep[m.kind as usize])) >> 8;
            let w = eff * WEIGHT[usize::from(miss) * 4] >> 8;
            sum += w;
            if best.is_none_or(|b| w > b.0 || (w == b.0 && cue.preferred == Some(m.fp))) {
                best = Some((w, miss, m));
            }
        }
        let Some((_, miss, m)) = best else { return none };
        let prior = 25600 / (256 + sum);
        let confidence = ((100 - prior) * (50 + u64::from(m.clarity.min(100)) / 2) / 100) as u8;
        Recalled { mem: Some(m.clone()), confidence, found, miss }
    }
}

/// The wording of a confidence (docs/lingua.md 18.4): 60 and over sure, 30 to 59 I think, 10 to 29 not sure.
pub fn recall_word(confidence: u8, found: u16) -> lingua::english::lead::Recall {
    use lingua::english::lead::Recall;
    match confidence {
        _ if found == 0 => Recall::Nothing,
        60.. => Recall::Sure,
        30..=59 => Recall::Think,
        10..=29 => Recall::Unsure,
        _ => Recall::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::{Params, Sheet, Skill};

    fn person(trade: &str, wits: u8) -> world::Person {
        let mut p = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() }).people[0].clone();
        p.trade = trade.to_string();
        p.sheet = Sheet::new([5, 5, wits, 5, 5, 5, 5], [Skill::Speak, Skill::Read, Skill::Charm]);
        p
    }

    fn at(day: u32, minute: u16) -> When {
        When { day, minute }
    }

    fn profile() -> Profile {
        Profile::of(&person("keeper", 5))
    }

    /// One record of each kind, the last with a message that holds " | ".
    fn samples() -> Vec<Mem> {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let heard_msg = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 amount:n3 t:fut m:can | n1 En addressee | n2 En #3 | n3 En asked").unwrap();
        let mut list = vec![
            trade(a, b, true, "Bread", 2, 7, at(4, 600), &p).unwrap(),
            talk(a, b, None, at(4, 601), &p).unwrap(),
            heard(a, b, &heard_msg, 80, at(4, 602), &p).unwrap(),
            sight(a, b, Some(PlaceId(9)), 2, true, at(4, 603), &p).unwrap(),
            sight(a, b, None, 1, true, at(4, 604), &p).unwrap(),
        ];
        // The kinds nothing fills yet, with a teller.
        for (kind, ev) in [(Kind::Deed, Ev::Told), (Kind::State, Ev::Saw), (Kind::Summary, Ev::Heard), (Kind::Decision, Ev::Did)] {
            let mut m = trade(a, b, false, "Axe", 1, 0, at(4, 700), &p).unwrap();
            m.kind = kind;
            m.fp = fingerprint(kind, 4, b"x");
            m.ev = ev;
            m.from = (ev == Ev::Told).then_some(PersonId(11));
            list.push(m);
        }
        list
    }

    #[test]
    fn a_line_round_trips_for_every_kind_and_a_message_with_a_bar() {
        let list = samples();
        for kind in Kind::ALL {
            assert!(list.iter().any(|m| m.kind == kind), "no sample of {kind:?}");
            assert_eq!(Kind::parse(kind.name()), Some(kind));
        }
        for m in &list {
            let line = m.line();
            assert!(line.starts_with("UK-MEM-1|"), "{line}");
            assert!(!line.contains('\n'));
            assert_eq!(Mem::parse_line(&line).as_ref(), Ok(m), "{line}");
        }
        // The messages hold " | " between their nodes, so the reader split only eleven fields.
        assert!(list[0].line().splitn(12, '|').nth(11).unwrap().contains(" | "));
        assert!(Mem::parse_line("UK-MEM-1|sight").is_err());
        assert!(Mem::parse_line(&list[0].line().replace("UK-MEM-1", "UK-MEM-2")).is_err());
    }

    #[test]
    fn older_arrivals_make_room_for_newer_ones() {
        let mut mem = Memory::new();
        let who = PersonId(1);
        for minute in 0..33 {
            mem.note_arrival(who, PlaceId(2), GameTime(minute * 60), &Profile::plain());
        }
        let records = mem.of(who);
        assert_eq!(records.len(), 32);
        assert_eq!(records.iter().map(|m| m.first).min(), Some(1));
        assert_eq!(records.iter().map(|m| m.first).max(), Some(32));
    }

    #[test]
    fn the_same_happening_twice_is_one_record_and_another_day_is_a_new_one() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let mut mem = Memory::new();
        mem.note(a, talk(a, b, None, at(4, 600), &p).unwrap());
        mem.note(a, talk(a, b, None, at(4, 640), &p).unwrap());
        let held = mem.of(a);
        assert_eq!(held.len(), 1);
        assert_eq!((held[0].n, held[0].first, held[0].last), (2, 600, 640));
        mem.note(a, talk(a, b, None, at(5, 100), &p).unwrap());
        assert_eq!(mem.of(a).len(), 2, "another day, another record");
        assert_eq!(mem.of(PersonId(5)).len(), 0);
        assert_eq!(mem.people(), vec![a]);
        // A repeat of a sale adds its quantity and coins.
        mem.note(a, trade(a, b, true, "Bread", 2, 6, at(5, 300), &p).unwrap());
        mem.note(a, trade(a, b, true, "Bread", 3, 9, at(5, 320), &p).unwrap());
        let sale = mem.of(a).into_iter().find(|m| m.kind == Kind::Trade).unwrap().clone();
        assert_eq!((sale.n, sale.first, sale.last), (2, 300, 320));
        assert_eq!(amounts(&sale.msg), (5, 15), "{}", sale.msg.spell());
        // A repeat that is no arrival moves `last` and leaves `n`.
        mem.note(a, sight(a, b, None, 1, true, at(5, 400), &p).unwrap());
        mem.note(a, sight(a, b, None, 1, false, at(5, 405), &p).unwrap());
        let seen = mem.of(a).into_iter().find(|m| m.kind == Kind::Sight).unwrap().clone();
        assert_eq!((seen.n, seen.first, seen.last), (1, 400, 405));
    }

    #[test]
    fn a_profile_keeps_longer_with_wits_and_a_keeper_notes_trade_more() {
        let (sharp, dull) = (Profile::of(&person("farmer", 9)), Profile::of(&person("farmer", 2)));
        assert!(sharp.keep[0] > dull.keep[0], "{sharp:?} {dull:?}");
        assert_eq!((sharp.keep[0], dull.keep[0]), (132, 76));
        let (keeper, farmer) = (Profile::of(&person("keeper", 5)), Profile::of(&person("farmer", 5)));
        assert!(keeper.gain[Kind::Trade as usize] > farmer.gain[Kind::Trade as usize]);
        assert_eq!(keeper.gain[Kind::Trade as usize] - farmer.gain[Kind::Trade as usize], 40);
        assert!(keeper.gain.iter().all(|g| *g >= 40));
    }

    #[test]
    fn a_file_loads_back_and_the_hash_follows_the_records() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let mut mem = Memory::new();
        let mut empty = Hash64::new();
        mem.hash_into(&mut empty);
        for m in samples() {
            mem.note(a, m);
        }
        mem.note(b, talk(b, a, None, at(4, 650), &p).unwrap());
        let text = mem.file(a, "Nela Ash", 4);
        assert!(text.starts_with("UK-MEMFILE-1|3|Nela Ash|4\n"), "{text}");
        let mut other = Memory::new();
        assert_eq!(other.load(&text), Ok(a));
        assert_eq!(other.of(a), mem.of(a));
        assert!(other.load("UK-MEMFILE-1|3|x|4\nnonsense").is_err());
        assert!(other.load("hello").is_err());
        let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
        mem.hash_into(&mut h1);
        mem.clone().hash_into(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
        assert_ne!(h1.finish(), empty.finish());
    }

    fn bread_cue() -> Cue {
        Cue { kinds: vec![Kind::Trade], other: Some(PersonId(5)), mentions: vec!["Bread"], ..Cue::default() }
    }

    #[test]
    fn recall_is_sure_of_a_fresh_clear_record_thinks_of_an_old_dim_one_and_finds_nothing_in_an_empty_memory() {
        use lingua::english::lead::Recall;
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let mut mem = Memory::new();
        mem.note(a, trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap());
        let fresh = mem.recall(a, &bread_cue(), at(4, 640), &p);
        assert!(fresh.confidence >= 80, "{fresh:?}");
        assert_eq!((recall_word(fresh.confidence, fresh.found), fresh.found, fresh.miss), (Recall::Sure, 1, 0));
        // The same record three days old, laid down with a clarity of 40.
        let mut dim = Memory::new();
        let mut m = trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap();
        m.clarity = 40;
        dim.note(a, m);
        let old = dim.recall(a, &bread_cue(), at(7, 600), &p);
        assert_eq!(recall_word(old.confidence, old.found), Recall::Think, "{old:?}");
        assert!((30..60).contains(&old.confidence), "{old:?}");
        // Nothing held, a person with no record, and a cue that no record meets.
        let none = Memory::new().recall(a, &bread_cue(), at(4, 640), &p);
        assert_eq!((none.confidence, none.found, none.mem.is_none()), (0, 0, true));
        assert_eq!(recall_word(none.confidence, none.found), Recall::Nothing);
        assert_eq!(mem.recall(b, &bread_cue(), at(4, 640), &p).found, 0);
        let other = Cue { other: Some(PersonId(9)), ..bread_cue() };
        assert_eq!(mem.recall(a, &other, at(4, 640), &p).found, 0);
    }

    #[test]
    fn a_loan_has_its_own_day_item_and_direction() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let mut mem = Memory::new();
        let now = at(4, 600);
        mem.note(a, trade(a, b, true, "Hammer", 1, 4, now, &p).unwrap());
        mem.note(a, loan(a, b, true, "Hammer", now, &p).unwrap());
        mem.note(b, loan(b, a, false, "Hammer", now, &p).unwrap());
        let count = |holder, other, ev, verb| {
            let cue = Cue { kinds: vec![Kind::Trade], ev: Some(ev), verb: Some(verb), other: Some(other),
                ..Cue::default() };
            mem.recall(holder, &cue, at(4, 610), &p).mem.map(|m| amounts(&m.msg))
        };
        assert_eq!(count(a, b, Ev::Did, "Sell"), Some((1, 4)));
        assert_eq!(count(a, b, Ev::Did, "Lend"), Some((1, 0)));
        assert_eq!(count(b, a, Ev::Got, "Lend"), Some((1, 0)));
        assert_eq!(count(b, a, Ev::Did, "Lend"), None);
        assert_eq!(count(a, b, Ev::Did, "Give"), None);
    }

    #[test]
    fn trade_totals_respect_direction_and_exact_counts_before_ranking() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let mut mem = Memory::new();
        for (day, sold, qty, price) in [(3, true, 2, 4), (4, true, 1, 2), (4, false, 1, 1), (4, true, 2, 3)] {
            mem.note(a, trade(a, b, sold, "Bread", qty, price, at(day, 600), &p).unwrap());
        }
        let ask = |mem: &Memory, ev, qty, coins| {
            let cue = Cue { ev: Some(ev), quantity: Some(qty), coins, ..bread_cue() };
            mem.recall(a, &cue, at(4, 610), &p).mem.map(|m| (m.day, amounts(&m.msg)))
        };
        assert_eq!(ask(&mem, Ev::Did, 2, None), Some((3, (2, 4))));
        assert_eq!(ask(&mem, Ev::Did, 3, Some(5)), Some((4, (3, 5))));
        assert_eq!(ask(&mem, Ev::Did, 3, Some(4)), None);
        assert_eq!(ask(&mem, Ev::Did, 1, None), None);
        assert_eq!(ask(&mem, Ev::Got, 1, None), Some((4, (1, 1))));
    }

    #[test]
    fn a_record_outside_a_hard_day_range_or_after_the_moment_is_not_found_and_a_missed_soft_cue_weighs_less() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let mut mem = Memory::new();
        mem.note(a, trade(a, b, true, "Bread", 2, 4, at(4, 600), &p).unwrap());
        let mut cue = bread_cue();
        cue.days = Some((5, 5));
        assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 0);
        cue.days = Some((4, 5));
        assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 1);
        cue.before = Some(at(4, 600));
        assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 0, "began at the moment, not before it");
        cue.before = Some(at(4, 601));
        assert_eq!(mem.recall(a, &cue, at(5, 100), &p).found, 1);
        // A soft cue the record misses lowers the confidence but does not drop the record.
        let exact = mem.recall(a, &bread_cue(), at(4, 640), &p);
        let off = mem.recall(a, &Cue { mentions: vec!["Axe"], ..bread_cue() }, at(4, 640), &p);
        assert_eq!((off.found, off.miss), (1, 1));
        assert!(off.confidence < exact.confidence, "{off:?} {exact:?}");
        // The record's strength, not the clock alone, carries the weight: the decay table is linear between rows.
        assert_eq!((decay(0, 100), decay(60, 100), decay(90, 100), decay(12960, 100), decay(25920, 100)), (256, 252, 251, 13, 0));
        assert!(decay(4320, 76) < decay(4320, 132));
    }

    #[test]
    fn low_wits_recalls_an_old_record_less_surely_than_high_wits() {
        let (a, b) = (PersonId(3), PersonId(5));
        let (sharp, dull) = (Profile::of(&person("keeper", 9)), Profile::of(&person("keeper", 2)));
        let mut note = |p: &Profile| {
            let mut mem = Memory::new();
            mem.note(a, trade(a, b, true, "Bread", 2, 4, at(4, 600), p).unwrap());
            mem.recall(a, &bread_cue(), at(7, 600), p).confidence
        };
        let (hi, lo) = (note(&sharp), note(&dull));
        assert!(lo < hi, "low wits {lo}, high wits {hi}");
    }

    #[test]
    fn a_talk_writes_its_topic_only_when_it_has_one() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let plain = talk(a, b, None, at(4, 600), &p).unwrap();
        assert!(!plain.msg.spell().contains("Nx") && !plain.msg.spell().contains("topic"), "{}", plain.msg.spell());
        let about = talk(a, b, Some(Topic::Thing("Bread")), at(4, 600), &p).unwrap();
        assert!(about.msg.spell().contains("topic:") && about.msg.spell().contains("D Bread"), "{}", about.msg.spell());
        assert_eq!(about.fp, plain.fp, "one talk with the same person on a day");
        let mut mem = Memory::new();
        mem.note(a, about.clone());
        mem.note(a, plain);
        assert!(mem.of(a)[0].msg.spell().contains("D Bread"), "a repeat without a topic keeps the topic");
        let person = talk(a, b, Some(Topic::Person(PersonId(7))), at(4, 600), &p).unwrap();
        assert_eq!(topic_of(&heard_topic()), Some(Topic::Thing("Apple")));
        assert!(person.msg.spell().contains("n3 En P7"));
    }

    #[test]
    fn a_talk_keeps_the_topic_of_the_later_minute_whichever_order_it_is_noted_in() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let late = talk(a, b, Some(Topic::Thing("Bread")), at(4, 610), &p).unwrap();
        let early = talk(a, b, Some(Topic::Thing("Apple")), at(4, 600), &p).unwrap();
        let bare = talk(a, b, None, at(4, 620), &p).unwrap();
        assert_eq!(late.fp, early.fp, "one talk with the same person on a day");
        let held = |order: &[&Mem]| {
            let mut mem = Memory::new();
            for m in order {
                mem.note(a, (*m).clone());
            }
            let rec = mem.of(a)[0];
            (rec.msg.spell(), rec.last, rec.n)
        };
        let forward = held(&[&early, &late]);
        let backward = held(&[&late, &early]);
        assert!(forward.0.contains("D Bread") && backward.0.contains("D Bread"), "{} / {}", forward.0, backward.0);
        assert_eq!(forward, backward, "the same record either way");
        // Repeated after the write: nothing flips.
        assert_eq!(held(&[&early, &late, &early, &late, &early]).0, forward.0);
        // A newer talk without a topic moves `last` but keeps the topic, in either order.
        for order in [[&early, &late, &bare], [&late, &early, &bare], [&late, &bare, &early]] {
            let (text, last, n) = held(&order);
            assert!(text.contains("D Bread"), "{text}");
            assert_eq!((last, n), (620, 3));
        }
        // A tie in the minute goes to the one noted last.
        let same = talk(a, b, Some(Topic::Thing("Apple")), at(4, 610), &p).unwrap();
        assert!(held(&[&late, &same]).0.contains("D Apple"));
    }

    #[test]
    fn matching_lists_the_records_a_cue_admits_and_no_soft_cue_misses_newest_first() {
        let (a, p) = (PersonId(3), profile());
        let mut mem = Memory::new();
        for (who, day, minute, at) in [(5, 4, 600, Some(9)), (6, 4, 700, Some(9)), (7, 3, 500, Some(9)), (8, 4, 650, Some(2))] {
            mem.note(a, sight(a, PersonId(who), at.map(PlaceId), 1, true, When { day, minute }, &p).unwrap());
        }
        let themes = |cue: &Cue| mem.matching(a, cue).iter().map(|m| m.msg.spell()).map(|t| t.split("n2 En P").nth(1).unwrap().split(' ').next().unwrap().to_string()).collect::<Vec<_>>();
        let cue = Cue { kinds: vec![Kind::Sight], ..Cue::default() };
        assert_eq!(themes(&cue), ["6", "8", "5", "7"], "newest first");
        assert_eq!(themes(&Cue { places: vec![PlaceId(9)], ..cue.clone() }), ["6", "5", "7"], "a soft cue the record misses drops it");
        assert_eq!(themes(&Cue { days: Some((4, 4)), places: vec![PlaceId(9)], ..cue.clone() }), ["6", "5"]);
        assert_eq!(themes(&Cue { minutes: Some((0, 559)), ..cue.clone() }), ["7"]);
        assert!(mem.matching(PersonId(4), &cue).is_empty());
    }

    #[test]
    fn a_request_heard_is_something_asked() {
        let (a, b, p) = (PersonId(3), PersonId(5), profile());
        let request = Message::parse("mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En #3").unwrap();
        let mut mem = Memory::new();
        mem.note(a, heard(a, b, &request, 80, at(4, 600), &p).unwrap());
        let asked = Cue { kinds: vec![Kind::Move], verb: Some("Ask"), ..Cue::default() };
        assert_eq!(mem.matching(a, &asked).len(), 1, "a request is found by the cue Ask");
        let told = Cue { kinds: vec![Kind::Move], verb: Some("Tell"), ..Cue::default() };
        assert!(mem.matching(a, &told).is_empty(), "a request is not a statement");
    }

    fn heard_topic() -> Message {
        Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Apple").unwrap()
    }
}
