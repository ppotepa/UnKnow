//! The music clock: fixed-point tempo, ticks, rows, beats, bars and phrases. Packet SEQ.

use crate::RATE;

/// Ticks in one row. Effects (arpeggio, vibrato, slide) step once a tick.
pub const TICKS_PER_ROW: u32 = 6;

/// Bars in one phrase.
pub const BARS_PER_PHRASE: u32 = 4;

/// Fractional bits of the sample clock (16.16 fixed point).
const FRAC: u32 = 16;

/// Samples per minute at a tempo of 1 BPM × 256: `RATE × 60 × 256`.
const SAMPLES_PER_MINUTE_256: u64 = RATE as u64 * 60 * 256;

/// Slowest tempo accepted, 1 BPM × 256.
const MIN_TEMPO: u32 = 256;

/// Fastest tempo accepted, 1000 BPM × 256.
const MAX_TEMPO: u32 = 1000 * 256;

/// Most rows per beat and beats per bar accepted.
const MAX_METER: u8 = 16;

/// Where the clock is. All counts start at 0 when the clock is made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Position {
    /// Ticks since the start.
    pub tick: u64,
    /// Rows since the start.
    pub row: u64,
    /// Beat within the bar, 0 to `beats_per_bar - 1`.
    pub beat: u8,
    /// Bars since the start.
    pub bar: u32,
}

/// A clock that turns samples into ticks at a tempo, with tempo glides.
///
/// Tempo is BPM × 256. Samples per tick are kept in 16.16 fixed point with an accumulator,
/// so the clock never drifts: at 120 BPM with 4 rows per beat and 4 beats per bar, 100 bars
/// are exactly 100 × 44,100 samples.
#[derive(Clone, Debug)]
pub struct Clock {
    /// Tempo now, BPM × 256.
    bpm256: u32,
    /// Rows per beat in force.
    rows_per_beat: u8,
    /// Beats per bar in force.
    beats_per_bar: u8,
    /// A meter asked for, taking effect at the next row.
    pending: Option<(u8, u8)>,
    /// Tick counter.
    tick: u64,
    /// Row counter.
    row: u64,
    /// Tick within the row, 0 to `TICKS_PER_ROW - 1`.
    tick_in_row: u32,
    /// Row within the beat, 0 to `rows_per_beat - 1`.
    row_in_beat: u8,
    /// Beat within the bar, 0 to `beats_per_bar - 1`.
    beat: u8,
    /// Bar counter.
    bar: u32,
    /// Tempo at the start of the glide.
    glide_from: u32,
    /// Tempo the glide ends at.
    glide_target: u32,
    /// Ticks the glide takes in all; 0 when no glide runs.
    glide_total: u64,
    /// Ticks of the glide done so far.
    glide_done: u64,
    /// Denominator of the tick length in force: BPM × 256 × rows per beat × ticks per row.
    den: u64,
    /// Carry of the tick length, in units of 1/`den` of a 1/65536 sample.
    acc: u64,
    /// Sample time at which the current tick ends, in 16.16 fixed point.
    end_fp: u64,
    /// Samples advanced so far.
    now: u64,
}

impl Clock {
    /// A clock at `bpm256` (BPM × 256), with rows per beat and beats per bar of the meter.
    ///
    /// The tempo is clamped to 1 to 1000 BPM and the meter to 1 to 16 rows or beats.
    pub fn new(bpm256: u32, rows_per_beat: u8, beats_per_bar: u8) -> Self {
        let (rows_per_beat, beats_per_bar) = clamp_meter(rows_per_beat, beats_per_bar);
        let mut clock = Clock {
            bpm256: bpm256.clamp(MIN_TEMPO, MAX_TEMPO),
            rows_per_beat,
            beats_per_bar,
            pending: None,
            tick: 0,
            row: 0,
            tick_in_row: 0,
            row_in_beat: 0,
            beat: 0,
            bar: 0,
            glide_from: 0,
            glide_target: 0,
            glide_total: 0,
            glide_done: 0,
            den: 0,
            acc: 0,
            end_fp: 0,
            now: 0,
        };
        clock.end_fp = clock.tick_fp();
        clock
    }

    /// Changes the meter from the next row on; counts of bars go on from where they are.
    pub fn set_meter(&mut self, rows_per_beat: u8, beats_per_bar: u8) {
        self.pending = Some(clamp_meter(rows_per_beat, beats_per_bar));
    }

    /// Tempo now, BPM × 256.
    pub fn tempo(&self) -> u32 {
        self.bpm256
    }

