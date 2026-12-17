//! The weather of the day: a pure function of the seed, the day and the season (masterplan 4S5).
//! Whole numbers and the kernel's draw only; nothing is stored, so it moves no hash and the same day
//! has the same weather wherever it is asked.

use kernel::{draw_below, stream, Season};

/// What the day is like out of doors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weather {
    Clear,
    Cloudy,
    Rain,
    /// Winter only: rain falls as snow.
    Snow,
    Fog,
}

/// The share, in a hundred, of each kind of day in a season: clear, cloudy, wet (rain, or snow in
/// winter) and fog. They sum to 100.
const fn shares(season: Season) -> [u32; 4] {
    match season {
        Season::Spring => [30, 25, 30, 15],
        Season::Summer => [55, 25, 17, 3],
        Season::Autumn => [20, 30, 30, 20],
        Season::Winter => [25, 30, 35, 10],
    }
}

/// The marker of the weather among the draws of its stream.
const MARK: u64 = 7_700;

/// The weather of a day (counted as `GameTime::day` counts it) in a season, for a world's seed.
pub fn weather_of(seed: u64, day: u64, season: Season) -> Weather {
    let roll = draw_below(seed, stream::TERRAIN, MARK, day, 0, 100);
    let [clear, cloudy, wet, _] = shares(season);
    if roll < clear {
        Weather::Clear
    } else if roll < clear + cloudy {
        Weather::Cloudy
    } else if roll < clear + cloudy + wet {
        if season == Season::Winter {
            Weather::Snow
        } else {
            Weather::Rain
        }
    } else {
        Weather::Fog
    }
}
