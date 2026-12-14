//! T8 · Hearth. The home motif in D major: 0 4 7 9 7 4 2 0. The stinger is the dinner bell.
//! A slow capstan shanty in 3/4 (Andante): the fiddle sings the motif in slurs, with cuts on its long notes and pickups on
//! the sixteenths, then climbs into the chorus and settles home. Bass and bed lean into every chord change, a
//! stomp falls on the work beat and a clap rolls on the pull, and the eighth bar ends in a tutti hit and a breath. Every second
//! pass the fiddle sings the opening an octave up, with other cuts, a bigger fill and a different answer from the hummed line.
//! Layers: fiddle with its echo and the chord sway, then bass, then the stomp and clap, then a hummed counter-line.

use crate::score::Cell::{self, Acc as C, Arp as A, Ghost as G, Grace as Gr, Hold as H, Late as Lt, Leg as L, Off as O, Roll as R, Thump as T, Vib as V, N};
use crate::score::{Echo, Layer, Theme, ThemeId};
use crate::synth::{table, Instrument, Wave};

const FIDDLE: Instrument = Instrument { wave: Wave::Table(table::STRING), duty: 0, attack: 500, decay: 3000, sustain: 190, release: 1400, volume: 175, sweep: 0 };
const BED: Instrument = Instrument { wave: Wave::Square, duty: 0, attack: 50, decay: 1400, sustain: 70, release: 300, volume: 90, sweep: 0 };
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 40, decay: 1800, sustain: 200, release: 400, volume: 210, sweep: 0 };
const DRUMS: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 10, decay: 500, sustain: 0, release: 250, volume: 110, sweep: 0 };
const HUM: Instrument = Instrument { wave: Wave::Square, duty: 2, attack: 250, decay: 3000, sustain: 160, release: 1200, volume: 100, sweep: 2 };
const BELL: Instrument = Instrument { wave: Wave::Bell, duty: 0, attack: 0, decay: 7000, sustain: 50, release: 4000, volume: 200, sweep: 0 };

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

// Chords by bar: D D G D | D G A D. The kime of bar 8 falls on its rows 6 and 9 (rows 90 and 93).
static LEAD_ROWS: [Cell; 96] = [
    C(0), H, H, H, L(4), H, H, H, Gr(9,7), H, H, H,
    V(9), H, H, H, H, H, H, H, L(7), H, L(4), H,
    L(2), H, H, H, Lt(0,2), H, H, H, H, O, H, H,
    C(4), H, H, H, L(7), H, Lt(9,3), H, V(12), H, H, N(11),
    C(12), H, H, H, L(14), H, H, H, Gr(17,16), H, H, H,
    V(19), H, H, H, H, H, O, H, L(16), H, L(14), H,
    L(12), H, H, H, L(9), H, H, H, Lt(7,2), H, L(9), H,
    L(4), H, H, H, L(2), H, C(7), H, H, C(4), O, G(-1),
];

static LEAD_ALT: [Cell; 96] = [
    C(12), H, H, H, L(16), H, H, H, Gr(21,19), H, H, H,
    V(21), H, H, H, H, H, H, H, L(19), H, L(16), H,
    L(14), H, H, H, Lt(12,3), H, H, H, H, O, H, H,
    C(4), H, H, H, L(7), H, L(9), H, V(12), H, H, N(11),
    C(12), H, H, H, Lt(14,2), H, H, H, Gr(14,16), H, H, H,
    V(19), H, H, H, H, H, O, H, Gr(17,16), H, L(14), H,
    L(12), H, H, H, L(9), H, H, H, Gr(9,7), H, L(9), H,
    L(4), H, H, H, L(2), H, C(7), H, H, C(4), O, G(-1),
];

