//! The music engine: plays a theme's layers by intensity and switches themes on the beat,
//! the bar or the phrase, with tempo glides and stingers. Packet MIX.
//!
//! Voices: 0 to 5 music (layers and their echoes), 6 effects (`effect(0, ..)`), 7 effects and
//! stingers (`effect(1, ..)`). A layer's echo replays its notes on another music voice some rows
//! later and quieter. Notes carry a delayed vibrato and an optional pulse-width sweep. The mix
//! has a master gain of 2 ahead of the synth's soft limiter.
//! The transition table is in docs/music-knowledge.md.
//!
//! The music is background (2026-12-16): it starts at `DEFAULT_VOLUME`, a stinger plays at
//! `STINGER_GAIN` and in the key of the theme under it, and a speech blip is a soft note of that
//! theme's scale.

use crate::score::{Cell, Layer, ThemeId, UNISON_DETUNE, UNISON_VOLUME};
use crate::themes::harmony::{in_key, pitched, scale_of, Scale};

/// Number of music voices.
const MUSIC: usize = 6;

/// Master gain of the mix, 8.8 fixed point (512 is ×2).
const MASTER: u16 = 512;

/// The level of the music voices a new `Music` starts at, 0 to 255 (`Music::set_volume`):
/// 8 dB under full, so that the themes play at -24 to -29 dBFS RMS, under reading and typing.
pub const DEFAULT_VOLUME: u8 = 101;

/// The level of a stinger, 0 to 255 of its instrument's volume: a stinger is heard over the
/// music, not above it (at most 3 dB over the quietest theme).
pub const STINGER_GAIN: u8 = 128;

/// The volume of a speech blip, 0 to 255.
const BLIP_VOLUME: u8 = 56;

/// The length of a speech blip in samples (about 41 ms).
const BLIP_FRAMES: u32 = 900;

const _: () = assert!(BLIP_VOLUME <= 60 && BLIP_FRAMES >= 800 && BLIP_FRAMES <= 1000);
use crate::seq::{Clock, TICKS_PER_ROW};
use crate::synth::{Instrument, Note, Pitch16, Synth, Wave};
use crate::themes::theme;
use crate::RATE;

mod voice;
pub(crate) use self::voice::cell_at;
use self::voice::*;

/// When a change lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantum {
    /// At once (fades still take their ramp).
    Now,
    /// At the start of the next beat.
    Beat,
    /// At the start of the next bar.
    Bar,
    /// At the start of the next phrase of four bars.
    Phrase,
}

/// What the game asks of the music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cue {
    /// The theme wanted.
    pub theme: ThemeId,
    /// How many layers: 0 (fewest) to 3 (all).
    pub intensity: u8,
}

/// What plays now, for the overlay and tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Playing {
    /// The theme sounding, if any.
    pub theme: Option<ThemeId>,
    /// Its intensity.
    pub intensity: u8,
    /// Bars since the music started.
    pub bar: u32,
    /// Beat within the bar.
    pub beat: u8,
    /// A theme waiting for its quantum.
    pub pending: Option<ThemeId>,
    /// Tempo now, BPM × 256.
    pub tempo: u32,
}


/// How long a change waits, by §3 of the plan.
fn quantum_for(from: ThemeId, to: ThemeId) -> Quantum {
    use ThemeId::*;
    let calm = |t: ThemeId| matches!(t, Day | Night | Tavern | Hearth);
    if to == Fear || matches!(to, Friend | Stranger) || matches!(from, Friend | Stranger) {
        Quantum::Beat
    } else if from == Fear {
        Quantum::Bar
    } else if calm(from) && calm(to) {
        Quantum::Phrase
    } else {
        Quantum::Bar
    }
}

/// The music and the effect voices, mixed into one mono stream.
pub struct Music {
    synth: Synth,
    clock: Clock,
    shift: i32,
    cur: Option<ThemeId>,
    intensity: u8,
    pending: Option<Pending>,
    started: bool,
    kick: bool,
    done_tick: Option<u64>,
    start_row: u64,
    music_on: bool,
    scale: u32,
    /// The player's level of the music voices, 0 to 255.
    volume: u8,
    /// The share of its level the music keeps under speech, 0 to 100.
    duck: u8,
    /// The music rests: its voices are faded out while the clock runs on.
    resting: bool,
    gains: [u8; MUSIC],
    act: [Option<Active>; MUSIC],
    later: [Option<Later>; MUSIC],
    seed: u64,
    stinger: Option<Stinger>,
}

