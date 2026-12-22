//! The town's state, true and believed (packet 6S3).
//!
//! The true state is computed from the world by the `town` crate and held here as plain numbers;
//! the believed state is what one observer (later the leader) holds, built only from the reports
//! that reached them: what they saw, were told or read on the board, each with a source, a day and
//! a confidence that fades with age. A measure nobody reported is absent from the believed state,
//! so a hidden shortage is absent from the leader's picture. All integers, 0 to 100.

use world::Evidence;

/// What is measured of the town.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum Measure {
    /// Days of food against need, and how few go hungry.
    Food,
    /// Coins' spread, trade volume, prices against their usual.
    Economy,
    /// Mean trust among residents.
    Trust,
    /// Mean anxiety, inverted.
    Safety,
    /// Health and mood.
    Wellbeing,
}

impl Measure {
    pub const ALL: [Measure; 5] = [Measure::Food, Measure::Economy, Measure::Trust, Measure::Safety, Measure::Wellbeing];

    pub fn word(self) -> &'static str {
        ["food", "economy", "trust", "safety", "wellbeing"][self as usize]
    }
}

/// A state of the town: each measure 0 to 100, or absent when it cannot be told.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct State {
    pub values: [Option<u8>; 5],
}

impl State {
    pub fn get(&self, m: Measure) -> Option<u8> {
        self.values[m as usize]
    }

    pub fn set(&mut self, m: Measure, v: u8) {
        self.values[m as usize] = Some(v.min(100));
    }

    /// The quality of information: the share (0 to 100) of the five measures that `believed`
    /// holds within `TOLERANCE` of this true state. A measure the observer lacks does not match.
    pub fn information(&self, believed: &State) -> u8 {
        let hit = Measure::ALL.iter().filter(|&&m| matches!(gap(self.get(m), believed.get(m)), Gap::Off(d) if d.abs() <= TOLERANCE)).count();
        (hit * 100 / Measure::ALL.len()) as u8
    }
}

/// How far a belief may be from the truth and still count as matching.
pub const TOLERANCE: i16 = 15;

/// How the believed value of one measure stands against the true one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gap {
    /// Believed minus true: positive when the observer thinks it better than it is.
    Off(i16),
    /// The truth is there and the observer has nothing of it.
    Blind,
    /// There is no true value to compare.
    Unknown,
}

/// The gap of one measure.
pub fn gap(truth: Option<u8>, believed: Option<u8>) -> Gap {
    match (truth, believed) {
        (Some(t), Some(b)) => Gap::Off(b as i16 - t as i16),
        (Some(_), None) => Gap::Blind,
        (None, _) => Gap::Unknown,
    }
}

/// One report that reached the observer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Report {
    pub measure: Measure,
    pub value: u8,
    pub evidence: Evidence,
    pub day: u32,
}

/// Confidence (percent) a report has on the day it arrives, by how it came.
pub fn base_confidence(e: Evidence) -> u8 {
    match e {
        Evidence::Own => 95,
        Evidence::Witnessed => 85,
        Evidence::Told => 65,
        Evidence::Hearsay => 40,
        Evidence::Opinion => 25,
    }
}

/// Percent of confidence lost for each day of age.
pub const FADE_PER_DAY: u8 = 10;
/// Below this a report is forgotten.
pub const FORGOTTEN: u8 = 10;

impl Report {
    /// Confidence on `today`, percent; 0 when forgotten.
    pub fn confidence(&self, today: u32) -> u8 {
        let age = today.saturating_sub(self.day).min(100);
        let fade = (age * FADE_PER_DAY as u32).min(255) as u8;
        let c = base_confidence(self.evidence).saturating_sub(fade);
        if c < FORGOTTEN { 0 } else { c }
    }
}

/// What an observer holds of one measure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Belief {
    pub value: u8,
    pub confidence: u8,
    pub evidence: Evidence,
    pub age: u32,
}

/// The believed state: for each measure the most confident report not forgotten, or nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Believed {
    pub beliefs: [Option<Belief>; 5],
}

impl Believed {
    pub fn get(&self, m: Measure) -> Option<Belief> {
        self.beliefs[m as usize]
    }

    /// The values alone, as a `State`.
    pub fn state(&self) -> State {
        let mut s = State::default();
        for m in Measure::ALL {
            s.values[m as usize] = self.get(m).map(|b| b.value);
        }
        s
    }
}

/// Everything that reached one observer, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    reports: Vec<Report>,
}

impl Picture {
    pub fn new() -> Picture {
        Picture::default()
    }

    /// Takes in a report. A report of the same measure, source kind and day is replaced.
    pub fn take(&mut self, r: Report) {
        match self.reports.iter_mut().find(|o| o.measure == r.measure && o.evidence == r.evidence && o.day == r.day) {
            Some(o) => *o = Report { value: r.value.min(100), ..r },
            None => self.reports.push(Report { value: r.value.min(100), ..r }),
        }
    }

    /// True when the picture already holds a report of the same measure, source kind and day that is worse (a lower
    /// value): the day's report is the worst felt, so a milder one of the same day does not replace it.
    pub fn holds_worse(&self, r: &Report) -> bool {
        self.reports.iter().any(|o| o.measure == r.measure && o.evidence == r.evidence && o.day == r.day && o.value < r.value)
    }

