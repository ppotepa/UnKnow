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

use std::collections::BTreeMap;

use kernel::{EventId, GameTime, PersonId, PlaceId};
use world::Frame;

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
    /// A memory losing detail with age, or forgotten.
    Faded,
    /// A person forming an intent from what they learnt.
    Intent,
}

impl Kind {
    /// Every kind, in a fixed order.
    pub const ALL: [Kind; 18] = [
        Kind::Run, Kind::End, Kind::Key, Kind::Snap, Kind::World, Kind::Go, Kind::Move, Kind::Heard,
        Kind::Sit, Kind::Op, Kind::Deed, Kind::Seen, Kind::Learnt, Kind::Refuted, Kind::Board, Kind::Read,
        Kind::Faded, Kind::Intent,
    ];

    /// The word that stands for the kind in a line.
    pub fn word(self) -> &'static str {
        const WORDS: [&str; 18] = [
            "RUN", "END", "KEY", "SNAP", "WORLD", "GO", "MOVE", "HEARD", "SIT", "OP", "DEED", "SEEN", "LEARNT",
            "REFUTED", "BOARD", "READ", "FADED", "INTEND",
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
        if list.split(',').count() > 2 {
            return None;
        }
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
    /// Where each person got each frame, sorted by person and claim.
    sources: Vec<((PersonId, Frame), EventId)>,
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

    /// The event that gave `who` this frame, when the chronicle knows it.
    pub fn source(&self, who: PersonId, claim: &Frame) -> Option<EventId> {
        let i = self.sources.binary_search_by(|(k, _)| k.cmp(&(who, *claim))).ok()?;
        Some(self.sources[i].1)
    }

    /// Notes that `event` gave `who` this frame. The first source is kept.
    pub fn set_source(&mut self, who: PersonId, claim: &Frame, event: EventId) {
        if let Err(i) = self.sources.binary_search_by(|(k, _)| k.cmp(&(who, *claim))) {
            self.sources.insert(i, ((who, *claim), event));
        }
    }
}

/// One fault found in a log: the line it sits on (counting from 1) and what is wrong.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fault {
    pub line: usize,
    pub message: String,
}

/// A whole log read back from text, indexed once so that questions about
/// causes and effects do not scan it again.
pub struct Log {
    events: Vec<Event>,
    /// The line number of each event, in step with `events`.
    line_nos: Vec<usize>,
    /// Lines that did not parse.
    unparsed: Vec<Fault>,
    /// Position in `events` of each event number (the first, if a number repeats).
    by_id: BTreeMap<u32, usize>,
    /// For each event number, the events it caused, in file order.
    effects: BTreeMap<u32, Vec<EventId>>,
}

impl Log {
    /// Reads a log. Blank lines are skipped; a line that does not parse is kept
    /// as a fault for `check`. Fails only when the text holds no line at all.
    pub fn read(text: &str) -> Result<Log, String> {
        let mut log = Log { events: Vec::new(), line_nos: Vec::new(), unparsed: Vec::new(), by_id: BTreeMap::new(), effects: BTreeMap::new() };
        for (i, raw) in text.lines().enumerate() {
            let line = raw.trim_end_matches('\r');
            if line.trim().is_empty() {
                continue;
            }
            match parse(line) {
                Some(e) => log.add(e, i + 1),
                None => log.unparsed.push(Fault { line: i + 1, message: "the line does not parse".to_string() }),
            }
        }
        if log.events.is_empty() && log.unparsed.is_empty() {
            return Err("the log holds no line".to_string());
        }
        Ok(log)
    }

    fn add(&mut self, e: Event, line_no: usize) {
        let at = self.events.len();
        self.by_id.entry(e.id.0).or_insert(at);
        let mut seen: Option<EventId> = None;
        for c in e.causes.iter().flatten() {
            if seen != Some(*c) {
                self.effects.entry(c.0).or_default().push(e.id);
            }
            seen = Some(*c);
        }
        self.events.push(e);
        self.line_nos.push(line_no);
    }

    /// Every event that parsed, in file order.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// The event with this number.
    pub fn get(&self, id: EventId) -> Option<&Event> {
        self.by_id.get(&id.0).map(|&i| &self.events[i])
    }

    /// The line of the file an event stands on, counting from 1.
    pub fn line_of(&self, id: EventId) -> Option<usize> {
        self.by_id.get(&id.0).map(|&i| self.line_nos[i])
    }

    /// The events that caused this one.
    pub fn causes_of(&self, id: EventId) -> Vec<EventId> {
        self.get(id).map(|e| e.causes.iter().flatten().copied().collect()).unwrap_or_default()
    }

    /// The events this one caused directly, in file order.
    pub fn effects_of(&self, id: EventId) -> &[EventId] {
        self.effects.get(&id.0).map_or(&[], |v| v.as_slice())
    }

    /// Every fault of the log, in line order: lines that do not parse, numbers
    /// that do not rise, causes that are not earlier events, and events that
    /// may not be roots yet name no cause.
    pub fn check(&self) -> Vec<Fault> {
        let mut faults = self.unparsed.clone();
        let mut last: Option<u32> = None;
        for (e, &line) in self.events.iter().zip(&self.line_nos) {
            let mut fault = |message: String| faults.push(Fault { line, message });
            if last.is_some_and(|l| e.id.0 <= l) {
                fault(format!("number #{} does not rise after #{}", e.id.0, last.unwrap_or(0)));
            }
            last = Some(e.id.0);
            if !e.kind.may_be_root() && e.causes[0].is_none() {
                fault(format!("{} #{} names no cause", e.kind.word(), e.id.0));
            }
            for c in e.causes.iter().flatten() {
                if c.0 >= e.id.0 {
                    fault(format!("cause #{} of #{} is not earlier", c.0, e.id.0));
                } else if !self.by_id.contains_key(&c.0) {
                    fault(format!("cause #{} of #{} is not in the log", c.0, e.id.0));
                }
            }
        }
        faults.sort_by_key(|f| f.line);
        faults
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: u64, h: u64, m: u64) -> GameTime {
        GameTime(day * GameTime::DAY + h * GameTime::HOUR + m * GameTime::MINUTE)
    }

