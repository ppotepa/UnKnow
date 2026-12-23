//! Voices: pulse, triangle and noise waves, envelopes, fine pitch and gain ramps.
//!
//! Voices 0 to 5 belong to the music (pulse, pulse, triangle, noise by convention, plus
//! two more for harmony and echoes); voices 6 and 7 to effects and stingers. The mix ends in
//! a master gain and an integer soft limiter, so eight loud voices never wrap.

mod dsp;
use dsp::*;

/// Phase steps per sample for MIDI notes 120 to 131, the top octave.
const TOP_STEPS: [u32; 12] = [
    1630727614, 1727695724, 1830429858, 1939272882, 2054588048, 2176760211, 2306197109,
    2443330725, 2588618730, 2742546010, 2905626283, 3078403812,
];

/// Peak amplitude of one voice at full volume.
const PEAK: i64 = 5400;

/// The built-in wave tables: 32 steps of 4 bits (0 to 15), in the order of `table`.
const TABLES: [[u8; 32]; 5] = [
    [8, 10, 13, 14, 15, 15, 14, 13, 12, 11, 10, 10, 10, 9, 9, 8, 8, 7, 6, 6, 5, 5, 5, 4, 3, 2, 1, 0, 0, 1, 2, 5],
    [8, 9, 11, 12, 13, 14, 15, 15, 15, 15, 14, 13, 12, 11, 10, 9, 8, 6, 5, 4, 3, 2, 1, 0, 0, 0, 0, 1, 2, 3, 4, 6],
    [8, 10, 13, 14, 15, 15, 15, 14, 14, 14, 15, 15, 15, 14, 13, 10, 8, 5, 2, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 1, 2, 5],
    [8, 13, 15, 15, 14, 14, 14, 13, 12, 12, 11, 11, 10, 10, 9, 8, 8, 7, 6, 5, 5, 4, 4, 3, 3, 2, 1, 1, 1, 0, 0, 2],
    [8, 13, 15, 15, 14, 14, 14, 14, 14, 14, 14, 14, 14, 15, 15, 13, 8, 2, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 2],
];

/// One full sine cycle in 256 steps, amplitude 32767, by Bhaskara's integer approximation.
const SINE: [i16; 256] = {
    let mut t = [0i16; 256];
    let mut i = 0;
    while i < 256 {
        let h = (i % 128) as i64;
        let u = h * (128 - h);
        let v = (32767 * 16 * u / (81920 - 4 * u)) as i16;
        t[i] = if i < 128 { v } else { -v };
        i += 1;
    }
    t
};

/// Longest delay line of a plucked string, in samples.
const DELAY: usize = 1024;

/// Starting depth of the bell's modulation in radians, 16.16 fixed point.
const BELL_INDEX: u32 = 5 << 15;

/// The bell's modulator against its carrier, chosen by `Instrument::duty`: 0 is 7 to 2, the
/// inharmonic church bell; 1 (4 to 1, a music box), 2 (3 to 1, a celesta) and 3 (1 to 1, a
/// soft electric piano) have only whole harmonics, so they sound in tune in a melody.
const BELL_RATIO: [(u64, u64); 4] = [(7, 2), (4, 1), (3, 1), (1, 1)];

/// Samples over which the last value of a note that is cut off fades away (about 4 ms). A note
/// that replaces a sounding one, or a shot that ends above zero, would else leave a step in the
/// wave: a click, plain to hear under soft instruments. Only the smooth waves get the fade: a
/// pulse or noise is all steps already, and a fade under a drum would blunt it.
const DECLICK: i64 = 96;

/// Waves without steps of their own, where a cut is heard as a click.
fn smooth(wave: Wave) -> bool {
    matches!(wave, Wave::Triangle | Wave::Table(_) | Wave::Bell | Wave::Pluck)
}

/// Phase units (of 2^32 per turn) in one radian.
const PER_RADIAN: i64 = 683_565_276;

/// The shape of a voice's wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    /// A square wave.
    Square,
    /// A triangle wave.
    Triangle,
    /// Shift-register noise (long sequence: hiss). Clocked at the note's pitch, so drums
    /// want MIDI 100 to 127; low pitches rasp.
    Noise,
    /// Short-sequence noise: metallic, tonal (cymbal, bell-like hits). Packet SYN2.
    Metal,
    /// One of the built-in single-cycle tables of 32 steps × 4 bits (`TABLES`). Packet SYN2.
    Table(u8),
    /// A plucked string (Karplus–Strong): harp, lute, music box. Packet SYN2.
    Pluck,
    /// A two-operator FM bell: celesta, glockenspiel. Packet SYN2.
    Bell,
}

