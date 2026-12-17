//! T6 · Friend. A warm port-town reunion in F Lydian: a squeezebox that quotes the hearth motif (a musette double) with pickups, cuts and
//! pushed notes, an oom-pah of bass and offbeat chords, a bodhran-stomp and ghosting shaker in a phrase of drums, and a music box that
//! answers in the lead's long notes. Bar 8 ends in a tutti kime and a short rest; every second pass the bed jumps an octave into a bouncing 3-3-2.

use crate::score::Cell::{self, Arp as A, Acc as C, Ghost as G, Hold as H, Leg as L, Off as O, Slide as S, Vib as V, N};
use crate::score::Cell::{Grace as K, Late as T, Roll as R, Thump as U};
use crate::score::{Echo, Layer, Theme, ThemeId};
use crate::synth::{Instrument, Wave};
const SQUEEZE: Instrument = Instrument { wave: Wave::Square, duty: 1, attack: 60, decay: 2800, sustain: 150, release: 900, volume: 140, sweep: 0 };
const CHORD: Instrument = Instrument { wave: Wave::Square, duty: 1, attack: 40, decay: 1200, sustain: 120, release: 300, volume: 85, sweep: 0 };
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 100, decay: 3000, sustain: 170, release: 900, volume: 195, sweep: 0 };
const HAT: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 10, decay: 350, sustain: 0, release: 100, volume: 80, sweep: 0 };
const BOX: Instrument = Instrument { wave: Wave::Bell, duty: 0, attack: 30, decay: 5000, sustain: 60, release: 3000, volume: 150, sweep: 0 };

static LEAD_ROWS: [Cell; 128] = [
    C(12), H, N(16), H, L(19), H, C(21), H, L(19), H, N(16), H, K(16,14), H, L(12), N(14),
    N(16), H, H, S(16,18), L(21), H, H, S(19,21), V(19), H, H, H, V(16), H, H, N(11),
    C(12), H, N(16), H, L(19), H, C(21), H, L(19), H, N(16), T(14,3), H, H, N(16), N(11),
    C(14), H, H, S(14,16), V(14), H, H, H, V(11), H, H, H, O, H, H, N(19),
    V(21), H, H, H, L(19), H, L(16), H, T(19,2), H, H, H, V(16), H, H, H,
    L(18), H, L(19), H, V(21), H, H, H, V(19), H, H, T(18,3), H, H, L(16), N(18),
    V(19), H, H, H, L(16), H, L(14), H, V(11), H, H, T(14,2), H, H, O, H,
    C(19), H, L(16), H, L(14), H, L(12), H, C(19), H, H, C(21), H, C(24), O, H,
];

static LEAD_ALT: [Cell; 128] = [
    C(12), H, N(16), H, L(19), H, C(21), H, K(21,19), H, N(16), T(14,3), H, H, L(12), N(14),
    N(16), H, H, S(16,18), L(21), H, H, S(19,21), K(23,21), H, H, H, V(18), H, H, N(11),
    C(12), H, N(16), H, L(19), H, C(21), H, L(19), H, T(16,2), H, L(14), H, N(16), N(12),
    C(14), H, H, S(14,16), V(14), H, H, H, V(11), H, H, T(14,3), H, L(16), H, N(19),
    V(33), H, H, H, L(31), H, L(28), H, T(31,3), H, H, H, V(28), H, H, H,
    L(30), H, L(31), H, V(33), H, H, H, K(35,33), H, H, T(30,2), H, H, L(28), N(30),
    V(31), H, H, H, L(28), H, L(26), H, V(23), H, H, T(26,3), H, H, O, H,
    C(24), L(26), L(28), L(30), L(31), L(33), L(35), L(36), C(31), H, H, C(33), H, C(36), O, H,
];

static CHORD_ROWS: [Cell; 128] = [
    H, H, H, H, A(0,4,7), H, O, H, H, H, H, H, A(0,4,7), H, O, A(2,4,7),
    H, H, H, H, A(2,4,7), H, O, H, H, H, H, H, A(2,4,7), H, O, H,
    H, H, H, H, A(0,4,7), H, O, H, H, H, H, H, A(0,4,7), H, O, A(-5,4,7),
    H, H, H, A(-5,4,7), O, H, A(-5,4,7), O, H, H, H, H, A(-5,4,7), H, O, H,
    H, H, H, H, A(-3,3,7), H, O, H, H, H, H, H, A(-3,3,7), O, H, A(2,7,12),
    H, H, H, H, A(2,4,7), H, O, H, H, H, A(2,7,12), H, A(2,4,7), H, O, H,
    H, H, H, H, A(-5,4,7), H, O, H, H, H, H, H, A(-5,4,7), H, O, A(0,4,7),
    H, H, H, H, A(0,4,7), H, O, H, C(4), H, H, C(7), H, C(12), O, H,
];