    fn event(kind: Kind, place: Option<PlaceId>, text: &str, causes: [Option<EventId>; 2]) -> Event {
        Event { id: EventId(77), at: at(60, 15, 40), place, kind, text: text.to_string(), causes }
    }

    #[test]
    fn a_line_reads_back_as_written() {
        let mut c = Chronicle::new();
        let key = c.push(Kind::Key, at(60, 12, 3), None, "Z", &[]);
        c.push(Kind::Move, at(60, 12, 3), Some(PlaceId(3)), "you vad greet plain -", &[key]);
        assert_eq!(c.lines_from(0), ["#0 d60 12:03 - KEY Z", "#1 d60 12:03 p3 MOVE you vad greet plain - because:#0"]);
        for line in c.lines_from(0) {
            assert_eq!(&spell(&parse(line).unwrap()), line);
        }
    }

    #[test]
    fn every_kind_round_trips_in_every_shape() {
        let texts = ["", "x", "a because: b", "because: first", "REL edda you trust -12 [0>-12]", "two  spaces"];
        let causes = [[None, None], [Some(EventId(5)), None], [Some(EventId(5)), Some(EventId(9))]];
        for kind in Kind::ALL {
            assert_eq!(Kind::from_word(kind.word()), Some(kind));
            for place in [None, Some(PlaceId(7))] {
                for text in texts {
                    for c in causes {
                        let e = event(kind, place, text, c);
                        let line = spell(&e);
                        assert!(!line.contains('\n'));
                        let back = parse(&line).unwrap_or_else(|| panic!("does not parse: {line}"));
                        assert_eq!(back, e, "{line}");
                        assert_eq!(spell(&back), line);
                    }
                }
            }
        }
    }

    #[test]
    fn bad_lines_do_not_parse() {
        for line in ["", "#1", "#x d1 00:00 - KEY", "#1 d1 00:00 - NOPE", "#1 d1 0000 - KEY", "#1 d1 00:00 q3 KEY", "#1 d1 00:00 - MOVE a because:#1,#2,#3", "#1 d1 00:00 - MOVE a because:5"] {
            assert!(parse(line).is_none(), "{line}");
        }
    }

    #[test]
    fn ids_only_rise_and_causes_come_first() {
        let mut c = Chronicle::new();
        let mut last = c.push(Kind::Run, at(1, 12, 0), None, "seed:1", &[]);
        for i in 0..20 {
            let next = c.push(Kind::World, at(1, 12, i), None, "tick", &[last]);
            assert!(next.0 > last.0);
            last = next;
        }
        assert_eq!(c.len(), 21);
        for (n, line) in c.lines_from(0).iter().enumerate() {
            let e = parse(line).unwrap();
            assert_eq!(e.id.0 as usize, n);
            assert!(e.causes.iter().flatten().all(|c| c.0 < e.id.0));
        }
        assert_eq!(c.lines_from(100).len(), 0);
    }

    #[test]
    fn the_first_source_is_kept() {
        let mut c = Chronicle::new();
        let claim = world::social::owes(PersonId(1), PersonId(2), 5);
        let other = world::social::owes(PersonId(2), PersonId(1), 5);
        assert_eq!(c.source(PersonId(3), &claim), None);
        c.set_source(PersonId(3), &claim, EventId(10));
        c.set_source(PersonId(3), &claim, EventId(20));
        c.set_source(PersonId(4), &claim, EventId(30));
        c.set_source(PersonId(3), &other, EventId(40));
        assert_eq!(c.source(PersonId(3), &claim), Some(EventId(10)));
        assert_eq!(c.source(PersonId(4), &claim), Some(EventId(30)));
        assert_eq!(c.source(PersonId(3), &other), Some(EventId(40)));
    }

    const GOOD: &str = "#0 d1 12:00 - RUN seed:1\n#1 d1 12:01 - KEY Z\n\n#2 d1 12:01 p0 MOVE you vad tell because:#1\n#3 d1 12:01 p0 HEARD bedre because:#2,#1\n";

    #[test]
    fn a_good_log_reads_and_checks() {
        let log = Log::read(GOOD).unwrap();
        assert_eq!(log.events().len(), 4);
        assert!(log.check().is_empty());
        assert_eq!(log.causes_of(EventId(3)), [EventId(2), EventId(1)]);
        assert_eq!(log.effects_of(EventId(1)), [EventId(2), EventId(3)]);
        assert_eq!(log.effects_of(EventId(3)), []);
        assert_eq!(log.line_of(EventId(2)), Some(4));
        assert!(Log::read("").is_err());
    }

    #[test]
    fn faults_are_found_with_their_lines() {
        let text = "#0 d1 12:00 - RUN\nnonsense\n#2 d1 12:01 p0 MOVE a because:#0\n#2 d1 12:02 p0 HEARD b because:#2\n#4 d1 12:03 p0 SIT c\n#5 d1 12:03 p0 OP d because:#9\n";
        let faults = Log::read(text).unwrap().check();
        let lines: Vec<usize> = faults.iter().map(|f| f.line).collect();
        assert_eq!(lines, [2, 4, 4, 5, 6], "{faults:?}");
    }
}
