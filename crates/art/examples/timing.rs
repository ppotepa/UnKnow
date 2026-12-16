//! Times the figure and the portrait of one person at each native size (5G5): 1000 draws of each,
//! after a warm-up, and prints the mean microseconds per draw. Run it in release: `cargo run --release -p art --example timing`. The times are the machine's, not
//! the game's; they compare the sizes with each other.

use art::people::Facing;
use art::{draw, Leaf};
use std::hint::black_box;
use std::time::Instant;

/// Draws per measurement, after `WARM` untimed draws.
const RUNS: u32 = 1000;
const WARM: u32 = 50;
/// The native sizes, the figure's; the portrait is drawn at twice the size, as the game does.
const SIZES: [i32; 5] = [16, 24, 32, 48, 64];

/// Mean microseconds per call of `f`, over `RUNS` calls after `WARM`.
fn mean_us(mut f: impl FnMut()) -> f64 {
    for _ in 0..WARM {
        f();
    }
    let start = Instant::now();
    for _ in 0..RUNS {
        f();
    }
    start.elapsed().as_secs_f64() * 1e6 / RUNS as f64
}

fn main() {
    println!("native size, figure us per draw, portrait (2x size) us per draw");
    for size in SIZES {
        let fig = mean_us(|| {
            black_box(draw(Leaf::Figure(Facing::Down, 0), black_box(1), black_box(size)));
        });
        let por = mean_us(|| {
            black_box(draw(Leaf::Portrait, black_box(1), black_box(size)));
        });
        println!("{size}, {fig:.1}, {por:.1}");
    }
}
