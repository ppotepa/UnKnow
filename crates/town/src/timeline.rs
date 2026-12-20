//! One order of work for play, recovery, catch-up and a town without a window.
//! A driver owns its optional observer and records effects while they are current.

use kernel::GameTime;
use sim::Sim;

pub trait Timeline {
    fn simulation(&mut self) -> &mut Sim;
    fn resolve(&mut self);
    fn minute(&mut self);
    fn morning(&mut self);
    /// A player decision can interrupt a jump. Town-only runs have no bell.
    fn paused(&mut self) -> bool { false }
}

/// A split inside a minute cannot move a scheduled decision or skip a morning.
pub fn advance(driver: &mut impl Timeline, mut seconds: u32) -> bool {
    // An input may already have emitted a shock at the current instant.
    driver.resolve();
    if driver.paused() { return false; }
    while seconds > 0 {
        let sim = driver.simulation();
        let to_minute = GameTime::MINUTE - sim.now().0 % GameTime::MINUTE;
        let elapsed = sim.advance_until_happening(seconds.min(to_minute as u32));
        seconds -= elapsed;
        let now = sim.now();
        driver.resolve();
        if now.0.is_multiple_of(GameTime::MINUTE) {
            driver.minute();
            // An intent can itself change the world at this instant.
            driver.resolve();
            if now.hour() == 6 && now.minute() == 0 {
                driver.morning();
                driver.resolve();
            }
        }
        if driver.paused() { return false; }
    }
    true
}

#[cfg(test)]
mod tests;