/// Names of the built-in wave tables, by index for `Wave::Table`. Packet SYN2 fills them.
pub mod table {
    /// Soft organ: fundamental and octave.
    pub const ORGAN: u8 = 0;
    /// Flute: nearly a sine.
    pub const FLUTE: u8 = 1;
    /// Round bass: sine with a little third harmonic.
    pub const BASS: u8 = 2;
    /// Reedy string: a softened saw.
    pub const STRING: u8 = 3;
    /// Hollow clarinet-like: odd harmonics, softened.
    pub const REED: u8 = 4;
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

/// Full envelope level (24-bit fixed point).
const FULL: u64 = 1 << 24;

/// Gain at 255 in 8.8 fixed point.
const GAIN_FULL: i64 = 255 * 256;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
}

#[derive(Clone, Copy)]
struct Held {
    ins: Instrument,
    stage: Stage,
    level: u64,
    sus: u64,
    rel_step: u64,
}

#[derive(Clone, Copy)]
enum Kind {
    Shot { note: Note, pos: u32 },
    Held(Held),
}

#[derive(Clone, Copy)]
struct Voice {
    kind: Kind,
    phase: u32,
    step: u32,
    /// Pulse width of a held note (0 to 3), changeable while it sounds.
    duty: u8,
    lfsr: u16,
    /// Bell modulator phase.
    mphase: u32,
    /// Bell modulation depth, 16.16 radians.
    index: u32,
    /// Pluck delay line, its used length, read position and last output.
    delay: [i16; DELAY],
    len: u16,
    pos: u16,
    last: i16,
    /// Pluck tuning: the allpass coefficient (16.16), its last input and its last output.
    coef: i32,
    apx: i32,
    apy: i32,
}

impl Voice {
    fn new(kind: Kind, step: u32) -> Voice {
        let wave = match kind {
            Kind::Shot { note, .. } => note.wave,
            Kind::Held(h) => h.ins.wave,
        };
        let mut v = Voice {
            kind,
            phase: 0,
            step,
            duty: match kind {
                Kind::Held(h) => h.ins.duty,
                Kind::Shot { .. } => 2,
            },
            lfsr: 0x7fff,
            mphase: 0,
            index: BELL_INDEX,
            delay: [0; DELAY],
            len: 0,
            pos: 0,
            last: 0,
            coef: 0,
            apx: 0,
            apy: 0,
        };
        if wave == Wave::Bell {
            v.index = bell_index(step, v.duty);
        }
        if wave == Wave::Pluck {
            // The string's loop must be one period long: a whole number of samples in the delay
            // line, half a sample in the averaging of two samples, and the rest (0.5 to 1.5
            // samples) in an allpass. A whole number alone left each note 3 to 23 cents sharp.
            let period = ((1u64 << 48) / u64::from(step.max(1))).min((DELAY as u64 + 2) << 16) as i64;
            let len = ((period - 65536).max(0) >> 16).clamp(2, DELAY as i64);
            let rest = (period - 32768 - (len << 16)).clamp(32768, 3 * 32768);
            v.coef = allpass_coef(rest, period);
            let len = len as usize;
            v.len = len as u16;
            for i in 0..len {
                v.lfsr = lfsr_next(v.lfsr, false);
                v.delay[i] = if v.lfsr & 1 != 0 { 24000 } else { -24000 };
            }
        }
        v
    }
}

#[derive(Clone, Copy)]
struct Gain {
    start: i64,
    target: i64,
    pos: u32,
    len: u32,
}

impl Gain {
    fn cur(&self) -> i64 {
        if self.pos >= self.len {
            self.target
        } else {
            self.start + (self.target - self.start) * self.pos as i64 / self.len as i64
        }
    }
}

