//! A small integer-only synthesizer: four voices, three waves, a few sound recipes.
#![forbid(unsafe_code)]

/// Samples per second of everything this crate produces.
pub const RATE: u32 = 22050;

/// Phase steps per sample for MIDI notes 120 to 131, the top octave.
const TOP_STEPS: [u32; 12] = [
    1630727614, 1727695724, 1830429858, 1939272882, 2054588048, 2176760211, 2306197109,
    2443330725, 2588618730, 2742546010, 2905626283, 3078403812,
];

/// Peak amplitude of one voice at full volume.
const PEAK: i64 = 8192;

/// The shape of a voice's wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    /// A square wave.
    Square,
    /// A triangle wave.
    Triangle,
    /// Shift-register noise.
    Noise,
}

/// One sound: a wave at a pitch for a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    /// The wave shape.
    pub wave: Wave,
    /// MIDI note number, 0 to 127. 69 is the A above middle C, 440 Hz.
    pub pitch: u8,
    /// Length in samples.
    pub frames: u32,
    /// 0 to 255.
    pub volume: u8,
    /// Fade evenly to silence over the length.
    pub decay: bool,
}

#[derive(Clone, Copy)]
struct Voice {
    note: Note,
    pos: u32,
    phase: u32,
    step: u32,
    lfsr: u16,
}

/// Four voices mixed into one mono stream.
pub struct Synth {
    voices: [Option<Voice>; 4],
}

impl Default for Synth {
    fn default() -> Self {
        Self::new()
    }
}

fn phase_step(pitch: u8) -> u32 {
    let p = pitch.min(127) as usize;
    let octave = (p / 12) as u32;
    TOP_STEPS[p % 12] >> (10 - octave)
}

impl Voice {
    fn sample(&mut self) -> i32 {
        let raw: i64 = match self.note.wave {
            Wave::Square => {
                if self.phase & 0x8000_0000 != 0 {
                    32767
                } else {
                    -32767
                }
            }
            Wave::Triangle => {
                let x = (self.phase >> 16) as i64;
                if x < 32768 {
                    x * 2 - 32768
                } else {
                    (65535 - x) * 2 - 32768
                }
            }
            Wave::Noise => {
                if self.lfsr & 1 != 0 {
                    32767
                } else {
                    -32767
                }
            }
        };
        let mut amp = PEAK * self.note.volume as i64;
        if self.note.decay {
            amp = amp * (self.note.frames - self.pos) as i64 / self.note.frames as i64;
        }
        let out = (raw * amp / (255 * 32768)) as i32;
        let (next, carry) = self.phase.overflowing_add(self.step);
        self.phase = next;
        if carry {
            let bit = (self.lfsr ^ (self.lfsr >> 1)) & 1;
            self.lfsr = (self.lfsr >> 1) | (bit << 14);
        }
        self.pos += 1;
        out
    }
}

impl Synth {
    /// Makes a synthesizer with every voice silent.
    pub fn new() -> Self {
        Synth { voices: [None; 4] }
    }

    /// Starts a note on a voice (0 to 3), replacing what plays there. Other voice numbers are ignored.
    pub fn play(&mut self, voice: usize, note: Note) {
        if let Some(slot) = self.voices.get_mut(voice) {
            *slot = Some(Voice {
                note,
                pos: 0,
                phase: 0,
                step: phase_step(note.pitch),
                lfsr: 0x7fff,
            });
        }
    }

    /// True while the voice is sounding.
    pub fn busy(&self, voice: usize) -> bool {
        matches!(self.voices.get(voice), Some(Some(v)) if v.pos < v.note.frames)
    }

    /// Writes the next samples into `out`: the voices mixed and clipped to the range of i16.
    pub fn render(&mut self, out: &mut [i16]) {
        for s in out.iter_mut() {
            let mut sum = 0i32;
            for slot in self.voices.iter_mut() {
                if let Some(v) = slot {
                    if v.pos < v.note.frames {
                        sum += v.sample();
                    } else {
                        *slot = None;
                    }
                }
            }
            *s = sum.clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        }
    }
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A soft step. A hurried one is shorter and higher.
pub fn footstep(hurried: bool) -> Note {
    Note {
        wave: Wave::Noise,
        pitch: if hurried { 48 } else { 36 },
        frames: if hurried { 900 } else { 1500 },
        volume: 120,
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
