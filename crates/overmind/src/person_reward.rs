//! The reward of a person (packet 7S2): one number a day, in thousandths, in integers, from what
//! that day did to them. Health, safety (100 less anxiety), needs met (the mean of the eight, each
//! 100 less its level), goals reached (intents formed and not given up), relations (mean liking and
//! trust of those they know), less the cost of acting (lines said and errands run).
//!
//! The five terms are each 0 to 100 and are weighed by the person's character: sociability weighs
//! relations, ambition goals, neuroticism safety (10 to 30 of 100 each; health and needs carry 20).
//! A term that cannot be told that day (no intent formed, nobody known, no living world) is left
//! out and the weights of the rest scaled to 100 again. The reward is computed beside the town and
//! read by no decision, so no hash moves. It is kept apart from the town's reward (`reward`, 7S3):
//! the conflict between the one and the many stays.

/// The terms, in the order of `PersonDay::terms`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Term {
    Health,
    Safety,
    Needs,
    Goals,
    Relations,
}

pub const TERMS: [Term; 5] = [Term::Health, Term::Safety, Term::Needs, Term::Goals, Term::Relations];

impl Term {
    pub fn word(self) -> &'static str {
        ["health", "safety", "needs", "goals", "relations"][self as usize]
    }
}

/// The traits that weigh the terms, each 0 to 100 (50 = no lean).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Traits {
    pub sociability: u8,
    pub ambition: u8,
    pub neuroticism: u8,
}

impl Traits {
    pub const MID: Traits = Traits { sociability: 50, ambition: 50, neuroticism: 50 };
}

/// What one person's day was.
#[derive(Clone, Debug, Default)]
pub struct PersonDay {
    /// Health, 0 to 100.
    pub health: u8,
    /// Anxiety in percent, 0 to 100.
    pub anxiety: u8,
    /// The eight need levels (100 = pressing), when the living world keeps them.
    pub needs: Option<[u8; 8]>,
    /// Intents formed today, and those of them given up.
    pub intents: u32,
    pub given_up: u32,
    /// Liking and trust (each -100 to 100) of each person they know.
    pub known: Vec<(i8, i8)>,
    /// Lines said and errands run (an errand is a set-out, an offer, a question, a bid).
    pub lines: u32,
    pub errands: u32,
}

/// The reward of a person on one day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PersonReward {
    pub day: u32,
    pub terms: [Option<u8>; 5],
    /// The weights used, out of 100 (0 for a term left out).
    pub weights: [u8; 5],
    /// The cost of acting, in thousandths (0 to 100).
    pub cost: u16,
    /// The reward, in thousandths: the weighted mean of the terms times ten, less the cost.
    pub total: i16,
}

/// The weights out of 100 before the missing terms are scaled away: health and needs 20, the three
/// weighed by character from 10 (trait 0) to 30 (trait 100), and the remaining 20 of base.
pub fn weights(t: Traits) -> [u32; 5] {
    let lean = |v: u8| 10 + u32::from(v.min(100)) / 5;
    [20, lean(t.neuroticism), 20, lean(t.ambition), lean(t.sociability)]
}

/// The cost of acting in thousandths: a line costs 1, an errand 3, to 100.
pub fn cost(lines: u32, errands: u32) -> u16 {
    (lines + 3 * errands).min(100) as u16
}

/// The reward of `who` on `day` from what the day was and their character.
pub fn person_reward(day: u32, d: &PersonDay, t: Traits) -> PersonReward {
    let needs = d.needs.map(|n| (n.iter().map(|&l| 100 - u32::from(l.min(100))).sum::<u32>() / 8) as u8);
    let goals = (d.intents > 0).then(|| (d.intents.saturating_sub(d.given_up) * 100 / d.intents).min(100) as u8);
    let relations = (!d.known.is_empty()).then(|| {
        let sum: i32 = d.known.iter().map(|&(l, t)| i32::from(l) + i32::from(t)).sum();
        // The mean of liking and trust is -100 to 100; 0 to 100 after the shift.
        ((sum / (2 * d.known.len() as i32) + 100) / 2).clamp(0, 100) as u8
    });
    let terms = [Some(d.health.min(100)), Some(100 - d.anxiety.min(100)), needs, goals, relations];
    let w = weights(t);
    let (mut sum, mut weight) = (0u32, 0u32);
    for (v, w) in terms.iter().zip(w) {
        if let Some(v) = v {
            sum += w * u32::from(*v);
            weight += w;
        }
    }
    let mut used = [0u8; 5];
    for (i, v) in terms.iter().enumerate() {
        if v.is_some() {
            used[i] = (w[i] * 100 / weight.max(1)) as u8;
        }
    }
    let cost = cost(d.lines, d.errands);
    let total = (sum * 10 / weight.max(1)) as i32 - i32::from(cost);
    PersonReward { day, terms, weights: used, cost, total: total as i16 }
}