/// Eight voices mixed into one mono stream.
pub struct Synth {
    voices: [Option<Voice>; VOICES],
    gains: [Gain; VOICES],
    /// DC estimate of the mix, 16.16 fixed point.
    dc: i64,
    /// Recent level of the mix, 8.8 fixed point.
    env: i64,
    /// One-pole low-pass state, 8.8 fixed point.
    lp: i64,
    /// Master gain applied before the soft limiter, 8.8 fixed point (256 is unity).
    master: i64,
    /// The last sample each voice gave.
    outs: [i64; VOICES],
    /// What is left of each voice's cut-off note: the value at the cut and the samples of fade left.
    tails: [(i64, i64); VOICES],
    /// The voice's new note has not sounded yet: its first sample is taken off the tail, so
    /// that the wave goes on from where the old note was.
    fresh: [bool; VOICES],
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

fn phase_step16(pitch: Pitch16) -> u32 {
    let p = pitch.min(127 * 16 + 15);
    let n = (p >> 4) as u8;
    let frac = (p & 15) as u64;
    let a = phase_step(n) as u64;
    let b = phase_step(n + 1) as u64;
    (a + (b - a) * frac / 16) as u32
}

impl Voice {
    fn done(&self) -> bool {
        match self.kind {
            Kind::Shot { note, pos } => pos >= note.frames,
            Kind::Held(_) => false,
        }
    }

    fn sample(&mut self, gain: i64) -> i32 {
        let wave = match self.kind {
            Kind::Shot { note, .. } => note.wave,
            Kind::Held(h) => h.ins.wave,
        };
        let (raw, amp): (i64, i64) = match self.kind {
            Kind::Shot { note, pos } => {
                let mut amp = PEAK * note.volume as i64;
                if note.decay {
                    amp = amp * (note.frames - pos) as i64 / note.frames as i64;
                }
                let raw = self.osc(note.wave, 1 << 31, 1 << 31);
                (raw, amp)
            }
            Kind::Held(h) => {
                let limit: u32 = match self.duty {
                    0 => 1 << 29,
                    1 => 1 << 30,
                    2 => 1 << 31,
                    _ => 3 << 30,
                };
                let raw = self.osc(h.ins.wave, limit, 0);
                (raw, (PEAK * h.ins.volume as i64 * h.level as i64) >> 24)
            }
        };
        let out = (raw * amp * gain / (255 * 32768 * GAIN_FULL)) as i32;
        let (next, carry) = self.phase.overflowing_add(self.step);
        self.phase = next;
        if carry {
            self.lfsr = lfsr_next(self.lfsr, wave == Wave::Metal);
        }
        match &mut self.kind {
            Kind::Shot { pos, .. } => *pos += 1,
            Kind::Held(h) => h.advance(),
        }
        out
    }

    /// One sample of the raw wave, 16-bit range. `limit` and `offset` shape the pulse.
    fn osc(&mut self, wave: Wave, limit: u32, offset: u32) -> i64 {
        match wave {
            Wave::Square => pulse(self.phase.wrapping_add(offset), self.step, limit),
            Wave::Triangle => self.triangle(),
            Wave::Noise | Wave::Metal => self.noise(),
            Wave::Table(i) => {
                let t = &TABLES[if (i as usize) < TABLES.len() { i as usize } else { 0 }];
                let k = (self.phase >> 27) as usize;
                let f = ((self.phase >> 11) & 0xffff) as i64;
                let (a, b) = (t[k] as i64, t[(k + 1) & 31] as i64);
                (a * 65536 + (b - a) * f) * 65534 / (15 * 65536) - 32767
            }
            Wave::Pluck => {
                let len = self.len.max(2) as usize;
                let a = self.delay[self.pos as usize] as i32;
                // The string's loss (an average of two samples), then the allpass that tunes it.
                let mean = (a + self.last as i32) * 2034 / 4096;
                let new = (i64::from(self.coef) * i64::from(mean - self.apy) / 65536) as i32 + self.apx;
                let new = new.clamp(-32767, 32767);
                self.apx = mean;
                self.apy = new;
                self.delay[self.pos as usize] = new as i16;
                self.last = a as i16;
                self.pos = ((self.pos as usize + 1) % len) as u16;
                a as i64
            }
            Wave::Bell => {
                let m = (sine(self.mphase) * self.index as i64 * PER_RADIAN) >> 31;
                let out = sine(self.phase.wrapping_add(m as u64 as u32));
                let (num, den) = BELL_RATIO[usize::from(self.duty.min(3))];
                self.mphase = self.mphase.wrapping_add((self.step as u64 * num / den) as u32);
                self.index -= self.index >> 12;
                out
            }
        }
    }

    fn triangle(&self) -> i64 {
        let x = (self.phase >> 16) as i64;
        if x < 32768 {
            x * 2 - 32768
        } else {
            (65535 - x) * 2 - 32768
        }
    }

