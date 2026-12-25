//! A sleeper settled on a bed: the body sinks to the mattress over its whole length, the head lies up on the pillow.

/// The width of a slice along the bed, in heights of a grown person.
const SLICE: f64 = 0.04;

/// How far the pillow holds the body up at `z`: all of it under the head, nothing from the shoulders down.
fn support(z: f64, head: f64, rise: f64) -> f64 {
    let t = (1.0 - (z - head - 0.09) / 0.14).clamp(0.0, 1.0);
    rise * t * t * (3.0 - 2.0 * t)
}

/// The mattress and the pillow under a lying body whose head is at `head` along the bed (toward the feet is up).
pub(super) struct Settle {
    head: f64,
    rise: f64,
    from: f64,
    gap: Vec<f64>,
}

impl Settle {
    /// Measures how far each slice of the body is from what it lies on. `rise`: the pillow over the mattress.
    pub fn new(body: impl Iterator<Item = [f64; 3]> + Clone, head: f64, rise: f64) -> Settle {
        let from = body.clone().map(|p| p[2]).fold(f64::MAX, f64::min);
        let to = body.clone().map(|p| p[2]).fold(f64::MIN, f64::max);
        let slices = ((to - from) / SLICE) as usize + 1;
        let mut low = vec![f64::MAX; slices];
        for p in body {
            let n = ((p[2] - from) / SLICE) as usize;
            low[n] = low[n].min(p[1] - support(p[2], head, rise));
        }
        // the body is soft, not broken: what one slice sinks, the next ones sink with it
        let gap = (0..slices)
            .map(|n| {
                let near = &low[n.saturating_sub(1)..(n + 2).min(slices)];
                let all: Vec<f64> = near.iter().copied().filter(|x| *x < f64::MAX).collect();
                all.iter().sum::<f64>() / all.len().max(1) as f64
            })
            .collect();
        Settle { head, rise, from, gap }
    }

    /// Where a place of the body comes to lie.
    pub fn put(&self, p: [f64; 3]) -> [f64; 3] {
        let at = ((p[2] - self.from) / SLICE - 0.5).clamp(0.0, (self.gap.len() - 1) as f64);
        let n = at as usize;
        let next = (n + 1).min(self.gap.len() - 1);
        let gap = self.gap[n] + (self.gap[next] - self.gap[n]) * (at - n as f64);
        [p[0], (p[1] - gap).max(support(p[2], self.head, self.rise)), p[2]]
    }
}
