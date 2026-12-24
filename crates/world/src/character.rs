//! The eleven further traits of a person's character (packet 5S5), each a whole
//! number from 0 to 100, beside the five of `Temperament`. They are drawn once
//! from the seed and never change; `town` reads them when a person weighs news.

/// The most a trait can be.
pub const TRAIT_MAX: u8 = 100;

/// Eleven traits, 0 to 100 each; 50 is the middle and changes nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Character {
    /// Wants to know more: asks.
    pub curiosity: u8,
    /// Waits rather than acts at once.
    pub patience: u8,
    /// Takes chances: fears less.
    pub risk: u8,
    /// Keeps to the truth, a guess is not posted as fact.
    pub honesty: u8,
    /// Feels for the troubled.
    pub empathy: u8,
    /// Wants to stand higher.
    pub ambition: u8,
    /// Holds to own family and friends.
    pub loyalty: u8,
    /// Expects the worst of others.
    pub suspicion: u8,
    /// Goes alone, leans on nobody.
    pub independence: u8,
    /// Likes to pass news on.
    pub gossip: u8,
    /// Wants things in own hands.
    pub control: u8,
}

/// The names of the traits in the order of `Character::values`.
pub const NAMES: [&str; 11] = ["curiosity", "patience", "risk", "honesty", "empathy", "ambition", "loyalty", "suspicion", "independence", "gossip", "need for control"];

impl Character {
    /// Every trait in the middle: a person with no lean either way.
    pub const MID: Character = Character { curiosity: 50, patience: 50, risk: 50, honesty: 50, empathy: 50, ambition: 50, loyalty: 50, suspicion: 50, independence: 50, gossip: 50, control: 50 };

    /// The traits in the order of `NAMES`.
    pub fn values(&self) -> [u8; 11] {
        [self.curiosity, self.patience, self.risk, self.honesty, self.empathy, self.ambition, self.loyalty, self.suspicion, self.independence, self.gossip, self.control]
    }

    /// The traits from values in the order of `NAMES`, each held to 0 to 100.
    pub fn from_values(v: [u8; 11]) -> Character {
        let v = v.map(|x| x.min(TRAIT_MAX));
        Character { curiosity: v[0], patience: v[1], risk: v[2], honesty: v[3], empathy: v[4], ambition: v[5], loyalty: v[6], suspicion: v[7], independence: v[8], gossip: v[9], control: v[10] }
    }

    /// The strongest traits, the ones 70 or more, strongest first (ties in
    /// the order of `NAMES`), at most `n`.
    pub fn strongest(&self, n: usize) -> Vec<(&'static str, u8)> {
        let mut all: Vec<(&'static str, u8)> = NAMES.iter().copied().zip(self.values()).filter(|&(_, v)| v >= 70).collect();
        all.sort_by_key(|a| std::cmp::Reverse(a.1));
        all.truncate(n);
        all
    }
}

impl Default for Character {
    fn default() -> Self {
        Character::MID
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_round_trip_and_are_held_in_range() {
        let c = Character::from_values([0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 255]);
        assert_eq!(c.control, 100);
        assert_eq!(Character::from_values(c.values()), c);
        assert_eq!(Character::MID.strongest(3), vec![]);
        assert_eq!(c.strongest(2), vec![("need for control", 100), ("gossip", 90)]);
    }
}
