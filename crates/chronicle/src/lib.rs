//! The chronicle of a run: every event with the events that caused it.
//!
//! It is not a save. Nothing is loaded from it. It exists so that any change
//! in the town can be traced back to what caused it, and so that the decisions
//! of minds can later be learnt from. See `docs/demo-stage5.md`.
//!
//! This is a core crate: no files and no clock. The game writes the lines to a
//! file; the `trace` tool reads them back.
//!
//! One event is one line:
//!
//! ```text
//! #142 d60 15:40 p7 OP REL edda you trust -12 [0>-12] because:#141
//! #57 d60 12:03 - KEY Z
//! ```
//!
//! That is: number, day, hour and minute, place or `-`, kind, the fields of
//! the kind as free text, and the causes when there are any.

use kernel::{EventId, GameTime, PersonId, PlaceId};
use world::Claim;

/// The closed set of kinds of event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The start of a run: seed, options, the hash of the world.
    Run,
    /// The end of a run: the final state hash.
    End,
    /// A key the player pressed.
    Key,
    /// A line of a snapshot of the town's state.
    Snap,
    /// Something the simulation did on its own.
    World,
    /// A person entering or leaving a place.
    Go,
    /// A move in a talk or a trade.
    Move,
    /// A bystander overhearing a move.
    Heard,
    /// The situation a mind was given.
    Sit,
    /// One operation applied.
    Op,
    /// A deed done.
    Deed,
    /// A witness of a deed.
    Seen,
    /// A person gaining a belief.
    Learnt,
    /// A person finding a claim false.
    Refuted,
    /// An entry written on the notice board.
    Board,
    /// A person reading an entry of the board.
    Read,
}

impl Kind {
    /// Every kind, in a fixed order.
    pub const ALL: [Kind; 16] = [
        Kind::Run, Kind::End, Kind::Key, Kind::Snap, Kind::World, Kind::Go, Kind::Move, Kind::Heard,
        Kind::Sit, Kind::Op, Kind::Deed, Kind::Seen, Kind::Learnt, Kind::Refuted, Kind::Board, Kind::Read,
    ];

    /// The word that stands for the kind in a line.
    pub fn word(self) -> &'static str {
        const WORDS: [&str; 16] = [
            "RUN", "END", "KEY", "SNAP", "WORLD", "GO", "MOVE", "HEARD", "SIT", "OP", "DEED", "SEEN", "LEARNT",
            "REFUTED", "BOARD", "READ",
        ];
        WORDS[self as usize]
    }

    /// The kind a word stands for.
    pub fn from_word(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word() == word)
    }

    /// Whether an event of this kind may stand without a cause. Every other
    /// kind must name at least one.
    pub fn may_be_root(self) -> bool {
        matches!(self, Kind::Run | Kind::End | Kind::Key | Kind::Snap | Kind::World | Kind::Go)
    }
}

/// One event of a run.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Event {
    pub id: EventId,
    /// Game time, kept to the minute in a line.
    pub at: GameTime,
    pub place: Option<PlaceId>,
    pub kind: Kind,
    /// The fields of the kind, already spelled, on one line.
    pub text: String,
    /// Up to two events that caused this one. Each has a lower number.
    pub causes: [Option<EventId>; 2],
}

/// Spells an event as one line, without a line break.
pub fn spell(e: &Event) -> String {
    let place = e.place.map_or("-".to_string(), |p| format!("p{}", p.0));
    let mut line = format!("#{} d{} {:02}:{:02} {} {}", e.id.0, e.at.day(), e.at.hour(), e.at.minute(), place, e.kind.word());
    if !e.text.is_empty() {
        line.push(' ');
        line.push_str(&e.text);
    }
    let causes: Vec<String> = e.causes.iter().flatten().map(|c| format!("#{}", c.0)).collect();
    if !causes.is_empty() {
        line.push_str(" because:");
        line.push_str(&causes.join(","));
    }
    line
}

