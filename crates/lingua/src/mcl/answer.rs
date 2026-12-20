//! The answer of one decision (docs/lingua.md#text-and-byte-forms): at most 12 operations that point at the
//! context's records by number. Manner rides on `Say`; it is how a mind chooses to speak,
//! not what is meant.

use super::context::Context;
use super::*;

/// The most operations an answer holds.
pub const MAX_OPS: usize = 12;

/// How it is worded, never what it means.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Register {
    Plain,
    Warm,
    Curt,
    Polite,
}

/// The manner of a `Say`: register, brevity 0 to 3, broken speech, a line cut off.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Manner {
    pub register: Register,
    pub brevity: u8,
    pub broken: bool,
    pub cut_off: bool,
}

/// Why a person says nothing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Silence {
    Busy,
    Cooling,
    NotAddressed,
    Unwilling,
    NotUnderstood,
}

/// A proposition given as a record of the context or as a message of its own.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Subject {
    Record(u8),
    Said(Message),
}

/// A part of a relation.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum RelPart {
    Liking,
    Trust,
    Familiarity,
    Respect,
    Resentment,
    Obligation,
    Reliability,
    Suspicion,
}

/// What a deed does with a person, a thing and an amount.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum DeedKind {
    Give,
    Pay,
    Sell,
    Lend,
    Take,
    Store,
    Use,
    Practise,
    Wound,
}

/// One operation of an answer.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Operation {
    /// Say a message to a record, or to all near (`to` none), after a delay in game seconds.
    Say { to: Option<u8>, message: Message, manner: Manner, delay: u16 },
    /// Say nothing, for a reason.
    Silent(Silence),
    /// Wait this many minutes (at most 1).
    Hold(u8),
    /// Raise or lower the sureness of a proposition or record.
    Believe { what: Subject, change: i8 },
    Doubt { what: Subject, change: i8 },
    Remember { what: Subject, change: i8 },
    /// Change a part of the relation to a person (a record).
    Relate { person: u8, part: RelPart, change: i8 },
    /// Change a feeling.
    Feel { feeling: Concept, change: i8 },
    /// Mean to do one of the 8 kinds of intent (0 to 7) about a proposition.
    Intend { kind: u8, what: Subject },
    /// A deed with records of a person and a thing and an amount.
    Deed { kind: DeedKind, person: Option<u8>, thing: Option<u8>, amount: u32 },
    /// A promise, a pledge, or the withdrawal of one, to whom.
    Promise { what: Subject, to: Option<u8> },
    Pledge { what: Subject, to: Option<u8> },
    Cancel { what: Subject, to: Option<u8> },
    Leave,
    End,
}

/// What a mind proposes for one decision.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Answer {
    pub ops: Vec<Operation>,
}

fn records_of(op: &Operation) -> Vec<u8> {
    let sub = |s: &Subject| match s {
        Subject::Record(k) => Some(*k),
        Subject::Said(_) => None,
    };
    match op {
        Operation::Say { to, .. } => to.iter().copied().collect(),
        Operation::Believe { what, .. } | Operation::Doubt { what, .. } | Operation::Remember { what, .. } => {
            sub(what).into_iter().collect()
        }
        Operation::Relate { person, .. } => vec![*person],
        Operation::Intend { what, .. } => sub(what).into_iter().collect(),
        Operation::Deed { person, thing, .. } => person.iter().chain(thing.iter()).copied().collect(),
        Operation::Promise { what, to } | Operation::Pledge { what, to } | Operation::Cancel { what, to } => {
            sub(what).into_iter().chain(to.iter().copied()).collect()
        }
        _ => Vec::new(),
    }
}

fn messages_of(op: &Operation) -> Vec<&Message> {
    fn sub(s: &Subject) -> Option<&Message> {
        match s {
            Subject::Said(m) => Some(m),
            Subject::Record(_) => None,
        }
    }
    match op {
        Operation::Say { message, .. } => vec![message],
        Operation::Believe { what, .. }
        | Operation::Doubt { what, .. }
        | Operation::Remember { what, .. }
        | Operation::Intend { what, .. }
        | Operation::Promise { what, .. }
        | Operation::Pledge { what, .. }
        | Operation::Cancel { what, .. } => sub(what).into_iter().collect(),
        _ => Vec::new(),
    }
}