/// One chronicle line of a person's reward.
pub fn line(day: u32, name: &str, r: &PersonReward) -> String {
    let mut s = format!("PREWARD day:{day} {name}");
    for (t, v) in TERMS.iter().zip(r.terms) {
        s += &format!(" {}:{}", t.word(), v.map_or("-".to_string(), |v| v.to_string()));
    }
    format!("{s} | cost:{} | total:{}", r.cost, r.total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn good() -> PersonDay {
        PersonDay { health: 100, anxiety: 0, needs: Some([0; 8]), intents: 4, given_up: 0, known: vec![(100, 100)], lines: 0, errands: 0 }
    }

    #[test]
    fn a_perfect_quiet_day_is_a_thousand_and_a_ruined_one_is_nought() {
        assert_eq!(person_reward(1, &good(), Traits::MID).total, 1000);
        let bad = PersonDay { health: 0, anxiety: 100, needs: Some([100; 8]), intents: 3, given_up: 3, known: vec![(-100, -100)], lines: 0, errands: 0 };
        assert_eq!(person_reward(1, &bad, Traits::MID).total, 0);
    }

    #[test]
    fn acting_costs_and_the_cost_is_capped() {
        let base = person_reward(1, &good(), Traits::MID).total;
        let busy = PersonDay { lines: 10, errands: 2, ..good() };
        assert_eq!(person_reward(1, &busy, Traits::MID).total, base - 16);
        let frantic = PersonDay { lines: 500, errands: 500, ..good() };
        assert_eq!(person_reward(1, &frantic, Traits::MID).total, base - 100);
    }

    #[test]
    fn a_term_nobody_can_tell_leaves_the_rest_to_carry_the_weight() {
        let d = PersonDay { needs: None, intents: 0, known: Vec::new(), ..good() };
        let r = person_reward(1, &d, Traits::MID);
        assert_eq!(r.terms, [Some(100), Some(100), None, None, None]);
        assert_eq!(r.total, 1000);
        assert_eq!(r.weights.iter().map(|&w| u32::from(w)).sum::<u32>(), 100);
    }

    #[test]
    fn character_weighs_the_terms_a_sociable_person_cares_about_relations() {
        // Lonely and hated, otherwise perfect.
        let d = PersonDay { known: vec![(-100, -100)], ..good() };
        let (social, hermit) = (Traits { sociability: 100, ..Traits::MID }, Traits { sociability: 0, ..Traits::MID });
        assert!(person_reward(1, &d, social).total < person_reward(1, &d, hermit).total);
        // The same day for a calm and a neurotic person, anxious.
        let a = PersonDay { anxiety: 80, ..good() };
        let (calm, nerves) = (Traits { neuroticism: 0, ..Traits::MID }, Traits { neuroticism: 100, ..Traits::MID });
        assert!(person_reward(1, &a, nerves).total < person_reward(1, &a, calm).total);
        // An ambitious person is hurt more by goals given up.
        let g = PersonDay { given_up: 4, ..good() };
        assert!(person_reward(1, &g, Traits { ambition: 100, ..Traits::MID }).total < person_reward(1, &g, Traits { ambition: 0, ..Traits::MID }).total);
    }

    #[test]
    fn the_weights_stay_between_ten_and_thirty() {
        for v in [0u8, 50, 100, 255] {
            let w = weights(Traits { sociability: v, ambition: v, neuroticism: v });
            assert!(w.iter().all(|&x| (10..=30).contains(&x)), "{w:?}");
        }
    }

    #[test]
    fn more_health_never_lowers_the_reward_and_the_same_input_gives_the_same_reward() {
        let mut last = i16::MIN;
        for h in (0..=100u8).step_by(9) {
            let r = person_reward(2, &PersonDay { health: h, ..good() }, Traits::MID);
            assert!(r.total >= last);
            last = r.total;
            assert_eq!(r, person_reward(2, &PersonDay { health: h, ..good() }, Traits::MID));
        }
    }

    #[test]
    fn the_line_names_every_term_the_cost_and_the_total() {
        let d = PersonDay { needs: None, known: Vec::new(), intents: 0, lines: 4, ..good() };
        let r = person_reward(3, &d, Traits::MID);
        assert_eq!(line(3, "edda", &r), "PREWARD day:3 edda health:100 safety:100 needs:- goals:- relations:- | cost:4 | total:996");
    }
}