impl Music {
    /// Silent music; `seed` shifts every theme's root by 0 to 4 semitones.
    pub fn new(seed: u64) -> Self {
        let mut synth = Synth::new();
        synth.set_master(MASTER);
        for v in 0..MUSIC {
            synth.set_gain(v, 0, 64);
        }
        Music {
            synth,
            clock: Clock::new(120 * 256, 4, 4),
            shift: (seed % 5) as i32,
            cur: None,
            intensity: 0,
            pending: None,
            started: false,
            kick: false,
            done_tick: None,
            start_row: 0,
            music_on: true,
            scale: 100,
            volume: DEFAULT_VOLUME,
            duck: 100,
            resting: false,
            gains: [0; MUSIC],
            act: [None; MUSIC],
            later: [None; MUSIC],
            seed,
            stinger: None,
        }
    }

    /// Asks for a theme and intensity; the quantum comes from the table in §3 of the plan.
    /// The first cue after `new` starts at once. Several cues before a switch lands: the last wins.
    pub fn cue(&mut self, cue: Cue) {
        let at = match self.cur {
            Some(cur) if cur != cue.theme => quantum_for(cur, cue.theme),
            _ => Quantum::Now,
        };
        self.cue_at(cue, at);
    }

    /// Asks for a theme and intensity at a given quantum.
    pub fn cue_at(&mut self, cue: Cue, at: Quantum) {
        let cue = Cue { intensity: cue.intensity.min(3), ..cue };
        if !self.started {
            self.started = true;
            self.start_theme(cue, false);
            return;
        }
        if Some(cue.theme) == self.cur {
            self.pending = None;
            self.intensity = cue.intensity;
            self.refresh_scale();
            let (beat, bar) = (self.beat_samples(), self.bar_samples());
            self.apply_gains(beat, bar);
            return;
        }
        let tick = self.clock.position().tick;
        let ticks = match at {
            Quantum::Now => 1,
            Quantum::Beat => self.clock.ticks_to_beat(),
            Quantum::Bar => self.clock.ticks_to_bar(),
            Quantum::Phrase => self.clock.ticks_to_phrase(),
        };
        self.pending = Some(Pending { cue, at_tick: tick + u64::from(ticks) });
        self.refresh_scale();
        let rem = (u64::from(ticks) * self.samples_per_tick()).min(u64::from(u32::MAX)) as u32;
        self.apply_gains(rem, rem);
    }

    /// Plays a theme's stinger at once on voice 7, at `STINGER_GAIN`; the music ducks while it
    /// plays. Over a sounding theme each of its notes moves to the nearest note of that theme's
    /// scale, in its own octave; with nothing sounding it plays as written. A noise stinger has
    /// no key and is never moved.
    pub fn stinger(&mut self, theme_id: ThemeId) {
        let t = theme(theme_id);
        if t.stinger.rows.is_empty() {
            return;
        }
        let key = match self.cur {
            Some(cur) if self.music_on && !self.resting && self.volume > 0 && pitched(&t.stinger) => {
                // Both roots carry the same shift, so the distance between them does not.
                Some((i32::from(t.root) - i32::from(theme(cur).root), scale_of(theme(cur))))
            }
            _ => None,
        };
        let mut ins = t.stinger.ins;
        ins.volume = (u32::from(ins.volume) * u32::from(STINGER_GAIN) / 255) as u8;
        let mut st = Stinger { layer: &t.stinger, ins, root: i32::from(t.root) + self.shift, ticks: 0, active: None, key };
        if let Some(first) = st.cell(0) {
            apply_cell(&mut self.synth, 7, st.ins, st.root, first, 0, &mut st.active);
        }
        self.stinger = Some(st);
        self.refresh_scale();
        self.apply_gains(256, 256);
    }

    /// Plays a one-shot effect note on effect slot 0 (voice 6) or 1 (voice 7).
    pub fn effect(&mut self, slot: usize, note: Note) {
        self.synth.play(6 + slot.min(1), note);
    }

    /// Turns the music voices on or off (effects keep sounding).
    pub fn set_music(&mut self, on: bool) {
        if on == self.music_on {
            return;
        }
        self.music_on = on;
        if !on {
            for v in 0..MUSIC {
                self.synth.note_off(v);
                self.act[v] = None;
                self.later[v] = None;
            }
        }
        self.apply_gains(256, 256);
    }

