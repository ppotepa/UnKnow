//! A small integer-only synthesizer, a sequencer and dynamic music made of eight themes.
//!
//! The plan is [docs/music-knowledge.md](../../../docs/music-knowledge.md).
#![forbid(unsafe_code)]

pub mod music;
pub mod score;
pub mod seq;
pub mod synth;
pub mod themes;

pub use music::{Cue, Music, Playing, Quantum};
pub use score::ThemeId;
pub use synth::{table, Instrument, Note, Synth, Wave, VOICES};

/// Samples per second of everything this crate produces.
pub const RATE: u32 = 22050;

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A soft step. A hurried one is shorter and higher. Its level sits at the music's
/// (`music::DEFAULT_VOLUME`), so that a walk does not drum over the score.
pub fn footstep(hurried: bool) -> Note {
    Note {
        wave: Wave::Noise,
        pitch: if hurried { 48 } else { 36 },
        frames: if hurried { 900 } else { 1500 },
        volume: 60,
        decay: true,
    }
}

/// A short blip for a spoken line. The pitch varies with `seed` over about an octave.
pub fn blip(seed: u32) -> Note {
    Note {
        wave: Wave::Square,
        pitch: 66 + (mix(seed as u64) % 13) as u8,
        frames: 1100,
        volume: 90,
        decay: true,
    }
}

/// The note at `step` of a slow background line. `tension` runs from 0 (calm) to 65535 (tense).
/// A calm line picks from a major pentatonic scale in a middle octave. As tension rises, notes
/// are more often drawn from a darker set that includes a minor second and a tritone above the
/// same root, and sit lower. `seed` varies the line from town to town.
///
/// The root is pitch class `seed % 12`, placed at MIDI `60 + seed % 12`.
pub fn ambient(step: u32, tension: u16, seed: u64) -> Note {
    const CALM: [u8; 5] = [0, 2, 4, 7, 9];
    const DARK: [u8; 6] = [1, 6, 1, 6, 3, 8];
    let root = 60 + (seed % 12) as u8;
    let h = mix(seed ^ (step as u64).wrapping_mul(0x2545_f491_4f6c_dd1d));
    let dark = ((h & 0xffff) as u32) < tension as u32;
    let pick = (h >> 16) as usize;
    let pitch = if dark {
        root + DARK[pick % DARK.len()] - 12
    } else {
        root + CALM[pick % CALM.len()]
    };
    Note {
        wave: Wave::Triangle,
        pitch,
        frames: RATE / 2,
        volume: 70,
        decay: true,
    }
}

/// What a test hears in rendered samples: the pitch of a note and its level. Floating point,
/// so for tests only.
#[cfg(test)]
pub(crate) mod hear {
    use crate::RATE;

    /// The samples as numbers around their mean.
    fn centred(samples: &[i16]) -> Vec<f64> {
        let mean = samples.iter().map(|&v| f64::from(v)).sum::<f64>() / samples.len().max(1) as f64;
        samples.iter().map(|&v| f64::from(v) - mean).collect()
    }

    /// How alike `x` is to itself `lag` samples later over `n` samples: 1 for a wave that repeats.
    fn alike(x: &[f64], lag: usize, n: usize) -> f64 {
        let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
        for i in 0..n {
            let (a, b) = (x[i], x[i + lag]);
            ab += a * b;
            aa += a * a;
            bb += b * b;
        }
        if aa > 0.0 && bb > 0.0 {
            ab / (aa * bb).sqrt()
        } else {
            0.0
        }
    }

    /// The frequency of a MIDI note in Hz, by equal temperament from A at 440.
    pub fn hz(midi: f64) -> f64 {
        440.0 * 2f64.powf((midi - 69.0) / 12.0)
    }

    /// How many cents the rendered note is above the MIDI note `midi`. The period is found by
    /// autocorrelation: first near one period of the note (within a semitone), then at twice
    /// that lag and twice again up to about `periods` periods, which makes the answer fine.
    /// `samples` must hold twice that many periods.
    pub fn cents_off(samples: &[i16], midi: f64, periods: usize) -> f64 {
        let x = centred(samples);
        let want = f64::from(RATE) / hz(midi);
        let mut times = 1usize;
        while times * 2 <= periods && ((times * 2) as f64 + 1.0) * want * 2.0 < x.len() as f64 {
            times *= 2;
        }
        let top = ((times as f64 + 0.5) * want).ceil() as usize + 2;
        let n = x.len() - top;
        let best = |lo: usize, hi: usize| (lo.max(1)..=hi).max_by(|&a, &b| alike(&x, a, n).total_cmp(&alike(&x, b, n))).unwrap();
        let mut lag = best((want * 0.94).floor() as usize, (want * 1.06).ceil() as usize);
        let half = ((want * 0.4) as usize).max(1);
        let mut m = 1;
        while m < times {
            lag = best(2 * lag - half, 2 * lag + half);
            m *= 2;
        }
        let (a, b, c) = (alike(&x, lag - 1, n), alike(&x, lag, n), alike(&x, lag + 1, n));
        let bend = a - 2.0 * b + c;
        let fine = if bend < 0.0 { 0.5 * (a - c) / bend } else { 0.0 };
        let period = (lag as f64 + fine) / m as f64;
        1200.0 * (want / period).log2()
    }

