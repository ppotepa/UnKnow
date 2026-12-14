//! T2 · Night. A lonely sea in A Dorian, a slow three-beat sway: a whistle that slides, slurs and takes the odd cut over a soft
//! drone, a rocking bass that leans into each chord, a harp that answers the whistle in its rests, and soft bodhran beats under
//! the surf. The eighth bar is a held swell, not a hit: the drone, bass and whistle strike again, each louder, and then take a breath.

use crate::score::Cell::{self, Acc as C, Arp as A, Ghost as G, Grace as Gr, Hold as H, Late as Lt, Leg as L, Off as O, Slide as S, Thump as T, Vib as V, N};
use crate::score::{Echo, Layer, Theme, ThemeId};
use crate::synth::{table, Instrument, Wave};
const DRONE: Instrument = Instrument { wave: Wave::Square, duty: 2, attack: 600, decay: 4000, sustain: 120, release: 3000, volume: 132, sweep: 0 };
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 200, decay: 3000, sustain: 170, release: 1500, volume: 255, sweep: 0 };
const WHISTLE: Instrument = Instrument { wave: Wave::Table(table::FLUTE), duty: 0, attack: 900, decay: 4000, sustain: 130, release: 3000, volume: 255, sweep: 0 };
const HARP: Instrument = Instrument { wave: Wave::Pluck, duty: 0, attack: 10, decay: 5000, sustain: 0, release: 2500, volume: 242, sweep: 0 };
const SURF: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 25000, decay: 25000, sustain: 0, release: 20000, volume: 99, sweep: 0 };
const OWL: Instrument = Instrument { wave: Wave::Table(table::FLUTE), duty: 0, attack: 1500, decay: 6000, sustain: 120, release: 5000, volume: 255, sweep: 0 };

/// An 8-bar accent table: a bar's pattern, scaled for each bar in percent, then single rows set by hand.
const fn phrase(base: [u8; 12], scale: [u8; 8], over: &[(usize, u8)]) -> [u8; 96] {
    let mut t = [0u8; 96];
    let mut i = 0;
    while i < 96 {
        t[i] = (base[i % 12] as u32 * scale[i / 12] as u32 / 100) as u8;
        i += 1;
    }
    let mut k = 0;
    while k < over.len() {
        t[over[k].0] = over[k].1;
        k += 1;
    }
    t
}

// Chords by bar: Am G Am D | C G D Am. Drone and bass lean in a sixteenth early into G, D, C and D (rows 11, 35, 47, 71).
static DRONE_ROWS: [Cell; 96] = [
    A(0,7,12), H, H, H, H, H, H, H, H, H, H, A(-2,7,12),
    H, H, H, H, H, H, H, H, A(-2,7,12), H, H, H,
    A(0,7,12), H, H, H, H, H, H, H, H, H, H, A(5,7,12),
    H, H, H, H, H, H, H, H, A(5,7,12), H, H, A(3,7,12),
    H, H, H, H, H, H, H, H, H, H, H, H,
    A(-2,7,12), H, H, H, H, H, H, H, H, H, H, A(5,7,12),
    H, H, H, H, H, H, H, H, A(5,7,12), H, H, H,
    A(0,7,12), H, H, H, A(0,7,12), H, H, H, A(0,7,12), H, O, H,
];

static BASS_ROWS: [Cell; 96] = [
    N(-12), H, H, H, G(-5), H, H, H, G(-5), H, H, N(-14),
    H, H, H, H, G(-7), H, H, H, G(-2), H, H, H,
    N(-12), H, H, H, G(-5), H, H, H, G(0), H, H, N(-7),
    H, H, H, H, G(0), H, H, H, G(-7), H, H, N(-9),
    H, H, H, H, G(-2), H, H, H, G(-2), H, H, H,
    N(-14), H, H, H, G(-7), H, H, H, G(-2), H, H, N(-7),
    H, H, H, H, G(0), H, H, H, N(-7), N(-9), N(-10), H,
    N(-12), H, H, H, N(-12), H, H, H, C(-12), H, O, H,
];

