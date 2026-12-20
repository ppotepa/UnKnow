//! The byte form of the legend version (docs/lingua.md#text-and-byte-forms, 1L9).
//!
//! ```text
//! message = version:u16-le act:u8 certainty:u8 source ent(speaker) ent(addressee)
//!           count:u8 node* names
//! source  = tag:u8 [ent if tag is TOLD]        tags: SAW 0, DID 1, TOLD 2, INFERRED 3, RUMOUR 4, NONE 5, LEGEND 6
//! ent     = tag:u8 fields                      tags: RECORD 0 (leb), PERSON 1 (leb), PLACE 2 (leb),
//!                                                    THING 3 (leb), SPEAKER 4, ADDRESSEE 5, UNKNOWN 6,
//!                                                    ASKED 7, NAME 8 (leb), DESC 9, KIND 10 (concept leb),
//!                                                    CANON 11 (leb), ENTRY 12 (leb, a saved number of the graph)
//!         version 3 and later: LEGEND, KIND and CANON; a message with none of them is written as version 2
//!         version 4 only: ENTRY; a message with none is written as version 2 or 3
//! desc    = concept:leb flags:u8 [count:leb] qualities:u8 quality:leb* [of:leb]
//!           flags: bit 0 count follows, bit 1 of follows, bit 2 given; no other bit
//! node    = tag:u8 fields                      tags: EV 0, OP 1, EN 2, NU 3, NX 4
//! ev      = concept:leb roles:u8 (role:u8 node:leb)* tense:u8 [day:zigzag-leb] aspect:u8 neg:u8 modality:u8
//!           tense: 0 none, 1..3 past, now, future without a day, 4..6 the same with a day
//!           aspect: 0 none, 1..5 state, ongoing, done, habit, done-ongoing; neg: 0 or 1; modality: 0..5 as the enum
//! op      = code:u8 args:u8 node:leb*          codes: NOT 0, AND 1, OR 2, IF_OPEN 3, IF_UNLIKELY 4, IF_COUNTER 5,
//!                                                     BECAUSE 6, SO_THAT 7, BEFORE 8, AFTER 9, WHILE 10, SAYS 11,
//!                                                     BELIEVES 12, KNOWS 13, WANTS 14, ASKS_WHETHER 15,
//!                                                     ASKS_FOR 16 + the role's number
//! en      = ent
//! nu      = n:leb coins:u8
//! nx      = start:leb len:leb
//! names   = count:u8 (length:u8 utf-8 bytes)*
//! ```
//!
//! Every integer is an unsigned LEB128 (7 bits a byte, low first), the shortest form only;
//! a day is a zigzag of an `i16`. `to_bytes` is meant for valid messages: counts above 255 are cut.

use super::*;

const SAW: u8 = 0;
const DID: u8 = 1;
const TOLD: u8 = 2;
const INFERRED: u8 = 3;
const RUMOUR: u8 = 4;
const NONE: u8 = 5;
const LEGEND: u8 = 6;

const E_RECORD: u8 = 0;
const E_PERSON: u8 = 1;
const E_PLACE: u8 = 2;
const E_THING: u8 = 3;
const E_SPEAKER: u8 = 4;
const E_ADDRESSEE: u8 = 5;
const E_UNKNOWN: u8 = 6;
const E_ASKED: u8 = 7;
const E_NAME: u8 = 8;
const E_DESC: u8 = 9;
const E_KIND: u8 = 10;
const E_CANON: u8 = 11;
const E_ENTRY: u8 = 12;

const N_EV: u8 = 0;
const N_OP: u8 = 1;
const N_EN: u8 = 2;
const N_NU: u8 = 3;
const N_NX: u8 = 4;

const OP_ASKS_FOR: u8 = 16;

const OPS: [Op; 16] = [
    Op::Not,
    Op::And,
    Op::Or,
    Op::If(IfKind::Open),
    Op::If(IfKind::Unlikely),
    Op::If(IfKind::Counter),
    Op::Because,
    Op::SoThat,
    Op::Before,
    Op::After,
    Op::While,
    Op::Says,
    Op::Believes,
    Op::Knows,
    Op::Wants,
    Op::AsksWhether,
];

/// The first code of the operators appended for the B2 constructions: the codes 16 to 31 stay with `AsksFor` and its
/// roles (15 now, room for 16), so that no older message changes its bytes.
const OP_NEW: u8 = 32;

const NEW_OPS: [Op; 7] = [Op::Rel, Op::Although, Op::Result, Op::InCase, Op::AsIf, Op::Wishes, Op::Causes];