    /// How strongly the note repeats after half and after a third of its period, as the larger
    /// of the two autocorrelations (-1 to 1), from the strength of its first 24 harmonics over
    /// the first 4096 samples. Near 1 means the ear hears it an octave (or a twelfth) above the
    /// written note: its first partial is nearly missing.
    pub fn repeats_sooner(samples: &[i16], midi: f64) -> f64 {
        let x = centred(&samples[..samples.len().min(4096)]);
        let f = hz(midi);
        let count = ((f64::from(RATE) * 0.47 / f) as usize).clamp(1, 24);
        let n = x.len() as f64;
        let power: Vec<f64> = (1..=count)
            .map(|k| {
                let w = std::f64::consts::TAU * f * k as f64 / f64::from(RATE);
                let (mut re, mut im) = (0.0, 0.0);
                for (i, &v) in x.iter().enumerate() {
                    // A Hann window, so that a partial a little off its place still counts.
                    let hann = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n).cos();
                    re += v * hann * (w * i as f64).cos();
                    im += v * hann * (w * i as f64).sin();
                }
                re * re + im * im
            })
            .collect();
        let all: f64 = power.iter().sum();
        let after = |part: f64| power.iter().enumerate().map(|(i, p)| p * (std::f64::consts::TAU * (i + 1) as f64 / part).cos()).sum::<f64>() / all.max(1e-9);
        after(2.0).max(after(3.0))
    }

    /// The level of samples in dB below full scale (RMS).
    pub fn dbfs(samples: &[i16]) -> f64 {
        let sum: f64 = samples.iter().map(|&v| f64::from(v) * f64::from(v)).sum();
        10.0 * (sum / samples.len().max(1) as f64 / (32768.0 * 32768.0)).max(1e-12).log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(wave: Wave, pitch: u8, frames: u32, decay: bool) -> Note {
        Note { wave, pitch, frames, volume: 255, decay }
    }

    fn render_one(n: Note, len: usize) -> Vec<i16> {
        let mut s = Synth::new();
        s.play(0, n);
        let mut out = vec![0i16; len];
        s.render(&mut out);
        out
    }

    fn crossings(v: &[i16]) -> usize {
        v.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count()
    }

    #[test]
    fn silence_is_zeros() {
        let mut s = Synth::new();
        let mut out = [7i16; 100];
        s.render(&mut out);
        assert!(out.iter().all(|&x| x == 0));
    }

    #[test]
    fn square_pitch() {
        let a = crossings(&render_one(note(Wave::Square, 69, RATE, false), RATE as usize));
        assert!((431..=449).contains(&a), "{a}");
        let b = crossings(&render_one(note(Wave::Square, 81, RATE, false), RATE as usize));
        assert!(b > a * 2 - 10 && b < a * 2 + 10, "{b}");
    }

    #[test]
    fn decay_and_busy() {
        let n = note(Wave::Triangle, 60, 5000, true);
        let out = render_one(n, 5000);
        let sum = |r: &[i16]| r.iter().map(|&x| (x as i64).abs()).sum::<i64>();
        assert!(sum(&out[..500]) > sum(&out[4500..]));
        let mut s = Synth::new();
        s.play(1, n);
        assert!(s.busy(1) && !s.busy(0) && !s.busy(9));
        let mut buf = vec![0i16; 4999];
        s.render(&mut buf);
        assert!(s.busy(1));
        s.render(&mut buf[..1]);
        assert!(!s.busy(1));
    }

    fn chord() -> Synth {
        let mut s = Synth::new();
        s.play(0, note(Wave::Square, 57, 3000, false));
        s.play(1, note(Wave::Triangle, 64, 3000, true));
        s.play(2, note(Wave::Noise, 60, 3000, false));
        s.play(3, note(Wave::Square, 72, 3000, false));
        s.play(7, note(Wave::Square, 72, 3000, false));
        s
    }

    #[test]
    fn chunking_is_invisible() {
        let mut a = vec![0i16; 1000];
        chord().render(&mut a);
        let mut b = vec![0i16; 1000];
        let mut s = chord();
        let mut at = 0;
        for len in [7, 64, 929] {
            s.render(&mut b[at..at + len]);
            at += len;
        }
        assert_eq!(a, b);
    }

    #[test]
    fn four_voices_stay_in_range() {
        let mut s = Synth::new();
        for v in 0..4 {
            s.play(v, note(Wave::Square, 60, 4000, false));
        }
        let mut out = vec![0i16; 4000];
        s.render(&mut out);
        let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
        assert!(peak > 16384 && peak <= 32768);
        assert!(out.iter().any(|&x| x < -16384) && out.iter().any(|&x| x > 16384));
    }

    #[test]
    fn deterministic() {
        let (mut a, mut b) = (vec![0i16; 500], vec![0i16; 500]);
        chord().render(&mut a);
        chord().render(&mut b);
        assert_eq!(a, b);
    }

    #[test]
    fn ambient_calm_and_tense() {
        let seed = 41u64;
        let root = (seed % 12) as i32;
        let pent = [0, 2, 4, 7, 9];
        let inside = |p: u8| pent.contains(&((p as i32 - root).rem_euclid(12)));
        let calm: Vec<u8> = (0..200).map(|s| ambient(s, 0, seed).pitch).collect();
        assert!(calm.iter().all(|&p| inside(p)));
        let tense: Vec<u8> = (0..200).map(|s| ambient(s, 65535, seed).pitch).collect();
        let outside = tense.iter().filter(|&&p| !inside(p)).count();
        assert!(outside * 5 >= 200, "{outside}");
        let mean = |v: &[u8]| v.iter().map(|&p| p as u32).sum::<u32>() * 1000 / v.len() as u32;
        assert!(mean(&tense) < mean(&calm));
    }

    #[test]
    fn footstep_and_blip() {
        let (s, h) = (footstep(false), footstep(true));
        assert!(h.frames < s.frames && h.pitch > s.pitch);
        let mut pitches: Vec<u8> = (0..32).map(|i| blip(i).pitch).collect();
        pitches.sort();
        pitches.dedup();
        assert!(pitches.len() >= 6, "{}", pitches.len());
    }
}
