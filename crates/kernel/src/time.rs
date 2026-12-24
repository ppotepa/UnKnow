//! Game time in whole seconds.

/// The four seasons.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Season {
    /// First season.
    Spring,
    /// Second season.
    Summer,
    /// Third season.
    Autumn,
    /// Fourth season.
    Winter,
}

/// The seven days of the week; day 0 of the world is a Monday.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Weekday {
    /// First day of the week.
    Monday,
    /// Second day.
    Tuesday,
    /// Third day.
    Wednesday,
    /// Fourth day.
    Thursday,
    /// Fifth day.
    Friday,
    /// Sixth day.
    Saturday,
    /// Seventh day.
    Sunday,
}

impl Weekday {
    /// The name of the day.
    pub const fn name(self) -> &'static str {
        match self {
            Weekday::Monday => "Monday",
            Weekday::Tuesday => "Tuesday",
            Weekday::Wednesday => "Wednesday",
            Weekday::Thursday => "Thursday",
            Weekday::Friday => "Friday",
            Weekday::Saturday => "Saturday",
            Weekday::Sunday => "Sunday",
        }
    }

    /// All seven, in order from Monday.
    pub const ALL: [Weekday; 7] = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];
}

/// Days in a week.
pub const DAYS_PER_WEEK: u64 = 7;

/// Game seconds since the world began; day 0 is the first day of spring, year 0.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct GameTime(pub u64);

impl GameTime {
    /// Seconds in a minute.
    pub const MINUTE: u64 = 60;
    /// Seconds in an hour.
    pub const HOUR: u64 = 60 * Self::MINUTE;
    /// Seconds in a day.
    pub const DAY: u64 = 24 * Self::HOUR;
    /// Days in a season.
    pub const DAYS_PER_SEASON: u64 = 28;
    /// Seasons in a year.
    pub const SEASONS: u64 = 4;
    /// Seconds in a year.
    pub const YEAR: u64 = Self::DAY * Self::DAYS_PER_SEASON * Self::SEASONS;

    /// Days since the world began.
    pub const fn day(self) -> u64 {
        self.0 / Self::DAY
    }

    /// Hour of the day, 0 to 23.
    pub const fn hour(self) -> u32 {
        (self.second_of_day() / Self::HOUR) as u32
    }

    /// Minute of the hour, 0 to 59.
    pub const fn minute(self) -> u32 {
        (self.0 % Self::HOUR / Self::MINUTE) as u32
    }

    /// Second of the day, 0 to 86399.
    pub const fn second_of_day(self) -> u64 {
        self.0 % Self::DAY
    }

    /// Day within the season, 0 to 27.
    pub const fn day_of_season(self) -> u32 {
        (self.day() % Self::DAYS_PER_SEASON) as u32
    }

    /// Day within the season counted from 1, 1 to 28.
    pub const fn day_of_season_from_one(self) -> u32 {
        self.day_of_season() + 1
    }

    /// The moon: 0 at the new moon (day 0 of each 28-day cycle), 256 at the full moon (day 14), a
    /// triangle in between, in whole numbers.
    pub const fn moon(self) -> u32 {
        let d = (self.day() % 28) as u32;
        if d <= 14 {
            d * 256 / 14
        } else {
            (28 - d) * 256 / 14
        }
    }

    /// The day of the week; day 0 is a Monday.
    pub const fn weekday(self) -> Weekday {
        Weekday::ALL[(self.day() % DAYS_PER_WEEK) as usize]
    }