fn op_code(op: Op) -> u8 {
    match op {
        Op::AsksFor(Role::Side) => 39,
        Op::AsksFor(r) => OP_ASKS_FOR + r as u8,
        other if NEW_OPS.contains(&other) => OP_NEW + NEW_OPS.iter().position(|o| *o == other).unwrap_or(0) as u8,
        other => OPS.iter().position(|o| *o == other).unwrap_or(0) as u8,
    }
}

fn op_from_code(c: u8) -> Option<Op> {
    if c == 39 { return Some(Op::AsksFor(Role::Side)); }
    if c >= OP_NEW {
        return NEW_OPS.get((c - OP_NEW) as usize).copied();
    }
    if c >= OP_ASKS_FOR {
        Role::ALL.get((c - OP_ASKS_FOR) as usize).map(|r| Op::AsksFor(*r))
    } else {
        OPS.get(c as usize).copied()
    }
}

// ----------------------------------------------------------------- writing

fn put_leb(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn put_ent(out: &mut Vec<u8>, e: &Ent) {
    match e {
        Ent::Record(n) => {
            out.push(E_RECORD);
            put_leb(out, *n as u64);
        }
        Ent::Person(n) => {
            out.push(E_PERSON);
            put_leb(out, *n as u64);
        }
        Ent::Place(n) => {
            out.push(E_PLACE);
            put_leb(out, *n as u64);
        }
        Ent::Thing(n) => {
            out.push(E_THING);
            put_leb(out, *n as u64);
        }
        Ent::Speaker => out.push(E_SPEAKER),
        Ent::Addressee => out.push(E_ADDRESSEE),
        Ent::Unknown => out.push(E_UNKNOWN),
        Ent::Asked => out.push(E_ASKED),
        Ent::Name(k) => {
            out.push(E_NAME);
            put_leb(out, *k as u64);
        }
        Ent::Kind(c) => {
            out.push(E_KIND);
            put_leb(out, c.0 as u64);
        }
        Ent::Canon(n) => {
            out.push(E_CANON);
            put_leb(out, *n as u64);
        }
        Ent::Entry(n) => {
            out.push(E_ENTRY);
            put_leb(out, *n as u64);
        }
        Ent::Desc { concept, count, qualities, of, given } => {
            out.push(E_DESC);
            put_leb(out, concept.0 as u64);
            out.push(count.is_some() as u8 | (of.is_some() as u8) << 1 | (*given as u8) << 2);
            if let Some(c) = count {
                put_leb(out, *c as u64);
            }
            out.push(qualities.len().min(255) as u8);
            for q in qualities.iter().take(255) {
                put_leb(out, q.0 as u64);
            }
            if let Some(o) = of {
                put_leb(out, o.0 as u64);
            }
        }
    }
}

/// True when the message holds a kind, an entry of the canon or the source `Legend`: the forms of version 3.
fn needs_kind_version(m: &Message) -> bool {
    let new = |e: &Ent| matches!(e, Ent::Kind(_) | Ent::Canon(_));
    new(&m.speaker)
        || new(&m.addressee)
        || match &m.source {
            Source::Legend => true,
            Source::Told(e) => new(e),
            _ => false,
        }
        || m.nodes.iter().any(|n| matches!(n, Node::En(e) if new(e)))
}

/// True when the message names an entry of the graph: the form of version 4.
fn needs_entry_version(m: &Message) -> bool {
    let new = |e: &Ent| matches!(e, Ent::Entry(_));
    new(&m.speaker)
        || new(&m.addressee)
        || matches!(&m.source, Source::Told(e) if new(e))
        || m.nodes.iter().any(|n| matches!(n, Node::En(e) if new(e)))
}

pub(super) fn to_bytes(m: &Message) -> Vec<u8> {
    let mut out = Vec::new();
    let version = if needs_entry_version(m) {
        VERSION_ENTRY
    } else if needs_kind_version(m) {
        VERSION_KIND
    } else {
        VERSION
    };
    out.extend_from_slice(&version.to_le_bytes());
    out.push(m.act as u8);
    out.push(m.certainty as u8);
    match &m.source {
        Source::Saw => out.push(SAW),
        Source::Did => out.push(DID),
        Source::Told(e) => {
            out.push(TOLD);
            put_ent(&mut out, e);
        }
        Source::Inferred => out.push(INFERRED),
        Source::Rumour => out.push(RUMOUR),
        Source::None => out.push(NONE),
        Source::Legend => out.push(LEGEND),
    }
    put_ent(&mut out, &m.speaker);
    put_ent(&mut out, &m.addressee);
    out.push(m.nodes.len().min(255) as u8);
    for n in m.nodes.iter().take(255) {
        match n {
            Node::Ev { concept, roles, attrs } => {
                out.push(N_EV);
                put_leb(&mut out, concept.0 as u64);
                out.push(roles.len().min(255) as u8);
                for (r, id) in roles.iter().take(255) {
                    out.push(*r as u8);
                    put_leb(&mut out, id.0 as u64);
                }
                match attrs.tense {
                    None => out.push(0),
                    Some((t, day)) => {
                        out.push(1 + t as u8 + if day.is_some() { 3 } else { 0 });
                        if let Some(d) = day {
                            let z = ((d as i32) << 1) ^ ((d as i32) >> 15);
                            put_leb(&mut out, z as u16 as u64);
                        }
                    }
                }
                out.push(attrs.aspect.map_or(0, |a| 1 + a as u8));
                out.push(attrs.negative as u8);
                out.push(attrs.modality as u8);
            }
            Node::Op { op, args } => {
                out.push(N_OP);
                out.push(op_code(*op));
                out.push(args.len().min(255) as u8);
                for a in args.iter().take(255) {
                    put_leb(&mut out, a.0 as u64);
                }
            }
            Node::En(e) => {
                out.push(N_EN);
                put_ent(&mut out, e);
            }
            Node::Nu { n, coins } => {
                out.push(N_NU);
                put_leb(&mut out, *n as u64);
                out.push(*coins as u8);
            }
            Node::Nx { start, len } => {
                out.push(N_NX);
                put_leb(&mut out, *start as u64);
                put_leb(&mut out, *len as u64);
            }
        }
    }
    out.push(m.names.len().min(255) as u8);
    for n in m.names.iter().take(255) {
        let b = n.as_bytes();
        let len = b.len().min(255);
        out.push(len as u8);
        out.extend_from_slice(&b[..len]);
    }
    out
}

// ----------------------------------------------------------------- reading

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
    /// The version the bytes say: the forms of version 3 are refused in version 2.
    version: u16,
}

