//! The wall-clock samples of `--timing` (moved out of `main.rs`).

/// Wall-clock samples of one kind of step, in microseconds. At most `Samples::CAP` are kept:
/// when the buffer is full every second sample is dropped and the stride doubles. The count,
/// the total and the maximum are exact whatever was dropped.
#[derive(Default)]
pub(crate) struct Samples {
    pub(crate) kept: Vec<u64>,
    pub(crate) stride: u64,
    pub(crate) seen: u64,
    pub(crate) total_us: u64,
    pub(crate) max_us: u64,
}

impl Samples {
    pub(crate) const CAP: usize = 200_000;

    pub(crate) fn push(&mut self, us: u64) {
        if self.stride == 0 { self.stride = 1; }
        if self.seen.is_multiple_of(self.stride) {
            if self.kept.len() == Self::CAP {
                let mut i = 0;
                self.kept.retain(|_| { i += 1; i % 2 == 1 });
                self.stride *= 2;
            }
            if self.seen.is_multiple_of(self.stride) { self.kept.push(us); }
        }
        self.seen += 1;
        self.total_us += us;
        self.max_us = self.max_us.max(us);
    }

    /// The line `timing unit=.. n=.. p50_us=.. p95_us=.. p99_us=.. max_us=.. total_ms=..`.
    pub(crate) fn line(&self, unit: &str) -> String {
        let mut sorted = self.kept.clone();
        sorted.sort_unstable();
        format!(
            "timing unit={unit} n={} p50_us={} p95_us={} p99_us={} max_us={} total_ms={}",
            self.seen, percentile(&sorted, 50), percentile(&sorted, 95), percentile(&sorted, 99), self.max_us, self.total_us / 1000
        )
    }
}

/// The nearest-rank percentile of an ascending slice (`p` in 1 to 100); 0 when empty.
pub(crate) fn percentile(sorted: &[u64], p: u64) -> u64 {
    if sorted.is_empty() { return 0; }
    let rank = (p * sorted.len() as u64).div_ceil(100).clamp(1, sorted.len() as u64);
    sorted[rank as usize - 1]
}

/// The clock of `--timing`. A game-minute sample runs from the end of the previous tick (or the
/// start of an advance) to the end of this minute's life tick: the simulation's advance to the
/// minute, the happenings it resolved, and the town's tick. The morning is timed apart.
pub(crate) struct Timing {
    pub(crate) mark: std::time::Instant,
    pub(crate) minutes: Samples,
    pub(crate) mornings: Samples,
}
