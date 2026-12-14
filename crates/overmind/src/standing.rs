//! Standing follows the current web of one-sided trust. A person
//! stands high when many people trust them, each weighed by how high they
//! stand themselves. Whole numbers, a fixed number of rounds.

use crate::society::Society;
use kernel::{PersonId, Unit};
use world::Tension;

/// Rounds in the original dense reference calculation.
#[cfg(any(test, feature = "reference-standing"))]
const ROUNDS: usize = 6;

/// The trades nearest to the office, in order; the first one present holds it.
const OFFICE: [&str; 5] = ["warden", "acolyte", "keeper", "host", "stallkeeper"];

impl Society {
    /// Everybody's standing, 0 to 100, indexed by person. The most trusted stand at 100;
    /// 50 for all when nobody trusts anybody.
    fn weigh_all(&self) -> std::borrow::Cow<'_, [u8]> {
        #[cfg(feature = "reference-standing")]
        { std::borrow::Cow::Owned(self.weigh_all_dense()) }
        #[cfg(not(feature = "reference-standing"))]
        { self.minds.standing_scores(self.people.len()) }
    }

    #[cfg(any(test, feature = "reference-standing"))]
    fn weigh_all_dense(&self) -> Vec<u8> {
        let n = self.people.len();
        let mut s = vec![100i64; n];
        let ids = (0..n as u32).map(PersonId);
        let trust: Vec<i64> = ids
            .clone()
            .flat_map(|i| ids.clone().map(move |j| (i, j)))
            .map(|(i, j)| {
                let r = self.minds.relation(i, j);
                match (r.familiarity, r.trust as i64) {
                    (0, _) => 0,
                    (_, t) if t < 0 => t / 2,
                    (_, t) => t,
                }
            })
            .collect();
        for _ in 0..ROUNDS {
            let next: Vec<i64> = (0..n).map(|j| (0..n).map(|i| (10 + s[i] * 9 / 10) * trust[i * n + j] / 100).sum::<i64>().max(0)).collect();
            let top = next.iter().copied().max().unwrap_or(0);
            if top == 0 {
                return vec![50; n];
            }
            s = next.iter().map(|v| v * 100 / top).collect();
        }
        s.iter().map(|&v| v as u8).collect()
    }

    /// How high a person stands in the town, 0 to 100. (`standing` is taken by the
    /// two-person view.)
    pub fn standing_of(&self, who: PersonId) -> u8 {
        self.weigh_all().get(who.index()).copied().unwrap_or(0)
    }

    /// Everyone, the highest standing first; ties by id.
    pub fn ranked(&self) -> Vec<PersonId> {
        let s = self.weigh_all();
        let mut ids: Vec<PersonId> = (0..s.len() as u32).map(PersonId).collect();
        ids.sort_by(|a, b| s[b.index()].cmp(&s[a.index()]).then(a.cmp(b)));
        ids
    }

    /// The one who holds the office and writes the board: the warden, or the nearest
    /// trade to it, the lowest id of that trade. `None` when nobody has a trade.
    pub fn office(&self) -> Option<PersonId> {
        let held = |t: &str| self.trades.iter().position(|x| x == t);
        let i = OFFICE.iter().find_map(|t| held(t)).or_else(|| self.trades.iter().position(|t| !t.is_empty()))?;
        Some(PersonId(i as u32))
    }

    /// The town's mood from everybody's tension, each person weighing in by standing:
    /// 1 to 11 parts, so that the tension of the high is felt more.
    pub fn mood(&self, tension: &[Tension]) -> Tension {
        let s = self.weigh_all();
        let (mut sum, mut w) = ([0u64; 3], 0u64);
        for (t, st) in tension.iter().zip(s.iter()) {
            let k = 10 + *st as u64;
            for (a, v) in sum.iter_mut().zip([t.anxiety, t.irritability, t.suspicion]) {
                *a += v.0 as u64 * k;
            }
            w += k;
        }
        let u = |i: usize| Unit(sum[i].checked_div(w).unwrap_or(0) as u16);
        Tension { anxiety: u(0), irritability: u(1), suspicion: u(2) }
    }

    /// `voucher` speaks for `stranger` to `listener`: the listener's trust in the
    /// stranger rises with the voucher's standing and the listener's trust in the voucher.
    pub fn vouch(&mut self, voucher: PersonId, listener: PersonId, stranger: PersonId) {
        let by = vouch_gain(self.standing_of(voucher), self.minds.relation(listener, voucher).trust);
        self.minds.adjust(listener, stranger, 0, 2, by as i16);
    }
}

