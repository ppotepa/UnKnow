//! The reward of the town (packet 7S3): one number a day, in integers, from the town's true state
//! (`picture::State`, packet 6S3) and what its observer holds (`picture::Believed`).
//!
//! Terms, each 0 to 100: food, economic stability, safety, well-being and the quality of
//! information (the share of the town's measures that the observer holds within `TOLERANCE` of
//! the truth). A term the truth cannot tell (economy without the living world) is left out and
//! the weights of the rest are scaled to 100 again. The reward is computed beside the town and
//! read by no decision, so no hash moves. It is kept apart from a person's reward (7S2): nothing
//! here reads a person.

use crate::picture::{gap, Believed, Gap, Measure, State, TOLERANCE};

/// The terms of the town's reward, in the order of `TERMS` and `WEIGHTS`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Term {
    Food,
    Economy,
    Safety,
    Wellbeing,
    Information,
}

pub const TERMS: [Term; 5] = [Term::Food, Term::Economy, Term::Safety, Term::Wellbeing, Term::Information];

/// Weight of each term, out of 100 in all. Food first: a town without it does not last.
pub const WEIGHTS: [u32; 5] = [30, 20, 20, 15, 15];

impl Term {
    pub fn word(self) -> &'static str {
        ["food", "economy", "safety", "wellbeing", "info"][self as usize]
    }
}

/// The town's reward of one day: each term 0 to 100 (`None` when it cannot be told) and the total,
/// the weighted mean of the terms that can be told, 0 to 100.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Reward {
    pub day: u32,
    pub terms: [Option<u8>; 5],
    pub total: u8,
}

/// The quality of information: of the measures the truth has, the share (0 to 100, rounded down)
/// that `believed` holds within `TOLERANCE`. A measure the observer lacks does not match.
/// `None` when the truth has no measure at all.
pub fn information(truth: &State, believed: &Believed) -> Option<u8> {
    let held = believed.state();
    let (mut hit, mut known) = (0u32, 0u32);
    for m in Measure::ALL {
        if truth.get(m).is_none() {
            continue;
        }
        known += 1;
        if matches!(gap(truth.get(m), held.get(m)), Gap::Off(d) if d.abs() <= TOLERANCE) {
            hit += 1;
        }
    }
    (known > 0).then(|| (hit * 100 / known) as u8)
}

/// The town's reward on `day`, from its true state and what its observer holds.
pub fn reward(day: u32, truth: &State, believed: &Believed) -> Reward {
    let terms = [
        truth.get(Measure::Food),
        truth.get(Measure::Economy),
        truth.get(Measure::Safety),
        truth.get(Measure::Wellbeing),
        information(truth, believed),
    ];
    let (mut sum, mut weight) = (0u32, 0u32);
    for (i, t) in terms.iter().enumerate() {
        if let Some(v) = t {
            sum += WEIGHTS[i] * u32::from(*v);
            weight += WEIGHTS[i];
        }
    }
    let total = sum.checked_div(weight).unwrap_or(0) as u8;
    Reward { day, terms, total }
}

