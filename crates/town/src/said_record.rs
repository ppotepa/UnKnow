//! The record of a speech decision (packet 3S9, docs/overmind.md "what is recorded"): for each
//! reply and each self-started line, the fingerprint of the context it was decided from and the
//! answer, so that a line can be traced to what shaped it, and a recorded run can be verified
//! against a re-run line by line. It is a text row, versioned (`TOWN-SAID-1`), in no hash.
//!
//! `TOWN-SAID-1|source|who|to|at|print|text|part;part...`
//!
//! `source` is `r` (a reply) or `s` (a self-started line); `to` the person addressed (`-` for the
//! air); `print` the context's fingerprint (16 hex digits); `text` the FNV of the line said. A
//! part is one `Said`: `to,register,brevity,broken,cut_off,delay,via,lost,message` where `to` is
//! the record the line is said to (`-` for all near), `lost` what the conversion of the plan to a
//! message left out (`-` for nothing, else names joined by `+`, spaces as `_`) and `message` the
//! hex of the message's canonical bytes.

use kernel::{Hash64, PersonId};
use lingua::mcl::{Manner, Message, Operation, Register};

use crate::answer::{Said, Via};

/// The version tag of a row.
pub const TAG: &str = "TOWN-SAID-1";

/// Who made the line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Reply,
    Own,
}

/// One answer of the record: the operation `Say` and how it was worded.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Part {
    pub to: Option<u8>,
    pub manner: Manner,
    pub delay: u16,
    pub via: Via,
    pub lost: Vec<String>,
    pub message: Vec<u8>,
}

/// The record of one line said.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SaidRecord {
    pub source: Source,
    pub who: PersonId,
    pub to: Option<PersonId>,
    pub at: u64,
    pub print: u64,
    pub text: u64,
    pub parts: Vec<Part>,
}

/// The fingerprint of the words of a line.
pub fn text_print(text: &str) -> u64 {
    Hash64::new().bytes(text.as_bytes()).finish()
}

impl Part {
    /// The part for an answer and how it was worded; `None` for an operation that is not `Say`.
    pub fn of(said: &Said, via: Via) -> Option<Part> {
        let Operation::Say { to, message, manner, delay } = &said.op else { return None };
        Some(Part { to: *to, manner: *manner, delay: *delay, via, lost: said.lost.iter().map(|s| s.replace(' ', "_")).collect(), message: message.to_bytes() })
    }

    fn encode(&self) -> String {
        let lost = if self.lost.is_empty() { "-".to_string() } else { self.lost.join("+") };
        let to = self.to.map_or("-".to_string(), |t| t.to_string());
        let m = &self.manner;
        format!("{to},{},{},{},{},{},{},{lost},{}", register_tag(m.register), m.brevity, u8::from(m.broken), u8::from(m.cut_off), self.delay, via_tag(self.via), hex(&self.message))
    }

    fn decode(s: &str) -> Option<Part> {
        let f: Vec<&str> = s.split(',').collect();
        let [to, register, brevity, broken, cut_off, delay, via, lost, message] = f.as_slice() else { return None };
        let to = if *to == "-" { None } else { Some(canonical::<u8>(to)?) };
        let manner = Manner { register: register_of(register)?, brevity: canonical::<u8>(brevity)?, broken: flag(broken)?, cut_off: flag(cut_off)? };
        let lost = if *lost == "-" { Vec::new() } else { lost.split('+').map(str::to_string).collect() };
        let message = unhex(message)?;
        // The bytes must be a valid message, and the canonical bytes of it.
        let read = Message::from_bytes(&message).ok()?;
        if read.to_bytes() != message {
            return None;
        }
        Some(Part { to, manner, delay: canonical(delay)?, via: via_of(via)?, lost, message })
    }
}

impl SaidRecord {
    pub fn encode(&self) -> String {
        let source = match self.source { Source::Reply => "r", Source::Own => "s" };
        let to = self.to.map_or("-".to_string(), |p| p.0.to_string());
        let parts = self.parts.iter().map(Part::encode).collect::<Vec<_>>().join(";");
        format!("{TAG}|{source}|{}|{to}|{}|{:016x}|{:016x}|{parts}", self.who.0, self.at, self.print, self.text)
    }