    pub fn len(&self) -> usize {
        self.reports.len()
    }

    pub fn is_empty(&self) -> bool {
        self.reports.is_empty()
    }

    /// What the observer holds on `today`. The most confident report wins; of equal confidence the newer.
    pub fn believed(&self, today: u32) -> Believed {
        let mut out = Believed::default();
        for r in &self.reports {
            let c = r.confidence(today);
            if c == 0 {
                continue;
            }
            let slot = &mut out.beliefs[r.measure as usize];
            let better = slot.is_none_or(|b| (c, r.day) > (b.confidence, today.saturating_sub(b.age)));
            if better {
                *slot = Some(Belief { value: r.value, confidence: c, evidence: r.evidence, age: today.saturating_sub(r.day) });
            }
        }
        out
    }
}

/// One line of both states side by side, for the chronicle and the headless run.
pub fn line(day: u32, truth: &State, believed: &Believed) -> String {
    let cell = |v: Option<u8>| v.map_or("-".to_string(), |v| v.to_string());
    let mut t = String::new();
    let mut b = String::new();
    let mut g = String::new();
    for m in Measure::ALL {
        t += &format!(" {}:{}", m.word(), cell(truth.get(m)));
        match believed.get(m) {
            Some(x) => b += &format!(" {}:{}(c{})", m.word(), x.value, x.confidence),
            None => b += &format!(" {}:-", m.word()),
        }
        g += &match gap(truth.get(m), believed.get(m).map(|x| x.value)) {
            Gap::Off(d) => format!(" {}:{:+}", m.word(), d),
            Gap::Blind => format!(" {}:blind", m.word()),
            Gap::Unknown => format!(" {}:?", m.word()),
        };
    }
    format!("STATE day:{day} true{t} | believed{b} | gap{g} | info:{}", truth.information(&believed.state()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_report_stays_forgotten() {
        let r = Report { measure: Measure::Food, value: 80, evidence: Evidence::Own, day: 0 };
        for today in [10, 26, 30, 40, 100, 400] {
            assert_eq!(r.confidence(today), 0, "day {today}");
        }
    }

    fn rep(m: Measure, value: u8, evidence: Evidence, day: u32) -> Report {
        Report { measure: m, value, evidence, day }
    }

    fn truth() -> State {
        let mut s = State::default();
        s.set(Measure::Food, 10);
        s.set(Measure::Safety, 80);
        s
    }

    #[test]
    fn an_unreported_shortage_is_absent_and_a_report_brings_it() {
        let mut p = Picture::new();
        p.take(rep(Measure::Safety, 85, Evidence::Witnessed, 3));
        let b = p.believed(3);
        assert_eq!(b.get(Measure::Food), None, "nobody reported the shortage");
        assert_eq!(gap(truth().get(Measure::Food), None), Gap::Blind);
        assert_eq!(truth().information(&b.state()), 20, "only safety matches of five");
        p.take(rep(Measure::Food, 12, Evidence::Told, 3));
        let b = p.believed(3);
        assert_eq!(b.get(Measure::Food).map(|x| x.value), Some(12));
        assert_eq!(gap(truth().get(Measure::Food), Some(12)), Gap::Off(2));
        assert_eq!(truth().information(&b.state()), 40);
    }

    #[test]
    fn age_fades_confidence_until_forgotten() {
        let r = rep(Measure::Food, 50, Evidence::Told, 0);
        assert_eq!(r.confidence(0), 65);
        assert_eq!(r.confidence(2), 45);
        assert!(r.confidence(4) < r.confidence(2));
        assert_eq!(r.confidence(6), 0);
        let mut p = Picture::new();
        p.take(r);
        assert!(p.believed(5).get(Measure::Food).is_some());
        assert!(p.believed(6).get(Measure::Food).is_none());
    }

    #[test]
    fn a_surer_source_beats_an_older_hearsay_and_a_wrong_belief_has_a_gap() {
        let mut p = Picture::new();
        p.take(rep(Measure::Food, 90, Evidence::Hearsay, 4));
        p.take(rep(Measure::Food, 20, Evidence::Witnessed, 4));
        assert_eq!(p.believed(4).get(Measure::Food).map(|x| x.value), Some(20));
        let mut q = Picture::new();
        q.take(rep(Measure::Food, 90, Evidence::Told, 4));
        assert_eq!(gap(truth().get(Measure::Food), q.believed(4).get(Measure::Food).map(|x| x.value)), Gap::Off(80));
        assert_eq!(gap(None, Some(3)), Gap::Unknown);
    }

    #[test]
    fn the_line_shows_both_states() {
        let mut p = Picture::new();
        p.take(rep(Measure::Safety, 85, Evidence::Witnessed, 3));
        let l = line(3, &truth(), &p.believed(3));
        assert!(l.starts_with("STATE day:3 true food:10"), "{l}");
        assert!(l.contains("believed food:- economy:-") && l.contains("safety:85(c85)"), "{l}");
        assert!(l.contains("gap food:blind") && l.contains("safety:+5"), "{l}");
    }
}
