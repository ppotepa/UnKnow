//! The status strip: where the character is, the day and hour, how they feel and
//! what coins they carry. The same facts the old header showed.

use crate::game::Game;
use pane::model::Status;

/// How the character feels, as the book's self page words it.
pub(crate) fn health_word(health: u8) -> &'static str {
    match health {
        80.. => "well",
        50..=79 => "a little bruised",
        25..=49 => "hurt",
        _ => "badly hurt",
    }
}

/// The part of the day in the world's words. They tell the four parts of the town's answers
/// (morning 5 to 10, day 11 to 16, evening 17 to 20, night otherwise: town's `answers/time.rs`)
/// in finer words, so a header never names a part the villagers would not.
pub(crate) fn hour_word(hour: u32) -> &'static str {
    match hour % 24 {
        5..=6 => "early morning",
        7..=10 => "morning",
        11..=13 => "midday",
        14..=16 => "afternoon",
        17..=18 => "dusk",
        19..=20 => "evening",
        21..=23 => "night",
        _ => "small hours",
    }
}

/// The number of a day in the player's count (`Sim::day_number`); 0 for a day before the first. Every day shown goes through here.
pub(crate) fn day_number(g: &Game, absolute: u64) -> u32 {
    g.sim.day_number(absolute).map_or(0, |n| n.min(u32::MAX as u64) as u32)
}

/// The status of the player's character, from their own state only.
pub(crate) fn model(g: &Game) -> Status {
    let now = g.sim.now();
    let world = g.sim.world();
    let place = g.room_place().map_or(&world.name, |p| &world.place(p).name);
    let day = day_number(g, now.day());
    let health = g.soc.health[g.player.index()].min(100);
    Status {
        place: if g.pace > 1 { format!("{place} >>") } else { place.clone() },
        day,
        hour: now.hour(),
        minute: now.minute(),
        part: hour_word(now.hour()).to_string(),
        health_word: health_word(health).to_string(),
        health,
        coins: g.life.coins(&g.soc, g.player),
    }
}

#[cfg(test)]
mod tests {
    use super::hour_word;

    #[test]
    fn the_header_names_the_part_of_the_day_in_the_worlds_words() {
        assert_eq!(hour_word(6), "early morning");
        assert_eq!(hour_word(9), "morning");
        assert_eq!(hour_word(12), "midday");
        assert_eq!(hour_word(15), "afternoon");
        assert_eq!(hour_word(18), "dusk");
        assert_eq!(hour_word(19), "evening");
        assert_eq!(hour_word(22), "night");
        assert_eq!(hour_word(2), "small hours");
        // Every hour has a word, and the day wraps at midnight.
        assert_eq!(hour_word(24), hour_word(0));
    }
}
