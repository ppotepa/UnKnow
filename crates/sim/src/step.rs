//! The steps of game time: `advance` and its relatives, in the two modes of stepping. The default skips the seconds
//! with no scheduled or calendar work and bounds each span by the next completion of a stretch of a walk; the `reference-step` feature
//! steps one second at a time, the order the first versions kept. The tests hold the two to the same events, state and
//! hash across irregular splits. A day boundary is a second like any other: it is stepped to, never over, so that
//! `DayTurned` is emitted at the first second of the day in both modes.

use super::*;

impl Sim {
    /// Advances game time by this many seconds, processing every due event in order.
    pub fn advance(&mut self, seconds: u32) {
        let mut remaining = seconds;
        while remaining != 0 {
            remaining -= self.advance_span(remaining);
        }
    }

    /// Advances through the first second that emits a new happening, or the
    /// whole limit. Already buffered output does not stop progress. Every
    /// event and movement due within the stopping second finishes first.
    pub fn advance_until_happening(&mut self, limit: u32) -> u32 {
        let before = self.out.len();
        let mut elapsed = 0;
        while elapsed < limit {
            elapsed += self.advance_span(limit - elapsed);
            if self.out.len() != before {
                break;
            }
        }
        elapsed
    }

    pub(crate) fn advance_second(&mut self) {
        self.now = self.now.plus(1);
        if self.now.0.is_multiple_of(GameTime::DAY) {
            self.emit(Happening::DayTurned { day: self.now.day() });
        }
        self.run_due();
        self.step_walkers(1);
    }

    fn advance_span(&mut self, limit: u32) -> u32 {
        #[cfg(not(feature = "reference-step"))]
        {
            // Skip only seconds with no scheduled or calendar work. The
            // ends of stretches bound a span so arrival times and order stay exact.
            let before_midnight = GameTime::DAY - self.now.0 % GameTime::DAY - 1;
            let mut span = u64::from(limit).min(before_midnight);
            if let Some((&(due, _), _)) = self.queue.first_key_value() {
                span = span.min(due.saturating_sub(self.now.0).saturating_sub(1));
            }
            for (walker, &hurry) in self.walkers.iter().zip(&self.hurry) {
                if let Some(walker) = walker {
                    let step = if hurry { HURRY_SECONDS } else { STEP_SECONDS };
                    span = span.min(u64::from(walker.path[0].seconds(step).saturating_sub(walker.progress).max(1)));
                }
            }
            if span > 0 {
                self.now = self.now.plus(span);
                self.step_walkers(span as u32);
                return span as u32;
            }
        }
        #[cfg(feature = "reference-step")]
        let _ = limit;
        self.advance_second();
        1
    }
}

#[cfg(test)]
mod tests {
    //! Card S10: the day boundary in both modes of stepping, against the second-by-second reference. Written without
    //! a run: none of these has been run yet.

    use super::*;
    use world::Params;

    fn town() -> Sim {
        Sim::new(genesis::generate(&Params { seed: 2, size: 44, people: 30, ..Params::default() }))
    }

    /// `sim` set to `seconds` before the next midnight.
    fn before_midnight(sim: &mut Sim, seconds: u64) {
        sim.now = GameTime((sim.now.day() + 1) * GameTime::DAY - seconds);
    }

    fn day_turns(sim: &Sim) -> Vec<(GameTime, u64)> {
        sim.out.iter().filter_map(|t| match t.what {
            Happening::DayTurned { day } => Some((t.at, day)),
            _ => None,
        }).collect()
    }

    #[test]
    fn the_day_turns_once_at_the_first_second_of_the_day_whatever_the_split() {
        for split in [[3u32, 0, 0, 0], [1, 2, 0, 0], [2, 1, 0, 0], [1, 1, 1, 0], [1, 1, 1, 3]] {
            let mut fast = town();
            before_midnight(&mut fast, 3);
            let mut reference = fast.clone();
            let day = fast.now.day();
            let mut total = 0;
            for seconds in split.into_iter().filter(|&s| s > 0) {
                fast.advance(seconds);
                total += seconds;
            }
            for _ in 0..total {
                reference.advance_second();
            }
            let midnight = GameTime((day + 1) * GameTime::DAY);
            assert_eq!(day_turns(&fast), vec![(midnight, day + 1)], "split {split:?}");
            assert_eq!(day_turns(&fast), day_turns(&reference), "split {split:?}");
            assert_eq!(fast.hash(), reference.hash(), "split {split:?}");
            assert_eq!(format!("{fast:?}"), format!("{reference:?}"), "complete state, split {split:?}");
        }
    }

    #[test]
    fn a_stop_for_a_happening_lands_on_the_second_that_emitted_it_and_the_day_turn_is_such_a_second() {
        let mut sim = town();
        sim.queue.clear();
        sim.walkers.fill(None);
        sim.out.clear();
        before_midnight(&mut sim, 3);
        let day = sim.now.day();
        let mut reference = sim.clone();
        // Nothing is due, so the first emitting second is the one that turns the day: the third.
        assert_eq!(sim.advance_until_happening(10), 3);
        for _ in 0..3 {
            reference.advance_second();
        }
        assert_eq!(sim.now, GameTime((day + 1) * GameTime::DAY), "it stops at midnight, not past it");
        assert_eq!(day_turns(&sim), vec![(sim.now, day + 1)]);
        assert_eq!(sim.hash(), reference.hash());
        assert_eq!(sim.out, reference.out);
        // A limit that ends before the turn leaves it for the next call.
        let mut early = town();
        early.queue.clear();
        early.walkers.fill(None);
        early.out.clear();
        before_midnight(&mut early, 3);
        assert_eq!(early.advance_until_happening(2), 2);
        assert!(day_turns(&early).is_empty());
        assert_eq!(early.advance_until_happening(5), 1);
        assert_eq!(day_turns(&early).len(), 1);
    }

    #[test]
    fn a_long_advance_across_two_midnights_equals_the_reference_in_events_and_state() {
        let mut fast = town();
        before_midnight(&mut fast, 10);
        let mut reference = fast.clone();
        fast.advance(2 * 86_400 + 20);
        for _ in 0..(2 * 86_400 + 20) {
            reference.advance_second();
        }
        assert_eq!(day_turns(&fast).len(), 3, "the turns of three midnights");
        assert_eq!(fast.out, reference.out);
        assert_eq!(fast.hash(), reference.hash());
    }
}
