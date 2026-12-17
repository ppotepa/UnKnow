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

/// A note that sounds on a voice, with its effect state.
#[derive(Clone, Copy)]
struct Active {
    cell: Cell,
    root: i32,
    age: u32,
    /// Pulse-width sweep period in ticks; 0 for none.
    sweep: u8,
    /// Fixed pitch offset in sixteenths of a semitone (a detuned echo).
    detune: i8,
    /// Ticks between strikes of a `Roll`; 0 for none.
    roll: u8,
    /// The instrument a roll strikes again, at its current volume.
    ins: Instrument,
}

/// A note start held back by swing or by a human late hit.
#[derive(Clone, Copy)]
struct Later {
    /// Ticks left before the note starts.
    ticks: u8,
    ins: Instrument,
    root: i32,
    cell: Cell,
    detune: i8,
}

/// How a theme plays: the swing, the bars' dynamics, the human touch.
#[derive(Clone, Copy)]
struct Feel {
    swing: u8,
    dynamics: &'static [u8],
    human: u8,
    seed: u64,
    rows_per_beat: u32,
    rows_per_bar: u32,
}

/// One row of one layer as it will be played: its cell, its instrument at the row's
/// velocity and how many ticks late it starts.
struct Plan {
    cell: Cell,
    ins: Instrument,
    delay: u8,
}

/// A switch waiting for its quantum.
#[derive(Clone, Copy)]
struct Pending {
    cue: Cue,
    at_tick: u64,
}

/// A stinger that plays row by row on voice 7.
struct Stinger {
    layer: &'static Layer,
    /// The layer's instrument at the stinger's level.
    ins: Instrument,
    root: i32,
    ticks: u32,
    active: Option<Active>,
    /// Over a sounding theme: the stinger's root above that theme's, and that theme's scale.
    key: Option<(i32, Scale)>,
}

impl Stinger {
    /// The cell of a row as it sounds: moved into the key of the theme under it, if one plays.
    fn cell(&self, row: usize) -> Option<Cell> {
        let cell = *self.layer.rows.get(row)?;
        Some(match &self.key {
            Some((offset, scale)) => in_key(cell, *offset, scale),
            None => cell,
        })
    }
}

/// The pitch of a speech blip: the root, second, third, fifth or sixth degree of a scale whose
/// root is the MIDI note `root`, chosen by `seed` and placed from MIDI 64 to 75.
fn blip_pitch(root: i32, scale: &Scale, seed: u32) -> u8 {
    const DEGREES: [usize; 5] = [0, 1, 2, 4, 5];
    let degree = DEGREES[(crate::mix(u64::from(seed)) % 5) as usize];
    let class = (root + scale.degree(degree)).rem_euclid(12);
    (64 + (class - 64).rem_euclid(12)) as u8
}

/// Vibrato offsets in sixteenths of a semitone over eight ticks (about 6 Hz), full depth: three
/// sixteenths is 19 cents. Six (37 cents) sounded like a note out of tune (2026-12-16).
const VIB: [i32; 8] = [0, 2, 3, 2, 0, -2, -3, -2];

/// Pulse widths a sweep steps through: 2, 1, 0, 1, 2, ...
const SWEEP: [u8; 4] = [2, 1, 0, 1];

/// The vibrato's offset at an age in ticks: none for a row, then ramping in over the next.
fn vib_at(age: u32) -> i32 {
    let depth = age.saturating_sub(TICKS_PER_ROW).min(TICKS_PER_ROW) as i32;
    VIB[(age % 8) as usize] * depth / TICKS_PER_ROW as i32
}

/// The pitch a note has at its age.
fn pitch_of(a: &Active) -> Pitch16 {
    let (semis, fine) = match a.cell {
        Cell::N(n) => (a.root + i32::from(n), 0),
        Cell::Arp(n, x, y) => {
            let off = [0, i32::from(x), i32::from(y)][(a.age % 3) as usize];
            (a.root + i32::from(n) + off, 0)
        }
        Cell::Vib(n) => (a.root + i32::from(n), vib_at(a.age)),
        Cell::Slide(p, q) => {
            let (p, q) = (i32::from(p) * 16, i32::from(q) * 16);
            let at = p + (q - p) * a.age.min(TICKS_PER_ROW - 1) as i32 / (TICKS_PER_ROW as i32 - 1);
            return (a.root * 16 + at + i32::from(a.detune)).clamp(0, 127 * 16) as Pitch16;
        }
        // Legato, accent and ghost differ from `N` in how they start, not in pitch.
        Cell::Leg(n) | Cell::Acc(n) | Cell::Ghost(n) => (a.root + i32::from(n), 0),
        Cell::Late(n, _) | Cell::Roll(n, _) => (a.root + i32::from(n), 0),
        Cell::Grace(g, n) => (a.root + i32::from(if a.age == 0 { g } else { n }), 0),
        // The drum body falls 12 semitones over 3 ticks, then stays.
        Cell::Thump(n) => (a.root + i32::from(n), -64 * a.age.min(3) as i32),
        Cell::Hold | Cell::Off => (a.root, 0),
    };
    (semis * 16 + fine + i32::from(a.detune)).clamp(0, 127 * 16) as Pitch16
}

