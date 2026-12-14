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

/// The number of a day as the header counts it: from the start of the demo when one runs,
/// else from the first day of the town. Every day shown on the side goes through here.
pub(crate) fn day_number(g: &Game, absolute: u64) -> u32 {
    let n = g.winter.as_ref().map_or_else(|| absolute + 1, |w| 1 + absolute.saturating_sub(w.clock.start.day()));
    n.min(u32::MAX as u64) as u32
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
        health_word: health_word(health).to_string(),
        health,
        coins: g.soc.goods[g.player.index()].coins,
    }
}
