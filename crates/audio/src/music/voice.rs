//! The notes of the engine: what a voice holds, how a row of a layer is planned and played,
//! and the per-tick effects (vibrato, sweep, roll). Pure helpers; `Music` owns the clock and the
//! transitions.

use super::*;

/// A note that sounds on a voice, with its effect state.
#[derive(Clone, Copy)]
pub(super) struct Active {
    pub(super) cell: Cell,
    pub(super) root: i32,
    pub(super) age: u32,
    /// Pulse-width sweep period in ticks; 0 for none.
    pub(super) sweep: u8,
    /// Fixed pitch offset in sixteenths of a semitone (a detuned echo).
    pub(super) detune: i8,
    /// Ticks between strikes of a `Roll`; 0 for none.
    pub(super) roll: u8,
    /// The instrument a roll strikes again, at its current volume.
    pub(super) ins: Instrument,
}

/// A note start held back by swing or by a human late hit.
#[derive(Clone, Copy)]
pub(super) struct Later {
    /// Ticks left before the note starts.
    pub(super) ticks: u8,
    pub(super) ins: Instrument,
    pub(super) root: i32,
    pub(super) cell: Cell,
    pub(super) detune: i8,
}

/// How a theme plays: the swing, the bars' dynamics, the human touch.
#[derive(Clone, Copy)]
pub(super) struct Feel {
    pub(super) swing: u8,
    pub(super) dynamics: &'static [u8],
    pub(super) human: u8,
    pub(super) seed: u64,
    pub(super) rows_per_beat: u32,
    pub(super) rows_per_bar: u32,
}

/// One row of one layer as it will be played: its cell, its instrument at the row's
/// velocity and how many ticks late it starts.
pub(super) struct Plan {
    pub(super) cell: Cell,
    pub(super) ins: Instrument,
    pub(super) delay: u8,
}

/// A switch waiting for its quantum.
#[derive(Clone, Copy)]
pub(super) struct Pending {
    pub(super) cue: Cue,
    pub(super) at_tick: u64,
}

/// A stinger that plays row by row on voice 7.
pub(super) struct Stinger {
    pub(super) layer: &'static Layer,
    /// The layer's instrument at the stinger's level.
    pub(super) ins: Instrument,
    pub(super) root: i32,
    pub(super) ticks: u32,
    pub(super) active: Option<Active>,
    /// Over a sounding theme: the stinger's root above that theme's, and that theme's scale.
    pub(super) key: Option<(i32, Scale)>,
}

impl Stinger {
    /// The cell of a row as it sounds: moved into the key of the theme under it, if one plays.
    pub(super) fn cell(&self, row: usize) -> Option<Cell> {
        let cell = *self.layer.rows.get(row)?;
        Some(match &self.key {
            Some((offset, scale)) => in_key(cell, *offset, scale),
            None => cell,
        })
    }
}

/// The pitch of a speech blip: the root, second, third, fifth or sixth degree of a scale whose
/// root is the MIDI note `root`, chosen by `seed` and placed from MIDI 64 to 75.
pub(super) fn blip_pitch(root: i32, scale: &Scale, seed: u32) -> u8 {
    const DEGREES: [usize; 5] = [0, 1, 2, 4, 5];
    let degree = DEGREES[(crate::mix(u64::from(seed)) % 5) as usize];
    let class = (root + scale.degree(degree)).rem_euclid(12);
    (64 + (class - 64).rem_euclid(12)) as u8
}

/// Vibrato offsets in sixteenths of a semitone over eight ticks (about 6 Hz), full depth: three
/// sixteenths is 19 cents. Six (37 cents) sounded like a note out of tune (2026-12-16).
const VIB: [i32; 8] = [0, 2, 3, 2, 0, -2, -3, -2];

/// Pulse widths a sweep steps through: 2, 1, 0, 1, 2, ...
pub(super) const SWEEP: [u8; 4] = [2, 1, 0, 1];

/// The vibrato's offset at an age in ticks: none for a row, then ramping in over the next.
pub(super) fn vib_at(age: u32) -> i32 {
    let depth = age.saturating_sub(TICKS_PER_ROW).min(TICKS_PER_ROW) as i32;
    VIB[(age % 8) as usize] * depth / TICKS_PER_ROW as i32
}

/// The pitch a note has at its age.
pub(super) fn pitch_of(a: &Active) -> Pitch16 {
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
pub(super) fn apply_cell(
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
pub(super) fn mix(seed: u64, bar: u32, row: u32, voice: u8) -> u64 {
    let mut x = seed
        ^ u64::from(bar).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ u64::from(row).wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ u64::from(voice).wrapping_mul(0x94D0_49BB_1331_11EB);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The level of a bar at a row within it, 0 to 255, gliding towards the next bar's level.
pub(super) fn dynamics_at(dynamics: &[u8], bar: u32, row: u32, rows_per_bar: u32) -> i32 {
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
pub(super) fn plan(l: &Layer, feel: &Feel, i: usize, at: usize) -> Option<Plan> {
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
pub(super) fn play_plan(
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
pub(super) fn step_later(synth: &mut Synth, act: &mut [Option<Active>; MUSIC], later: &mut [Option<Later>; MUSIC]) {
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
pub(super) fn effect_tick(synth: &mut Synth, voice: usize, a: &Active) {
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
pub(super) fn roll_tick(synth: &mut Synth, voice: usize, a: &mut Active) {
    if a.roll > 0 && a.age > 0 && a.age < TICKS_PER_ROW && a.age.is_multiple_of(u32::from(a.roll)) {
        a.ins.volume = (u32::from(a.ins.volume) * 205 / 256) as u8;
        synth.note_on(voice, a.ins, pitch_of(a));
    }
}

/// Starts what a layer has on row `idx`, and what its echo repeats from `rows` rows before.
/// An echo with 0 rows doubles the layer in unison, `detune` sixteenths of a semitone away: at
/// most `UNISON_DETUNE` away and `UNISON_VOLUME` loud, whatever the score says.
pub(super) fn start_layer_row(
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
