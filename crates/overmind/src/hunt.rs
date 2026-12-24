//! The hunt: beasts in the wild, and one strike at one of them. A strike is a
//! single resolution from the striker's Body, the weapon in hand and the armour
//! worn, with chance from the seed. There is no fight: the beast falls, runs,
//! or wounds the striker, and the result is a short list of operations.

use crate::op::Op;
use kernel::{draw_below, stream, PersonId};
use world::items::Item;

/// Separates the hunt's draws from every other use of the talk stream.
const HUNT: u64 = 0x4855_4E54;

/// A beast of the wild.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Beast {
    /// Dangerous: it runs or wounds, and gives meat and a hide.
    Boar,
    /// Easy: it only runs, and gives little.
    Squirrel,
}

/// How one strike went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blow {
    /// The beast fell.
    Killed,
    /// The beast got away unhurt.
    Fled,
    /// The beast struck back and took this much health.
    Wounded(u8),
}

impl Beast {
    /// Lower-case English, with its article.
    pub const fn name(self) -> &'static str {
        match self {
            Beast::Boar => "the boar",
            Beast::Squirrel => "a squirrel",
        }
    }

    /// The power a strike needs to bring the beast down.
    pub const fn toughness(self) -> u32 {
        match self {
            Beast::Boar => 34,
            Beast::Squirrel => 20,
        }
    }

    /// How hard the beast hits back before armour; zero for one that only runs.
    pub const fn tusk(self) -> u8 {
        match self {
            Beast::Boar => 16,
            Beast::Squirrel => 0,
        }
    }

    /// What a killed beast gives.
    pub const fn spoils(self) -> &'static [(Item, u16)] {
        match self {
            Beast::Boar => &[(Item::Meat, 4), (Item::Hide, 1)],
            Beast::Squirrel => &[(Item::Meat, 1)],
        }
    }
}

/// One strike at a beast. `body` is the striker's Body (1 to 10), `attack` and
/// `guard` come from the weapon in hand and the armour worn, `salt` makes this
/// strike's draws differ from every other.
///
/// Power is three points per point of Body, two per point of attack, and a draw
/// of 0 to 19. Reaching the beast's toughness kills it. Otherwise a beast that
/// hits back does so half the time, for its tusk plus a draw of 0 to 9, less two
/// per point of guard, never under 2; the rest of the time it runs.
pub fn strike(beast: Beast, body: u8, attack: u8, guard: u8, seed: u64, salt: u64) -> Blow {
    strike_together(beast, body, attack, guard, 0, seed, salt)
}

/// `strike` with a second hunter at the striker's side: `help` is added to the power.
pub fn strike_together(beast: Beast, body: u8, attack: u8, guard: u8, help: u8, seed: u64, salt: u64) -> Blow {
    let roll = |what: u64, n: u32| draw_below(seed, stream::TALK, HUNT, what, salt, n);
    let power = body.min(10) as u32 * 3 + attack as u32 * 2 + help as u32 + roll(0, 20);
    if power >= beast.toughness() {
        return Blow::Killed;
    }
    if beast.tusk() == 0 || roll(1, 2) == 0 {
        return Blow::Fled;
    }
    let hit = (beast.tusk() as i32 + roll(2, 10) as i32 - guard as i32 * 2).max(2);
    Blow::Wounded(hit as u8)
}

impl Blow {
    /// The striker's own operations for this blow: the spoils taken, or the wound.
    pub fn ops(self, who: PersonId, beast: Beast) -> Vec<Op> {
        match self {
            Blow::Killed => beast.spoils().iter().map(|&(item, n)| Op::Take { who, item, n }).collect(),
            Blow::Fled => Vec::new(),
            Blow::Wounded(by) => vec![Op::Wound { who, by }],
        }
    }
}

/// How a person takes a gift made to them or to their household: they like the
/// giver more, the more so when it was given to them, and remember it.
pub fn thanks_claim(me: PersonId, giver: PersonId, gift: &know::claim::Claim, to_me: bool) -> Vec<Op> {
    use crate::op::Bond;
    let by = if to_me { 8 } else { 5 };
    vec![
        Op::Relate { from: me, to: giver, bond: Bond::Liking, by },
        Op::Relate { from: me, to: giver, bond: Bond::Trust, by: by / 2 },
        Op::remember(me, gift),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tally(beast: Beast, attack: u8, guard: u8) -> [u32; 3] {
        let mut out = [0; 3];
        for salt in 0..400 {
            match strike(beast, 5, attack, guard, 7, salt) {
                Blow::Killed => out[0] += 1,
                Blow::Fled => out[1] += 1,
                Blow::Wounded(_) => out[2] += 1,
            }
        }
        out
    }

    #[test]
    fn a_weapon_helps_and_a_boar_is_dangerous() {
        let bare = tally(Beast::Boar, 0, 0);
        let spear = tally(Beast::Boar, Item::Spear.effect().attack, 0);
        assert!(spear[0] > bare[0] * 3, "{bare:?} {spear:?}");
        assert!(bare[2] > 100 && spear[2] > 40, "{bare:?} {spear:?}");
        let squirrel = tally(Beast::Squirrel, 0, 0);
        assert!(squirrel[0] > 200 && squirrel[2] == 0, "{squirrel:?}");
    }

    #[test]
    fn armour_softens_a_wound_and_a_strike_repeats() {
        let wound = |guard| (0..200).filter_map(|s| match strike(Beast::Boar, 5, 0, guard, 3, s) { Blow::Wounded(w) => Some(w as u32), _ => None }).sum::<u32>();
        assert!(wound(5) < wound(0));
        assert_eq!(strike(Beast::Boar, 5, 3, 0, 9, 11), strike(Beast::Boar, 5, 3, 0, 9, 11));
        assert_eq!(Blow::Killed.ops(PersonId(1), Beast::Boar).len(), 2);
    }

    /// The ops of a thanks for a gift, both ways round: `golden/overmind-thanks-claim.txt` was
    /// written from the frame form `thanks` before the claims.
    #[test]
    fn thanks_claim_is_thanks() {
        use world::{Who};
        let gift = know::claim::Claim::event("Kill").agent(Who::Person(PersonId(2)));
        let mut text = String::new();
        for to_me in [true, false] {
            let x = thanks_claim(PersonId(1), PersonId(2), &gift, to_me);
            text.push_str(&format!("to_me {to_me}\n{x:?}\n"));
        }
        golden::check("overmind-thanks-claim", &text);
    }
}