    /// Sets the level of the music voices, 0 to 255; the effects, the speech blips and the
    /// steps keep theirs.
    pub fn set_volume(&mut self, volume: u8) {
        if volume != self.volume {
            self.volume = volume;
            self.apply_gains(256, 256);
        }
    }

    /// The level of the music voices, 0 to 255.
    pub fn volume(&self) -> u8 {
        self.volume
    }

    /// Ducks the music under speech to `percent` of its level (100 ends the duck). The change
    /// takes about a third of a second.
    pub fn duck(&mut self, percent: u8) {
        let percent = percent.min(100);
        if percent != self.duck {
            self.duck = percent;
            self.apply_gains(RATE / 3, RATE / 3);
        }
    }

    /// Lets the music rest: its voices fade out over about two seconds. `false` brings the
    /// theme back from its first bar (the one asked for during the rest, if one was), over a beat.
    pub fn rest(&mut self, on: bool) {
        if on == self.resting {
            return;
        }
        self.resting = on;
        if on {
            let beat = self.beat_samples();
            self.apply_gains(beat, RATE * 2);
        } else if let Some(cue) = self.pending.map(|p| p.cue).or(self.cur.map(|theme| Cue { theme, intensity: self.intensity })) {
            self.start_theme(cue, false);
        }
    }

    /// Whether the music rests.
    pub fn resting(&self) -> bool {
        self.resting
    }

    /// How many times the playing theme has come round to its start since it began.
    pub fn passes(&self) -> u32 {
        let Some(id) = self.cur else { return 0 };
        let longest = theme(id).layers.iter().map(|l| l.rows.len()).max().unwrap_or(0) as u64;
        let row = self.clock.position().row;
        if longest == 0 || row < self.start_row {
            return 0;
        }
        u32::try_from((row - self.start_row) / longest).unwrap_or(u32::MAX)
    }

    /// A soft blip for a spoken line, on effect slot 1: a short triangle note in the key of the
    /// playing theme (its root, second, third, fifth or sixth, chosen by `seed`, from MIDI 64 to
    /// 75), or in C major when no theme plays.
    pub fn blip(&mut self, seed: u32) {
        let (root, scale) = match self.cur {
            Some(id) => (i32::from(theme(id).root) + self.shift, scale_of(theme(id))),
            None => (60, Scale::MAJOR),
        };
        let pitch = blip_pitch(root, &scale, seed);
        self.effect(1, Note { wave: Wave::Triangle, pitch, frames: BLIP_FRAMES, volume: BLIP_VOLUME, decay: true });
    }

    /// Writes the next samples. Rendering in one call equals rendering in chunks.
    pub fn render(&mut self, out: &mut [i16]) {
        if self.kick {
            self.kick = false;
            self.on_tick();
        }
        let mut at = 0;
        while at < out.len() {
            let n = (self.clock.samples_to_tick() as usize).min(out.len() - at);
            self.synth.render(&mut out[at..at + n]);
            at += n;
            if self.clock.advance(n as u32) {
                self.on_tick();
            }
        }
    }

    /// What plays now.
    pub fn now(&self) -> Playing {
        let pos = self.clock.position();
        Playing {
            theme: self.cur,
            intensity: self.intensity,
            bar: pos.bar,
            beat: pos.beat,
            pending: self.pending.map(|p| p.cue.theme),
            tempo: self.clock.tempo(),
        }
    }

    fn beat_samples(&self) -> u32 {
        (u64::from(RATE) * 60 * 256 / u64::from(self.clock.tempo().max(1))) as u32
    }

    fn bar_samples(&self) -> u32 {
        self.beat_samples() * u32::from(self.clock.meter().1)
    }

    fn samples_per_tick(&self) -> u64 {
        let (rpb, _) = self.clock.meter();
        u64::from(RATE) * 60 * 256
            / (u64::from(self.clock.tempo().max(1)) * u64::from(rpb) * u64::from(TICKS_PER_ROW))
    }

    /// Chooses the music's volume scale: faded for a pending switch, ducked for a stinger.
    fn refresh_scale(&mut self) {
        self.scale = if self.pending.is_some() {
            40
        } else if self.stinger.is_some() {
            50
        } else {
            100
        };
    }

