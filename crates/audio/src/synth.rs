//! Voices: pulse, triangle and noise waves, envelopes, fine pitch and gain ramps.
//!
//! Voices 0 to 5 belong to the music (pulse, pulse, triangle, noise by convention, plus
//! two more for harmony and echoes); voices 6 and 7 to effects and stingers. The mix ends in
//! a master gain and an integer soft limiter, so eight loud voices never wrap.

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

/// Phase units (of 2^32 per turn) in one radian.
const PER_RADIAN: i64 = 683_565_276;

/// Pi in 4.28 fixed point.
const PI_Q28: i64 = 843_314_857;

/// The sine of `x` radians, both in 4.28 fixed point, for `x` from about -1.6 to 1.6 (a Taylor
/// series to the ninth power: exact to a few parts in a million there).
fn sin_q28(x: i64) -> i64 {
    const ONE: i64 = 1 << 28;
    let x2 = (x * x) >> 28;
    let mut t = ONE - x2 / 72;
    t = ONE - (((x2 / 42) * t) >> 28);
    t = ONE - (((x2 / 20) * t) >> 28);
    t = ONE - (((x2 / 6) * t) >> 28);
    (x * t) >> 28
}

/// The coefficient (16.16) of the first-order allpass that delays a wave of `period` samples
/// (16.16) by `delay` samples (16.16, 0.5 to 1.5): sin((1 - d) w) / sin((1 + d) w) with w = pi /
/// period. The plain (1 - d) / (1 + d) is right only for low notes; it is 8 cents off at MIDI 94.
fn allpass_coef(delay: i64, period: i64) -> i32 {
    // w is held to 0.6, so that the sine's argument stays within its range (notes above MIDI 108).
    let w = ((PI_Q28 << 16) / period.max(1)).min(161_061_274);
    let a = sin_q28(((65536 - delay) * w) >> 16);
    let b = sin_q28(((65536 + delay) * w) >> 16);
    if b <= 0 {
        return 0;
    }
    ((a << 16) / b).clamp(-65535, 65535) as i32
}

/// The bell's modulation depth at the start of a note (16.16 radians): `BELL_INDEX`, or less
/// for a high note. A depth of I puts partials up to I + 1 times the modulator above the note;
/// past half the sample rate they would fold back, out of tune with the note.
fn bell_index(step: u32, duty: u8) -> u32 {
    let (num, den) = BELL_RATIO[usize::from(duty.min(3))];
    // Half the sample rate over the note's frequency, 16.16.
    let room = ((1u64 << 47) / u64::from(step.max(1))).min(1 << 40) as i64;
    let limit = (room - 65536) * den as i64 / num as i64 - 65536;
    limit.clamp(0, i64::from(BELL_INDEX)) as u32
}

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

fn lfsr_next(l: u16, short: bool) -> u16 {
    let bit = (l ^ (l >> if short { 6 } else { 1 })) & 1;
    (l >> 1) | (bit << 14)
}

fn blep_after(d: u32, step: u32) -> i64 {
    if d >= step {
        return 0;
    }
    let t = ((d as u64) << 16) / step as u64;
    let t = t as i64;
    2 * t - ((t * t) >> 16) - 65536
}

fn blep_before(e: u32, step: u32) -> i64 {
    if e == 0 || e > step {
        return 0;
    }
    let u = 65536 - (((e as u64) << 16) / step as u64) as i64;
    (u * u) >> 16
}

/// An anti-aliased pulse wave, high while `phase < limit`, with PolyBLEP at both edges.
fn pulse(phase: u32, step: u32, limit: u32) -> i64 {
    let a = 32767i64;
    let naive = if phase < limit { a } else { -a };
    let rise = blep_after(phase, step) + blep_before(0u32.wrapping_sub(phase), step);
    let fall = blep_after(phase.wrapping_sub(limit), step)
        + blep_before(limit.wrapping_sub(phase), step);
    (naive + ((a * (rise - fall)) >> 16)).clamp(-a, a)
}