static CHORD_ALT: [Cell; 128] = [
    A(12,4,7), H, O, A(12,4,7), H, O, A(12,4,7), H, A(12,4,7), H, O, A(12,4,7), H, O, A(12,4,7), H,
    A(14,4,7), H, O, A(14,4,7), H, O, A(14,4,7), H, A(14,4,7), H, O, A(14,4,7), H, O, A(14,4,7), H,
    A(12,4,7), H, O, A(12,4,7), H, O, A(12,4,7), H, A(12,4,7), H, O, A(12,4,7), H, O, A(12,4,7), H,
    A(7,4,7), H, O, A(7,4,7), H, O, A(7,4,7), H, A(7,4,7), H, O, A(7,4,7), H, O, A(7,4,7), H,
    A(9,3,7), H, O, A(9,3,7), H, O, A(9,3,7), H, A(9,3,7), H, O, A(9,3,7), H, O, A(9,3,7), H,
    A(14,4,7), H, O, A(9,5,12), H, O, A(14,4,7), H, A(14,4,7), H, O, A(14,4,7), H, O, A(14,4,7), H,
    A(7,4,7), H, O, A(7,4,7), H, O, A(7,4,7), H, A(7,4,7), H, O, A(7,4,7), H, O, A(12,4,7), H,
    A(12,4,7), H, O, A(12,4,7), H, O, A(12,4,7), H, C(16), H, H, C(19), H, C(24), O, H,
];

static BASS_ROWS: [Cell; 128] = [
    N(-24), H, H, H, H, H, N(-12), H, N(-17), H, H, H, N(-24), H, H, N(-22),
    H, H, H, N(-10), H, H, H, H, N(-15), H, H, N(-10), N(-15), H, H, H,
    N(-24), H, H, H, H, H, N(-12), H, N(-17), H, H, H, N(-24), H, H, N(-17),
    H, H, H, H, N(-10), H, H, H, N(-5), H, N(-10), H, N(-20), N(-22), N(-24), N(-27),
    H, H, H, H, H, H, N(-15), H, N(-20), H, H, H, N(-15), H, H, N(-22),
    N(-22), H, H, N(-10), H, H, H, H, N(-15), H, H, N(-10), H, N(-15), H, H,
    N(-17), H, H, H, H, H, N(-5), H, N(-10), H, H, H, N(-17), H, H, N(-24),
    H, H, H, H, N(-17), H, N(-12), H, C(-24), H, H, C(-12), H, C(-24), O, H,
];

static BASS_ALT: [Cell; 128] = [
    N(-24), H, N(-12), H, N(-17), H, N(-12), H, N(-24), H, N(-12), H, N(-17), H, N(-12), N(-22),
    H, H, H, N(-10), H, H, N(-15), H, N(-10), H, H, N(-15), N(-22), H, N(-10), H,
    N(-24), H, H, N(-12), H, H, N(-24), H, N(-17), H, H, N(-12), H, H, N(-17), N(-17),
    H, H, H, H, N(-10), H, N(-5), H, N(-10), H, N(-17), H, N(-20), N(-22), N(-25), N(-27),
    N(-27), H, N(-15), H, N(-20), H, N(-15), H, N(-27), H, N(-15), H, N(-20), H, N(-15), N(-22),
    N(-22), H, H, N(-10), H, H, N(-15), H, N(-22), H, H, N(-10), N(-15), H, N(-10), H,
    N(-17), H, N(-5), H, N(-10), H, N(-5), H, N(-17), H, N(-5), H, N(-10), H, N(-12), N(-24),
    H, H, H, H, N(-24), H, N(-12), N(-24), C(-24), H, H, C(-12), H, C(-24), O, H,
];

