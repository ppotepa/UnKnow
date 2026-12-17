//! T7 · Stranger. A figure at the docks in A Aeolian with a Phrygian touch: sparse fiddle phrases with ghost notes, cuts and pushed
//! notes, creaking accents off the beat, a syncopated minor bed, a bass with octave jumps and a run into the change, and a bodhran
//! that plays a phrase of eight bars. Bar 8 closes in a tutti kime and a rest; every second pass the bed climbs an octave and steadies.

use crate::score::Cell::{self, Arp as A, Acc as C, Ghost as G, Hold as H, Leg as L, Off as O, Slide as S, Vib as V, N};
use crate::score::Cell::{Grace as K, Late as T, Roll as R, Thump as U};
use crate::score::{Echo, Layer, Theme, ThemeId};
use crate::synth::{table, Instrument, Wave};
const FIDDLE: Instrument = Instrument { wave: Wave::Table(table::STRING), duty: 0, attack: 120, decay: 3000, sustain: 140, release: 1500, volume: 255, sweep: 0 };
const BED: Instrument = Instrument { wave: Wave::Square, duty: 0, attack: 40, decay: 1800, sustain: 110, release: 600, volume: 187, sweep: 0 };
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 150, decay: 3000, sustain: 170, release: 1500, volume: 255, sweep: 0 };
const TICK: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 10, decay: 500, sustain: 0, release: 150, volume: 165, sweep: 0 };
const HARM: Instrument = Instrument { wave: Wave::Square, duty: 2, attack: 300, decay: 3500, sustain: 120, release: 2000, volume: 154, sweep: 0 };
const REED: Instrument = Instrument { wave: Wave::Table(table::REED), duty: 0, attack: 500, decay: 3000, sustain: 140, release: 2500, volume: 255, sweep: 0 };

static LEAD_ROWS: [Cell; 128] = [
    V(12), H, H, H, H, H, G(14), H, C(15), H, H, L(14), V(12), H, H, G(10),
    K(14,12), H, H, H, H, G(15), H, H, C(17), H, H, L(14), V(14), H, H, O,
    V(10), H, H, H, H, G(12), H, H, K(13,12), H, H, H, T(12,3), H, O, G(7),
    V(10), H, H, H, G(12), H, H, L(10), V(7), H, H, H, H, T(10,3), H, N(14),
    V(15), H, H, H, H, G(17), H, H, S(17,19), H, H, H, V(17), H, O, H,
    V(20), H, H, H, G(17), H, H, L(15), V(14), H, H, T(12,2), V(12), H, H, H,
    V(12), H, H, H, H, G(15), H, H, C(14), V(12), H, H, H, O, H, G(12),
    V(10), H, H, H, H, G(10), H, H, G(7), H, C(19), H, H, C(15), O, H,
];

static LEAD_ALT: [Cell; 128] = [
    V(12), H, H, H, H, H, G(14), H, C(15), H, T(14,3), H, K(14,12), H, H, G(10),
    V(12), H, H, H, H, G(15), H, H, C(17), H, H, L(15), V(14), H, H, G(12),
    K(12,10), H, H, H, H, G(12), H, H, K(13,12), H, H, T(13,2), V(12), H, O, H,
    V(10), H, H, H, G(12), H, H, L(10), V(7), H, H, T(10,2), H, L(10), H, N(14),
    V(15), H, H, H, H, G(17), H, H, S(17,19), H, H, H, K(19,17), H, O, H,
    V(20), H, H, H, G(17), H, H, L(15), L(14), L(12), L(14), H, V(12), H, H, G(14),
    V(12), H, H, H, H, G(15), H, H, C(14), V(12), H, T(10,3), H, H, O, H,
    V(10), H, H, G(10), L(7), L(10), L(10), L(12), H, H, C(19), H, H, C(15), O, H,
];

static BED_ROWS: [Cell; 128] = [
    A(12,3,7), H, H, A(12,3,7), H, H, A(7,5,12), H, A(12,3,7), H, H, A(7,5,12), H, O, H, H,
    A(12,3,7), H, A(12,3,7), H, A(12,3,7), H, O, H, A(12,3,7), H, A(7,5,12), H, A(7,5,12), H, O, A(8,4,7),
    A(8,4,7), H, H, A(8,4,7), H, H, A(8,4,7), H, A(8,4,7), H, H, A(8,4,7), H, O, H, A(7,3,7),
    A(7,3,7), H, H, H, H, H, A(7,3,7), H, H, H, A(7,3,7), H, H, H, O, A(7,5,12),
    A(12,3,7), H, H, H, H, H, H, H, A(12,3,7), H, H, H, O, H, H, A(5,3,7),
    A(5,3,7), H, A(5,3,7), H, A(5,3,7), H, O, H, A(5,3,7), H, A(5,3,7), H, A(5,3,7), H, O, A(12,3,7),
    A(12,3,7), H, H, A(12,3,7), H, H, A(12,3,7), H, A(7,5,12), H, H, A(12,3,7), H, O, H, A(7,3,7),
    A(7,3,7), H, H, A(7,3,7), H, H, A(7,3,7), H, O, H, C(7), H, H, C(10), O, H,
];