impl Answer {
    /// Checks the answer against its context: at most 12 operations; every record number
    /// exists; at most one `Silent`, and never with a `Say`; every message validates; a manner
    /// has brevity 0 to 3; a hold is at most 1 minute.
    pub fn check(&self, cx: &Context) -> Result<(), &'static str> {
        if self.ops.len() > MAX_OPS {
            return Err("more than 12 operations");
        }
        let silent = self.ops.iter().filter(|o| matches!(o, Operation::Silent(_))).count();
        let says = self.ops.iter().filter(|o| matches!(o, Operation::Say { .. })).count();
        if silent > 1 {
            return Err("more than one silence");
        }
        if silent == 1 && says > 0 {
            return Err("silence with a say");
        }
        for op in &self.ops {
            if records_of(op).iter().any(|k| *k as usize >= cx.records.len()) {
                return Err("no such record");
            }
            if messages_of(op).iter().any(|m| m.validate().is_err()) {
                return Err("invalid message");
            }
            match op {
                Operation::Say { manner, .. } if manner.brevity > 3 => return Err("brevity above 3"),
                Operation::Hold(m) if *m > 1 => return Err("hold above 1 minute"),
                Operation::Intend { kind, .. } if *kind > 7 => return Err("no such intent"),
                _ => {}
            }
        }
        Ok(())
    }

    /// The operations with every record number replaced by the record's canonical bytes: what
    /// the answer means, whatever the numbers. None when a number is outside the context.
    /// Two answers to two orderings of one context resolve to the same thing.
    pub fn resolved(&self, cx: &Context) -> Option<Vec<Vec<u8>>> {
        let rec = |k: u8| cx.records.get(k as usize).map(Record::to_bytes);
        let mut out = Vec::new();
        for op in &self.ops {
            let mut b: Vec<u8> = Vec::new();
            // The operation without its numbers, as text, then the records it points at.
            let shape = match op {
                Operation::Say { message, manner, delay, .. } => {
                    format!("say {} {:?} {} {} {} {}", message.spell(), manner.register, manner.brevity, manner.broken, manner.cut_off, delay)
                }
                Operation::Believe { what, change } => format!("believe {} {change}", subject_text(what)),
                Operation::Doubt { what, change } => format!("doubt {} {change}", subject_text(what)),
                Operation::Remember { what, change } => format!("remember {} {change}", subject_text(what)),
                Operation::Relate { part, change, .. } => format!("relate {part:?} {change}"),
                Operation::Intend { kind, what } => format!("intend {kind} {}", subject_text(what)),
                Operation::Deed { kind, amount, .. } => format!("deed {kind:?} {amount}"),
                Operation::Promise { what, .. } => format!("promise {}", subject_text(what)),
                Operation::Pledge { what, .. } => format!("pledge {}", subject_text(what)),
                Operation::Cancel { what, .. } => format!("cancel {}", subject_text(what)),
                other => format!("{other:?}"),
            };
            b.extend_from_slice(shape.as_bytes());
            let to_opt = |k: &Option<u8>| -> Option<Vec<u8>> {
                match k {
                    Some(k) => Some(rec(*k)?),
                    None => Some(vec![255]),
                }
            };
            match op {
                Operation::Say { to, .. } => b.extend(to_opt(to)?),
                Operation::Relate { person, .. } => b.extend(rec(*person)?),
                Operation::Deed { person, thing, .. } => {
                    b.extend(to_opt(person)?);
                    b.push(b'|');
                    b.extend(to_opt(thing)?);
                }
                Operation::Promise { what, to } | Operation::Pledge { what, to } | Operation::Cancel { what, to } => {
                    if let Subject::Record(k) = what {
                        b.extend(rec(*k)?);
                    }
                    b.push(b'|');
                    b.extend(to_opt(to)?);
                }
                Operation::Believe { what, .. }
                | Operation::Doubt { what, .. }
                | Operation::Remember { what, .. }
                | Operation::Intend { what, .. } => {
                    if let Subject::Record(k) = what {
                        b.extend(rec(*k)?);
                    }
                }
                _ => {}
            }
            out.push(b);
        }
        Some(out)
    }
}

fn subject_text(s: &Subject) -> String {
    match s {
        Subject::Record(_) => "record".to_string(),
        Subject::Said(m) => m.spell(),
    }
}
