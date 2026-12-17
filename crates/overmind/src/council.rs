//! A council in place of one leader (packet 8S1, experiment E-03). Several members, each with a
//! `Character`, hold one picture between them (what reaches the council reaches all). A need is
//! acted on only when a majority of the members would act: each member votes by their own
//! `alarm_below` against the believed value, so the council's threshold is the median member's.
//! The council acts through one `Leader` (the chair) whose character is the median of the members'
//! on every field; `ballot` shows the votes behind it. Integers, deterministic, off unless a caller
//! makes a council.

use crate::leader::{Character, Decree, Leader, RuleKind};
use crate::picture::{Measure, Picture, Report};
use kernel::PersonId;

#[derive(Clone, Debug)]
pub struct Council {
    pub members: Vec<(PersonId, Character)>,
    /// The council's one hand: a leader with the median character, the first member's name.
    pub chair: Leader,
    /// What each member holds of the town, from the reports that reached them (`hear_some`).
    pictures: Vec<Picture>,
    /// Days between sittings (`sitting`).
    pub every: u32,
    /// The tax the council has voted, percent a day (0 to 10).
    pub tax: u8,
}

/// Days between sittings of a council made by `Council::new`.
pub const SITTING_EVERY: u32 = 3;

fn median<T: Copy + Ord>(mut v: Vec<T>) -> T {
    v.sort();
    v[v.len() / 2]
}

/// The character a council of these members acts with: the median on each field (the lower
/// middle for an even number).
pub fn median_character(members: &[Character]) -> Character {
    let mid = |f: fn(&Character) -> u32| median(members.iter().map(f).collect());
    Character {
        alarm_below: mid(|c| u32::from(c.alarm_below)) as u8,
        relief_from: mid(|c| u32::from(c.relief_from)) as u8,
        days: mid(|c| c.days),
        coins_per_point: mid(|c| c.coins_per_point),
    }
}

impl Council {
    /// A council of at least one member; none gives `None`.
    pub fn new(members: Vec<(PersonId, Character)>) -> Option<Council> {
        let first = members.first()?.0;
        let ch = median_character(&members.iter().map(|m| m.1).collect::<Vec<_>>());
        let pictures = members.iter().map(|_| Picture::new()).collect();
        Some(Council { chair: Leader::new(first, ch), members, pictures, every: SITTING_EVERY, tax: 0 })
    }

    pub fn hear(&mut self, r: Report) {
        self.chair.hear(r);
    }

    /// Whether the member `i` hears a report: about two in three do, by the day, the measure and the
    /// member (and one member besides, chosen by the day and the measure, always does).
    pub fn reaches(&self, i: usize, r: &Report) -> bool {
        let k = (r.day as usize + r.measure as usize + i) % 3;
        k != 0 || i == (r.day as usize + r.measure as usize) % self.members.len().max(1)
    }

    /// A report reaches the members who hear it, each into their own picture; the chair's is
    /// unchanged. Members hear different things, so they differ on what the town needs.
    pub fn hear_some(&mut self, r: Report) {
        for i in 0..self.members.len() {
            if self.reaches(i, &r) {
                self.pictures[i].take(r);
            }
        }
    }

    /// Whether the council sits today: every `every` days, from day 0.
    pub fn sitting(&self, day: u32) -> bool {
        self.every > 0 && day % self.every == 0
    }

    /// What member `i` believes of a measure today, from their own picture.
    fn believes(&self, i: usize, day: u32, m: Measure) -> Option<u8> {
        self.pictures[i].believed(day).get(m).map(|b| b.value)
    }

    /// Votes (for, against) on a decree today, each member by their own picture and character.
    /// A decree to hire, order or lend a power is the chair's business and carries unopposed; the
    /// others each have a question put to the members: the tax goes up when the member believes
    /// food or the economy low (below their `alarm_below`) and down when both are fine (from their
    /// `relief_from`); a store, a warning and a rule when the member believes a need low.
    pub fn vote(&self, day: u32, d: Decree) -> (usize, usize) {
        let n = self.members.len();
        let low = |i: usize, m: Measure| self.believes(i, day, m).is_some_and(|v| v < self.members[i].1.alarm_below);
        let fine = |i: usize, m: Measure| self.believes(i, day, m).is_none_or(|v| v >= self.members[i].1.relief_from);
        let yes = (0..n)
            .filter(|&i| match d {
                Decree::Tax(to) if to > self.tax => low(i, Measure::Food) || low(i, Measure::Economy),
                Decree::Tax(_) => fine(i, Measure::Food) && fine(i, Measure::Economy),
                Decree::Store(_) => Measure::ALL.iter().any(|&m| low(i, m)),
                Decree::Warn(m) => self.believes(i, day, m).is_some_and(|v| v < self.members[i].1.alarm_below / 2),
                Decree::Rule(RuleKind::NoNightWandering) => low(i, Measure::Safety),
                Decree::Rule(RuleKind::NoBrawling) => low(i, Measure::Trust),
                Decree::Hire { .. } | Decree::Order { .. } | Decree::Delegate { .. } => true,
            })
            .count();
        (yes, n - yes)
    }

