//! How fast the world's clock runs and how fast people go on foot.

/// Who has fewer years than this is a child. The figures of the game draw a child up to 15
/// (`app-game`, `figures::signature::person_with`).
const CHILD_UNDER: u8 = 16;
/// Who has at least this many years is old, the years from which the same place draws an old person.
const OLD_FROM: u8 = 60;

/// How fast the world's clock runs and how fast people go. Speeds are in centimetres a second of the player's time,
/// so that people walk the same whatever the clock does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tempo {
    /// Game seconds that pass in one second of the player's time.
    pub time_scale: u16,
    /// A grown person's walk.
    pub walk: u16,
    /// The walk of one who hurries.
    pub hurry: u16,
    /// A child's speed, in percent of a grown person's.
    pub child: u8,
    /// An old person's speed, in percent of a grown person's.
    pub old: u8,
    /// The player's walk.
    pub player_walk: u16,
    /// The player's run.
    pub player_run: u16,
}

impl Tempo {
    /// The tempo of a world when nothing else is asked for.
    pub const DEFAULT: Tempo = Tempo { time_scale: 60, walk: 192, hurry: 300, child: 70, old: 75, player_walk: 225, player_run: 450 };

    /// Game seconds a person of `age` years needs to cross a tile `tile_cm` wide: a whole number, at least one.
    pub fn tile_seconds(&self, tile_cm: u16, age: u8, hurries: bool) -> u32 {
        let speed = if hurries { self.hurry } else { self.walk };
        let share = if age < CHILD_UNDER {
            self.child
        } else if age >= OLD_FROM {
            self.old
        } else {
            100
        };
        let cm = (u32::from(speed) * u32::from(share) / 100).max(1);
        ((u32::from(tile_cm) * u32::from(self.time_scale) + cm / 2) / cm).max(1)
    }
}

impl Default for Tempo {
    fn default() -> Self {
        Tempo::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Map, Params, Tile, World};

    #[test]
    fn a_grown_person_needs_more_game_seconds_for_a_tile_the_faster_the_clock_runs() {
        assert_eq!(Tempo::DEFAULT.tile_seconds(120, 30, false), 38);
        assert_eq!(Tempo { time_scale: 24, ..Tempo::DEFAULT }.tile_seconds(120, 30, false), 15);
    }

    #[test]
    fn who_hurries_needs_fewer_seconds() {
        assert_eq!(Tempo::DEFAULT.tile_seconds(120, 30, true), 24);
        assert_eq!(Tempo { time_scale: 24, ..Tempo::DEFAULT }.tile_seconds(120, 30, true), 10);
    }

    #[test]
    fn a_child_and_an_old_person_need_more_than_a_grown_one() {
        let need = |age| Tempo::DEFAULT.tile_seconds(120, age, false);
        assert!(need(CHILD_UNDER - 1) > need(CHILD_UNDER));
        assert!(need(OLD_FROM) > need(OLD_FROM - 1));
    }

    #[test]
    fn no_speed_and_no_scale_gives_zero_seconds() {
        let still = Tempo { walk: 0, hurry: 0, child: 0, old: 0, ..Tempo::DEFAULT };
        let stopped = Tempo { time_scale: 0, ..Tempo::DEFAULT };
        let fastest = Tempo { walk: u16::MAX, hurry: u16::MAX, ..Tempo::DEFAULT };
        for tempo in [still, stopped, fastest] {
            for age in [8, 30, 70] {
                for hurries in [false, true] {
                    assert!(tempo.tile_seconds(120, age, hurries) >= 1, "{tempo:?}, {age} years, hurries {hurries}");
                }
            }
        }
    }

    #[test]
    fn worlds_that_differ_only_in_the_time_scale_have_different_hashes() {
        let world = |time_scale| World {
            params: Params { tempo: Tempo { time_scale, ..Tempo::DEFAULT }, ..Params::default() },
            name: "test".into(),
            map: Map::new(4, Tile::Grass),
            places: Vec::new(),
            people: Vec::new(),
            bios: Vec::new(),
            lair: None,
            wild: Vec::new(),
            built: Vec::new(),
            canon: Default::default(),
        };
        assert_ne!(world(60).hash(), world(24).hash());
    }
}
