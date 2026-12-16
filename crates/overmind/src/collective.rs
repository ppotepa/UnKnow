//! What the town holds as its own (packet 6S4): a collective belief about each measure and a
//! memory of the town, apart from the chronicle (the truth, for the developer) and the board
//! (what was posted). The town's account is made of what reached its people, moves slowly toward
//! it and fades slower than one person's, so it can hold something false for days after the
//! reports that made it are forgotten. Integers, 0 to 100, deterministic, read-only to the town.

use crate::picture::{gap, Gap, Measure, Picture, State, TOLERANCE};

/// Strength lost each day with no report; a person forgets ten a day, the town three.
pub const DECAY: u8 = 3;
/// Below this the town no longer holds the belief.
pub const GONE: u8 = 10;
/// A belief this strong and this far from the truth counts as held falsely.
pub const FIRM: u8 = 30;
/// The memory keeps this many entries, the oldest dropped first.
pub const MEMORY_MAX: usize = 16;
/// A held value at or below this is remembered as a want, at or above `PLENTY` as plenty.
pub const WANT: u8 = 35;
pub const PLENTY: u8 = 70;

/// What the town holds of one measure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Held {
    pub value: u8,
    pub strength: u8,
    pub since: u32,
}

/// What the town remembers happening to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Want,
    Plenty,
}

/// One entry of the town's memory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Memory {
    pub measure: Measure,
    pub kind: Kind,
    pub day: u32,
    pub value: u8,
}

/// The town's own account: beliefs and memory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collective {
    held: [Option<Held>; 5],
    memory: Vec<Memory>,
}

impl Collective {
    pub fn new() -> Collective {
        Collective::default()
    }

    pub fn held(&self, m: Measure) -> Option<Held> {
        self.held[m as usize]
    }

    /// The held values alone, as a `State`.
    pub fn state(&self) -> State {
        let mut s = State::default();
        for m in Measure::ALL {
            s.values[m as usize] = self.held(m).map(|h| h.value);
        }
        s
    }

    /// The town's memory, oldest first.
    pub fn memory(&self) -> &[Memory] {
        &self.memory
    }

    /// The latest thing the town remembers of a measure.
    pub fn recall(&self, m: Measure) -> Option<Memory> {
        self.memory.iter().rev().find(|e| e.measure == m).copied()
    }

    /// One day's turn. `heard` is what reached the town's people (their shared picture): a report
    /// pulls the held value toward it by its confidence, halved, and lifts the strength to it; no
    /// report lets the strength fall by `DECAY` and the value stay. Entering a want or plenty is
    /// written into the memory once per spell.
    pub fn day(&mut self, today: u32, heard: &Picture) {
        let believed = heard.believed(today);
        for m in Measure::ALL {
            let slot = &mut self.held[m as usize];
            match (believed.get(m), *slot) {
                (Some(b), Some(h)) => {
                    let pull = i32::from(b.confidence) / 2;
                    let value = i32::from(h.value) + (i32::from(b.value) - i32::from(h.value)) * pull / 100;
                    *slot = Some(Held { value: value as u8, strength: h.strength.max(b.confidence), since: h.since });
                }
                (Some(b), None) => *slot = Some(Held { value: b.value, strength: b.confidence, since: today }),
                (None, Some(h)) => {
                    let strength = h.strength.saturating_sub(DECAY);
                    *slot = if strength < GONE { None } else { Some(Held { strength, ..h }) };
                }
                (None, None) => {}
            }
        }
        for m in Measure::ALL {
            let Some(h) = self.held[m as usize] else { continue };
            let kind = if h.value <= WANT { Kind::Want } else if h.value >= PLENTY { Kind::Plenty } else { continue };
            if self.memory.iter().rev().find(|e| e.measure == m).is_some_and(|e| e.kind == kind) {
                continue;
            }
            self.memory.push(Memory { measure: m, kind, day: today, value: h.value });
            if self.memory.len() > MEMORY_MAX {
                self.memory.remove(0);
            }
        }
    }