static BED_ALT: [Cell; 128] = [
    A(24,3,7), H, H, H, A(19,5,12), H, H, H, A(19,5,12), H, H, H, A(24,3,7), H, O, H,
    A(24,3,7), H, H, H, A(24,3,7), H, O, H, A(24,3,7), H, H, H, A(19,5,12), H, O, H,
    A(20,4,7), H, H, H, A(20,4,7), H, H, H, A(20,4,7), H, H, H, A(20,4,7), H, O, H,
    A(19,3,7), H, H, H, A(19,3,7), H, O, H, A(19,3,7), H, H, H, A(19,3,7), H, O, H,
    A(24,3,7), H, H, H, A(24,3,7), H, H, H, A(24,3,7), H, H, H, A(24,3,7), H, O, H,
    A(17,3,7), H, H, H, A(17,3,7), H, O, H, A(17,3,7), H, H, H, A(17,3,7), H, O, H,
    A(24,3,7), H, H, H, A(24,3,7), H, H, H, A(19,5,12), H, H, H, A(24,3,7), H, O, H,
    A(19,3,7), H, H, H, A(19,3,7), H, H, H, O, H, C(19), H, H, C(22), O, H,
];

static BASS_ROWS: [Cell; 128] = [
    N(-12), H, H, N(-5), H, H, N(0), H, N(-12), H, H, N(-5), H, H, N(0), H,
    N(-12), H, H, H, N(0), H, H, H, N(-5), H, H, H, N(0), H, H, N(-16),
    N(-16), H, H, H, N(-4), H, H, H, N(-9), H, H, H, N(-4), H, H, N(-17),
    N(-17), H, H, H, N(-5), H, H, H, N(-10), H, H, H, N(-19), N(-17), N(-14), N(-12),
    N(-12), H, H, H, H, H, H, H, N(-5), H, H, H, H, H, H, N(-19),
    N(-19), H, H, N(-12), H, H, N(-7), H, N(-19), H, H, N(-12), H, H, N(-7), N(-12),
    N(-12), H, H, H, N(0), H, H, H, N(-5), H, H, H, N(0), H, H, N(-17),
    H, H, H, H, N(-5), H, H, H, N(-10), H, C(-17), H, H, C(-5), O, H,
];

static BASS_ALT: [Cell; 128] = [
    N(-12), H, H, H, N(0), H, H, H, N(-5), H, H, H, N(0), H, H, H,
    N(-12), H, H, N(-5), H, H, N(0), H, N(-12), H, H, N(-5), H, H, N(0), N(-16),
    N(-16), H, H, N(-9), H, H, N(-4), H, N(-16), H, H, N(-9), H, H, N(-4), N(-17),
    N(-17), H, H, N(-10), H, H, N(-5), H, N(-17), H, H, N(-10), N(-19), N(-17), N(-14), N(-12),
    N(-12), H, H, H, N(0), H, H, H, N(-5), H, H, H, N(0), H, H, N(-19),
    N(-19), H, H, H, N(-7), H, H, H, N(-12), H, H, H, N(-7), H, H, N(-12),
    N(-12), H, H, N(-5), H, H, N(0), H, N(-12), H, H, N(-5), H, H, N(0), N(-17),
    N(-17), H, N(-5), H, N(-17), H, N(-5), H, N(-10), H, C(-17), H, H, C(-5), O, H,
];

static TICK_ROWS: [Cell; 128] = [
    U(-18), H, H, H, H, H, G(53), H, N(57), H, H, G(53), H, H, G(53), H,
    U(-18), H, H, G(53), H, H, G(53), H, N(57), H, U(-16), H, H, H, G(53), H,
    U(-18), H, H, H, H, H, G(53), H, N(57), H, H, G(53), U(-18), H, G(53), H,
    U(-18), H, H, H, H, H, G(53), H, N(57), H, G(53), H, R(53,3), H, R(55,2), N(59),
    U(-18), H, H, H, H, H, H, H, G(53), H, H, H, H, H, G(53), H,
    U(-18), H, H, G(53), H, H, G(53), H, N(57), H, H, G(53), H, G(53), R(55,3), H,
    U(-18), H, H, H, H, H, G(53), H, N(57), H, U(-16), H, G(53), H, R(53,2), R(55,2),
    U(-18), H, H, H, H, H, G(53), H, R(55,3), H, C(57), H, U(-18), C(59), O, H,
];