type R<T> = Result<T, Error>;

fn bad<T>(what: &'static str) -> R<T> {
    Err(Error::Bytes(what))
}

impl Reader<'_> {
    fn u8(&mut self) -> R<u8> {
        match self.b.get(self.at) {
            Some(v) => {
                self.at += 1;
                Ok(*v)
            }
            None => bad("the bytes end too soon"),
        }
    }

    fn leb(&mut self) -> R<u64> {
        let mut v: u64 = 0;
        for i in 0..10 {
            let b = self.u8()?;
            let low = (b & 0x7f) as u64;
            if i == 9 && low > 1 {
                return bad("an integer is too large");
            }
            v |= low << (7 * i);
            if b & 0x80 == 0 {
                if i > 0 && b == 0 {
                    return bad("an integer is not in its shortest form");
                }
                return Ok(v);
            }
        }
        bad("an integer is too long")
    }

    fn leb_u32(&mut self) -> R<u32> {
        u32::try_from(self.leb()?).or_else(|_| bad("an integer is too large"))
    }

    fn leb_u16(&mut self) -> R<u16> {
        u16::try_from(self.leb()?).or_else(|_| bad("an integer is too large"))
    }

    fn leb_u8(&mut self) -> R<u8> {
        u8::try_from(self.leb()?).or_else(|_| bad("an integer is too large"))
    }

    fn ent(&mut self) -> R<Ent> {
        Ok(match self.u8()? {
            E_RECORD => Ent::Record(self.leb_u8()?),
            E_PERSON => Ent::Person(self.leb_u32()?),
            E_PLACE => Ent::Place(self.leb_u32()?),
            E_THING => Ent::Thing(self.leb_u32()?),
            E_SPEAKER => Ent::Speaker,
            E_ADDRESSEE => Ent::Addressee,
            E_UNKNOWN => Ent::Unknown,
            E_ASKED => Ent::Asked,
            E_NAME => Ent::Name(self.leb_u8()?),
            E_KIND | E_CANON if self.version < VERSION_KIND => return bad("a form of a later version"),
            E_ENTRY if self.version < VERSION_ENTRY => return bad("a form of a later version"),
            E_KIND => Ent::Kind(Concept(self.leb_u16()?)),
            E_CANON => Ent::Canon(self.leb_u32()?),
            E_ENTRY => Ent::Entry(self.leb_u32()?),
            E_DESC => {
                let concept = Concept(self.leb_u16()?);
                let flags = self.u8()?;
                if flags & !0b111 != 0 {
                    return bad("unknown description flags");
                }
                let count = if flags & 1 != 0 { Some(self.leb_u16()?) } else { None };
                let q = self.u8()?;
                let mut qualities = Vec::new();
                for _ in 0..q {
                    qualities.push(Concept(self.leb_u16()?));
                }
                let of = if flags & 2 != 0 { Some(NodeId(self.leb_u8()?)) } else { None };
                Ent::Desc { concept, count, qualities, of, given: flags & 4 != 0 }
            }
            _ => return bad("an entity tag"),
        })
    }

    fn node(&mut self) -> R<Node> {
        Ok(match self.u8()? {
            N_EV => {
                let concept = Concept(self.leb_u16()?);
                let n = self.u8()?;
                let mut roles = Vec::new();
                for _ in 0..n {
                    let Some(r) = Role::ALL.get(self.u8()? as usize) else { return bad("a role") };
                    roles.push((*r, NodeId(self.leb_u8()?)));
                }
                let t = self.u8()?;
                let tense = match t {
                    0 => None,
                    1..=6 => {
                        let tense = [Tense::Past, Tense::Now, Tense::Future][((t - 1) % 3) as usize];
                        let day = if t > 3 {
                            let z = self.leb()?;
                            if z > u16::MAX as u64 {
                                return bad("a day is too large");
                            }
                            let z = z as u16;
                            Some(((z >> 1) as i16) ^ -((z & 1) as i16))
                        } else {
                            None
                        };
                        Some((tense, day))
                    }
                    _ => return bad("a tense"),
                };
                let aspect = match self.u8()? {
                    0 => None,
                    1 => Some(Aspect::State),
                    2 => Some(Aspect::Ongoing),
                    3 => Some(Aspect::Done),
                    4 => Some(Aspect::Habit),
                    5 => Some(Aspect::DoneOngoing),
                    _ => return bad("an aspect"),
                };
                let negative = match self.u8()? {
                    0 => false,
                    1 => true,
                    _ => return bad("a polarity"),
                };
                let modality = match self.u8()? {
                    0 => Modality::None,
                    1 => Modality::May,
                    2 => Modality::Can,
                    3 => Modality::Must,
                    4 => Modality::Should,
                    5 => Modality::Intend,
                    _ => return bad("a modality"),
                };
                Node::Ev { concept, roles, attrs: Attrs { tense, aspect, negative, modality } }
            }
            N_OP => {
                let Some(op) = op_from_code(self.u8()?) else { return bad("an operator") };
                let n = self.u8()?;
                let mut args = Vec::new();
                for _ in 0..n {
                    args.push(NodeId(self.leb_u8()?));
                }
                Node::Op { op, args }
            }
            N_EN => Node::En(self.ent()?),
            N_NU => {
                let n = self.leb_u32()?;
                let coins = match self.u8()? {
                    0 => false,
                    1 => true,
                    _ => return bad("a coins flag"),
                };
                Node::Nu { n, coins }
            }
            N_NX => Node::Nx { start: self.leb_u16()?, len: self.leb_u16()? },
            _ => return bad("a node tag"),
        })
    }
}