    /// Sets each music voice's gain from the intensity, the scale and the music switch.
    fn apply_gains(&mut self, up: u32, down: u32) {
        let t = self.cur.map(theme);
        for v in 0..MUSIC {
            let sounds = self.music_on
                && !self.resting
                && t.is_some_and(|t| {
                    t.layers.iter().any(|l| {
                        l.from <= self.intensity && (l.voice as usize == v || l.echo.is_some_and(|e| e.voice as usize == v))
                    })
                });
            let want = if sounds { (255 * self.scale / 100 * u32::from(self.volume) / 255 * u32::from(self.duck) / 100) as u8 } else { 0 };
            if want != self.gains[v] {
                let ramp = if want > self.gains[v] { up } else { down };
                self.synth.set_gain(v, want, ramp);
                self.gains[v] = want;
            }
        }
    }

    /// Starts a theme now: new meter, tempo, rows from the start and gains in over a beat.
    fn start_theme(&mut self, cue: Cue, in_tick: bool) {
        let t = theme(cue.theme);
        for v in 0..MUSIC {
            self.synth.note_off(v);
            self.act[v] = None;
            self.later[v] = None;
        }
        let bpm = u32::from(t.bpm) * 256;
        let fresh = self.cur.is_none() && self.clock.position().tick == 0;
        if fresh {
            self.clock = Clock::new(bpm, t.rows_per_beat, t.beats_per_bar);
            self.done_tick = None;
        } else {
            self.clock.set_meter(t.rows_per_beat, t.beats_per_bar);
            if self.cur.is_none() {
                self.clock.glide(bpm, 0);
            } else if cue.theme != ThemeId::Friend {
                self.clock.glide(bpm, 2);
            }
        }
        self.cur = Some(cue.theme);
        self.intensity = cue.intensity;
        self.pending = None;
        self.refresh_scale();
        let row = self.clock.position().row;
        let unprocessed = self.clock.row_start() && (in_tick || self.done_tick != Some(self.clock.position().tick));
        self.start_row = if unprocessed { row } else { row + 1 };
        self.kick = unprocessed && !in_tick;
        let ramp = if fresh { 64 } else { self.beat_samples() };
        self.apply_gains(ramp, ramp);
    }

    /// Steps the music and the stinger by one tick.
    fn on_tick(&mut self) {
        let pos = self.clock.position();
        self.done_tick = Some(pos.tick);
        for a in self.act.iter_mut().flatten() {
            a.age += 1;
        }
        step_later(&mut self.synth, &mut self.act, &mut self.later);
        if let Some(p) = self.pending {
            if pos.tick >= p.at_tick {
                self.start_theme(p.cue, true);
            }
        }
        if let (true, Some(id)) = (self.music_on, self.cur) {
            if self.clock.row_start() && pos.row >= self.start_row {
                let idx = (pos.row - self.start_row) as usize;
                let t = theme(id);
                let root = i32::from(t.root) + self.shift;
                let (rpb, bpb) = self.clock.meter();
                let feel = Feel {
                    swing: t.swing,
                    dynamics: t.dynamics,
                    human: t.human,
                    seed: self.seed,
                    rows_per_beat: u32::from(rpb),
                    rows_per_bar: u32::from(rpb) * u32::from(bpb),
                };
                for l in t.layers {
                    start_layer_row(&mut self.synth, &mut self.act, &mut self.later, l, root, idx, &feel);
                }
            }
            for (v, a) in self.act.iter_mut().enumerate() {
                if let Some(a) = a {
                    roll_tick(&mut self.synth, v, a);
                    effect_tick(&mut self.synth, v, a);
                }
            }
        }
        self.step_stinger();
    }

    fn step_stinger(&mut self) {
        let Some(st) = self.stinger.as_mut() else { return };
        st.ticks += 1;
        if let Some(a) = st.active.as_mut() {
            a.age += 1;
        }
        let mut done = false;
        if st.ticks % TICKS_PER_ROW == 0 {
            let row = (st.ticks / TICKS_PER_ROW) as usize;
            match st.cell(row) {
                Some(cell) => apply_cell(&mut self.synth, 7, st.ins, st.root, cell, 0, &mut st.active),
                None => done = true,
            }
        }
        if let Some(a) = st.active.as_mut() {
            roll_tick(&mut self.synth, 7, a);
            effect_tick(&mut self.synth, 7, a);
        }
        if done {
            self.synth.note_off(7);
            self.stinger = None;
            self.refresh_scale();
            let beat = self.beat_samples();
            self.apply_gains(beat, beat);
        }
    }
}

#[cfg(test)]
mod key_tests;
#[cfg(test)]
mod tests;
