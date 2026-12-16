//! A council in place of one leader (packet 8S1, experiment E-03). Several members, each with a
//! `Character`, hold one picture between them (what reaches the council reaches all). A need is
//! acted on only when a majority of the members would act: each member votes by their own
//! `alarm_below` against the believed value, so the council's threshold is the median member's.
//! The council acts through one `Leader` (the chair) whose character is the median of the members'
//! on every field; `ballot` shows the votes behind it. Integers, deterministic, off unless a caller
//! makes a council.

use crate::leader::{Character, Leader};
use crate::picture::{Measure, Report};
use kernel::PersonId;

#[derive(Clone, Debug)]
pub struct Council {
    pub members: Vec<(PersonId, Character)>,
    /// The council's one hand: a leader with the median character, the first member's name.
    pub chair: Leader,
}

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
        Some(Council { chair: Leader::new(first, ch), members })
    }

    pub fn hear(&mut self, r: Report) {
        self.chair.hear(r);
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
    fn nothing_reported_no_votes() {
        let c = council(&[30, 40, 50]);
        assert_eq!(c.ballot(0, Measure::Food), (0, 0));
        assert_eq!(c.dissent(0), 0);
    }
}