    /// Glides the tempo linearly to `bpm256` over `beats` beats (0 = at once). The new
    /// tempo is reached exactly on a beat boundary.
    pub fn glide(&mut self, bpm256: u32, beats: u32) {
        let target = bpm256.clamp(MIN_TEMPO, MAX_TEMPO);
        if beats == 0 {
            self.bpm256 = target;
            self.glide_total = 0;
            return;
        }
        // The first boundary is the next beat; each further beat adds a whole beat of ticks.
        let total =
            u64::from(self.ticks_to_beat()) + u64::from(beats - 1) * u64::from(self.beat_ticks());
        self.glide_from = self.bpm256;
        self.glide_target = target;
        self.glide_total = total;
        self.glide_done = 0;
    }

    /// Samples from now until the next tick starts (at least 1).
    pub fn samples_to_tick(&self) -> u32 {
        let left = self.end_samples().saturating_sub(self.now).max(1);
        u32::try_from(left).unwrap_or(u32::MAX)
    }

    /// Advances the clock by `n` samples, `n <= samples_to_tick()`. Returns true when this
    /// reaches the start of a new tick; the position then names that new tick.
    pub fn advance(&mut self, n: u32) -> bool {
        debug_assert!(n <= self.samples_to_tick(), "advance past the next tick");
        self.now += u64::from(n.min(self.samples_to_tick()));
        if self.now < self.end_samples() {
            return false;
        }
        self.enter_tick();
        true
    }

    /// The position of the current tick.
    pub fn position(&self) -> Position {
        Position {
            tick: self.tick,
            row: self.row,
            beat: self.beat,
            bar: self.bar,
        }
    }

    /// True when the current tick is the first of a row.
    pub fn row_start(&self) -> bool {
        self.tick_in_row == 0
    }

    /// Rows per beat and beats per bar now.
    pub fn meter(&self) -> (u8, u8) {
        (self.rows_per_beat, self.beats_per_bar)
    }

    /// Ticks from the current tick to the start of the next beat (1 to a beat's ticks).
    pub fn ticks_to_beat(&self) -> u32 {
        u32::from(self.rows_per_beat - self.row_in_beat) * TICKS_PER_ROW - self.tick_in_row
    }

    /// Ticks from the current tick to the start of the next bar.
    pub fn ticks_to_bar(&self) -> u32 {
        self.ticks_to_beat() + u32::from(self.beats_per_bar - self.beat - 1) * self.beat_ticks()
    }

    /// Ticks from the current tick to the start of the next phrase (`BARS_PER_PHRASE` bars).
    pub fn ticks_to_phrase(&self) -> u32 {
        let bars_left = BARS_PER_PHRASE - self.bar % BARS_PER_PHRASE;
        self.ticks_to_bar() + (bars_left - 1) * self.bar_ticks()
    }

    /// Ticks in one beat at the meter in force.
    fn beat_ticks(&self) -> u32 {
        u32::from(self.rows_per_beat) * TICKS_PER_ROW
    }

    /// Ticks in one bar at the meter in force.
    fn bar_ticks(&self) -> u32 {
        self.beat_ticks() * u32::from(self.beats_per_bar)
    }

    /// Sample index at which the current tick ends (rounded up to a whole sample).
    fn end_samples(&self) -> u64 {
        (self.end_fp + (1 << FRAC) - 1) >> FRAC
    }

    /// Length of the next tick in 1/65536 samples, from the tempo and meter now. The carry
    /// keeps the sum over many ticks exact to within one unit.
    fn tick_fp(&mut self) -> u64 {
        let den =
            u64::from(self.bpm256) * u64::from(self.rows_per_beat) * u64::from(TICKS_PER_ROW);
        if den != self.den {
            // The carry is a fraction of the old denominator; keep that fraction.
            self.acc = self.acc.checked_mul(den).and_then(|v| v.checked_div(self.den)).unwrap_or(0);
            self.den = den;
        }
        let x = SAMPLES_PER_MINUTE_256 << FRAC;
        let mut len = x / den;
        self.acc += x % den;
        if self.acc >= den {
            self.acc -= den;
            len += 1;
        }
        len
    }

    /// Moves the clock onto the next tick, applying a pending meter at a row start and one
    /// step of a glide.
    fn enter_tick(&mut self) {
        self.tick += 1;
        self.tick_in_row += 1;
        if self.tick_in_row == TICKS_PER_ROW {
            self.tick_in_row = 0;
            self.enter_row();
        }
        self.glide_step();
        let len = self.tick_fp();
        self.end_fp += len;
    }

    /// Counts a new row: applies a pending meter, then moves the row and beat counters.
    fn enter_row(&mut self) {
        self.row += 1;
        if let Some((rows, beats)) = self.pending.take() {
            self.rows_per_beat = rows;
            self.beats_per_bar = beats;
            // A smaller meter ends the beat or bar that is under way at its last row or beat.
            self.row_in_beat = self.row_in_beat.min(rows - 1);
            self.beat = self.beat.min(beats - 1);
        }
        self.row_in_beat += 1;
        if self.row_in_beat >= self.rows_per_beat {
            self.row_in_beat = 0;
            self.beat += 1;
            if self.beat >= self.beats_per_bar {
                self.beat = 0;
                self.bar += 1;
            }
        }
    }