/// Reads a line back. `spell(&parse(line)?) == line` for every line `spell` wrote.
pub fn parse(line: &str) -> Option<Event> {
    let mut words = line.split(' ');
    let id = EventId(words.next()?.strip_prefix('#')?.parse().ok()?);
    let day: u64 = words.next()?.strip_prefix('d')?.parse().ok()?;
    let (hour, minute) = words.next()?.split_once(':')?;
    let at = GameTime(day * GameTime::DAY + hour.parse::<u64>().ok()? * GameTime::HOUR + minute.parse::<u64>().ok()? * GameTime::MINUTE);
    let place = match words.next()? {
        "-" => None,
        p => Some(PlaceId(p.strip_prefix('p')?.parse().ok()?)),
    };
    let kind = Kind::from_word(words.next()?)?;
    let mut rest: Vec<&str> = words.collect();
    let mut causes = [None; 2];
    if let Some(list) = rest.last().and_then(|w| w.strip_prefix("because:")) {
        for (slot, c) in causes.iter_mut().zip(list.split(',')) {
            *slot = Some(EventId(c.strip_prefix('#')?.parse().ok()?));
        }
        rest.pop();
    }
    Some(Event { id, at, place, kind, text: rest.join(" "), causes })
}

/// The events of one run, in order, with the lines that spell them.
#[derive(Default)]
pub struct Chronicle {
    lines: Vec<String>,
    /// Where each person got each claim, sorted by person and claim.
    sources: Vec<((PersonId, Claim), EventId)>,
}

impl Chronicle {
    /// An empty chronicle.
    pub fn new() -> Chronicle {
        Chronicle::default()
    }

    /// Records an event and gives its number. `causes` holds at most two
    /// earlier events; a kind that may not be a root needs at least one.
    pub fn push(&mut self, kind: Kind, at: GameTime, place: Option<PlaceId>, text: &str, causes: &[EventId]) -> EventId {
        let id = EventId(self.lines.len() as u32);
        debug_assert!(causes.len() <= 2 && causes.iter().all(|c| c.0 < id.0), "causes come earlier, two at most");
        debug_assert!(kind.may_be_root() || !causes.is_empty(), "{} needs a cause", kind.word());
        debug_assert!(!text.contains('\n'), "an event is one line");
        let mut pair = [None; 2];
        for (slot, c) in pair.iter_mut().zip(causes) {
            *slot = Some(*c);
        }
        self.lines.push(spell(&Event { id, at, place, kind, text: text.to_string(), causes: pair }));
        id
    }

    /// How many events there are.
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Whether nothing has been recorded.
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    /// The lines from event number `n` on, for writing to a file.
    pub fn lines_from(&self, n: usize) -> &[String] {
        &self.lines[n.min(self.lines.len())..]
    }

    /// The event that gave `who` this claim, when the chronicle knows it.
    pub fn source(&self, who: PersonId, claim: &Claim) -> Option<EventId> {
        let i = self.sources.binary_search_by(|(k, _)| k.cmp(&(who, *claim))).ok()?;
        Some(self.sources[i].1)
    }

    /// Notes that `event` gave `who` this claim. The first source is kept.
    pub fn set_source(&mut self, who: PersonId, claim: &Claim, event: EventId) {
        if let Err(i) = self.sources.binary_search_by(|(k, _)| k.cmp(&(who, *claim))) {
            self.sources.insert(i, ((who, *claim), event));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_reads_back_as_written() {
        let mut c = Chronicle::new();
        let at = GameTime(60 * GameTime::DAY + 12 * GameTime::HOUR + 3 * GameTime::MINUTE);
        let key = c.push(Kind::Key, at, None, "Z", &[]);
        c.push(Kind::Move, at, Some(PlaceId(3)), "you vad greet plain -", &[key]);
        assert_eq!(c.lines_from(0), ["#0 d60 12:03 - KEY Z", "#1 d60 12:03 p3 MOVE you vad greet plain - because:#0"]);
        for line in c.lines_from(0) {
            assert_eq!(&spell(&parse(line).unwrap()), line);
        }
    }
}