// The bed moves a sixteenth early into G, A and D (rows 23, 59, 71, 83 are anticipations).
static BED_ROWS: [Cell; 96] = [
    O, H, H, H, A(0,4,7), H, H, H, A(0,4,7), H, H, O,
    O, H, H, H, A(0,4,7), H, H, H, A(0,4,7), H, H, A(5,4,7),
    H, H, H, H, A(5,4,7), H, H, H, A(5,4,7), H, H, O,
    O, H, H, H, A(0,4,7), H, H, A(0,4,7), H, H, A(0,4,7), H,
    O, H, H, H, A(0,4,7), H, H, H, H, H, H, A(5,4,7),
    H, H, H, H, A(5,4,7), H, H, H, A(5,4,7), H, H, A(7,4,7),
    H, H, H, H, A(7,4,7), H, H, H, A(7,4,7), H, H, A(0,4,7),
    H, H, H, H, A(0,4,7), H, C(4), H, H, C(7), O, H,
];

static BASS_ROWS: [Cell; 96] = [
    C(-24), H, H, H, O, H, G(-12), H, N(-17), H, H, H,
    C(-24), H, H, H, O, H, G(-12), H, N(-17), H, H, N(-19),
    H, H, H, H, O, H, G(-7), H, N(-12), H, H, O,
    C(-24), H, H, H, N(-12), H, N(-17), H, N(-24), H, G(-17), N(-12),
    C(-24), H, H, H, O, H, H, H, G(-17), H, H, N(-19),
    H, H, H, H, O, H, G(-7), H, N(-12), H, H, N(-17),
    H, H, H, H, O, H, G(-5), H, N(-10), H, H, N(-24),
    H, H, H, H, N(-12), H, C(-24), H, H, C(-17), O, H,
];

static BASS_ALT: [Cell; 96] = [
    C(-24), H, H, H, N(-12), H, N(-24), H, N(-17), H, N(-12), H,
    C(-24), H, H, H, N(-12), H, H, H, N(-17), H, N(-20), N(-19),
    H, H, H, H, N(-7), H, N(-12), H, N(-19), H, H, O,
    C(-24), H, H, H, N(-12), H, N(-17), H, N(-12), N(-17), N(-24), N(-12),
    C(-24), H, H, H, O, H, H, H, G(-17), H, H, N(-19),
    H, H, H, H, N(-7), H, N(-12), H, N(-7), N(-12), H, N(-17),
    H, H, H, H, O, H, G(-5), H, N(-10), H, H, N(-24),
    H, H, N(-22), N(-20), N(-19), H, C(-24), H, H, C(-17), O, H,
];

// Stomp on the work beat (one), clap on the pull (three), a bodhran body between; bar 4 and 8 are fills.
static DRUM_ROWS: [Cell; 96] = [
    T(-26), H, H, H, G(60), H, T(-18), H, R(46,2), H, G(62), H,
    T(-26), H, H, G(58), G(60), H, H, H, R(46,2), H, G(62), G(58),
    T(-26), H, H, H, G(60), H, H, T(-18), R(46,2), H, G(62), H,
    T(-26), H, H, H, T(-18), H, G(60), H, R(46,2), H, N(54), N(56),
    T(-26), H, H, H, H, H, H, H, R(44,2), H, H, H,
    T(-26), H, H, H, G(60), H, T(-18), G(56), R(46,2), H, G(62), H,
    T(-26), H, H, G(58), T(-18), H, G(60), H, R(46,2), H, G(62), N(54),
    T(-26), H, H, H, T(-18), H, C(64), H, H, C(60), O, H,
];

static DRUM_ALT: [Cell; 96] = [
    T(-26), H, H, H, G(60), H, T(-18), H, R(46,2), H, G(62), G(58),
    T(-26), H, H, G(58), G(60), H, H, H, R(46,2), H, G(62), G(58),
    T(-26), H, H, H, G(60), H, H, T(-18), R(46,2), H, G(62), H,
    T(-26), H, H, H, T(-18), H, T(-16), H, R(46,2), R(50,2), R(54,2), N(58),
    T(-26), H, H, H, G(60), H, H, H, R(44,2), H, H, H,
    T(-26), H, H, H, G(60), H, T(-18), G(56), R(46,2), H, G(62), H,
    T(-26), H, H, G(58), T(-18), H, G(60), H, R(46,2), H, G(62), N(54),
    T(-26), H, G(56), G(58), R(48,2), G(60), C(64), H, H, C(60), O, H,
];

