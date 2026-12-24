//! Work on the rows of a picture shared out among a few threads. What a row gets depends on no other row, so the picture
//! is the same whatever their number. Only drawing uses this: the simulation runs on one thread.

use std::ops::Range;

/// The most threads a frame is drawn with.
const MOST: usize = 6;
/// The fewest rows worth a thread.
const FEWEST: i32 = 64;

/// How many threads this machine draws with: half of what it has, so that the rest of the machine stays free.
fn threads() -> usize {
    static COUNT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *COUNT.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, MOST)))
}

/// `h` rows cut into bands, one for a thread, in order from the top. More bands than threads would only cost: the rows
/// of a frame are much alike.
pub(crate) fn rows(h: i32) -> Vec<Range<i32>> {
    let n = (threads() as i32).min(h / FEWEST).max(1);
    (0..n).map(|i| h * i / n..h * (i + 1) / n).collect()
}

/// Runs `work` on each of `bands`, the last on this thread and each of the others on its own.
pub(crate) fn each<T: Send>(mut bands: Vec<T>, work: impl Fn(T) + Sync) {
    let Some(last) = bands.pop() else { return };
    std::thread::scope(|s| {
        for band in bands {
            s.spawn(|| work(band));
        }
        work(last);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bands_hold_every_row_once() {
        for h in [0, 1, 63, 64, 459, 918, 1080] {
            let bands = rows(h);
            assert_eq!(bands.first().map(|b| b.start), Some(0));
            assert_eq!(bands.last().map(|b| b.end), Some(h));
            assert!(bands.windows(2).all(|b| b[0].end == b[1].start), "{h}: {bands:?}");
        }
    }

    #[test]
    fn each_band_is_worked_on_once() {
        let mut out = [0u8; 100];
        each(out.chunks_mut(30).collect(), |part| part.iter_mut().for_each(|p| *p += 1));
        assert_eq!(out, [1; 100]);
    }
}