    /// Takes one tick's step of the glide, if one runs. The last step lands on the target.
    fn glide_step(&mut self) {
        if self.glide_total == 0 {
            return;
        }
        self.glide_done += 1;
        if self.glide_done >= self.glide_total {
            self.bpm256 = self.glide_target;
            self.glide_total = 0;
            return;
        }
        let from = i64::from(self.glide_from);
        let span = i64::from(self.glide_target) - from;
        let step = span * self.glide_done as i64 / self.glide_total as i64;
        self.bpm256 = u32::try_from(from + step).unwrap_or(self.glide_target);
    }
}

/// Clamps rows per beat and beats per bar to 1 to `MAX_METER`.
fn clamp_meter(rows_per_beat: u8, beats_per_bar: u8) -> (u8, u8) {
    (rows_per_beat.clamp(1, MAX_METER), beats_per_bar.clamp(1, MAX_METER))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Advances the clock by `ticks` ticks, checking each step enters a tick; returns the
    /// samples taken.
    fn run_ticks(clock: &mut Clock, ticks: u64) -> u64 {
        let mut total = 0u64;
        let target = clock.position().tick + ticks;
        while clock.position().tick < target {
            let n = clock.samples_to_tick();
            assert!(n >= 1);
            total += u64::from(n);
            assert!(clock.advance(n));
        }
        total
    }

    #[test]
    fn hundred_bars_at_120_are_exact() {
        let mut clock = Clock::new(120 * 256, 4, 4);
        let total = run_ticks(&mut clock, 100 * 4 * 4 * 6);
        assert_eq!(total, 4_410_000);
        let p = clock.position();
        assert_eq!((p.bar, p.beat, p.row), (100, 0, 1600));
    }

    #[test]
    fn drift_at_133_over_a_thousand_bars_is_at_most_one_sample() {
        let mut clock = Clock::new(133 * 256, 4, 4);
        let ticks = 1000 * 4 * 4 * 6;
        let total = run_ticks(&mut clock, ticks);
        // Exact value: ticks × RATE × 60 × 256 / (133 × 256 × 4 × 6), rounded down.
        let num = u128::from(ticks) * u128::from(RATE) * 60 * 256;
        let den = u128::from(133u32 * 256 * 4 * 6);
        let exact = u64::try_from(num / den).unwrap();
        assert!(total.abs_diff(exact) <= 1, "total {total}, exact {exact}");
    }

    #[test]
    fn glide_reaches_target_at_the_fourth_beat() {
        let mut clock = Clock::new(100 * 256, 4, 4);
        clock.glide(160 * 256, 4);
        run_ticks(&mut clock, 48);
        // Halfway through a linear glide of 96 ticks.
        assert_eq!(clock.tempo(), 130 * 256);
        run_ticks(&mut clock, 47);
        assert!(clock.tempo() < 160 * 256);
        run_ticks(&mut clock, 1);
        let p = clock.position();
        assert_eq!((p.tick, p.beat, p.bar), (96, 0, 1));
        assert_eq!(clock.tempo(), 160 * 256);
    }

    #[test]
    fn glide_of_zero_beats_is_at_once() {
        let mut clock = Clock::new(100 * 256, 4, 4);
        clock.glide(140 * 256, 0);
        assert_eq!(clock.tempo(), 140 * 256);
    }

    #[test]
    fn boundaries_at_tick_zero() {
        let clock = Clock::new(120 * 256, 4, 4);
        assert_eq!(clock.ticks_to_beat(), 24);
        assert_eq!(clock.ticks_to_bar(), 96);
        assert_eq!(clock.ticks_to_phrase(), 384);
    }

    #[test]
    fn boundaries_mid_beat() {
        let mut clock = Clock::new(120 * 256, 4, 4);
        run_ticks(&mut clock, 30);
        assert_eq!(clock.ticks_to_beat(), 18);
        assert_eq!(clock.ticks_to_bar(), 66);
        assert_eq!(clock.ticks_to_phrase(), 354);
    }

    #[test]
    fn row_starts_every_six_ticks() {
        let mut clock = Clock::new(120 * 256, 4, 4);
        for tick in 0..60u64 {
            assert_eq!(clock.position().tick, tick);
            assert_eq!(clock.row_start(), tick % 6 == 0);
            run_ticks(&mut clock, 1);
        }
    }

    #[test]
    fn meter_changes_from_the_next_row() {
        let mut clock = Clock::new(120 * 256, 4, 4);
        clock.set_meter(3, 4);
        assert_eq!(clock.meter(), (4, 4));
        run_ticks(&mut clock, 17);
        assert_eq!(clock.position().beat, 0);
        run_ticks(&mut clock, 1);
        assert_eq!(clock.position().beat, 1);
        assert_eq!(clock.meter(), (3, 4));
        assert_eq!(clock.ticks_to_beat(), 18);
    }
}