    fn noise(&self) -> i64 {
        if self.lfsr & 1 != 0 {
            32767
        } else {
            -32767
        }
    }
}

impl Held {
    fn advance(&mut self) {
        match self.stage {
            Stage::Attack => {
                self.level += (FULL / self.ins.attack.max(1) as u64).max(1);
                if self.level >= FULL {
                    self.level = FULL;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                if self.ins.decay == 0 || self.level <= self.sus {
                    self.level = self.sus;
                    self.stage = Stage::Sustain;
                } else {
                    let step = ((FULL - self.sus) / self.ins.decay as u64).max(1);
                    self.level = self.level.saturating_sub(step).max(self.sus);
                    if self.level == self.sus {
                        self.stage = Stage::Sustain;
                    }
                }
            }
            Stage::Sustain => {}
            Stage::Release => self.level = self.level.saturating_sub(self.rel_step),
        }
    }

    fn silent(&self) -> bool {
        self.stage == Stage::Release && self.level == 0
    }
}

impl Synth {
    /// Makes a synthesizer with every voice silent.
    pub fn new() -> Self {
        let g = Gain { start: GAIN_FULL, target: GAIN_FULL, pos: 0, len: 0 };
        Synth { voices: [None; VOICES], gains: [g; VOICES], dc: 0, env: 0, lp: 0, master: 256, outs: [0; VOICES], tails: [(0, 0); VOICES], fresh: [false; VOICES] }
    }

    /// Turns what a voice sounds right now into a short fade, before the voice is given a new note.
    fn cut(&mut self, voice: usize) {
        let Some(Some(old)) = self.voices.get(voice) else { return };
        let wave = match old.kind {
            Kind::Shot { note, .. } => note.wave,
            Kind::Held(h) => h.ins.wave,
        };
        if smooth(wave) {
            let (value, left) = self.tails[voice];
            self.tails[voice] = (self.outs[voice] + value * left / DECLICK, DECLICK);
            self.fresh[voice] = true;
        }
        self.outs[voice] = 0;
    }

    /// Starts a note on a voice (0 to 5), replacing what plays there. Other voice numbers are ignored.
    pub fn play(&mut self, voice: usize, note: Note) {
        self.cut(voice);
        if let Some(slot) = self.voices.get_mut(voice) {
            *slot = Some(Voice::new(Kind::Shot { note, pos: 0 }, phase_step(note.pitch)));
        }
    }

    /// True while the voice is sounding.
    pub fn busy(&self, voice: usize) -> bool {
        matches!(self.voices.get(voice), Some(Some(v)) if !v.done())
    }