static HAT_ROWS: [Cell; 128] = [
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), H, N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), U(-22), N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), H, N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), H, N(57), R(55,3), R(57,2), N(60),
    U(-24), H, G(47), H, H, H, G(47), H, U(-24), H, G(47), H, H, H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, R(55,2), H, U(-24), H, G(47), H, N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), G(47), N(51), H, N(57), G(47), R(57,2), R(60,2),
    U(-24), H, G(47), H, N(57), H, G(47), G(47), C(57), H, H, C(57), U(-24), C(60), O, H,
];

static HAT_ALT: [Cell; 128] = [
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), U(-22), N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), H, N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), H, G(47), U(-22), N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), U(-22), G(47), H, R(57,2), R(57,2), R(60,2), N(60),
    U(-24), H, R(51,3), H, G(47), H, R(51,3), H, U(-24), H, G(47), H, U(-22), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, R(55,2), H, U(-24), H, G(47), H, N(57), H, G(47), G(47),
    U(-24), H, G(47), H, N(57), H, G(47), H, U(-24), G(47), N(51), H, N(57), G(47), R(57,2), R(60,2),
    U(-24), H, R(55,2), R(55,2), U(-22), R(57,2), R(57,2), R(60,2), C(57), H, H, C(57), U(-24), C(60), O, H,
];

static BELL_ROWS: [Cell; 128] = [
    H, H, H, H, H, N(28), H, N(31), H, H, H, H, H, N(28), H, H,
    H, H, H, H, H, N(30), H, N(33), H, H, H, H, H, N(26), H, H,
    H, H, H, H, H, N(28), H, N(31), H, H, H, H, H, N(33), H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, N(31), H, N(33), N(36),
    H, H, H, H, H, N(33), H, N(31), H, H, H, H, H, N(28), H, H,
    H, H, H, H, H, N(30), H, N(33), H, H, H, H, H, N(26), H, H,
    H, H, H, N(31), H, H, H, N(28), H, H, H, H, H, N(31), H, H,
    H, H, N(31), H, N(28), H, H, H, C(31), H, H, C(33), H, C(36), O, H,
];

static BELL_ALT: [Cell; 128] = [
    H, H, H, N(31), H, H, H, N(28), H, H, H, N(24), H, H, H, H,
    H, H, H, N(33), H, H, H, N(30), H, H, H, N(26), H, H, H, N(33),
    H, H, H, N(31), H, H, H, N(28), H, H, H, N(33), H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, N(33), N(31), N(28), N(31),
    H, N(33), H, H, H, N(36), H, H, H, N(33), H, H, H, N(28), H, H,
    H, N(26), H, H, H, N(35), H, H, H, N(33), H, H, H, N(26), H, H,
    H, N(31), H, H, H, N(35), H, H, H, N(31), H, H, H, N(28), H, H,
    H, N(28), N(31), N(33), N(36), H, H, H, C(36), H, H, C(40), H, C(43), O, H,
];

