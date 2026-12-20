//! The context of one decision (docs/lingua.md#text-and-byte-forms): at most 64 numbered records, built by the
//! engine, with a fingerprint that does not depend on their order.
//!
//! A record refers to nobody by number: whom it is about is an entity (an id, `addressee`, a
//! description), so that a record means the same wherever it stands. Only an answer refers to
//! records by number.

use kernel::Hash64;

use super::*;

/// The most records a context holds.
pub const MAX_RECORDS: usize = 64;

/// One thing held: a world id, its kind and the amount.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Held {
    pub thing: u32,
    pub kind: Concept,
    pub amount: u32,
}

/// What an open record is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum OpenKind {
    Offer,
    Request,
    Question,
    Promise,
    Pledge,
    Loan,
}

/// One record of the context, in the 13 kinds of docs/lingua.md#text-and-byte-forms.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Record {
    /// The person: id, trade, place, what they hold, their five traits.
    SelfRec { person: u32, trade: Option<Concept>, place: u32, holds: Vec<Held>, traits: [u8; 5] },
    /// The person spoken with or the target: an entity, familiarity.
    Facing { who: Ent, familiarity: u8 },
    /// A person within hearing: an entity, free or busy, distance.
    Near { who: Ent, busy: bool, distance: u8 },
    /// A thing at hand or asked about: entity, amount, holder, price if quoted.
    Thing { thing: Ent, amount: u32, holder: Option<Ent>, price: Option<u32> },
    /// The place stood in or named: entity, kind, keeper, open or shut.
    Place { place: Ent, kind: Option<Concept>, keeper: Option<Ent>, open: bool },
    /// A line just heard: from whom, the message as the reader gave it, clarity, whether addressed.
    Heard { from: Ent, message: Message, clarity: u8, addressed: bool },
    /// A memory recalled for the moment: a proposition, its source, sureness 0 to 100, day.
    Memory { proposition: Message, source: Source, sureness: u8, day: i16 },
    /// To one person: the eight parts of a relation, each from -100 to 100.
    Relation {
        to: Ent,
        liking: i8,
        trust: i8,
        familiarity: i8,
        respect: i8,
        resentment: i8,
        obligation: i8,
        reliability: i8,
        suspicion: i8,
    },
    /// An open offer, request, question, promise, pledge or loan: its proposition, from whom to whom, since when.
    Open { kind: OpenKind, proposition: Message, from: Ent, to: Ent, since: i16 },
    /// One of the needs and how hard it presses, 0 to 100.
    Need { need: Concept, pressure: u8 },
    /// One of the 16 feelings and its strength.
    Feeling { feeling: Concept, strength: u8 },
    /// Time of day (minutes), day, season (0 to 3), silence since the person's last line, cooldown left.
    Now { minute: u16, day: u32, season: u8, silence: u16, cooldown: u16 },
    /// A line the rules propose: its motive, urgency, relevance and cost, as a message.
    Candidate { motive: u8, urgency: u8, relevance: u8, cost: u8, message: Message },
}

struct W(Vec<u8>);

impl W {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn leb(&mut self, mut v: u64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.0.push(b);
                return;
            }
            self.0.push(b | 0x80);
        }
    }
    fn int(&mut self, v: i64) {
        self.leb(((v << 1) ^ (v >> 63)) as u64);
    }
    fn opt<T>(&mut self, v: &Option<T>, f: impl Fn(&mut W, &T)) {
        match v {
            Some(x) => {
                self.u8(1);
                f(self, x);
            }
            None => self.u8(0),
        }
    }
    fn concept(&mut self, c: Concept) {
        self.leb(u64::from(c.0));
    }
    fn ent(&mut self, e: &Ent) {
        match e {
            Ent::Record(k) => {
                self.u8(0);
                self.u8(*k);
            }
            Ent::Person(k) => {
                self.u8(1);
                self.leb(u64::from(*k));
            }
            Ent::Place(k) => {
                self.u8(2);
                self.leb(u64::from(*k));
            }
            Ent::Thing(k) => {
                self.u8(3);
                self.leb(u64::from(*k));
            }
            Ent::Speaker => self.u8(4),
            Ent::Addressee => self.u8(5),
            Ent::Unknown => self.u8(6),
            Ent::Asked => self.u8(7),
            Ent::Name(k) => {
                self.u8(8);
                self.u8(*k);
            }
            Ent::Kind(c) => {
                self.u8(10);
                self.concept(*c);
            }
            Ent::Canon(k) => {
                self.u8(11);
                self.leb(u64::from(*k));
            }
            Ent::Entry(k) => {
                self.u8(12);
                self.leb(u64::from(*k));
            }
            Ent::Desc { concept, count, qualities, of, given } => {
                self.u8(9);
                self.concept(*concept);
                self.opt(count, |w, c| w.leb(u64::from(*c)));
                self.u8(qualities.len() as u8);
                for q in qualities {
                    self.concept(*q);
                }
                self.opt(of, |w, n| w.u8(n.0));
                self.u8(u8::from(*given));
            }
        }
    }
    fn source(&mut self, s: &Source) {
        match s {
            Source::Saw => self.u8(0),
            Source::Did => self.u8(1),
            Source::Told(e) => {
                self.u8(2);
                self.ent(e);
            }
            Source::Inferred => self.u8(3),
            Source::Rumour => self.u8(4),
            Source::None => self.u8(5),
            Source::Legend => self.u8(6),
        }
    }
    fn message(&mut self, m: &Message) {
        let b = m.to_bytes();
        self.leb(b.len() as u64);
        self.0.extend_from_slice(&b);
    }
}