// The hummed line answers the fiddle in its rests (bars 3 and 6) and joins the tutti hit.
static COUNTER_ROWS: [Cell; 96] = [
    V(4), H, H, H, H, H, H, H, H, H, H, O,
    H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, G(7), L(9), L(7),
    V(7), H, H, H, H, H, H, H, H, H, H, O,
    H, H, H, H, H, H, H, H, H, H, G(12), L(14),
    O, H, H, H, H, H, G(9), L(12), H, H, H, O,
    H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, C(12), H, H, C(7), O, H,
];

static COUNTER_ALT: [Cell; 96] = [
    V(7), H, H, H, H, H, H, H, H, H, H, O,
    H, H, H, H, H, H, H, H, H, H, G(4), L(7),
    O, H, H, H, H, H, H, H, H, G(9), L(12), L(9),
    V(4), H, H, H, H, H, H, H, H, H, H, O,
    H, H, H, H, H, H, H, H, H, H, G(14), L(12),
    O, H, H, H, H, H, G(14), L(12), H, H, H, O,
    H, H, H, H, H, H, H, H, H, G(7), L(9), O,
    H, H, H, H, H, H, C(12), H, H, C(7), O, H,
];

static ACC_LEAD: [u8; 96] = phrase([255, 90, 110, 90, 170, 90, 110, 90, 150, 90, 110, 90], [100, 90, 96, 88, 70, 84, 94, 100], &[(90, 255), (93, 255)]);

static ACC_BED: [u8; 96] = phrase([0, 0, 0, 0, 200, 100, 100, 100, 150, 100, 100, 100], [100, 92, 96, 100, 70, 86, 94, 100], &[(90, 255), (93, 255)]);

static ACC_BASS: [u8; 96] = phrase(
    [255, 90, 90, 90, 90, 90, 90, 90, 150, 90, 90, 90],
    [100, 90, 96, 94, 72, 84, 94, 100],
    &[(23, 200), (40, 170), (59, 200), (71, 200), (83, 200), (90, 255), (93, 255)],
);

static ACC_DRUM: [u8; 96] = phrase([255, 70, 70, 90, 120, 70, 110, 70, 200, 70, 110, 90], [100, 90, 96, 100, 66, 84, 94, 100], &[(90, 255), (93, 255)]);

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Hearth,
    bpm: 84,
    rows_per_beat: 4,
    beats_per_bar: 3,
    root: 62,
    layers: &[
        Layer { voice: 0, from: 0, ins: FIDDLE, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 3, volume: 70, detune: 1 }), accents: &ACC_LEAD, alt: &LEAD_ALT },
        Layer { voice: 1, from: 0, ins: BED, rows: &BED_ROWS, echo: None, accents: &ACC_BED, alt: &[] },
        Layer { voice: 2, from: 1, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &ACC_BASS, alt: &BASS_ALT },
        Layer { voice: 3, from: 2, ins: DRUMS, rows: &DRUM_ROWS, echo: None, accents: &ACC_DRUM, alt: &DRUM_ALT },
        Layer { voice: 5, from: 3, ins: HUM, rows: &COUNTER_ROWS, echo: None, accents: &[], alt: &COUNTER_ALT },
    ],
    // Dinner bell: ding on the octave, dong on the fifth, the octave again, and it rings out.
    stinger: Layer { voice: 0, from: 0, ins: BELL, rows: &[N(24), H, H, H, H, H, N(19), H, H, H, H, H, N(24), H, H, H, H, H, H, H, H, H, O, H], echo: None, accents: &[], alt: &[] },
    swing: 1,
    dynamics: &[170, 175, 205, 230, 185, 210, 240, 255],
    human: 70,
};