    /// The current season.
    pub const fn season(self) -> Season {
        match self.day() / Self::DAYS_PER_SEASON % Self::SEASONS {
            0 => Season::Spring,
            1 => Season::Summer,
            2 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    /// Years since the world began.
    pub const fn year(self) -> u64 {
        self.0 / Self::YEAR
    }

    /// This time moved forward by `seconds`, saturating.
    pub const fn plus(self, seconds: u64) -> GameTime {
        GameTime(self.0.saturating_add(seconds))
    }

    /// Seconds elapsed since `earlier`, zero if `earlier` is later.
    pub const fn since(self, earlier: GameTime) -> u64 {
        self.0.saturating_sub(earlier.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(GameTime::DAY, 86_400);
        assert_eq!(GameTime::YEAR, 86_400 * 112);
        assert_eq!(GameTime::DAYS_PER_SEASON, 28);
        assert_eq!(GameTime::SEASONS, 4);
    }

    #[test]
    fn origin() {
        let t = GameTime(0);
        assert_eq!((t.day(), t.hour(), t.minute(), t.year()), (0, 0, 0, 0));
        assert_eq!(t.season(), Season::Spring);
        assert_eq!(t.day_of_season(), 0);
    }

    #[test]
    fn fields() {
        let t = GameTime(GameTime::DAY * 30 + 5 * GameTime::HOUR + 7 * GameTime::MINUTE + 9);
        assert_eq!(t.day(), 30);
        assert_eq!(t.hour(), 5);
        assert_eq!(t.minute(), 7);
        assert_eq!(t.second_of_day(), 5 * 3600 + 7 * 60 + 9);
        assert_eq!(t.day_of_season(), 2);
        assert_eq!(t.season(), Season::Summer);
    }

    #[test]
    fn seasons_and_year_wrap() {
        let at = |d: u64| GameTime(d * GameTime::DAY);
        assert_eq!(at(27).season(), Season::Spring);
        assert_eq!(at(56).season(), Season::Autumn);
        assert_eq!(at(84).season(), Season::Winter);
        assert_eq!(at(111).season(), Season::Winter);
        assert_eq!(at(111).day_of_season(), 27);
        assert_eq!(at(112).season(), Season::Spring);
        assert_eq!(at(112).year(), 1);
        assert_eq!(at(111).year(), 0);
    }

    #[test]
    fn weekdays_run_from_monday_over_the_borders() {
        let at = |d: u64| GameTime(d * GameTime::DAY);
        assert_eq!(at(0).weekday(), Weekday::Monday);
        assert_eq!(at(6).weekday(), Weekday::Sunday);
        assert_eq!(at(7).weekday(), Weekday::Monday);
        // the last day of the first season and the first of the next
        assert_eq!(at(27).weekday(), Weekday::Sunday);
        assert_eq!(at(27).day_of_season_from_one(), 28);
        assert_eq!(at(28).weekday(), Weekday::Monday);
        assert_eq!(at(28).day_of_season_from_one(), 1);
        // the year border: 112 days is 16 whole weeks
        assert_eq!(at(111).weekday(), Weekday::Sunday);
        assert_eq!(at(112).weekday(), Weekday::Monday);
        assert_eq!(at(112).day_of_season_from_one(), 1);
        assert_eq!(Weekday::ALL.len() as u64, DAYS_PER_WEEK);
    }

    #[test]
    fn the_moon_is_new_and_full_fourteen_days_apart() {
        let at = |d: u64| GameTime(d * GameTime::DAY + 12 * GameTime::HOUR);
        assert_eq!(at(0).moon(), 0);
        assert_eq!(at(7).moon(), 128);
        assert_eq!(at(14).moon(), 256);
        assert_eq!(at(21).moon(), 128);
        assert_eq!(at(28).moon(), 0);
        assert_eq!(at(112).moon(), 0);
        assert_eq!(at(42).moon(), 256);
        for d in 0..=14 {
            assert_eq!(at(d).moon(), at(28 - d).moon(), "day {d}");
        }
    }

    #[test]
    fn plus_and_since() {
        let a = GameTime(100);
        assert_eq!(a.plus(50), GameTime(150));
        assert_eq!(GameTime(u64::MAX).plus(1), GameTime(u64::MAX));
        assert_eq!(GameTime(150).since(a), 50);
        assert_eq!(a.since(GameTime(150)), 0);
    }
}