    /// Reads a row; strict: another version, a malformed field or a row that does not re-encode to
    /// the same bytes is `None`.
    pub fn decode(row: &str) -> Option<SaidRecord> {
        let f: Vec<&str> = row.split('|').collect();
        let [TAG, source, who, to, at, print, text, parts] = f.as_slice() else { return None };
        let source = match *source { "r" => Source::Reply, "s" => Source::Own, _ => return None };
        let to = if *to == "-" { None } else { Some(PersonId(canonical(to)?)) };
        let parts = if parts.is_empty() { Vec::new() } else { parts.split(';').map(Part::decode).collect::<Option<Vec<_>>>()? };
        let record = SaidRecord { source, who: PersonId(canonical(who)?), to, at: canonical(at)?, print: hash(print)?, text: hash(text)?, parts };
        (record.encode() == row).then_some(record)
    }
}

fn canonical<T: core::str::FromStr + ToString>(s: &str) -> Option<T> {
    let n: T = s.parse().ok()?;
    (n.to_string() == s).then_some(n)
}

fn hash(s: &str) -> Option<u64> {
    if s.len() != 16 || !s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    u64::from_str_radix(s, 16).ok()
}

fn flag(s: &str) -> Option<bool> {
    match s {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

fn register_tag(r: Register) -> u8 {
    match r {
        Register::Plain => 0,
        Register::Warm => 1,
        Register::Curt => 2,
        Register::Polite => 3,
    }
}

fn register_of(s: &str) -> Option<Register> {
    Some(match s {
        "0" => Register::Plain,
        "1" => Register::Warm,
        "2" => Register::Curt,
        "3" => Register::Polite,
        _ => return None,
    })
}

fn via_tag(v: Via) -> char {
    match v {
        Via::Adapter => 'a',
        Via::Passed => 'p',
        Via::Text => 't',
    }
}

fn via_of(s: &str) -> Option<Via> {
    Some(match s {
        "a" => Via::Adapter,
        "p" => Via::Passed,
        "t" => Via::Text,
        _ => return None,
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::english::{Act, Certainty, Register as English, SpeechPlan, Utterance};

    fn greet() -> Said {
        let plan = lingua::english::say::Say::bare(Act::Greet).register(English::Warm).plan();
        Said::of(plan, Some(2))
    }

    #[test]
    fn a_row_round_trips_and_refuses_what_is_not_canonical() {
        let said = greet();
        let (_, via) = said.wording();
        let record = SaidRecord { source: Source::Reply, who: PersonId(3), to: Some(PersonId(5)), at: 86_400, print: 0xabc, text: text_print("Hello."), parts: vec![Part::of(&said, via).unwrap()] };
        let row = record.encode();
        assert_eq!(SaidRecord::decode(&row), Some(record.clone()));
        assert!(SaidRecord::decode(&row.replace(TAG, "TOWN-SAID-2")).is_none());
        assert!(SaidRecord::decode(&format!("{row}|x")).is_none());
        assert!(SaidRecord::decode(&row.replacen("|r|", "|x|", 1)).is_none());
        assert!(SaidRecord::decode(&row.replacen("|3|5|", "|03|5|", 1)).is_none());
        let flipped = row.replace(&hex(&record.parts[0].message), &hex(&[0, 1, 2]));
        assert!(SaidRecord::decode(&flipped).is_none());
        let own = SaidRecord { source: Source::Own, to: None, parts: Vec::new(), ..record };
        assert_eq!(SaidRecord::decode(&own.encode()), Some(own));
    }

    /// What the wording left out and the order of the parts are part of the record: a resumed play compares them row by row.
    #[test]
    fn what_wording_left_out_and_the_order_of_the_parts_survive_the_row() {
        let said = greet();
        let (_, via) = said.wording();
        let mut part = Part::of(&said, via).unwrap();
        part.lost = vec!["time_of_day".to_string(), "register".to_string()];
        let second = Part { to: Some(3), ..part.clone() };
        let record = SaidRecord { source: Source::Own, who: PersonId(1), to: None, at: 7, print: 1, text: text_print("Hi."), parts: vec![part, second] };
        let row = record.encode();
        assert!(row.contains("time_of_day+register"), "{row}");
        let back = SaidRecord::decode(&row).expect("the row reads back");
        assert_eq!(back, record);
        assert_eq!(back.parts[0].lost, vec!["time_of_day".to_string(), "register".to_string()]);
        // The order of the names left out is kept: the other order is another row, and it reads back as itself.
        let mut swapped = record.clone();
        swapped.parts[0].lost.reverse();
        assert_ne!(swapped.encode(), row);
        assert_eq!(SaidRecord::decode(&swapped.encode()), Some(swapped));
        // So is the order of the parts.
        let mut reversed = record.clone();
        reversed.parts.reverse();
        assert_ne!(SaidRecord::decode(&reversed.encode()), Some(record));
    }
}
