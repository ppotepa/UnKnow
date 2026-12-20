//! The positive causal effect of one told line in the shipping profile (card F006), as pure classification over typed pairs.
//!
//! The admission test of the shipping profile only rejects a lost telling. It lets a masked pair and an eligible pair with no
//! different decision through, so it proves nothing of the effect. This module holds the rule of the separate effect test:
//! the seeds are declared here before any arm runs, a pair is classified from its two controls by the one oracle (`pair`), and a
//! seed that is masked or lost is reported and never forced to differ. Success needs at least one pair that was eligible against
//! both controls and differed in its decision against both; zero such pairs fails with every reason listed.

use super::oracle::{Loss, Pair};
use super::trial::Obs;

/// The seeds declared before any arm is run: 1 and 2, then 3 to [`LAST_SEED`].
pub(super) const FIRST_SEEDS: [u64; 2] = [1, 2];
pub(super) const LAST_SEED: u64 = 20;

pub(super) fn seeds() -> Vec<u64> {
    FIRST_SEEDS.iter().copied().chain(3..=LAST_SEED).collect()
}

/// How one seed counts after its telling arm is set against both controls (silence and the line that says there is bread).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Class {
    /// Eligible against both controls, and the decision differed against both: the telling alone made the task.
    Positive,
    /// Eligible against both controls, but the decision did not differ against at least one: an eligible miss.
    Miss,
    /// A measured or recovered cause selected the report in some arm: counted, never read as the effect.
    Masked,
    /// The telling did not become a held claim at the clerk.
    Lost(Loss),
}

/// Classifies a seed from the two pairs; a lost telling comes first, then a masked pair, then the effect.
pub(super) fn classify(vs_silence: Pair, vs_bread: Pair) -> Class {
    for p in [vs_silence, vs_bread] {
        if let Pair::Lost(loss) = p {
            return Class::Lost(loss);
        }
    }
    if vs_silence == Pair::Masked || vs_bread == Pair::Masked {
        return Class::Masked;
    }
    match (vs_silence, vs_bread) {
        (Pair::Eligible { differs: true }, Pair::Eligible { differs: true }) => Class::Positive,
        _ => Class::Miss,
    }
}

/// The seeds that showed the effect, or the reason there is none: how many seeds were eligible, and every miss, masked and lost
/// seed by name. Zero eligible pairs is never a success.
pub(super) fn verdict(classes: &[(u64, Class)]) -> Result<Vec<u64>, String> {
    let of = |want: fn(&Class) -> bool| classes.iter().filter(|(_, c)| want(c)).map(|(s, c)| (*s, *c)).collect::<Vec<_>>();
    let positive: Vec<u64> = of(|c| *c == Class::Positive).into_iter().map(|(s, _)| s).collect();
    if !positive.is_empty() {
        return Ok(positive);
    }
    let (miss, masked, lost) = (of(|c| *c == Class::Miss), of(|c| *c == Class::Masked), of(|c| matches!(c, Class::Lost(_))));
    Err(format!(
        "no matched eligible pair differed against both controls over {} seeds ({} eligible); eligible misses {miss:?}; masked {masked:?}; lost {lost:?}",
        classes.len(),
        miss.len()
    ))
}

/// At most this many seeds in this many may be lost: a run where most tellings never became a held claim proves nothing,
/// even when one seed happened to show the effect.
pub(super) const LOST_AT_MOST: (usize, usize) = (1, 2);

/// Fails, naming every lost seed, when more than [`LOST_AT_MOST`] of the seeds were lost.
pub(super) fn lost_bounded(classes: &[(u64, Class)]) -> Result<(), String> {
    let lost: Vec<(u64, Class)> = classes.iter().filter(|(_, c)| matches!(c, Class::Lost(_))).copied().collect();
    if lost.len() * LOST_AT_MOST.1 > classes.len() * LOST_AT_MOST.0 {
        return Err(format!("{} of {} seeds lost the telling (at most {} in {} allowed): {lost:?}", lost.len(), classes.len(), LOST_AT_MOST.0, LOST_AT_MOST.1));
    }
    Ok(())
}

