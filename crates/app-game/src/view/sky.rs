//! The weather and the season of the game's day, in the words each drawer of it takes.

use crate::game::Game;
use present::palette::Sky;
use setting::Season;

/// What the sky and the year are like now.
pub(crate) struct Day {
    /// The sky, as the palette reads it.
    pub sky: Sky,
    /// The weather's name, as the style of the picture has it.
    pub weather: &'static str,
    /// The season, as the picture takes it.
    pub season: Season,
    /// The season's number from spring, as the palette reads it.
    pub number: u8,
}

/// The weather and the season of this minute.
pub(crate) fn day_of(g: &Game) -> Day {
    let (sky, weather) = match g.sim.weather() {
        sim::weather::Weather::Clear => (Sky::Clear, "clear"),
        sim::weather::Weather::Cloudy => (Sky::Cloudy, "cloudy"),
        sim::weather::Weather::Rain => (Sky::Rain, "rain"),
        sim::weather::Weather::Snow => (Sky::Snow, "snow"),
        sim::weather::Weather::Fog => (Sky::Fog, "fog"),
    };
    let (season, number) = match g.sim.now().season() {
        kernel::time::Season::Spring => (Season::Spring, 0),
        kernel::time::Season::Summer => (Season::Summer, 1),
        kernel::time::Season::Autumn => (Season::Autumn, 2),
        kernel::time::Season::Winter => (Season::Winter, 3),
    };
    Day { sky, weather, season, number }
}