/// Starts a row's cell on a voice. `Acc` and `Ghost` scale the instrument's volume; `Leg`
/// moves a sounding note without a new attack.
fn apply_cell(
    synth: &mut Synth,
    voice: usize,
    mut ins: Instrument,
    root: i32,
    cell: Cell,
    detune: i8,
    slot: &mut Option<Active>,
) {
    match cell {
        Cell::Hold => {}
        Cell::Off => {
            synth.note_off(voice);
            *slot = None;
        }
        Cell::Leg(_) if slot.is_some() && synth.busy(voice) => {
            if let Some(a) = slot.as_mut() {
                a.cell = cell;
                a.root = root;
                a.detune = detune;
                synth.set_pitch(voice, pitch_of(a));
            }
        }
        _ => {
            let f = match cell {
                Cell::Acc(_) => 345,
                Cell::Ghost(_) => 102,
                _ => 256,
            };
            ins.volume = (u32::from(ins.volume) * f / 256).min(255) as u8;
            if matches!(cell, Cell::Thump(_)) {
                ins = Instrument { wave: Wave::Triangle, attack: 10, decay: 2400, sustain: 0, release: 200, sweep: 0, ..ins };
            }
            let sweep = if ins.wave == Wave::Square { ins.sweep } else { 0 };
            let roll = if let Cell::Roll(_, t) = cell { t.clamp(1, 5) } else { 0 };
            let a = Active { cell, root, age: 0, sweep, detune, roll, ins };
            synth.note_on(voice, ins, pitch_of(&a));
            *slot = Some(a);
        }
    }
}