/// What the arms of one seed must share before the line is said: the same clock, people, clerk, visitor and switches.
#[derive(Debug, PartialEq)]
pub(super) struct Frozen<'a> {
    tick: u64,
    day: u32,
    people: u32,
    clerk: u32,
    visitor: u32,
    memory: bool,
    organic: &'a town::features::Organic,
    speech: &'a town::organic::SpeechMode,
}

pub(super) fn frozen(o: &Obs) -> Frozen<'_> {
    Frozen { tick: o.tick, day: o.morning.day, people: o.people, clerk: o.clerk.0, visitor: o.visitor.0, memory: o.memory, organic: &o.organic, speech: &o.speech }
}

/// The arms that differ only in the line also share the whole state before it, and the speaker's place.
pub(super) fn same_start(a: &Obs, b: &Obs) -> Result<(), String> {
    let key = |o: &Obs| (o.hash_before, o.recipient, o.distance, o.same_place, o.leader);
    if frozen(a) != frozen(b) || key(a) != key(b) {
        return Err(format!("seed {}: {} and {} did not start alike: {:?} {:?} / {:?} {:?}", a.spec.seed, a.spec.arm(), b.spec.arm(), frozen(a), key(a), frozen(b), key(b)));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIT: Pair = Pair::Eligible { differs: true };
    const NO_EFFECT: Pair = Pair::Eligible { differs: false };

    #[test]
    fn the_seeds_are_one_and_two_then_three_to_twenty_once_each() {
        let all = seeds();
        assert_eq!(all.len(), 20);
        assert_eq!(all[..3], [1, 2, 3]);
        assert_eq!(all.last(), Some(&20));
        assert!(all.windows(2).all(|w| w[0] + 1 == w[1]), "{all:?}");
    }

    #[test]
    fn only_a_pair_that_differs_against_both_controls_is_positive() {
        assert_eq!(classify(HIT, HIT), Class::Positive);
        assert_eq!(classify(HIT, NO_EFFECT), Class::Miss);
        assert_eq!(classify(NO_EFFECT, HIT), Class::Miss);
        assert_eq!(classify(NO_EFFECT, NO_EFFECT), Class::Miss);
    }

    #[test]
    fn a_masked_or_lost_pair_is_never_read_as_the_effect() {
        assert_eq!(classify(HIT, Pair::Masked), Class::Masked);
        assert_eq!(classify(Pair::Masked, HIT), Class::Masked);
        assert_eq!(classify(Pair::Lost(Loss::Route), Pair::Masked), Class::Lost(Loss::Route));
        assert_eq!(classify(HIT, Pair::Lost(Loss::Admission)), Class::Lost(Loss::Admission));
    }

    #[test]
    fn one_positive_seed_among_misses_masked_and_lost_is_enough() {
        let classes = [(1, Class::Masked), (2, Class::Miss), (3, Class::Lost(Loss::Route)), (4, Class::Positive)];
        assert_eq!(verdict(&classes), Ok(vec![4]));
    }

    #[test]
    fn a_run_where_most_seeds_are_lost_fails_even_with_one_positive() {
        let lost = Class::Lost(Loss::Route);
        let mostly_lost = [(1, Class::Positive), (2, lost), (3, lost), (4, lost)];
        assert_eq!(verdict(&mostly_lost), Ok(vec![1]));
        let why = lost_bounded(&mostly_lost).expect_err("three of four lost");
        assert!(why.contains("3 of 4"), "{why}");
        assert_eq!(lost_bounded(&[(1, Class::Positive), (2, lost), (3, Class::Miss), (4, Class::Masked)]), Ok(()));
        assert_eq!(lost_bounded(&[(1, Class::Positive), (2, lost)]), Ok(()), "exactly half is allowed");
    }

    #[test]
    fn zero_eligible_pairs_fail_and_list_every_reason() {
        let classes = [(1, Class::Masked), (2, Class::Lost(Loss::Refused("concept"))), (3, Class::Miss)];
        let why = verdict(&classes).expect_err("no positive pair is a failure");
        assert!(why.contains("Masked") && why.contains("Refused(\"concept\")") && why.contains("(3, Miss)"), "{why}");
        let none = verdict(&[]).expect_err("an empty run is a failure too");
        assert!(none.contains("over 0 seeds (0 eligible)"), "{none}");
    }
}
