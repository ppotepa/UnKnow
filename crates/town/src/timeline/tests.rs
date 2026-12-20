//! Card S10: what `advance` does at the borders of the minute, the morning and the day, and when the player breaks in.
//! The same town and the same seconds go through different splits and must give the same minutes, mornings, state and
//! time. Written without a run: none of these has been run yet.

use super::*;
use sim::Sim;
use world::Params;

/// A driver that only notes what the timeline asked of it, and breaks in after `stop_after` minutes when it is told to.
struct Driver {
    sim: Sim,
    /// The calls that are not `resolve`: the time and which call.
    calls: Vec<(u64, &'static str)>,
    minutes: u32,
    stop_after: Option<u32>,
}

impl Driver {
    fn at(seconds_into_next_day: u64) -> Driver {
        let mut sim = Sim::new(genesis::generate(&Params { seed: 2, size: 44, people: 30, ..Params::default() }));
        // The simulation starts at 06:00; one day on, `seconds_into_next_day` after midnight.
        let target = (sim.now().day() + 1) * GameTime::DAY + seconds_into_next_day;
        sim.advance((target - sim.now().0) as u32);
        Driver { sim, calls: Vec::new(), minutes: 0, stop_after: None }
    }
}

impl Timeline for Driver {
    fn simulation(&mut self) -> &mut Sim {
        &mut self.sim
    }
    fn resolve(&mut self) {}
    fn minute(&mut self) {
        self.minutes += 1;
        self.calls.push((self.sim.now().0, "minute"));
    }
    fn morning(&mut self) {
        self.calls.push((self.sim.now().0, "morning"));
    }
    fn paused(&mut self) -> bool {
        self.stop_after.is_some_and(|n| self.minutes >= n)
    }
}

/// The calls and the final state after the given splits of seconds, from `start` seconds past midnight.
fn run(start: u64, splits: &[u32]) -> (Vec<(u64, &'static str)>, u64, GameTime) {
    let mut d = Driver::at(start);
    for &seconds in splits {
        assert!(advance(&mut d, seconds), "no one breaks in");
    }
    (d.calls, d.sim.hash(), d.sim.now())
}

const SIX: u64 = 6 * GameTime::HOUR;

#[test]
fn the_morning_is_called_once_at_six_from_one_second_before_to_one_second_after_whatever_the_split() {
    let start = SIX - 1;
    let whole = run(start, &[3]);
    let day = whole.2.day();
    let six = day * GameTime::DAY + SIX;
    assert_eq!(whole.0, vec![(six, "minute"), (six, "morning")], "one minute and one morning, both at 06:00:00");
    for splits in [&[1u32, 1, 1][..], &[2, 1], &[1, 2], &[1, 1, 1, 0]] {
        assert_eq!(run(start, splits), whole, "splits {splits:?}");
    }
}

#[test]
fn a_morning_is_not_called_at_the_minutes_around_it() {
    let (calls, _, _) = run(SIX - 61, &[122]);
    let minutes: Vec<&(u64, &str)> = calls.iter().filter(|c| c.1 == "minute").collect();
    assert_eq!(minutes.len(), 3, "05:59:00, 06:00:00 and 06:01:00 are minutes: {calls:?}");
    assert_eq!(calls.iter().filter(|c| c.1 == "morning").count(), 1, "{calls:?}");
}

#[test]
fn the_midnight_is_a_minute_and_no_morning_and_the_state_does_not_depend_on_the_split() {
    let start = 86_400 - 2;
    let whole = run(start, &[4]);
    let midnight = (whole.2.day()) * GameTime::DAY;
    assert!(whole.0.contains(&(midnight, "minute")), "{:?}", whole.0);
    assert!(!whole.0.iter().any(|c| c.1 == "morning"), "{:?}", whole.0);
    for splits in [&[1u32, 1, 1, 1][..], &[2, 2], &[1, 3], &[3, 1]] {
        assert_eq!(run(start, splits), whole, "splits {splits:?}");
    }
}

#[test]
fn a_player_who_breaks_in_stops_the_jump_and_the_time_kept_is_the_time_that_ran() {
    let start = SIX - 90;
    let mut d = Driver::at(start);
    let began = d.sim.now();
    d.stop_after = Some(1);
    // A jump of 300 seconds from 05:58:30 is cut at the first minute, 05:59:00.
    assert!(!advance(&mut d, 300), "the jump was interrupted");
    let ran = d.sim.now().0 - began.0;
    assert_eq!(ran, 30, "the first minute border");
    assert_eq!(d.calls, vec![(began.0 + 30, "minute")]);
    // The same span run plainly on the same data gives the same state.
    let mut plain = Driver::at(start);
    plain.sim.advance(ran as u32);
    assert_eq!(plain.sim.hash(), d.sim.hash());
    assert_eq!(plain.sim.now(), d.sim.now());
    // Already paused at the start: nothing runs.
    let mut stopped = Driver::at(start);
    stopped.stop_after = Some(0);
    let (hash, now) = (stopped.sim.hash(), stopped.sim.now());
    assert!(!advance(&mut stopped, 100));
    assert_eq!((stopped.sim.hash(), stopped.sim.now()), (hash, now));
    assert!(stopped.calls.is_empty());
}

#[test]
fn the_morning_of_a_resumed_jump_comes_once_when_it_is_cut_before_six_and_finished_after() {
    let start = SIX - 90;
    let whole = run(start, &[200]);
    // Cut at the first minute by the player, then the rest of the jump (170 seconds) is run: the same calls overall.
    let mut d = Driver::at(start);
    d.stop_after = Some(1);
    assert!(!advance(&mut d, 200));
    d.stop_after = None;
    assert!(advance(&mut d, 200 - 30));
    assert_eq!((d.calls, d.sim.hash(), d.sim.now()), whole);
}
