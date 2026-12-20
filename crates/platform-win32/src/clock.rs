//! The clock of the adapter, backed by the Windows performance counter.

use super::*;

/// A clock backed by the Windows performance counter.
pub struct Win32Clock {
    start: i64,
    freq: i64,
}

impl Win32Clock {
    /// Creates a clock that reads zero now.
    pub fn new() -> Self {
        let (mut start, mut freq) = (0i64, 1i64);
        unsafe {
            QueryPerformanceFrequency(&mut freq);
            QueryPerformanceCounter(&mut start);
        }
        Win32Clock { start, freq: freq.max(1) }
    }
}

impl Default for Win32Clock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for Win32Clock {
    fn micros(&self) -> u64 {
        let mut now = 0i64;
        unsafe { QueryPerformanceCounter(&mut now) };
        let ticks = (now - self.start).max(0) as u128;
        (ticks * 1_000_000 / self.freq as u128) as u64
    }

    fn sleep(&self, micros: u64) {
        let target = self.micros() + micros;
        std::thread::sleep(std::time::Duration::from_micros(micros));
        // Sleep may wake early on a coarse timer; finish the wait by yielding.
        while self.micros() < target {
            std::thread::yield_now();
        }
    }
}