static BASS_ALT: [Cell; 96] = [
    N(-12), H, H, H, G(-5), H, G(0), H, G(-5), H, H, N(-14),
    H, H, H, H, G(-7), H, H, H, N(-14), H, H, H,
    N(-12), H, H, H, G(-5), H, G(-7), H, G(-5), H, H, N(-7),
    H, H, H, H, G(0), H, G(-7), H, G(0), H, H, N(-9),
    H, H, H, H, G(-2), H, H, H, G(-9), H, G(-2), H,
    N(-14), H, H, H, G(-7), H, G(-2), H, G(-7), H, H, N(-7),
    H, H, H, H, G(0), H, H, H, N(-7), N(-9), N(-10), H,
    N(-12), H, H, H, N(-5), H, H, H, C(0), H, O, H,
];

static LEAD_ROWS: [Cell; 96] = [
    Gr(14,12), H, H, H, S(12,14), H, L(15), H, V(14), H, H, H,
    V(14), H, H, H, Lt(12,2), H, H, H, V(10), H, O, H,
    V(12), H, H, H, L(14), H, L(15), H, L(17), H, H, H,
    V(17), H, H, H, L(19), H, L(21), H, V(19), H, H, G(21),
    V(22), H, H, H, L(19), H, Lt(15,2), H, V(19), H, H, H,
    V(17), H, H, H, L(14), H, Lt(17,3), H, V(14), H, O, H,
    V(21), H, H, H, L(19), H, L(17), H, L(14), H, H, H,
    G(12), H, H, H, N(14), H, H, H, C(15), H, O, G(10),
];

static LEAD_ALT: [Cell; 96] = [
    V(12), H, H, H, S(12,14), H, L(15), H, Gr(15,14), H, H, H,
    S(10,14), H, H, H, L(17), H, L(14), H, V(12), H, O, H,
    V(12), H, H, H, L(14), H, L(15), H, Gr(19,17), H, H, H,
    V(17), H, H, H, L(19), H, L(21), H, V(24), H, H, G(21),
    Gr(24,22), H, H, H, Lt(19,2), H, L(15), H, V(19), H, H, H,
    S(14,17), H, H, H, L(21), H, L(19), H, V(17), H, O, H,
    V(21), H, H, H, L(19), H, L(17), H, L(14), H, H, H,
    G(12), H, H, H, N(14), H, H, H, C(17), H, O, G(10),
];

// The harp answers the whistle's rests in bars 2 and 6.
static HARP_ROWS: [Cell; 96] = [
    H, H, H, H, G(3), H, H, H, G(7), H, H, H,
    H, H, H, H, G(2), H, H, H, H, H, N(5), N(10),
    H, H, H, H, G(3), H, G(7), H, G(12), H, H, H,
    H, H, H, H, G(9), H, H, H, G(12), H, G(9), H,
    H, H, H, H, G(7), H, H, H, G(10), H, H, H,
    H, H, H, H, G(2), H, H, H, H, H, N(10), N(5),
    H, H, H, H, G(9), H, G(12), H, G(9), H, H, H,
    G(7), H, H, H, H, H, H, H, G(3), H, H, H,
];

static HARP_ALT: [Cell; 96] = [
    H, H, H, H, G(7), H, H, H, G(12), H, H, H,
    H, H, H, H, G(5), H, H, H, H, H, N(2), N(5),
    H, H, H, H, G(7), H, G(12), H, G(7), H, G(3), H,
    H, H, H, H, G(12), H, H, H, G(9), H, H, H,
    H, H, H, H, G(10), H, G(7), H, G(3), H, H, H,
    H, H, H, H, G(5), H, H, H, H, H, N(5), N(14),
    H, H, H, H, G(12), H, H, H, G(9), H, G(5), H,
    G(3), H, H, H, H, H, H, H, G(7), H, H, H,
];