    /// A decree carries on a majority of the members, not the median's word: more for than against.
    pub fn passes(&self, day: u32, d: Decree) -> bool {
        let (y, n) = self.vote(day, d);
        y > n
    }

    /// The tax after a sitting: up by 2 (to 10) when a majority wants it up, else down by 1 when a
    /// majority finds food and the economy fine, else as it was. Sets and returns `tax`.
    pub fn vote_tax(&mut self, day: u32) -> u8 {
        let up = (self.tax + 2).min(10);
        if up > self.tax && self.passes(day, Decree::Tax(up)) {
            self.tax = up;
        } else if self.tax > 0 && self.passes(day, Decree::Tax(self.tax - 1)) {
            self.tax -= 1;
        }
        self.tax
    }

    /// Votes (for, against) on acting on a measure today, from what the council believes.
    /// A measure nobody reported gives no votes.
    pub fn ballot(&self, day: u32, m: Measure) -> (usize, usize) {
        match self.chair.picture().believed(day).get(m) {
            None => (0, 0),
            Some(b) => {
                let yes = self.members.iter().filter(|x| b.value < x.1.alarm_below).count();
                (yes, self.members.len() - yes)
            }
        }
    }

    /// The need carries: more members for than against.
    pub fn carried(&self, day: u32, m: Measure) -> bool {
        let (y, n) = self.ballot(day, m);
        y > n
    }

    /// The members who would have acted alone on this measure but were outvoted, and those who
    /// would not have but went along: how divided the council is today.
    pub fn dissent(&self, day: u32) -> usize {
        Measure::ALL
            .iter()
            .map(|&m| {
                let (y, n) = self.ballot(day, m);
                if y > n { n } else { y }
            })
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Evidence;

    fn ch(alarm: u8) -> Character {
        Character { alarm_below: alarm, ..Character::default() }
    }

    fn council(alarms: &[u8]) -> Council {
        Council::new(alarms.iter().enumerate().map(|(i, &a)| (PersonId(i as u32), ch(a))).collect()).unwrap()
    }

    fn rep(m: Measure, v: u8, day: u32) -> Report {
        Report { measure: m, value: v, evidence: Evidence::Told, day }
    }

    #[test]
    fn no_members_no_council() {
        assert!(Council::new(Vec::new()).is_none());
    }

    #[test]
    fn a_council_of_one_is_that_leader() {
        let c = council(&[37]);
        assert_eq!(c.chair.character, ch(37));
    }

    #[test]
    fn the_chair_has_the_median_character() {
        let c = council(&[30, 50, 36, 44, 32]);
        assert_eq!(c.chair.character.alarm_below, 36);
    }

    #[test]
    fn a_need_carries_only_on_a_majority() {
        let mut c = council(&[30, 34, 38, 42, 46]);
        c.hear(rep(Measure::Food, 36, 0));
        assert_eq!(c.ballot(0, Measure::Food), (3, 2));
        assert!(c.carried(0, Measure::Food));
        assert_eq!(c.dissent(0), 2);
        let mut d = council(&[30, 34, 38, 42, 46]);
        d.hear(rep(Measure::Food, 33, 0));
        assert_eq!(d.ballot(0, Measure::Food), (4, 1));
        let mut e = council(&[30, 34, 38, 42, 46]);
        e.hear(rep(Measure::Food, 39, 0));
        assert_eq!(e.ballot(0, Measure::Food), (2, 3));
        assert!(!e.carried(0, Measure::Food));
    }

    #[test]
    fn the_vote_agrees_with_the_chairs_act() {
        for v in 20..60u8 {
            let mut c = council(&[30, 34, 38, 42, 46]);
            c.hear(rep(Measure::Safety, v, 0));
            let acted = !c.chair.act(0, 100).is_empty();
            assert_eq!(acted, c.carried(0, Measure::Safety), "value {v}");
        }
    }

    #[test]
    fn members_hear_different_reports_and_the_tax_follows_a_majority() {
        let mut c = council(&[30, 34, 38, 42, 46]);
        for day in 0..9 {
            c.hear_some(rep(Measure::Food, 10, day));
            c.hear_some(rep(Measure::Economy, 10, day));
        }
        assert!(c.sitting(3) && !c.sitting(4));
        // Some member missed a report that another heard, yet most believe food low: the tax rises.
        assert!((0..5).any(|i| (0..9).any(|d| !c.reaches(i, &rep(Measure::Food, 10, d)))));
        assert_eq!(c.vote_tax(9), 2);
        assert_eq!(c.vote(9, Decree::Hire { task: 1, who: PersonId(1), wage: 3 }), (5, 0));
    }

    #[test]
    fn nothing_reported_no_votes() {
        let c = council(&[30, 40, 50]);
        assert_eq!(c.ballot(0, Measure::Food), (0, 0));
        assert_eq!(c.dissent(0), 0);
    }
}
