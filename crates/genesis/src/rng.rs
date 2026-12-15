//! A small cursor over `kernel::rng`: every call is a pure draw with a counter.
use kernel::{chance, draw_below, draw_unit, Unit};

/// A numbered run of draws from one seed, stream and subject.
pub struct Rng {
    seed: u64,
    stream: u16,
    subject: u64,
    count: u64,
}

impl Rng {
    /// Starts a run for one subject (a person, the layout, a name).
    pub fn new(seed: u64, stream: u16, subject: u64) -> Self {
        Rng {
            seed,
            stream,
            subject,
            count: 0,
        }
    }

    /// A number below `n`.
    pub fn below(&mut self, n: u32) -> u32 {
        self.count += 1;
        draw_below(self.seed, self.stream, self.subject, self.count, 0, n)
    }

    /// A number from `lo` to `hi`, both included.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        lo + self.below((hi - lo + 1) as u32) as i32
    }

    /// True with the given chance in percent.
    pub fn percent(&mut self, p: u32) -> bool {
        self.below(100) < p
    }

    /// A random fraction.
    pub fn unit(&mut self) -> Unit {
        self.count += 1;
        draw_unit(self.seed, self.stream, self.subject, self.count, 0)
    }

    /// True with the given probability.
    pub fn chance(&mut self, p: Unit) -> bool {
        self.count += 1;
        chance(self.seed, self.stream, self.subject, self.count, 0, p)
    }

    /// The mean of two fractions, so the middle is more common.
    pub fn mean2(&mut self) -> Unit {
        let a = self.unit().0 as u32;
        let b = self.unit().0 as u32;
        Unit(((a + b) / 2) as u16)
    }

    /// One item of a table.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u32) as usize]
    }
}