    /// The measures the town firmly holds wrongly: strength at `FIRM` or more, and further from
    /// the truth than `TOLERANCE`. With the gap (held minus true).
    pub fn falsehoods(&self, truth: &State) -> Vec<(Measure, i16)> {
        Measure::ALL
            .iter()
            .filter_map(|&m| match (self.held(m), gap(truth.get(m), self.held(m).map(|h| h.value))) {
                (Some(h), Gap::Off(d)) if h.strength >= FIRM && d.abs() > TOLERANCE => Some((m, d)),
                _ => None,
            })
            .collect()
    }

    /// One chronicle line.
    pub fn line(&self, day: u32, truth: &State) -> String {
        let mut held = String::new();
        for m in Measure::ALL {
            match self.held(m) {
                Some(h) => held += &format!(" {}:{}(s{})", m.word(), h.value, h.strength),
                None => held += &format!(" {}:-", m.word()),
            }
        }
        let mut wrong = String::new();
        for (m, d) in self.falsehoods(truth) {
            wrong += &format!(" {}:{:+}", m.word(), d);
        }
        format!("TOWN day:{day} holds{held} | false{} | remembers:{}", if wrong.is_empty() { " none".to_string() } else { wrong }, self.memory.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::Report;
    use world::Evidence;

    fn told(m: Measure, v: u8, day: u32) -> Report {
        Report { measure: m, value: v, evidence: Evidence::Told, day }
    }

    #[test]
    fn the_town_can_hold_something_false_and_keeps_it_after_the_reports_fade() {
        let mut truth = State::default();
        truth.set(Measure::Food, 10);
        let mut heard = Picture::new();
        heard.take(told(Measure::Food, 100, 0));
        let mut c = Collective::new();
        c.day(0, &heard);
        assert_eq!(c.held(Measure::Food).map(|h| h.value), Some(100));
        assert_eq!(c.falsehoods(&truth), vec![(Measure::Food, 90)]);
        // The individual report is forgotten after six days; the town still holds it.
        for d in 1..=8 {
            c.day(d, &heard);
        }
        assert!(heard.believed(8).get(Measure::Food).is_none());
        assert!(c.held(Measure::Food).is_some_and(|h| h.strength >= FIRM && h.value >= 90), "{:?}", c.held(Measure::Food));
        assert_eq!(c.falsehoods(&truth).len(), 1);
        assert_eq!(c.recall(Measure::Food).map(|e| e.kind), Some(Kind::Plenty));
        // Fresh word of the shortage corrects it, slowly; with time it is let go.
        let mut heard2 = Picture::new();
        heard2.take(told(Measure::Food, 10, 9));
        c.day(9, &heard2);
        assert!(c.held(Measure::Food).unwrap().value < 100);
        for d in 10..60 {
            c.day(d, &Picture::new());
        }
        assert_eq!(c.held(Measure::Food), None);
    }

    #[test]
    fn a_want_is_remembered_once_and_the_memory_is_bounded() {
        let mut c = Collective::new();
        let mut p = Picture::new();
        p.take(told(Measure::Food, 20, 0));
        p.take(told(Measure::Safety, 90, 0));
        c.day(0, &p);
        c.day(1, &p);
        assert_eq!(c.memory().len(), 2);
        assert_eq!(c.recall(Measure::Food).map(|e| (e.kind, e.day)), Some((Kind::Want, 0)));
        assert_eq!(c.recall(Measure::Trust), None);
        let mut c = Collective::new();
        for d in 0..60u32 {
            let mut p = Picture::new();
            p.take(told(Measure::Food, if d % 2 == 0 { 10 } else { 100 }, d));
            for _ in 0..3 {
                c.day(d, &p);
            }
            assert!(c.memory().len() <= MEMORY_MAX);
        }
    }

    #[test]
    fn nothing_heard_nothing_held_and_the_line_reads() {
        let mut c = Collective::new();
        c.day(3, &Picture::new());
        assert_eq!(c.state(), State::default());
        let mut truth = State::default();
        truth.set(Measure::Food, 5);
        let mut p = Picture::new();
        p.take(told(Measure::Food, 95, 3));
        c.day(3, &p);
        let l = c.line(3, &truth);
        assert!(l.starts_with("TOWN day:3 holds food:95(s65)") && l.contains("| false food:+90 |"), "{l}");
    }
}