// Soft bodhran beats and the surf. Bar 4 is busier, bar 5 near empty, bar 8 only the swell of the surf.
static SURF_ROWS: [Cell; 96] = [
    N(42), H, H, H, H, H, H, H, T(-14), H, H, H,
    T(-14), H, H, H, H, H, H, H, H, H, T(-17), H,
    N(42), H, H, H, H, H, H, H, T(-14), H, G(48), H,
    T(-14), H, H, H, T(-16), H, H, H, T(-14), H, H, T(-18),
    N(42), H, H, H, H, H, H, H, H, H, H, H,
    T(-14), H, H, H, H, H, H, H, N(42), H, H, H,
    T(-14), H, H, H, H, H, H, H, T(-14), H, T(-17), H,
    N(46), H, H, H, H, H, H, H, H, H, O, H,
];

static SURF_ALT: [Cell; 96] = [
    N(42), H, H, H, H, H, H, H, T(-14), H, H, T(-17),
    T(-14), H, H, H, H, H, H, H, H, H, T(-17), H,
    N(42), H, H, H, H, H, H, H, T(-14), H, G(48), H,
    T(-14), H, H, H, T(-16), H, T(-14), H, T(-14), H, T(-17), T(-19),
    N(42), H, H, H, H, H, H, H, H, H, H, H,
    T(-14), H, H, H, H, H, H, H, N(44), H, H, H,
    T(-14), H, H, H, H, H, T(-17), H, T(-14), H, T(-17), H,
    N(46), H, H, H, H, H, H, H, H, H, O, T(-14),
];

static ACC_DRONE: [u8; 96] = phrase([200, 120, 160, 120, 200, 120, 160, 120, 200, 120, 160, 150], [100, 85, 95, 90, 70, 80, 92, 100], &[(84, 140), (88, 190), (92, 255)]);

static ACC_BASS: [u8; 96] = phrase(
    [255, 60, 60, 60, 150, 60, 60, 60, 150, 60, 60, 60],
    [100, 88, 96, 92, 70, 82, 94, 100],
    &[(11, 190), (35, 190), (47, 190), (71, 190), (80, 150), (81, 120), (82, 150), (83, 190), (84, 120), (88, 180), (92, 255)],
);

static ACC_LEAD: [u8; 96] = phrase(
    [220, 110, 140, 110, 170, 110, 140, 110, 170, 110, 140, 110],
    [100, 88, 98, 100, 72, 86, 96, 100],
    &[(47, 150), (84, 120), (88, 180), (92, 255), (95, 100)],
);

static ACC_SURF: [u8; 96] = phrase([255, 60, 60, 60, 200, 60, 60, 60, 230, 60, 150, 120], [100, 90, 100, 100, 70, 90, 100, 100], &[]);

static OWL_ROWS: [Cell; 12] = [
    N(12), H, H, H, O, H, N(12), H, N(7), H, H, H,
];

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Night,
    bpm: 72,
    rows_per_beat: 4,
    beats_per_bar: 3,
    root: 57,
    layers: &[
        Layer { voice: 1, from: 0, ins: DRONE, rows: &DRONE_ROWS, echo: None, accents: &ACC_DRONE, alt: &[] },
        Layer { voice: 2, from: 0, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &ACC_BASS, alt: &BASS_ALT },
        Layer { voice: 0, from: 1, ins: WHISTLE, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 6, volume: 70, detune: 0 }), accents: &ACC_LEAD, alt: &LEAD_ALT },
        Layer { voice: 5, from: 2, ins: HARP, rows: &HARP_ROWS, echo: None, accents: &[], alt: &HARP_ALT },
        Layer { voice: 3, from: 2, ins: SURF, rows: &SURF_ROWS, echo: None, accents: &ACC_SURF, alt: &SURF_ALT },
    ],
    stinger: Layer { voice: 0, from: 0, ins: OWL, rows: &OWL_ROWS, echo: None, accents: &[], alt: &[] },
    swing: 0,
    dynamics: &[110, 150, 205, 240, 185, 150, 215, 255],
    human: 150,
};