impl Record {
    /// The canonical bytes of the record: a tag, then the fields in order.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut w = W(Vec::new());
        match self {
            Record::SelfRec { person, trade, place, holds, traits } => {
                w.u8(0);
                w.leb(u64::from(*person));
                w.opt(trade, |w, c| w.concept(*c));
                w.leb(u64::from(*place));
                let mut h = holds.clone();
                h.sort();
                w.u8(h.len() as u8);
                for x in &h {
                    w.leb(u64::from(x.thing));
                    w.concept(x.kind);
                    w.leb(u64::from(x.amount));
                }
                for t in traits {
                    w.u8(*t);
                }
            }
            Record::Facing { who, familiarity } => {
                w.u8(1);
                w.ent(who);
                w.u8(*familiarity);
            }
            Record::Near { who, busy, distance } => {
                w.u8(2);
                w.ent(who);
                w.u8(u8::from(*busy));
                w.u8(*distance);
            }
            Record::Thing { thing, amount, holder, price } => {
                w.u8(3);
                w.ent(thing);
                w.leb(u64::from(*amount));
                w.opt(holder, |w, e| w.ent(e));
                w.opt(price, |w, p| w.leb(u64::from(*p)));
            }
            Record::Place { place, kind, keeper, open } => {
                w.u8(4);
                w.ent(place);
                w.opt(kind, |w, c| w.concept(*c));
                w.opt(keeper, |w, e| w.ent(e));
                w.u8(u8::from(*open));
            }
            Record::Heard { from, message, clarity, addressed } => {
                w.u8(5);
                w.ent(from);
                w.message(message);
                w.u8(*clarity);
                w.u8(u8::from(*addressed));
            }
            Record::Memory { proposition, source, sureness, day } => {
                w.u8(6);
                w.message(proposition);
                w.source(source);
                w.u8(*sureness);
                w.int(i64::from(*day));
            }
            Record::Relation { to, liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion } => {
                w.u8(7);
                w.ent(to);
                for v in [liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion] {
                    w.int(i64::from(*v));
                }
            }
            Record::Open { kind, proposition, from, to, since } => {
                w.u8(8);
                w.u8(*kind as u8);
                w.message(proposition);
                w.ent(from);
                w.ent(to);
                w.int(i64::from(*since));
            }
            Record::Need { need, pressure } => {
                w.u8(9);
                w.concept(*need);
                w.u8(*pressure);
            }
            Record::Feeling { feeling, strength } => {
                w.u8(10);
                w.concept(*feeling);
                w.u8(*strength);
            }
            Record::Now { minute, day, season, silence, cooldown } => {
                w.u8(11);
                w.leb(u64::from(*minute));
                w.leb(u64::from(*day));
                w.u8(*season);
                w.leb(u64::from(*silence));
                w.leb(u64::from(*cooldown));
            }
            Record::Candidate { motive, urgency, relevance, cost, message } => {
                w.u8(12);
                w.u8(*motive);
                w.u8(*urgency);
                w.u8(*relevance);
                w.u8(*cost);
                w.message(message);
            }
        }
        w.0
    }
}

/// The records of one decision, numbered from 0 in the order they were pushed.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Context {
    pub records: Vec<Record>,
}

impl Context {
    /// Adds a record and gives its number; none when the context already holds 64.
    pub fn push(&mut self, r: Record) -> Option<u8> {
        if self.records.len() >= MAX_RECORDS {
            return None;
        }
        self.records.push(r);
        Some((self.records.len() - 1) as u8)
    }

    /// A 64-bit hash of the records' canonical bytes, sorted: the order the records were
    /// pushed in changes nothing.
    pub fn fingerprint(&self) -> u64 {
        let mut all: Vec<Vec<u8>> = self.records.iter().map(Record::to_bytes).collect();
        all.sort();
        let mut h = Hash64::new();
        h.u8(all.len() as u8);
        for b in &all {
            h.u32(b.len() as u32).bytes(b);
        }
        h.finish()
    }
}
