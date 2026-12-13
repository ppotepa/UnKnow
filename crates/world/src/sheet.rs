//! What a character can do: seven attributes set when the character is made and
//! six social skills that start from them and grow with use. Every person has
//! the same sheet, the player included (FOUNDATION 3.4).

use crate::{Temperament, Tension};
use kernel::Unit;

/// The seven attributes, each from 1 to 10.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Attribute {
    Body,
    Senses,
    Wits,
    Presence,
    Warmth,
    /// Steadiness: neuroticism read from the other end.
    Nerve,
    Fortune,
}

/// The six social skills, each from 0 to 100.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Skill {
    Read,
    Speak,
    Charm,
    Guile,
    Grit,
    Lore,
}

impl Skill {
    pub const ALL: [Skill; 6] = [Skill::Read, Skill::Speak, Skill::Charm, Skill::Guile, Skill::Grit, Skill::Lore];

    /// The two attributes a skill starts from.
    pub const fn roots(self) -> (Attribute, Attribute) {
        match self {
            Skill::Read => (Attribute::Senses, Attribute::Warmth),
            Skill::Speak => (Attribute::Wits, Attribute::Presence),
            Skill::Charm => (Attribute::Warmth, Attribute::Presence),
            Skill::Guile => (Attribute::Wits, Attribute::Nerve),
            Skill::Grit => (Attribute::Nerve, Attribute::Body),
            Skill::Lore => (Attribute::Wits, Attribute::Senses),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sheet {
    /// Indexed by `Attribute as usize`.
    pub attributes: [u8; 7],
    /// Indexed by `Skill as usize`.
    pub skills: [u8; 6],
    /// Successful uses since each skill last grew.
    pub practice: [u8; 6],
}

impl Sheet {
    /// Skills start at `10 + 2 * (root + root)`; each marked skill starts 15 higher.
    pub fn new(attributes: [u8; 7], marked: [Skill; 3]) -> Sheet {
        let attributes = attributes.map(|a| a.clamp(1, 10));
        let mut skills = [0u8; 6];
        for s in Skill::ALL {
            let (a, b) = s.roots();
            skills[s as usize] = 10 + 2 * (attributes[a as usize] + attributes[b as usize]);
        }
        for s in marked {
            skills[s as usize] += 15;
        }
        Sheet { attributes, skills, practice: [0; 6] }
    }

    /// A sheet that fits a temperament. `noise` is 64 bits drawn from the world
    /// seed for this person; the same inputs give the same sheet.
    pub fn from_temperament(t: &Temperament, noise: u64) -> Sheet {
        let bits = |shift: u32, span: u64| ((noise >> shift) % span) as u8;
        let from = |part: Unit, shift: u32| 1 + (part.0 as u32 * 7 / 65535) as u8 + bits(shift, 3);
        let attributes = [
            2 + bits(0, 7),
            2 + bits(4, 7),
            from(t.openness, 8),
            from(t.sociability, 12),
            from(t.warmth, 16),
            from(t.neuroticism.complement(), 20),
            2 + bits(24, 7),
        ];
        let a = bits(28, 6) as usize;
        let b = (a + 1 + bits(32, 2) as usize) % 6;
        let c = (a + 3 + bits(36, 3) as usize) % 6;
        Sheet::new(attributes, [Skill::ALL[a], Skill::ALL[b], Skill::ALL[c]])
    }

    pub fn attribute(&self, a: Attribute) -> u8 {
        self.attributes[a as usize]
    }

    pub fn skill(&self, s: Skill) -> u8 {
        self.skills[s as usize]
    }

    /// How much of their skill a character can use right now. Full when calm;
    /// at the highest tension an unsteady character keeps 40%. Nerve and Grit
    /// slow the fall.
    pub fn composure(&self, tension: Tension) -> Unit {
        let steady = (self.attribute(Attribute::Nerve) as u32 * 5 + self.skill(Skill::Grit) as u32 / 2).min(100);
        let exposed = 100 - steady * 8 / 10;
        let loss = tension.level().0 as u32 * 60 / 100 * exposed / 100;
        Unit((65535 - loss) as u16)
    }

    /// The skill scaled by composure: a rattled character speaks worse than the sheet says.
    pub fn effective(&self, s: Skill, tension: Tension) -> u8 {
        (self.skill(s) as u32 * self.composure(tension).0 as u32 / 65535) as u8
    }

    /// Records one successful use. A skill grows by one after `5 + skill / 10` uses, up to 100.
    pub fn practise(&mut self, s: Skill) {
        let i = s as usize;
        if self.skills[i] >= 100 {
            return;
        }
        self.practice[i] += 1;
        if self.practice[i] >= 5 + self.skills[i] / 10 {
            self.practice[i] = 0;
            self.skills[i] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tense(percent: u32) -> Tension {
        let u = Unit((percent * 65535 / 100) as u16);
        Tension { anxiety: u, irritability: u, suspicion: u }
    }

    #[test]
    fn sheets_stay_in_range_and_repeat() {
        let t = Temperament { openness: Unit(65535), discipline: Unit(0), sociability: Unit(65535), warmth: Unit(0), neuroticism: Unit(0) };
        for noise in [0u64, 1, 0xFFFF_FFFF_FFFF_FFFF, 0x1234_5678_9ABC_DEF0] {
            let s = Sheet::from_temperament(&t, noise);
            assert!(s.attributes.iter().all(|a| (1..=10).contains(a)));
            assert!(s.skills.iter().all(|k| (14..=65).contains(k)));
            assert_eq!(s, Sheet::from_temperament(&t, noise));
        }
    }

    #[test]
    fn a_rattled_character_speaks_worse() {
        let s = Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Lore]);
        assert_eq!(s.effective(Skill::Speak, Tension::ZERO), s.skill(Skill::Speak));
        assert!(s.effective(Skill::Speak, tense(80)) < s.effective(Skill::Speak, tense(30)));
    }

    #[test]
    fn nerve_slows_the_fall() {
        let shaky = Sheet::new([5, 5, 5, 5, 5, 1, 5], [Skill::Speak, Skill::Read, Skill::Lore]);
        let steady = Sheet::new([5, 5, 5, 5, 5, 10, 5], [Skill::Speak, Skill::Read, Skill::Lore]);
        assert!(steady.composure(tense(70)) > shaky.composure(tense(70)));
    }

    #[test]
    fn skills_grow_with_use_and_stop_at_100() {
        let mut s = Sheet::new([5; 7], [Skill::Charm, Skill::Read, Skill::Lore]);
        let before = s.skill(Skill::Charm);
        for _ in 0..40 {
            s.practise(Skill::Charm);
        }
        assert!(s.skill(Skill::Charm) > before);
        for _ in 0..5000 {
            s.practise(Skill::Charm);
        }
        assert_eq!(s.skill(Skill::Charm), 100);
    }
}
