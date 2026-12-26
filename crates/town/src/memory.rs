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
mod notes;
mod recall;
use recall::{other_of, habit_of, root};
pub use recall::{Cue, Recalled, RecallScore, decay, place_of, recall_word};
pub(crate) use recall::{own_work, work_of};
mod records;
use records::{record, parsed, has_topic, trade_sum};
pub use records::{trade, loan, posted, outcome, Topic, topic_of, talk, heard, said, decision, sight, amounts};
pub(crate) use records::bound;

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
/// The mark of a line after the records of a file: the minute of the topic of a talk (`UK-MEMTOPIC-1|fp|HH:MM`).
const TOPIC_TAG: &str = "UK-MEMTOPIC-1";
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
        // A text that reads is not yet a message that means something: a saved line is kept only if it validates.
        let checked = |text: &str, what: &str| -> Result<Message, String> {
            let m = Message::parse(text).map_err(|e| format!("bad {what}: {e:?}"))?;
            m.validate().map_err(|e| format!("invalid {what}: {e:?}"))?;
            Ok(m)
        };
        let (msg, why) = if f[0] == LINE_TAG {
            (checked(f[11], "message")?, None)
        } else {
            let (len, rest) = f[11].split_once('|').ok_or_else(|| format!("no message length in {line:?}"))?;
            let len = usize::try_from(num(len, "message length")?).map_err(|_| format!("bad message length {len:?}"))?;
            let text = rest.get(..len).ok_or_else(|| format!("bad message length {len}"))?;
            let reason = rest[len..].strip_prefix('|').ok_or_else(|| format!("no reason after the message in {line:?}"))?;
            (checked(text, "message")?, Some(checked(reason, "reason")?))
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

/// What each person keeps, by fingerprint.
#[derive(Clone, Debug, Default)]
pub struct Memory {
    by: BTreeMap<u32, BTreeMap<u64, Mem>>,
    /// The minute of the topic a talk record holds, only where it differs from `last` (a later talk had no topic):
    /// `(holder, fingerprint) -> minute`. Saved with the records and hashed, only when there is one.
    topic_at: BTreeMap<u32, BTreeMap<u64, u16>>,
    /// Who is in whose sight in this pass of the sight and in the one before: `(holder, other)`.
    seen_now: BTreeSet<(u32, u32)>,
    seen_before: BTreeSet<(u32, u32)>,
    pass: Option<u64>,
}

impl Memory {
    pub fn new() -> Memory {
        Memory::default()
    }

    /// The records a cue admits that no soft cue misses, newest first (the day, then the last minute; the lower
    /// fingerprint breaks ties). What a question about "who" is answered from.
    pub fn matching(&self, who: PersonId, cue: &Cue) -> Vec<&Mem> {
        self.matching_observed(who, cue, |_, _| {})
    }

    pub(crate) fn matching_observed(
        &self, who: PersonId, cue: &Cue, mut observe: impl FnMut(&Mem, Option<&'static str>),
    ) -> Vec<&Mem> {
        let mut found: Vec<&Mem> = self.by.get(&who.0).map_or(Vec::new(), |m| m.values().filter(|m| {
            let why = cue.exclusion(m).or_else(|| (cue.misses(m) != 0).then_some("soft-miss"));
            observe(m, why);
            why.is_none()
        }).collect());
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
        for (fp, minute) in self.topic_at.get(&who.0).into_iter().flatten() {
            out.push_str(&format!("{TOPIC_TAG}|{fp:016x}|{}\n", hhmm(*minute)));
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
        let mut topics = BTreeMap::new();
        for (n, line) in lines.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            if let Some(rest) = line.trim_end().strip_prefix(TOPIC_TAG).and_then(|r| r.strip_prefix('|')) {
                let (fp, minute) = rest.split_once('|').ok_or_else(|| format!("line {}: bad topic minute", n + 2))?;
                let fp = u64::from_str_radix(fp, 16).map_err(|_| format!("line {}: bad fingerprint {fp:?}", n + 2))?;
                topics.insert(fp, minute_of(minute).map_err(|e| format!("line {}: {e}", n + 2))?);
                continue;
            }
            let m = Mem::parse_line(line).map_err(|e| format!("line {}: {e}", n + 2))?;
            mine.insert(m.fp, m);
        }
        if let Some(fp) = topics.keys().find(|fp| mine.get(*fp).map_or(true, |m| m.kind != Kind::Talk)) {
            return Err(format!("topic minute of no talk {fp:016x}"));
        }
        self.by.insert(who.0, mine);
        self.topic_at.insert(who.0, topics);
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
        // Only a talk whose topic is older than its last minute adds anything, so a memory without one hashes as before.
        let held: usize = self.topic_at.values().map(BTreeMap::len).sum();
        if held > 0 {
            h.u64(held as u64);
            for (who, minutes) in &self.topic_at {
                for (fp, minute) in minutes {
                    h.u32(*who).u64(*fp).u16(*minute);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod layout_tests;