/// Mixes the seed, the bar, the row and the voice into 64 well-spread bits.
fn mix(seed: u64, bar: u32, row: u32, voice: u8) -> u64 {
    let mut x = seed
        ^ u64::from(bar).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(row).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ u64::from(voice).wrapping_mul(0x94D0_49BB_1331_11EB);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The level of a bar at a row within it, 0 to 255, gliding towards the next bar's level.
fn dynamics_at(dynamics: &[u8], bar: u32, row: u32, rows_per_bar: u32) -> i32 {
    if dynamics.is_empty() {
        return 255;
    }
    let len = dynamics.len();
    let d0 = i32::from(dynamics[bar as usize % len]);
    let d1 = i32::from(dynamics[(bar as usize + 1) % len]);
    d0 + (d1 - d0) * row as i32 / rows_per_bar.max(1) as i32
}

/// The cell a layer has at row `i`: `rows`, or `alt` on every second pass of the loop.
pub(crate) fn cell_at(l: &Layer, i: usize) -> Option<Cell> {
    let len = l.rows.len().max(1);
    let k = i % len;
    if !l.alt.is_empty() && (i / len) % 2 == 1 {
        if let Some(&c) = l.alt.get(k) {
            return Some(c);
        }
    }
    l.rows.get(k).copied()
}

/// What a layer plays at row `i`: the cell, the velocity (accent, bar level, human jitter)
/// and the late start. `at` is the row the note sounds on, which decides the swing.
fn plan(l: &Layer, feel: &Feel, i: usize, at: usize) -> Option<Plan> {
    let cell = cell_at(l, i)?;
    let rpb = feel.rows_per_beat.max(1);
    let rpbar = feel.rows_per_bar.max(1);
    let (bar, row) = ((i as u32) / rpbar, (i as u32) % rpbar);
    let accent = if l.accents.is_empty() { 255 } else { u32::from(l.accents[i % l.accents.len()]) };
    let level = dynamics_at(feel.dynamics, bar, row, rpbar) as u32;
    let h = mix(feel.seed, bar, row, l.voice);
    let amp = u32::from(feel.human) * 31 / 255;
    let jitter = (256 + ((h >> 16) % (2 * u64::from(amp) + 1)) as i64 - i64::from(amp)) as u32;
    let mut ins = l.ins;
    ins.volume = (u32::from(ins.volume) * accent / 255 * level / 255 * jitter / 256).min(255) as u8;
    let mut delay = 0;
    if !matches!(cell, Cell::Hold | Cell::Off) {
        if (at as u32 % rpb) % 2 == 1 {
            delay += feel.swing.min(3);
        }
        if let Cell::Late(_, t) = cell {
            delay += t.clamp(1, 5);
        }
        if feel.human >= 128 && (h >> 40).is_multiple_of(4) {
            delay += 1;
        }
    }
    Some(Plan { cell, ins, delay })
}

/// Starts a plan now, or holds it back for its late ticks.
#[allow(clippy::too_many_arguments)]
fn play_plan(
    synth: &mut Synth,
    act: &mut [Option<Active>; MUSIC],
    later: &mut [Option<Later>; MUSIC],
    voice: usize,
    root: i32,
    p: Plan,
    detune: i8,
) {
    if p.cell == Cell::Hold {
        return;
    }
    if p.delay > 0 {
        later[voice] = Some(Later { ticks: p.delay, ins: p.ins, root, cell: p.cell, detune });
    } else {
        later[voice] = None;
        apply_cell(synth, voice, p.ins, root, p.cell, detune, &mut act[voice]);
    }
}

/// Counts down the held-back notes by one tick and starts those that are due.
fn step_later(synth: &mut Synth, act: &mut [Option<Active>; MUSIC], later: &mut [Option<Later>; MUSIC]) {
    for v in 0..MUSIC {
        if let Some(l) = later[v].as_mut() {
            l.ticks = l.ticks.saturating_sub(1);
            if l.ticks == 0 {
                let l = *l;
                later[v] = None;
                apply_cell(synth, v, l.ins, l.root, l.cell, l.detune, &mut act[v]);
            }
        }
    }
}

/// Applies the per-tick pitch effect of a sounding note.
fn effect_tick(synth: &mut Synth, voice: usize, a: &Active) {
    if a.sweep > 0 && a.age.is_multiple_of(u32::from(a.sweep)) {
        synth.set_duty(voice, SWEEP[(a.age / u32::from(a.sweep) % 4) as usize]);
    }
    let moves = match a.cell {
        Cell::Arp(..) | Cell::Vib(_) | Cell::Slide(..) => true,
        Cell::Grace(..) => a.age == 1,
        Cell::Thump(_) => a.age <= 3,
        _ => false,
    };
    if a.age > 0 && moves {
        synth.set_pitch(voice, pitch_of(a));
    }
}

/// Strikes a roll again when its tick comes, each strike about 80 % of the one before.
fn roll_tick(synth: &mut Synth, voice: usize, a: &mut Active) {
    if a.roll > 0 && a.age > 0 && a.age < TICKS_PER_ROW && a.age.is_multiple_of(u32::from(a.roll)) {
        a.ins.volume = (u32::from(a.ins.volume) * 205 / 256) as u8;
        synth.note_on(voice, a.ins, pitch_of(a));
    }
}

/// Starts what a layer has on row `idx`, and what its echo repeats from `rows` rows before.
/// An echo with 0 rows doubles the layer in unison, `detune` sixteenths of a semitone away: at
/// most `UNISON_DETUNE` away and `UNISON_VOLUME` loud, whatever the score says.
fn start_layer_row(
    synth: &mut Synth,
    act: &mut [Option<Active>; MUSIC],
    later: &mut [Option<Later>; MUSIC],
    l: &Layer,
    root: i32,
    idx: usize,
    feel: &Feel,
) {
    let v = (l.voice as usize).min(MUSIC - 1);
    if let Some(p) = plan(l, feel, idx, idx) {
        play_plan(synth, act, later, v, root, p, 0);
    }
    if let Some(e) = l.echo {
        if idx >= usize::from(e.rows) {
            let ev = (e.voice as usize).min(MUSIC - 1);
            if let Some(mut p) = plan(l, feel, idx - usize::from(e.rows), idx) {
                let (volume, detune) = if e.rows == 0 {
                    (e.volume.min(UNISON_VOLUME), e.detune.clamp(-UNISON_DETUNE, UNISON_DETUNE))
                } else {
                    (e.volume, e.detune)
                };
                p.ins.volume = (u32::from(p.ins.volume) * u32::from(volume) / 255) as u8;
                play_plan(synth, act, later, ev, root, p, detune);
            }
        }
    }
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

    /// Lets the music rest: its voices fade out over about two seconds while the clock runs
    /// on, so that it comes back in time; `false` brings it back over a beat.
    pub fn rest(&mut self, on: bool) {
        if on != self.resting {
            self.resting = on;
            let beat = self.beat_samples();
            self.apply_gains(beat, RATE * 2);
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
mod tests {
    use super::*;

    fn cue(theme: ThemeId, intensity: u8) -> Cue {
        Cue { theme, intensity }
    }

    fn jump(v: &[i16]) -> i32 {
        v.windows(2).map(|w| (i32::from(w[1]) - i32::from(w[0])).abs()).max().unwrap_or(0)
    }

    fn flat() -> Feel {
        Feel { swing: 0, dynamics: &[], human: 0, seed: 1, rows_per_beat: 4, rows_per_bar: 16 }
    }

    static ROWS: [Cell; 4] = [Cell::N(0), Cell::Hold, Cell::N(7), Cell::Off];

    fn echo_layer(sweep: u8) -> Layer {
        Layer {
            voice: 0,
            from: 0,
            ins: Instrument {
                wave: Wave::Square,
                duty: 2,
                attack: 0,
                decay: 0,
                sustain: 255,
                release: 100,
                volume: 200,
                sweep,
            },
            rows: &ROWS,
            echo: Some(crate::score::Echo { voice: 4, rows: 3, volume: 128, detune: 0 }),
            accents: &[],
            alt: &[],
        }
    }

    fn plain(rows: &'static [Cell], attack: u32) -> Layer {
        let mut l = echo_layer(0);
        l.echo = None;
        l.ins.volume = 120;
        l.ins.attack = attack;
        l.rows = rows;
        l
    }

    /// Plays rows 0.. of a layer, 1200 samples each, and returns the samples.
    fn play_rows(l: &Layer, feel: &Feel, rows: usize) -> Vec<i16> {
        let mut synth = Synth::new();
        synth.set_master(MASTER);
        let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
        let mut out = vec![0i16; 1200 * rows];
        for idx in 0..rows {
            start_layer_row(&mut synth, &mut act, &mut later, l, 60, idx, feel);
            synth.render(&mut out[idx * 1200..(idx + 1) * 1200]);
        }
        out
    }

    fn peak(v: &[i16]) -> i32 {
        v.iter().map(|&x| i32::from(x).abs()).max().unwrap_or(0)
    }

    #[test]
    fn accents_change_the_peaks() {
        static R: [Cell; 2] = [Cell::N(0), Cell::N(0)];
        let mut l = plain(&R, 0);
        l.accents = &[255, 64];
        let out = play_rows(&l, &flat(), 2);
        let (a, b) = (peak(&out[..1200]), peak(&out[1200..]));
        assert!(a > b * 3 && b > 0, "{a} {b}");
    }

    #[test]
    fn dynamics_glide_within_a_bar() {
        static R: [Cell; 1] = [Cell::N(0)];
        let l = plain(&R, 0);
        let feel = Feel { dynamics: &[255, 64], ..flat() };
        let vols: Vec<u8> = (0..16).map(|i| plan(&l, &feel, i, i).unwrap().ins.volume).collect();
        assert!(vols.windows(2).all(|w| w[1] <= w[0]) && vols[0] > vols[15] + 40, "{vols:?}");
        assert_eq!(plan(&l, &feel, 16, 16).unwrap().ins.volume, 30);
    }

    #[test]
    fn swing_delays_the_off_row_by_exactly_swing_ticks() {
        static R: [Cell; 2] = [Cell::N(0), Cell::N(2)];
        let l = plain(&R, 0);
        let feel = Feel { swing: 2, ..flat() };
        let mut synth = Synth::new();
        let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
        start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 0, &feel);
        assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(0)));
        start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 1, &feel);
        assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(0)));
        step_later(&mut synth, &mut act, &mut later);
        assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(0)));
        step_later(&mut synth, &mut act, &mut later);
        assert_eq!(act[0].map(|a| a.cell), Some(Cell::N(2)));
        assert!(later[0].is_none());
        // Even rows stay on the grid.
        start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 2, &feel);
        assert!(later[0].is_none());
    }

    #[test]
    fn ghost_is_quieter_and_accent_louder_than_plain() {
        static P: [Cell; 1] = [Cell::N(0)];
        static G: [Cell; 1] = [Cell::Ghost(0)];
        static A: [Cell; 1] = [Cell::Acc(0)];
        let level = |r: &'static [Cell]| peak(&play_rows(&plain(r, 0), &flat(), 1));
        let (n, g, a) = (level(&P), level(&G), level(&A));
        assert!(g * 2 < n && n < a, "{g} {n} {a}");
    }

    #[test]
    fn legato_keeps_the_envelope() {
        static L: [Cell; 3] = [Cell::N(0), Cell::Hold, Cell::Leg(7)];
        static N: [Cell; 3] = [Cell::N(0), Cell::Hold, Cell::N(7)];
        let after = |r: &'static [Cell]| {
            let out = play_rows(&plain(r, 600), &flat(), 3);
            (peak(&out[1200..2400]), peak(&out[2400..2500]))
        };
        let (before, leg) = after(&L);
        let (_, restart) = after(&N);
        assert!(leg * 10 >= before * 9, "{before} {leg}");
        assert!(restart * 2 < leg, "{leg} {restart}");
        // On a silent voice a legato note starts like N.
        let mut synth = Synth::new();
        let mut slot = None;
        apply_cell(&mut synth, 0, plain(&L, 0).ins, 60, Cell::Leg(3), 0, &mut slot);
        assert!(synth.busy(0) && slot.is_some());
    }

    /// Runs one layer's first row, then ticks: returns the active note per tick (age 0..).
    fn run_ticks(l: &Layer, feel: &Feel, row: usize, ticks: usize) -> (Vec<Option<Active>>, Vec<i16>) {
        let mut synth = Synth::new();
        synth.set_master(MASTER);
        let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
        let mut seen = vec![];
        let mut out = vec![];
        start_layer_row(&mut synth, &mut act, &mut later, l, 60, row, feel);
        for t in 0..ticks {
            if t > 0 {
                for a in act.iter_mut().flatten() {
                    a.age += 1;
                }
                step_later(&mut synth, &mut act, &mut later);
            }
            if let Some(a) = act[0].as_mut() {
                roll_tick(&mut synth, 0, a);
                effect_tick(&mut synth, 0, a);
            }
            seen.push(act[0]);
            let mut b = vec![0i16; 200];
            synth.render(&mut b);
            out.extend(b);
        }
        (seen, out)
    }

    fn first_sound(out: &[i16]) -> usize {
        out.iter().position(|&x| x != 0).unwrap_or(usize::MAX) / 200
    }

    #[test]
    fn late_starts_after_the_row_and_after_swing() {
        static L: [Cell; 2] = [Cell::Late(0, 3), Cell::Late(0, 3)];
        static N: [Cell; 2] = [Cell::N(0), Cell::N(0)];
        let tick_of = |r: &'static [Cell], row| first_sound(&run_ticks(&plain(r, 0), &flat(), row, 8).1);
        assert_eq!(tick_of(&N, 0), 0);
        assert_eq!(tick_of(&L, 0), 3);
        let swung = Feel { swing: 2, ..flat() };
        assert_eq!(first_sound(&run_ticks(&plain(&L, 0), &swung, 1, 8).1), 5);
        assert_eq!(first_sound(&run_ticks(&plain(&N, 0), &swung, 1, 8).1), 2);
    }

    #[test]
    fn roll_strikes_three_times_each_softer() {
        static R: [Cell; 1] = [Cell::Roll(0, 2)];
        let mut l = plain(&R, 0);
        l.ins.volume = 200;
        let (seen, out) = run_ticks(&l, &flat(), 0, 6);
        let vols: Vec<u8> = seen.iter().flatten().map(|a| a.ins.volume).collect();
        assert_eq!(vols, [200, 200 * 205 / 256, 200 * 205 / 256 * 205 / 256].iter().flat_map(|&v| [v as u8, v as u8]).collect::<Vec<_>>());
        let peaks: Vec<i32> = (0..3).map(|k| peak(&out[k * 400 + 20..k * 400 + 200])).collect();
        assert!(peaks[0] > peaks[1] && peaks[1] > peaks[2] && peaks[2] > 0, "{peaks:?}");
    }

    #[test]
    fn grace_is_one_tick_then_the_note() {
        static G: [Cell; 1] = [Cell::Grace(2, 0)];
        let l = plain(&G, 0);
        let (seen, out) = run_ticks(&l, &flat(), 0, 3);
        let p: Vec<Pitch16> = seen.iter().flatten().map(pitch_of).collect();
        assert_eq!(p[0], p[1] + 32);
        assert_eq!(p[1], p[2]);
        // One attack: with a slow attack the level only rises through the row.
        let slow = plain(&G, 600);
        let (_, o) = run_ticks(&slow, &flat(), 0, 3);
        assert!(peak(&o[400..600]) > peak(&o[..200]), "single envelope");
        assert!(out.iter().any(|&x| x != 0));
    }

    #[test]
    fn thump_is_a_triangle_even_on_noise_and_falls_an_octave() {
        static T: [Cell; 1] = [Cell::Thump(36)];
        let mut l = plain(&T, 0);
        l.ins.wave = Wave::Noise;
        l.echo = Some(crate::score::Echo { voice: 4, rows: 0, volume: 128, detune: 3 });
        let (seen, out) = run_ticks(&l, &flat(), 0, 5);
        assert!(out.iter().any(|&x| x != 0));
        let p: Vec<Pitch16> = seen.iter().flatten().map(pitch_of).collect();
        assert_eq!(p[0], p[3] + 12 * 16);
        assert_eq!(p[3], p[4]);
        let mut synth = Synth::new();
        let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
        start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 0, &flat());
        assert_eq!(act[0].map(|a| a.ins.wave), Some(Wave::Triangle));
        assert!(synth.busy(4));
    }

    #[test]
    fn alt_plays_on_every_second_pass() {
        static R: [Cell; 2] = [Cell::N(0), Cell::N(1)];
        static ALT: [Cell; 1] = [Cell::N(9)];
        let mut l = plain(&R, 0);
        l.alt = &ALT;
        let cells: Vec<Cell> = (0..8).map(|i| cell_at(&l, i).unwrap()).collect();
        use Cell::N;
        assert_eq!(cells, [N(0), N(1), N(9), N(1), N(0), N(1), N(9), N(1)]);
    }

    #[test]
    fn detuned_unison_beats() {
        static R: [Cell; 1] = [Cell::N(0)];
        let mk = |detune| {
            let mut l = plain(&R, 0);
            l.echo = Some(crate::score::Echo { voice: 4, rows: 0, volume: 255, detune });
            l
        };
        let straight = play_rows(&mk(0), &flat(), 2);
        let beating = play_rows(&mk(1), &flat(), 2);
        assert_ne!(straight, beating);
        assert!(peak(&beating) > 0);
        let mut synth = Synth::new();
        let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
        start_layer_row(&mut synth, &mut act, &mut later, &mk(-1), 60, 0, &flat());
        assert_eq!(act[4].map(|a| a.detune), Some(-1));
        assert!(synth.busy(0) && synth.busy(4));
    }

    /// A unison double is a quiet chorus whatever the score says: a copy written 3 sixteenths
    /// away at full volume plays 1 away at `UNISON_VOLUME`. A delayed echo keeps what it has.
    #[test]
    fn a_unison_double_is_held_to_a_chorus() {
        static R: [Cell; 4] = [Cell::N(0), Cell::Hold, Cell::Hold, Cell::Hold];
        let mk = |rows, detune| {
            let mut l = plain(&R, 0);
            l.echo = Some(crate::score::Echo { voice: 4, rows, volume: 255, detune });
            l
        };
        let copy = |l: &Layer, idx: usize| {
            let mut synth = Synth::new();
            let (mut act, mut later) = ([None; MUSIC], [None; MUSIC]);
            for i in 0..=idx {
                start_layer_row(&mut synth, &mut act, &mut later, l, 60, i, &flat());
            }
            act[4].map(|a| (a.detune, a.ins.volume))
        };
        assert_eq!(copy(&mk(0, 3), 0), Some((UNISON_DETUNE, (120 * u32::from(UNISON_VOLUME) / 255) as u8)));
        assert_eq!(copy(&mk(0, -3), 0), Some((-UNISON_DETUNE, (120 * u32::from(UNISON_VOLUME) / 255) as u8)));
        assert_eq!(copy(&mk(2, 3), 2), Some((3, 120)));
    }

    #[test]
    fn human_is_deterministic_per_seed() {
        static R: [Cell; 1] = [Cell::N(0)];
        let l = plain(&R, 0);
        let run = |seed| {
            let feel = Feel { human: 200, seed, ..flat() };
            (0..64).map(|i| plan(&l, &feel, i, i).map(|p| (p.ins.volume, p.delay)).unwrap()).collect::<Vec<_>>()
        };
        assert_eq!(run(7), run(7));
        assert_ne!(run(7), run(8));
        let a = run(7);
        assert!(a.iter().any(|x| x.1 == 1) && a.iter().any(|x| x.1 == 0));
        assert!(a.iter().all(|x| u32::from(x.0) <= 120 + 120 * 13 / 100 && u32::from(x.0) >= 120 * 87 / 100 - 1), "{a:?}");
        let calm = Feel { human: 0, ..flat() };
        assert!((0..16).all(|i| plan(&l, &calm, i, i).map(|p| (p.ins.volume, p.delay)) == Some((120, 0))));
    }

    #[test]
    fn echo_starts_exactly_n_rows_later() {
        let l = echo_layer(0);
        let mut synth = Synth::new();
        let mut act = [None; MUSIC];
        let mut later = [None; MUSIC];
        for idx in 0..6 {
            start_layer_row(&mut synth, &mut act, &mut later, &l, 60, idx, &flat());
            assert!(synth.busy(0));
            assert_eq!(synth.busy(4), idx >= 3, "row {idx}");
            if idx == 3 {
                assert_eq!(act[4].map(|a| a.cell), Some(Cell::N(0)));
            }
        }
        assert!(act[4].is_some());
    }

    #[test]
    fn echo_is_deterministic_and_chunk_free() {
        let l = echo_layer(0);
        let play = |chunks: &[usize]| {
            let mut synth = Synth::new();
            synth.set_master(MASTER);
            let mut act = [None; MUSIC];
            let mut later = [None; MUSIC];
            let mut out = Vec::new();
            for idx in 0..8 {
                start_layer_row(&mut synth, &mut act, &mut later, &l, 60, idx, &flat());
                let mut buf = vec![0i16; 1200];
                let mut at = 0;
                let mut i = 0;
                while at < buf.len() {
                    let n = chunks[i % chunks.len()].min(buf.len() - at);
                    synth.render(&mut buf[at..at + n]);
                    at += n;
                    i += 1;
                }
                out.extend(buf);
            }
            out
        };
        let a = play(&[1200]);
        assert_eq!(a, play(&[7, 64, 929]));
        assert_eq!(a, play(&[1200]));
        assert!(a.iter().any(|&x| x != 0));
    }

    #[test]
    fn sweep_changes_the_duty_over_time() {
        let mut l = echo_layer(1);
        l.echo = None;
        let mut synth = Synth::new();
        let mut act = [None; MUSIC];
        let mut later = [None; MUSIC];
        start_layer_row(&mut synth, &mut act, &mut later, &l, 60, 0, &flat());
        let ratio = |v: &[i16]| v.iter().filter(|&&x| x > 0).count() * 1000 / v.len();
        let mut r = Vec::new();
        for _ in 0..3 {
            effect_tick(&mut synth, 0, act[0].as_ref().unwrap());
            let mut b = vec![0i16; 3000];
            synth.render(&mut b);
            r.push(ratio(&b[200..]));
            act[0].as_mut().unwrap().age += 1;
        }
        assert!(r[0].abs_diff(500) < 40 && r[1].abs_diff(250) < 40 && r[2].abs_diff(125) < 40, "{r:?}");
    }

    #[test]
    fn vibrato_is_delayed_then_ramps() {
        assert!((0..=TICKS_PER_ROW).all(|a| vib_at(a) == 0));
        // Never deeper than 3 sixteenths of a semitone (19 cents), and that depth is reached.
        assert_eq!((0..40).map(vib_at).max().unwrap(), 3);
        assert_eq!((0..40).map(vib_at).min().unwrap(), -3);
        // Two ticks into the ramp it is at most a third of the full depth.
        assert!(vib_at(TICKS_PER_ROW + 2).abs() <= 1);
        // It ramps: the first swing is smaller than a later one.
        let swing = |from: u32| (from..from + 8).map(|a| vib_at(a).abs()).max().unwrap();
        assert!(swing(TICKS_PER_ROW) < swing(3 * TICKS_PER_ROW));
    }

    #[test]
    fn chunking_is_invisible() {
        let make = || {
            let mut m = Music::new(3);
            m.cue(cue(ThemeId::Day, 3));
            m.cue_at(cue(ThemeId::Fear, 3), Quantum::Bar);
            m
        };
        let total = 3 * RATE as usize;
        let mut a = vec![0i16; total];
        make().render(&mut a);
        let mut b = vec![0i16; total];
        let mut m = make();
        let (mut at, mut i) = (0, 0);
        while at < total {
            let len = [7, 64, 929][i % 3].min(total - at);
            m.render(&mut b[at..at + len]);
            at += len;
            i += 1;
        }
        assert_eq!(a, b);
        assert!(a.iter().any(|&x| x != 0));
    }

    /// Largest step of a steady theme (square edges already jump this much).
    fn steady(id: ThemeId) -> i32 {
        let mut m = Music::new(0);
        m.cue(cue(id, 3));
        let mut out = vec![0i16; 4 * RATE as usize];
        m.render(&mut out);
        jump(&out)
    }

    #[test]
    fn no_click_around_switch_and_stinger() {
        // A square wave steps by its full height; a switch or stinger may add at most 4000.
        let limit = steady(ThemeId::Day).max(steady(ThemeId::Fear)) + 4000;
        let mut m = Music::new(0);
        m.cue(cue(ThemeId::Day, 3));
        let mut warm = vec![0i16; 2 * RATE as usize];
        m.render(&mut warm);
        m.cue(cue(ThemeId::Fear, 3));
        let mut out = vec![0i16; 2 * RATE as usize];
        m.render(&mut out);
        assert_eq!(m.now().theme, Some(ThemeId::Fear));
        assert!(jump(&out) < limit, "switch {}", jump(&out));
        m.stinger(ThemeId::Hearth);
        let mut out = vec![0i16; 2 * RATE as usize];
        m.render(&mut out);
        assert!(jump(&out) < limit, "stinger {}", jump(&out));
    }

    #[test]
    fn bar_switch_lands_on_the_next_bar() {
        let mut m = Music::new(0);
        m.cue(cue(ThemeId::Day, 1));
        let mut buf = [0i16; 1];
        for _ in 0..30_000 {
            m.render(&mut buf);
        }
        m.cue_at(cue(ThemeId::Night, 1), Quantum::Bar);
        let before = m.now();
        assert_eq!(before.pending, Some(ThemeId::Night));
        let mut last = before;
        let mut switched = false;
        for _ in 0..100_000 {
            m.render(&mut buf);
            let now = m.now();
            if now.theme != last.theme {
                assert_eq!(now.theme, Some(ThemeId::Night));
                assert_eq!(now.beat, 0);
                assert_eq!(now.bar, before.bar + 1);
                assert_eq!(last.bar, before.bar);
                switched = true;
                break;
            }
            last = now;
        }
        assert!(switched);
    }

    #[test]
    fn three_cues_in_a_beat_make_one_switch() {
        let mut m = Music::new(0);
        m.cue(cue(ThemeId::Day, 1));
        let mut buf = [0i16; 16];
        for _ in 0..1000 {
            m.render(&mut buf);
        }
        m.cue(cue(ThemeId::Fear, 3));
        m.cue(cue(ThemeId::Tension, 2));
        m.cue(cue(ThemeId::Tavern, 2));
        let mut seen = vec![];
        let mut last = m.now().theme;
        for _ in 0..(12 * RATE as usize / 16) {
            m.render(&mut buf);
            let t = m.now().theme;
            if t != last {
                seen.push(t);
                last = t;
            }
        }
        assert_eq!(seen, vec![Some(ThemeId::Tavern)]);
        assert_eq!(m.now().intensity, 2);
    }

    #[test]
    fn music_off_is_near_silence() {
        let mut m = Music::new(0);
        m.cue(cue(ThemeId::Day, 3));
        let mut out = vec![0i16; RATE as usize];
        m.render(&mut out);
        m.set_music(false);
        let mut out = vec![0i16; 3000];
        m.render(&mut out);
        let peak = out[1000..].iter().map(|&x| i32::from(x).abs()).max().unwrap();
        assert!(peak <= 8, "{peak}");
        m.set_music(true);
        let mut out = vec![0i16; RATE as usize];
        m.render(&mut out);
        assert!(out.iter().any(|&x| x.unsigned_abs() > 100));
    }

    fn rms(v: &[i16]) -> u64 {
        let sum: u64 = v.iter().map(|&x| (i64::from(x) * i64::from(x)) as u64).sum();
        ((sum / v.len().max(1) as u64) as f64).sqrt() as u64
    }

    /// One second of Day at level 2 after two seconds of settling, with `change` applied in between.
    fn day_after(change: impl Fn(&mut Music)) -> Vec<i16> {
        let mut m = Music::new(0);
        m.cue(cue(ThemeId::Day, 2));
        let mut out = vec![0i16; 2 * RATE as usize];
        m.render(&mut out);
        change(&mut m);
        let mut out = vec![0i16; 4 * RATE as usize];
        m.render(&mut out);
        out[3 * RATE as usize..].to_vec()
    }

    #[test]
    fn the_volume_and_the_duck_lower_the_music_and_a_rest_silences_it() {
        let full = rms(&day_after(|_| {}));
        let half = rms(&day_after(|m| m.set_volume(128)));
        let ducked = rms(&day_after(|m| m.duck(50)));
        let resting = day_after(|m| m.rest(true));
        assert!(full > 160, "{full}");
        assert!(half * 10 < full * 7 && half * 10 > full * 3, "{half} of {full}");
        assert!(ducked * 10 < full * 7 && ducked * 10 > full * 3, "{ducked} of {full}");
        assert!(resting.iter().all(|&x| x.unsigned_abs() <= 8), "a rest is silent");
    }

    #[test]
    fn a_rest_ends_and_the_music_is_back_and_effects_sound_through_it() {
        let mut m = Music::new(0);
        m.cue(cue(ThemeId::Day, 2));
        m.rest(true);
        let mut out = vec![0i16; 3 * RATE as usize];
        m.render(&mut out);
        assert!(m.resting());
        m.effect(0, crate::footstep(false));
        let mut out = vec![0i16; 2000];
        m.render(&mut out);
        assert!(out.iter().any(|&x| x.unsigned_abs() > 100), "a step sounds while the music rests");
        m.rest(false);
        let mut out = vec![0i16; 2 * RATE as usize];
        m.render(&mut out);
        assert!(rms(&out[RATE as usize..]) > 160, "the music is back");
    }

    #[test]
    fn passes_count_the_loops_of_the_playing_theme() {
        let mut m = Music::new(0);
        assert_eq!(m.passes(), 0);
        m.cue(cue(ThemeId::Fear, 3));
        let mut out = vec![0i16; RATE as usize];
        m.render(&mut out);
        assert_eq!(m.passes(), 0);
        // Fear's loop is 12 seconds: after 13 it has come round once.
        for _ in 0..12 {
            m.render(&mut out);
        }
        assert_eq!(m.passes(), 1);
    }

    #[test]
    fn every_theme_sounds_at_full_intensity() {
        for id in ThemeId::ALL {
            let mut m = Music::new(2);
            m.cue(cue(id, 3));
            let mut out = vec![0i16; 4 * RATE as usize];
            m.render(&mut out);
            let peak = out.iter().map(|&x| i32::from(x).abs()).max().unwrap();
            assert!(peak > 0, "{id:?} is silent");
        }
    }

    /// The notes the stinger sounds now, as MIDI notes (both ends of a slide).
    fn stinger_notes(m: &Music) -> Vec<i32> {
        let active = m.stinger.as_ref().and_then(|st| st.active);
        active.map(|a| crate::themes::harmony::pitches_of(a.cell).into_iter().map(|p| a.root + p).collect()).unwrap_or_default()
    }

    /// Every stinger over every theme has no note outside that theme's scale, with the seed's
    /// shift of the roots in force; with nothing sounding it plays as written.
    #[test]
    fn a_stinger_plays_in_the_key_of_the_theme_under_it() {
        let seed = 3;
        for over in ThemeId::ALL {
            let scale = scale_of(theme(over));
            let root = i32::from(theme(over).root) + (seed % 5) as i32;
            for from in ThemeId::ALL {
                if !pitched(&theme(from).stinger) {
                    continue;
                }
                let mut m = Music::new(seed);
                m.cue(cue(over, 1));
                m.render(&mut [0i16; 4000]);
                m.stinger(from);
                let mut heard = 0;
                while m.stinger.is_some() {
                    for midi in stinger_notes(&m) {
                        assert!(scale.has(midi - root), "the {} stinger over {}: MIDI {midi} is outside the scale", from.name(), over.name());
                        heard += 1;
                    }
                    m.render(&mut [0i16; 256]);
                }
                assert!(heard > 0, "the {} stinger over {} was not heard", from.name(), over.name());
            }
        }
        // Tension's stinger starts on the flat second of E, an F: outside Hearth's D major.
        let written = theme(ThemeId::Tension).stinger.rows[0];
        let first = |m: &Music| m.stinger.as_ref().and_then(|st| st.active).map(|a| a.cell);
        let mut m = Music::new(seed);
        m.cue(cue(ThemeId::Hearth, 1));
        m.stinger(ThemeId::Tension);
        assert!(first(&m).is_some_and(|c| c != written), "{:?}", first(&m));
        // Alone, and over music that rests, it plays as written.
        let mut m = Music::new(seed);
        m.stinger(ThemeId::Tension);
        assert_eq!(first(&m), Some(written));
        let mut m = Music::new(seed);
        m.cue(cue(ThemeId::Hearth, 1));
        m.rest(true);
        m.stinger(ThemeId::Tension);
        assert_eq!(first(&m), Some(written));
    }

    /// A speech blip is a note of the scale of the theme under it, from MIDI 64 to 76, and the
    /// seed gives at least 3 different pitches; with no theme it is in C major. It is soft and short.
    #[test]
    fn a_speech_blip_is_a_soft_note_of_the_playing_scale() {
        let distinct = |pitches: &[u8]| {
            let mut d = pitches.to_vec();
            d.sort_unstable();
            d.dedup();
            d.len()
        };
        for id in ThemeId::ALL {
            let scale = scale_of(theme(id));
            for shift in 0..5 {
                let root = i32::from(theme(id).root) + shift;
                let pitches: Vec<u8> = (0..64).map(|seed| blip_pitch(root, &scale, seed)).collect();
                for &p in &pitches {
                    assert!((64..=76).contains(&p), "{id:?}: a blip at MIDI {p}");
                    assert!(scale.has(i32::from(p) - root), "{id:?} shift {shift}: the blip {p} is outside the scale");
                }
                assert!(distinct(&pitches) >= 3, "{id:?}: {} blip pitches", distinct(&pitches));
            }
        }
        let alone: Vec<u8> = (0..64).map(|seed| blip_pitch(60, &Scale::MAJOR, seed)).collect();
        assert!(alone.iter().all(|p| [72, 74, 64, 67, 69].contains(p)), "{alone:?}");
        assert!(distinct(&alone) >= 3);
        // The note itself: a triangle of at most volume 60 that is over in about 900 samples.
        let mut m = Music::new(0);
        m.blip(5);
        let mut out = vec![0i16; 2000];
        m.render(&mut out);
        let top = out.iter().map(|&x| i32::from(x).abs()).max().unwrap();
        assert!(top > 300 && top <= 2600, "{top}");
        assert!(out[1000..].iter().all(|&x| x.unsigned_abs() <= 8), "the blip is over");
    }
}