    /// Writes the next samples into `out`: the voices mixed, scaled by the master gain and
    /// soft-limited into the range of i16.
    pub fn render(&mut self, out: &mut [i16]) {
        for s in out.iter_mut() {
            let mut sum = 0i64;
            let mut any = false;
            for (i, (slot, gain)) in self.voices.iter_mut().zip(self.gains.iter_mut()).enumerate() {
                if let Some(v) = slot {
                    let end = match v.kind {
                        Kind::Shot { .. } => v.done(),
                        Kind::Held(h) => h.silent(),
                    };
                    if end {
                        let wave = match v.kind {
                            Kind::Shot { note, .. } => note.wave,
                            Kind::Held(h) => h.ins.wave,
                        };
                        *slot = None;
                        if smooth(wave) {
                            let (value, left) = self.tails[i];
                            self.tails[i] = (self.outs[i] + value * left / DECLICK, DECLICK);
                        }
                        self.outs[i] = 0;
                        self.fresh[i] = false;
                    } else {
                        let x = v.sample(gain.cur()) as i64;
                        if self.fresh[i] {
                            self.tails[i].0 -= x;
                            self.fresh[i] = false;
                        }
                        self.outs[i] = x;
                        sum += x;
                        any = true;
                    }
                }
                let (value, left) = self.tails[i];
                if left > 0 {
                    sum += value * left / DECLICK;
                    self.tails[i].1 = left - 1;
                    any = true;
                }
                if gain.pos < gain.len {
                    gain.pos += 1;
                }
            }
            if !any {
                self.dc = 0;
                self.env = 0;
                self.lp = 0;
                *s = 0;
                continue;
            }
            // Gentle DC blocker (about 1 Hz), then a one-pole low-pass (about 11 kHz).
            // The correction is held to a sixteenth of the recent level, so a muted mix
            // leaves no tail.
            let lvl = sum.abs() << 8;
            self.env = if lvl > self.env { lvl } else { self.env - self.env / 128 };
            let lim = self.env >> 12;
            let y = sum - (self.dc / 65536).clamp(-lim, lim);
            self.dc += ((sum << 16) - self.dc) / 4096;
            self.lp += (((y << 8) - self.lp) * 245) / 256;
            *s = soft_limit(self.lp / 256 * self.master / 256);
        }
    }
}

/// Number of voices a `Synth` mixes: 0 to 5 for music, 6 and 7 for effects and stingers.
pub const VOICES: usize = 8;

/// How a music voice sounds: wave, pulse width and envelope. Times are in samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instrument {
    /// The wave shape.
    pub wave: Wave,
    /// Pulse width for `Wave::Square`: 0 = 12.5 %, 1 = 25 %, 2 = 50 %, 3 = 75 %. For
    /// `Wave::Bell` it chooses the timbre: 0 the inharmonic bell, 1 a music box, 2 a celesta,
    /// 3 a soft electric piano (the last three are harmonic: use them for melodies).
    pub duty: u8,
    /// Samples from silence to full level.
    pub attack: u32,
    /// Samples from full level down to `sustain`.
    pub decay: u32,
    /// Level held while the note is on, 0 to 255 of `volume`.
    pub sustain: u8,
    /// Samples from the current level to silence after `note_off`.
    pub release: u32,
    /// 0 to 255.
    pub volume: u8,
    /// Duty macro for `Wave::Square`: 0 keeps `duty`; n > 0 steps the duty every n ticks
    /// through 2, 1, 0, 1, 2, ... from the note's start (the classic chip "wah").
    pub sweep: u8,
}

/// Pitch in sixteenths of a semitone: MIDI note × 16. 69 × 16 is 440 Hz.
pub type Pitch16 = u16;

impl Synth {
    /// Starts a held note on a voice with an instrument's envelope, replacing what plays there.
    pub fn note_on(&mut self, voice: usize, ins: Instrument, pitch: Pitch16) {
        self.cut(voice);
        if let Some(slot) = self.voices.get_mut(voice) {
            let sus = ins.sustain as u64 * FULL / 255;
            let (stage, level) =
                if ins.attack == 0 { (Stage::Decay, FULL) } else { (Stage::Attack, 0) };
            let kind = Kind::Held(Held { ins, stage, level, sus, rel_step: 0 });
            *slot = Some(Voice::new(kind, phase_step16(pitch)));
        }
    }

    /// Moves a held note into its release. Nothing happens on a silent voice.
    pub fn note_off(&mut self, voice: usize) {
        if let Some(Some(Voice { kind: Kind::Held(h), .. })) = self.voices.get_mut(voice) {
            if h.stage != Stage::Release {
                h.stage = Stage::Release;
                h.rel_step = (h.level / h.ins.release.max(1) as u64).max(1);
            }
        }
    }

    /// Changes the pitch of what a voice plays without restarting its envelope or phase
    /// (for vibrato, arpeggio and slides driven by the sequencer). A `Wave::Pluck` keeps
    /// the pitch it was struck at: its delay line fixes it.
    pub fn set_pitch(&mut self, voice: usize, pitch: Pitch16) {
        if let Some(Some(v)) = self.voices.get_mut(voice) {
            v.step = phase_step16(pitch);
        }
    }

    /// Changes the pulse width of what a voice plays (0 to 3, as `Instrument::duty`)
    /// without restarting it. Packet ENG.
    pub fn set_duty(&mut self, voice: usize, duty: u8) {
        if let Some(Some(v)) = self.voices.get_mut(voice) {
            v.duty = duty.min(3);
        }
    }

    /// Sets the master gain applied to the whole mix before the soft limiter, 8.8 fixed
    /// point: 256 is unity, 512 doubles the level.
    pub fn set_master(&mut self, gain: u16) {
        self.master = i64::from(gain);
    }

    /// Moves a voice's gain (0 to 255, 255 at start) linearly to `gain` over `ramp` samples
    /// (at least 64, so no click). The gain multiplies every note on that voice.
    pub fn set_gain(&mut self, voice: usize, gain: u8, ramp: u32) {
        if let Some(g) = self.gains.get_mut(voice) {
            g.start = g.cur();
            g.target = gain as i64 * 256;
            g.pos = 0;
            g.len = ramp.max(64);
        }
    }
}

#[cfg(test)]
mod tests;