fn sine(phase: u32) -> i64 {
    let i = (phase >> 24) as usize;
    let f = ((phase >> 8) & 0xffff) as i64;
    let a = SINE[i] as i64;
    let b = SINE[(i + 1) & 255] as i64;
    a + (((b - a) * f) >> 16)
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
}

/// Passes samples below 20000 unchanged and bends the rest smoothly toward 32767, never past it.
fn soft_limit(x: i64) -> i16 {
    const KNEE: i64 = 20000;
    const ROOM: i64 = 32767 - KNEE;
    let m = x.abs();
    let o = if m <= KNEE {
        m
    } else {
        let e = m - KNEE;
        KNEE + ROOM * e / (e + ROOM)
    };
    (if x < 0 { -o } else { o }) as i16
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
        Synth { voices: [None; VOICES], gains: [g; VOICES], dc: 0, env: 0, lp: 0, master: 256 }
    }

    /// Starts a note on a voice (0 to 5), replacing what plays there. Other voice numbers are ignored.
    pub fn play(&mut self, voice: usize, note: Note) {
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
            for (slot, gain) in self.voices.iter_mut().zip(self.gains.iter_mut()) {
                if let Some(v) = slot {
                    let end = match v.kind {
                        Kind::Shot { .. } => v.done(),
                        Kind::Held(h) => h.silent(),
                    };
                    if end {
                        *slot = None;
                    } else {
                        sum += v.sample(gain.cur()) as i64;
                        any = true;
                    }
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
mod tests {
    use super::*;

    fn ins(wave: Wave, duty: u8) -> Instrument {
        Instrument { wave, duty, attack: 0, decay: 0, sustain: 255, release: 200, volume: 255, sweep: 0 }
    }

    fn run(s: &mut Synth, n: usize) -> Vec<i16> {
        let mut v = vec![0i16; n];
        s.render(&mut v);
        v
    }

    fn crossings(v: &[i16]) -> usize {
        v.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count()
    }

    #[test]
    fn duty_ratios() {
        for (duty, per_mille) in [(0u8, 125usize), (1, 250), (2, 500), (3, 750)] {
            let mut s = Synth::new();
            s.note_on(0, ins(Wave::Square, duty), 60 * 16);
            let out = run(&mut s, 20000);
            let high = out.iter().filter(|&&x| x > 0).count() * 1000 / out.len();
            assert!(high.abs_diff(per_mille) < 20, "duty {duty}: {high}");
        }
    }

    #[test]
    fn release_ends_in_silence() {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Square, 2), 60 * 16);
        run(&mut s, 500);
        assert!(s.busy(0));
        s.note_off(0);
        let out = run(&mut s, 400);
        assert!(out[..50].iter().any(|&x| x != 0));
        assert!(!s.busy(0) || out[399] == 0);
        let out = run(&mut s, 100);
        assert!(!s.busy(0));
        assert!(out.iter().all(|&x| x == 0));
    }

    #[test]
    fn gain_ramp_is_smooth() {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Triangle, 0), 24 * 16);
        let a = run(&mut s, 300);
        s.set_gain(0, 0, 1000);
        let b = run(&mut s, 1200);
        let all: Vec<i16> = a.into_iter().chain(b).collect();
        // The first samples are the low-pass settling on the note's start, not the ramp.
        let max = all[16..].windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
        assert!(max < 50, "{max}");
        assert!(all[1500 - 1].abs() < 5 && all[1400..].iter().all(|&x| x.abs() < 5));
    }

    #[test]
    fn set_pitch_doubles_crossings() {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Square, 2), 69 * 16);
        let a = crossings(&run(&mut s, 44100));
        s.set_pitch(0, 81 * 16);
        let b = crossings(&run(&mut s, 44100));
        assert!(b > a * 2 - 10 && b < a * 2 + 10, "{a} {b}");
    }

    #[test]
    fn eight_voices_in_range() {
        let mut s = Synth::new();
        for v in 0..VOICES {
            s.note_on(v, ins(Wave::Square, 2), 60 * 16);
        }
        let out = run(&mut s, 4000);
        let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
        assert!(peak > 16384 && peak <= 32767, "{peak}");
    }

    #[test]
    fn eight_loud_voices_never_wrap_with_master() {
        let mut s = Synth::new();
        s.set_master(512);
        for v in 0..VOICES {
            s.note_on(v, ins(Wave::Square, 2), (48 + 3 * v as u16) * 16);
        }
        let out = run(&mut s, 8000);
        let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
        assert!(peak > 20000 && peak <= 32767, "{peak}");
        // A wrap would swing a sample across the whole range; a square edge is bounded.
        let jump = out.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
        assert!(jump < 50000, "{jump}");
    }

    #[test]
    fn soft_limit_is_monotone_and_bounded() {
        let mut last = 0;
        for x in (0..200_000).step_by(37) {
            let y = i32::from(soft_limit(x));
            assert!(y >= last && y <= 32767);
            if x <= 20000 {
                assert_eq!(y, x as i32);
            }
            assert_eq!(i32::from(soft_limit(-x)), -y);
            last = y;
        }
    }

    #[test]
    fn set_duty_changes_the_width() {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Square, 2), 60 * 16);
        run(&mut s, 2000);
        let ratio = |v: &[i16]| v.iter().filter(|&&x| x > 0).count() * 1000 / v.len();
        let a = ratio(&run(&mut s, 8000));
        s.set_duty(0, 0);
        run(&mut s, 200);
        let b = ratio(&run(&mut s, 8000));
        assert!(a.abs_diff(500) < 30 && b.abs_diff(125) < 30, "{a} {b}");
    }

    fn song() -> Synth {
        let mut s = Synth::new();
        let mut i = ins(Wave::Square, 1);
        i.attack = 100;
        i.decay = 300;
        i.sustain = 120;
        s.note_on(0, i, 57 * 16 + 5);
        s.note_on(2, ins(Wave::Triangle, 0), 64 * 16);
        s.note_on(3, ins(Wave::Noise, 0), 60 * 16);
        s.play(4, Note { wave: Wave::Square, pitch: 72, frames: 900, volume: 200, decay: true });
        s.set_gain(2, 100, 500);
        s
    }

    #[test]
    fn chunking_and_determinism() {
        let a = run(&mut song(), 1000);
        let mut s = song();
        let mut b = Vec::new();
        for n in [7, 64, 929] {
            b.extend(run(&mut s, n));
        }
        assert_eq!(a, b);
        assert_eq!(a, run(&mut song(), 1000));
    }

    const NEW: [Wave; 6] = [
        Wave::Table(table::ORGAN),
        Wave::Table(table::REED),
        Wave::Pluck,
        Wave::Bell,
        Wave::Metal,
        Wave::Table(99),
    ];

    fn second_diff(v: &[i64]) -> i64 {
        v.windows(3).map(|w| (w[2] - 2 * w[1] + w[0]).abs()).sum()
    }

    #[test]
    fn pulse_aliases_less_than_naive() {
        let step = phase_step(100);
        let (mut phase, mut a, mut b) = (0u32, Vec::new(), Vec::new());
        for _ in 0..2000 {
            a.push(pulse(phase, step, 1 << 30));
            b.push(if phase < 1 << 30 { 32767 } else { -32767 });
            phase = phase.wrapping_add(step);
        }
        let (aa, naive) = (second_diff(&a), second_diff(&b));
        assert!(aa * 10 < naive * 8, "{aa} {naive}");
    }

    #[test]
    fn new_waves_sound_and_end() {
        for w in NEW {
            let mut s = Synth::new();
            let mut i = ins(w, 0);
            i.release = 300;
            s.note_on(0, i, 60 * 16);
            let out = run(&mut s, 3000);
            let peak = out.iter().map(|&x| (x as i32).abs()).max().unwrap();
            assert!(peak > 1000, "{w:?} {peak}");
            s.note_off(0);
            run(&mut s, 400);
            assert!(!s.busy(0), "{w:?}");
            assert!(run(&mut s, 100).iter().all(|&x| x == 0), "{w:?}");
        }
    }

    #[test]
    fn pluck_decays_by_itself() {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Pluck, 0), 60 * 16);
        let out = run(&mut s, 22050);
        let e = |r: &[i16]| r.iter().map(|&x| (x as i64).abs()).sum::<i64>();
        assert!(e(&out[19845..]) * 4 < e(&out[..2205]), "{} {}", e(&out[..2205]), e(&out[19845..]));
    }

    /// One second of a held note of a wave at a MIDI pitch.
    fn held(wave: Wave, duty: u8, midi: u8) -> Vec<i16> {
        let mut s = Synth::new();
        s.note_on(0, ins(wave, duty), u16::from(midi) * 16);
        run(&mut s, crate::RATE as usize)
    }

    /// Cents a plucked string is above its note, heard over its first 48 periods or so (a high
    /// string rings for a twentieth of a second).
    fn pluck_cents(midi: u8) -> f64 {
        let out = held(Wave::Pluck, 0, midi);
        let period = f64::from(crate::RATE) / crate::hear::hz(f64::from(midi));
        let len = ((100.0 * period) as usize + 64).min(out.len() - 64);
        crate::hear::cents_off(&out[64..64 + len], f64::from(midi), 32)
    }

    /// The plucked string sounds at its note from MIDI 48 to 96, to 3 cents. With a delay line of
    /// a whole number of samples it was 3 to 23 cents sharp, a different amount on each note.
    #[test]
    fn the_plucked_string_is_in_tune() {
        let mut bad = Vec::new();
        for midi in 48..=96 {
            let cents = pluck_cents(midi);
            if cents.abs() > 3.0 {
                bad.push(format!("MIDI {midi}: {cents:+.1} cents"));
            }
        }
        assert!(bad.is_empty(), "{}", bad.join(", "));
    }

    #[test]
    fn the_sine_and_the_allpass_coefficient_are_right() {
        for (x, want) in [(0.0f64, 0.0f64), (0.3, 0.3f64.sin()), (-0.9, (-0.9f64).sin()), (1.5, 1.5f64.sin())] {
            let got = sin_q28((x * 268_435_456.0) as i64) as f64 / 268_435_456.0;
            assert!((got - want).abs() < 2e-5, "sin {x}: {got} for {want}");
        }
        // A delay of one sample is the allpass that does nothing: its coefficient is 0.
        assert_eq!(allpass_coef(65536, 100 << 16), 0);
        // For a long period the coefficient is (1 - d) / (1 + d).
        let c = allpass_coef(32768, 400 << 16);
        assert!((c - 65536 / 3).abs() < 8, "{c}");
        let c = allpass_coef(3 * 32768, 400 << 16);
        assert!((c + 65536 / 5).abs() < 8, "{c}");
        // For a short one it differs: the plain formula would give -13107 here.
        assert!(allpass_coef(3 * 32768, 11 << 16) < -13107 - 500);
    }

    /// A high bell keeps its partials under half the sample rate: its wave repeats every period
    /// (nothing folds back between the harmonics), and it sounds at its note.
    #[test]
    fn a_high_harmonic_bell_does_not_fold_back() {
        // Low notes keep the full depth, the church bell too.
        for duty in 0..=3 {
            assert_eq!(bell_index(phase_step(60), duty), BELL_INDEX, "duty {duty}");
        }
        assert!(bell_index(phase_step(100), 1) < BELL_INDEX / 4);
        assert_eq!(bell_index(phase_step(127), 1), 0);
        for duty in 1..=3 {
            for midi in [88u8, 96, 100, 105, 108] {
                let out = held(Wave::Bell, duty, midi);
                let cents = crate::hear::cents_off(&out[200..6200], f64::from(midi), 256);
                assert!(cents.abs() <= 5.0, "bell duty {duty} at MIDI {midi}: {cents:+.1} cents");
                // Energy outside the harmonics shows as a wave that does not repeat.
                let period = f64::from(crate::RATE) / crate::hear::hz(f64::from(midi) + cents / 100.0);
                let lag = (period * (256.0 / period).round()).round() as usize;
                let (a, b) = (&out[200..3200], &out[200 + lag..3200 + lag]);
                let dot: f64 = a.iter().zip(b).map(|(&x, &y)| f64::from(x) * f64::from(y)).sum();
                let (ea, eb): (f64, f64) = (a.iter().map(|&x| f64::from(x).powi(2)).sum(), b.iter().map(|&x| f64::from(x).powi(2)).sum());
                let alike = dot / (ea * eb).sqrt();
                assert!(alike > 0.95, "bell duty {duty} at MIDI {midi} repeats only {alike:.3}");
            }
        }
    }

    #[test]
    fn bell_pitch_is_near() {
        let mut s = Synth::new();
        s.note_on(0, ins(Wave::Bell, 0), 60 * 16);
        let out = run(&mut s, 22050);
        let n = crossings(&out[11025..]);
        assert!(n > 105 && n < 155, "{n}");
    }

    /// How alike a bell note is to itself one period later, in parts of 1000 (1000 is periodic).
    fn bell_periodic(duty: u8) -> i64 {
        let mut s = Synth::new();
        // MIDI 45 is 110 Hz: 2205 samples hold 11 periods, an odd count, so a partial at two and
        // a half times the note (the church bell's) comes back upside down.
        s.note_on(0, ins(Wave::Bell, duty), 45 * 16);
        let out = run(&mut s, 6000);
        let (a, b) = (&out[500..2705], &out[2705..4910]);
        let dot: i64 = a.iter().zip(b).map(|(&x, &y)| i64::from(x) * i64::from(y)).sum();
        let (ea, eb): (i64, i64) = (a.iter().map(|&x| i64::from(x) * i64::from(x)).sum(), b.iter().map(|&x| i64::from(x) * i64::from(x)).sum());
        dot * 1000 / (((ea as f64) * (eb as f64)).sqrt() as i64).max(1)
    }

    #[test]
    fn the_harmonic_bells_repeat_every_period_and_the_church_bell_does_not() {
        let church = bell_periodic(0);
        assert!(church < 300, "the church bell repeats: {church} of 1000");
        for duty in 1..=3 {
            let p = bell_periodic(duty);
            // Not 1000: the modulation dies away, so the timbre itself changes between the two windows.
            assert!(p >= 650, "bell duty {duty}: {p} of 1000 (church {church})");
        }
    }

    #[test]
    fn metal_differs_from_noise() {
        let mut a = Synth::new();
        let mut b = Synth::new();
        a.note_on(0, ins(Wave::Noise, 0), 100 * 16);
        b.note_on(0, ins(Wave::Metal, 0), 100 * 16);
        assert_ne!(run(&mut a, 500), run(&mut b, 500));
    }

    #[test]
    fn new_waves_chunk_and_repeat() {
        let make = || {
            let mut s = Synth::new();
            for (v, w) in NEW.iter().enumerate() {
                s.note_on(v, ins(*w, 0), (48 + 5 * v as u16) * 16);
            }
            s
        };
        let a = run(&mut make(), 1500);
        let mut s = make();
        let mut b = Vec::new();
        for n in [1, 63, 500, 936] {
            b.extend(run(&mut s, n));
        }
        assert_eq!(a, b);
        assert_eq!(a, run(&mut make(), 1500));
    }
}