/// How far a vouch moves trust: 2 to 12 for the voucher's standing, in half to full
/// measure by the listener's trust in them.
pub(crate) fn vouch_gain(rank: u8, trust_in_voucher: i8) -> i8 {
    ((2 + rank as i32 / 10) * (50 + trust_in_voucher.max(0) as i32) / 100).clamp(1, 20) as i8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::society::Persona;
    use kernel::GameTime;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: Unit::HALF, discipline: Unit::HALF, sociability: Unit::HALF, warmth: Unit::HALF, neuroticism: Unit::HALF } }
    }

    fn equivalent(soc: &Society) {
        let expected = soc.weigh_all_dense();
        assert_eq!(soc.minds.standing_scores(soc.people.len()), expected);
        assert_eq!(soc.weigh_all(), expected);
        for (i, &rank) in expected.iter().enumerate() {
            assert_eq!(soc.standing_of(PersonId(i as u32)), rank);
        }
        assert_eq!(soc.standing_of(PersonId(u32::MAX)), 0);
        let mut ranked: Vec<_> = (0..expected.len() as u32).map(PersonId).collect();
        ranked.sort_by(|a, b| expected[b.index()].cmp(&expected[a.index()]).then(a.cmp(b)));
        assert_eq!(soc.ranked(), ranked);
    }

    #[test]
    fn sparse_matches_dense_for_empty_and_unconnected_people_and_ties() {
        for n in [0, 1, 2, 17] {
            let soc = Society::new(vec![persona(); n]);
            equivalent(&soc);
            assert_eq!(soc.minds.standing_scores(n), vec![50; n]);
        }
    }

    #[test]
    fn asymmetric_signed_graphs_and_changed_trust_remain_exact() {
        let mut soc = Society::new(vec![persona(); 7]);
        for (from, to, familiar, trust) in [
            (0, 1, 20, 99), (1, 2, 50, -3), (2, 1, 50, 37),
            (3, 1, 40, -99), (1, 3, 10, 52), (4, 3, 0, 100),
            (4, 0, 100, -1), (6, 6, 1, 47), (5, 2, 100, 0),
        ] { soc.minds.adjust(PersonId(from), PersonId(to), familiar, 0, trust); }
        equivalent(&soc);
        // A trust change must invalidate any previously computed scores.
        for trust in [-100, 37, 100, -55, 0] {
            soc.minds.adjust(PersonId(0), PersonId(1), 0, 0, trust);
            equivalent(&soc);
        }
        // The dense matrix only sees IDs below people.len(), regardless of
        // the number of people used to construct Minds.
        soc.minds.adjust(PersonId(99), PersonId(0), 100, 0, 100);
        soc.minds.adjust(PersonId(0), PersonId(u32::MAX), 100, 0, 100);
        equivalent(&soc);
        soc.people.truncate(3);
        equivalent(&soc);
    }

    #[test]
    fn negative_contributions_are_clamped_only_after_the_complete_sum() {
        let mut soc = Society::new(vec![persona(); 4]);
        soc.minds.adjust(PersonId(0), PersonId(2), 100, 0, -100);
        soc.minds.adjust(PersonId(1), PersonId(2), 100, 0, 30);
        soc.minds.adjust(PersonId(1), PersonId(3), 100, 0, 50);
        equivalent(&soc);
        assert_eq!(soc.minds.standing_scores(4).as_ref(), [0, 0, 0, 100]);
        soc.minds.adjust(PersonId(1), PersonId(2), 0, 0, -100);
        soc.minds.adjust(PersonId(1), PersonId(3), 0, 0, -100);
        equivalent(&soc);
        assert_eq!(soc.minds.standing_scores(4).as_ref(), [50; 4]);
    }

    #[test]
    fn generated_relationships_and_all_ranks_match_the_reference() {
        for (seed, people) in [(1, 8), (2, 16), (17, 30), (99, 60)] {
            let world = genesis::generate(&Params { seed, size: 96, people, ..Params::default() });
            let mut soc = Society::from_world(&world, persona(), GameTime(60 * GameTime::DAY));
            equivalent(&soc);
            for from in 0..soc.people.len() as u32 {
                let to = (from * 7 + 3) % soc.people.len() as u32;
                let trust = ((from * 37 + seed as u32) % 201) as i16 - 100;
                soc.minds.adjust(PersonId(from), PersonId(to), 33, 0, trust);
            }
            equivalent(&soc);
        }
    }
}