static TICK_ALT: [Cell; 128] = [
    U(-18), H, H, G(53), H, H, G(53), H, N(57), H, U(-16), H, H, H, G(53), H,
    U(-18), H, H, H, H, H, G(53), H, N(57), H, H, G(53), H, H, G(53), H,
    U(-18), H, H, H, H, H, G(53), H, N(57), H, H, G(53), U(-18), H, G(53), H,
    U(-18), H, G(53), H, H, H, G(53), H, N(57), H, U(-16), H, R(53,2), R(55,2), R(55,2), N(59),
    U(-18), H, H, H, G(53), H, H, H, G(53), H, H, U(-16), H, H, G(53), H,
    U(-18), H, H, G(53), H, H, G(53), H, N(57), H, H, G(53), H, G(53), R(55,3), H,
    U(-18), H, H, H, H, H, G(53), H, N(57), H, U(-16), H, G(53), H, R(53,2), R(55,2),
    U(-18), H, G(53), H, R(53,3), R(55,3), R(55,2), R(57,2), U(-16), H, C(57), H, U(-18), C(59), O, H,
];

static HARM_ROWS: [Cell; 128] = [
    H, H, N(10), H, V(7), H, H, H, H, H, N(10), H, H, H, H, H,
    H, H, N(7), N(10), H, H, H, H, H, N(12), H, O, H, H, H, H,
    H, H, H, N(10), N(8), H, H, H, H, N(5), H, H, H, H, H, H,
    H, H, N(12), N(10), H, H, H, H, H, H, V(7), H, H, H, O, H,
    H, H, H, H, N(12), H, H, H, V(10), H, H, H, H, H, H, H,
    H, H, N(5), N(8), H, H, H, H, H, N(12), H, N(10), H, H, H, H,
    H, H, H, N(7), N(10), H, H, H, H, H, V(12), H, H, H, O, H,
    H, H, H, N(7), H, N(10), H, H, H, H, C(12), H, H, C(10), O, H,
];

static HARM_ALT: [Cell; 128] = [
    H, N(12), N(10), H, H, H, H, H, H, V(7), H, H, H, H, H, H,
    H, H, H, N(10), N(12), H, H, H, H, N(10), H, N(5), H, H, H, H,
    H, H, N(10), N(8), N(5), H, H, H, H, H, V(10), H, H, H, H, H,
    H, N(5), H, N(7), H, H, H, H, H, N(10), H, N(12), H, H, H, H,
    H, H, H, H, N(15), H, H, H, V(12), H, H, H, O, H, H, H,
    H, H, N(8), N(10), H, H, H, H, H, N(12), N(10), N(5), H, H, H, H,
    H, N(12), H, N(10), N(7), H, H, H, H, H, V(5), H, H, H, O, H,
    H, N(5), N(7), N(7), N(10), N(12), H, H, H, H, C(12), H, H, C(10), O, H,
];