/// One chronicle line of the reward.
pub fn line(r: &Reward) -> String {
    let mut s = format!("REWARD day:{}", r.day);
    for (t, v) in TERMS.iter().zip(r.terms) {
        s += &format!(" {}:{}", t.word(), v.map_or("-".to_string(), |v| v.to_string()));
    }
    format!("{s} | total:{}", r.total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(v: u8) -> State {
        let mut s = State::default();
        for m in Measure::ALL {
            s.set(m, v);
        }
        s
    }

    /// A believed state that holds every measure of `truth` exactly.
    fn exact(truth: &State) -> Believed {
        let mut p = crate::picture::Picture::new();
        for m in Measure::ALL {
            if let Some(v) = truth.get(m) {
                p.take(crate::picture::Report { measure: m, value: v, evidence: world::Evidence::Own, day: 5 });
            }
        }
        p.believed(5)
    }

    #[test]
    fn the_weights_make_one_hundred() {
        assert_eq!(WEIGHTS.iter().sum::<u32>(), 100);
        assert_eq!(TERMS.len(), WEIGHTS.len());
    }

    #[test]
    fn a_full_town_with_a_true_picture_scores_a_hundred_and_an_empty_one_nought() {
        let full = all(100);
        assert_eq!(reward(10, &full, &exact(&full)).total, 100);
        let empty = all(0);
        let r = reward(10, &empty, &exact(&empty));
        assert_eq!(r.terms, [Some(0), Some(0), Some(0), Some(0), Some(100)]);
        assert_eq!(r.total, 15, "only the information term, which is true, is above nought");
    }

    #[test]
    fn a_term_nobody_can_tell_leaves_the_rest_to_carry_the_weight() {
        // Without the living world there is no economy: the other terms carry the whole weight.
        let mut truth = all(80);
        truth.values[Measure::Economy as usize] = None;
        truth.values[Measure::Trust as usize] = None;
        let r = reward(10, &truth, &exact(&truth));
        assert_eq!(r.terms[1], None);
        assert_eq!(r.terms[4], Some(100), "the three measures known all match");
        assert_eq!(r.total, 83, "(80 * 30 + 80 * 20 + 80 * 15 + 100 * 15) / 80: the weights of the rest scaled to 100");
    }

    #[test]
    fn a_food_shortage_costs_its_weight_and_nothing_else() {
        let mut truth = all(100);
        truth.set(Measure::Food, 0);
        let r = reward(10, &truth, &exact(&truth));
        assert_eq!(r.terms[0], Some(0));
        assert_eq!(r.total, 70, "the other 70 points of weight are all at 100");
    }

    #[test]
    fn a_hidden_shortage_lowers_the_town_reward_through_the_information() {
        // Food is 10 and nobody reported it; the one report that reached the observer is safety.
        let mut truth = all(100);
        truth.set(Measure::Food, 10);
        let mut p = crate::picture::Picture::new();
        p.take(crate::picture::Report { measure: Measure::Safety, value: 100, evidence: world::Evidence::Witnessed, day: 5 });
        let believed = p.believed(5);
        let r = reward(10, &truth, &believed);
        assert_eq!(r.terms[4], Some(20), "one of five measures held");
        // 10 * 30 + 100 * 20 + 100 * 20 + 100 * 15 + 20 * 15, over 100.
        assert_eq!(r.total, 61);
        assert!(r.total < reward(10, &truth, &exact(&truth)).total, "a wrong picture is worth less than a true one");
    }

    #[test]
    fn a_belief_within_tolerance_matches_and_one_beyond_does_not() {
        let mut truth = State::default();
        truth.set(Measure::Food, 50);
        let mut near = crate::picture::Picture::new();
        near.take(crate::picture::Report { measure: Measure::Food, value: 50 + TOLERANCE as u8, evidence: world::Evidence::Told, day: 1 });
        assert_eq!(information(&truth, &near.believed(1)), Some(100));
        let mut far = crate::picture::Picture::new();
        far.take(crate::picture::Report { measure: Measure::Food, value: 50 + TOLERANCE as u8 + 1, evidence: world::Evidence::Told, day: 1 });
        assert_eq!(information(&truth, &far.believed(1)), Some(0));
        assert_eq!(information(&State::default(), &near.believed(1)), None, "nothing true, nothing to score");
    }

    #[test]
    fn raising_food_never_lowers_the_reward_and_the_total_stays_whole() {
        let mut last = 0u8;
        for f in (0..=100u8).step_by(7).chain(std::iter::once(100)) {
            let mut truth = all(60);
            truth.set(Measure::Food, f);
            let r = reward(3, &truth, &exact(&truth));
            assert!(r.total <= 100);
            assert!(r.total >= last, "food {f}: {} after {last}", r.total);
            last = r.total;
        }
    }

    #[test]
    fn the_line_names_every_term_and_the_total() {
        let mut truth = all(40);
        truth.values[Measure::Economy as usize] = None;
        let r = reward(3, &truth, &exact(&truth));
        assert_eq!(line(&r), "REWARD day:3 food:40 economy:- safety:40 wellbeing:40 info:100 | total:51");
        assert_eq!(reward(3, &truth, &exact(&truth)), r, "the same input gives the same reward");
    }
}