pub(super) fn from_bytes(b: &[u8]) -> Result<Message, Error> {
    let mut r = Reader { b, at: 0, version: 0 };
    let version = u16::from_le_bytes([r.u8()?, r.u8()?]);
    if version != VERSION && version != VERSION_KIND && version != VERSION_ENTRY {
        return bad("another version");
    }
    r.version = version;
    let Some(act) = Act::ALL.get(r.u8()? as usize).copied() else { return bad("an act") };
    let Some(certainty) = Certainty::ALL.get(r.u8()? as usize).copied() else { return bad("a certainty") };
    let source = match r.u8()? {
        SAW => Source::Saw,
        DID => Source::Did,
        TOLD => Source::Told(r.ent()?),
        INFERRED => Source::Inferred,
        RUMOUR => Source::Rumour,
        NONE => Source::None,
        LEGEND if version >= VERSION_KIND => Source::Legend,
        _ => return bad("a source tag"),
    };
    let speaker = r.ent()?;
    let addressee = r.ent()?;
    let count = r.u8()?;
    let mut nodes = Vec::new();
    for _ in 0..count {
        nodes.push(r.node()?);
    }
    let n = r.u8()?;
    let mut names = Vec::new();
    for _ in 0..n {
        let len = r.u8()? as usize;
        let Some(raw) = r.b.get(r.at..r.at + len) else { return bad("the bytes end too soon") };
        r.at += len;
        match String::from_utf8(raw.to_vec()) {
            Ok(s) => names.push(s),
            Err(_) => return bad("a name is not UTF-8"),
        }
    }
    if r.at != b.len() {
        return bad("trailing bytes");
    }
    let m = Message { act, speaker, addressee, certainty, source, nodes, names };
    m.validate().map_err(Error::Invalid)?;
    Ok(m)
}