static SPARK_ROWS: [Cell; 16] = [
    N(12), H, N(16), H, N(19), H, N(21), H, N(24), H, H, H, H, H, H, H,
];

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Friend,
    bpm: 104,
    rows_per_beat: 4,
    beats_per_bar: 4,
    root: 65,
    layers: &[
        Layer { voice: 0, from: 0, ins: SQUEEZE, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 0, volume: 110, detune: -1 }), accents: &[255, 100, 170, 100, 210, 100, 170, 100, 230, 100, 170, 100, 200, 100, 170, 100, 234, 92, 156, 92, 193, 92, 156, 92, 211, 92, 156, 92, 184, 92, 156, 92, 255, 100, 170, 100, 210, 100, 170, 100, 230, 100, 170, 100, 200, 100, 170, 100, 255, 108, 183, 108, 226, 108, 183, 108, 248, 108, 183, 108, 216, 108, 183, 108, 178, 70, 119, 70, 147, 70, 119, 70, 161, 70, 119, 70, 140, 70, 119, 70, 229, 90, 153, 90, 189, 90, 153, 90, 207, 90, 153, 90, 180, 90, 153, 90, 255, 106, 180, 106, 222, 106, 180, 106, 243, 106, 180, 106, 212, 106, 180, 106, 255, 122, 207, 122, 255, 122, 207, 122, 255, 122, 207, 255, 244, 255, 60, 60], alt: &LEAD_ALT },
        Layer { voice: 1, from: 0, ins: CHORD, rows: &CHORD_ROWS, echo: None, accents: &[100, 100, 100, 100, 200, 100, 100, 100, 100, 100, 100, 100, 230, 100, 100, 100, 92, 92, 92, 92, 184, 92, 92, 92, 92, 92, 92, 92, 211, 92, 92, 92, 100, 100, 100, 100, 200, 100, 100, 100, 100, 100, 100, 100, 230, 100, 100, 100, 108, 108, 108, 108, 216, 108, 108, 108, 108, 108, 108, 108, 248, 108, 108, 108, 70, 70, 70, 70, 140, 70, 70, 70, 70, 70, 70, 70, 161, 70, 70, 70, 90, 90, 90, 90, 180, 90, 90, 90, 90, 90, 90, 90, 207, 90, 90, 90, 106, 106, 106, 106, 212, 106, 106, 106, 106, 106, 106, 106, 243, 106, 106, 106, 122, 122, 122, 122, 244, 122, 122, 122, 255, 122, 122, 255, 255, 255, 60, 60], alt: &CHORD_ALT },
        Layer { voice: 2, from: 0, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &[255, 50, 60, 50, 120, 50, 60, 50, 200, 50, 60, 50, 120, 50, 60, 50, 234, 46, 55, 46, 110, 46, 55, 46, 184, 46, 55, 46, 110, 46, 55, 46, 255, 50, 60, 50, 120, 50, 60, 50, 200, 50, 60, 50, 120, 50, 60, 50, 255, 54, 64, 54, 129, 54, 64, 54, 216, 54, 64, 54, 129, 54, 64, 54, 178, 35, 42, 35, 84, 35, 42, 35, 140, 35, 42, 35, 84, 35, 42, 35, 229, 45, 54, 45, 108, 45, 54, 45, 180, 45, 54, 45, 108, 45, 54, 45, 255, 53, 63, 53, 127, 53, 63, 53, 212, 53, 63, 53, 127, 53, 63, 53, 255, 61, 73, 61, 146, 61, 73, 61, 255, 61, 73, 255, 146, 255, 60, 60], alt: &BASS_ALT },
        Layer { voice: 3, from: 1, ins: HAT, rows: &HAT_ROWS, echo: None, accents: &[210, 70, 120, 70, 170, 70, 120, 70, 210, 70, 120, 70, 170, 70, 120, 70, 193, 64, 110, 64, 156, 64, 110, 64, 193, 64, 110, 64, 156, 64, 110, 64, 210, 70, 120, 70, 170, 70, 120, 70, 210, 70, 120, 70, 170, 70, 120, 70, 226, 75, 129, 75, 183, 75, 129, 75, 226, 75, 129, 75, 183, 75, 129, 75, 147, 49, 84, 49, 119, 49, 84, 49, 147, 49, 84, 49, 119, 49, 84, 49, 189, 63, 108, 63, 153, 63, 108, 63, 189, 63, 108, 63, 153, 63, 108, 63, 222, 74, 127, 74, 180, 74, 127, 74, 222, 74, 127, 74, 180, 74, 127, 74, 255, 85, 146, 85, 207, 85, 146, 85, 255, 85, 146, 255, 207, 255, 60, 60], alt: &HAT_ALT },
        Layer { voice: 5, from: 2, ins: BOX, rows: &BELL_ROWS, echo: None, accents: &[200, 60, 110, 60, 160, 60, 110, 60, 200, 60, 110, 60, 160, 60, 110, 60, 184, 55, 101, 55, 147, 55, 101, 55, 184, 55, 101, 55, 147, 55, 101, 55, 200, 60, 110, 60, 160, 60, 110, 60, 200, 60, 110, 60, 160, 60, 110, 60, 216, 64, 118, 64, 172, 64, 118, 64, 216, 64, 118, 64, 172, 64, 118, 64, 140, 42, 77, 42, 112, 42, 77, 42, 140, 42, 77, 42, 112, 42, 77, 42, 180, 54, 99, 54, 144, 54, 99, 54, 180, 54, 99, 54, 144, 54, 99, 54, 212, 63, 116, 63, 169, 63, 116, 63, 212, 63, 116, 63, 169, 63, 116, 63, 244, 73, 134, 73, 195, 73, 134, 73, 255, 73, 134, 255, 195, 255, 60, 60], alt: &BELL_ALT },
    ],
    stinger: Layer { voice: 0, from: 0, ins: BOX, rows: &SPARK_ROWS, echo: None, accents: &[], alt: &[] },
    swing: 1,
    dynamics: &[170, 190, 210, 230, 150, 195, 225, 255],
    human: 70,
};