static ASK_ROWS: [Cell; 16] = [
    N(7), H, H, H, N(12), H, H, H, N(14), H, H, H, H, H, H, H,
];

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Stranger,
    bpm: 88,
    rows_per_beat: 4,
    beats_per_bar: 4,
    root: 57,
    layers: &[
        Layer { voice: 1, from: 0, ins: BED, rows: &BED_ROWS, echo: None, accents: &[150, 60, 110, 60, 200, 60, 110, 60, 150, 60, 110, 60, 200, 60, 110, 60, 138, 55, 101, 55, 184, 55, 101, 55, 138, 55, 101, 55, 184, 55, 101, 55, 150, 60, 110, 60, 200, 60, 110, 60, 150, 60, 110, 60, 200, 60, 110, 60, 156, 62, 114, 62, 208, 62, 114, 62, 156, 62, 114, 62, 208, 62, 114, 62, 102, 40, 74, 40, 136, 40, 74, 40, 102, 40, 74, 40, 136, 40, 74, 40, 138, 55, 101, 55, 184, 55, 101, 55, 138, 55, 101, 55, 184, 55, 101, 55, 159, 63, 116, 63, 212, 63, 116, 63, 159, 63, 116, 63, 212, 63, 116, 63, 187, 75, 137, 75, 250, 75, 137, 75, 187, 75, 255, 75, 250, 255, 60, 60], alt: &BED_ALT },
        Layer { voice: 2, from: 0, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &[200, 40, 40, 40, 130, 40, 40, 40, 170, 40, 40, 40, 130, 40, 40, 40, 184, 36, 36, 36, 119, 36, 36, 36, 156, 36, 36, 36, 119, 36, 36, 36, 200, 40, 40, 40, 130, 40, 40, 40, 170, 40, 40, 40, 130, 40, 40, 40, 208, 41, 41, 41, 135, 41, 41, 41, 176, 41, 41, 41, 135, 41, 41, 41, 136, 27, 27, 27, 88, 27, 27, 27, 115, 27, 27, 27, 88, 27, 27, 27, 184, 36, 36, 36, 119, 36, 36, 36, 156, 36, 36, 36, 119, 36, 36, 36, 212, 42, 42, 42, 137, 42, 42, 42, 180, 42, 42, 42, 137, 42, 42, 42, 250, 50, 50, 50, 162, 50, 50, 50, 212, 50, 255, 50, 162, 255, 50, 50], alt: &BASS_ALT },
        Layer { voice: 0, from: 1, ins: FIDDLE, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 6, volume: 90, detune: 0 }), accents: &[160, 70, 255, 70, 120, 70, 230, 70, 160, 70, 255, 70, 120, 70, 230, 70, 147, 64, 234, 64, 110, 64, 211, 64, 147, 64, 234, 64, 110, 64, 211, 64, 160, 70, 255, 70, 120, 70, 230, 70, 160, 70, 255, 70, 120, 70, 230, 70, 166, 72, 255, 72, 124, 72, 239, 72, 166, 72, 255, 72, 124, 72, 239, 72, 108, 47, 173, 47, 81, 47, 156, 47, 108, 47, 173, 47, 81, 47, 156, 47, 147, 64, 234, 64, 110, 64, 211, 64, 147, 64, 234, 64, 110, 64, 211, 64, 169, 74, 255, 74, 127, 74, 243, 74, 169, 74, 255, 74, 127, 74, 243, 74, 200, 87, 255, 87, 150, 87, 255, 87, 200, 87, 255, 87, 150, 255, 60, 60], alt: &LEAD_ALT },
        Layer { voice: 3, from: 2, ins: TICK, rows: &TICK_ROWS, echo: None, accents: &[100, 40, 70, 40, 40, 40, 110, 40, 255, 40, 70, 40, 40, 40, 200, 40, 92, 36, 64, 36, 36, 36, 101, 36, 234, 36, 64, 36, 36, 36, 184, 36, 100, 40, 70, 40, 40, 40, 110, 40, 255, 40, 70, 40, 40, 40, 200, 40, 104, 41, 72, 41, 41, 41, 114, 41, 255, 41, 72, 41, 41, 41, 208, 41, 68, 27, 47, 27, 27, 27, 74, 27, 173, 27, 47, 27, 27, 27, 136, 27, 92, 36, 64, 36, 36, 36, 101, 36, 234, 36, 64, 36, 36, 36, 184, 36, 106, 42, 74, 42, 42, 42, 116, 42, 255, 42, 74, 42, 42, 42, 212, 42, 125, 50, 87, 50, 50, 50, 137, 50, 255, 50, 255, 50, 50, 255, 60, 50], alt: &TICK_ALT },
        Layer { voice: 5, from: 3, ins: HARM, rows: &HARM_ROWS, echo: None, accents: &[140, 80, 200, 80, 110, 80, 190, 80, 140, 80, 200, 80, 110, 80, 190, 80, 128, 73, 184, 73, 101, 73, 174, 73, 128, 73, 184, 73, 101, 73, 174, 73, 140, 80, 200, 80, 110, 80, 190, 80, 140, 80, 200, 80, 110, 80, 190, 80, 145, 83, 208, 83, 114, 83, 197, 83, 145, 83, 208, 83, 114, 83, 197, 83, 95, 54, 136, 54, 74, 54, 129, 54, 95, 54, 136, 54, 74, 54, 129, 54, 128, 73, 184, 73, 101, 73, 174, 73, 128, 73, 184, 73, 101, 73, 174, 73, 148, 84, 212, 84, 116, 84, 201, 84, 148, 84, 212, 84, 116, 84, 201, 84, 175, 100, 250, 100, 137, 100, 237, 100, 175, 100, 255, 100, 137, 255, 60, 60], alt: &HARM_ALT },
    ],
    // A question with no answer.
    stinger: Layer { voice: 0, from: 0, ins: REED, rows: &ASK_ROWS, echo: None, accents: &[], alt: &[] },
    swing: 1,
    dynamics: &[130, 160, 185, 215, 150, 190, 225, 255],
    human: 110,
};
