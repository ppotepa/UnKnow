//! T1 · Town day. A calm walking tune in C major, 92 to the minute, with a light swing; it is the tune the player
//! hears most, so it is written to loop for an hour under reading. The lead sings the DAY cell 0 2 4 7 9 7
//! (C D E G A G) as its hook: a long note, a late eighth, two quarters and a held note.
//! Thirty-two bars, AA'BA', every section two phrases of four bars. In each A the hook sounds in bar 1 and is
//! answered in bar 3 by the same rhythm going down; the first A ends half closed on E, A' closes on C; B sits on
//! F and A minor, climbs to E5 and comes down to G for the return. Every phrase ends on a held note and two beats
//! of rest, and the electric piano answers in that rest. The second pass (`alt`) is the same tune with other cuts,
//! a passing note or two and bigger answers.
//! Chords by bar: C Am F G | C Am Dm-G C (A and A'), F C F G | Am F Dm G (B). No voice is ever a semitone from
//! another, and no note is outside C major: the tests below hold the tune to that.
//! Every line is written so that no note cuts off a sounding one: the lead slurs (`Leg`) or lifts for a row before
//! a new attack, and the bass, the keys and the reed release a row before their next note. A cut note clicks, and
//! in a tune this soft the click is heard.
//! Layers: electric piano and bass, then the lead with a quiet echo, then a thump and a shaker, then a low reed line.

use crate::score::Cell::{self, Ghost as G, Grace as Gr, Hold as H, Late as Lt, Leg as L, Off as O, Roll as R, Thump as T, Vib as V, N};
use crate::score::{Echo, Layer, Theme, ThemeId};
use crate::synth::{table, Instrument, Wave};

// A soft organ pipe (a fundamental, its octave and a little twelfth: nothing above 2 kHz in this register).
const LEAD: Instrument = Instrument { wave: Wave::Table(table::ORGAN), duty: 0, attack: 500, decay: 8000, sustain: 160, release: 2200, volume: 225, sweep: 0 };
// The harmonic bell of duty 3: a soft electric piano.
const KEYS: Instrument = Instrument { wave: Wave::Bell, duty: 3, attack: 40, decay: 9000, sustain: 50, release: 2200, volume: 185, sweep: 0 };
// A bass that blooms and settles, like a plucked string, so that it does not drone.
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 160, decay: 9000, sustain: 90, release: 1800, volume: 200, sweep: 0 };
// A slow attack makes the noise a shaker, not a snare; the thump takes its level from here too.
const BRUSH: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 160, decay: 1500, sustain: 0, release: 200, volume: 150, sweep: 0 };
const REED: Instrument = Instrument { wave: Wave::Table(table::REED), duty: 0, attack: 700, decay: 5000, sustain: 190, release: 2200, volume: 70, sweep: 0 };
// The stinger's celesta: the harmonic bell of duty 2.
const BELL: Instrument = Instrument { wave: Wave::Bell, duty: 2, attack: 0, decay: 6000, sustain: 40, release: 3000, volume: 170, sweep: 0 };

/// Phrases of four bars, end to end.
const fn join<const P: usize, const N: usize>(phrases: [&[Cell; 64]; P]) -> [Cell; N] {
    assert!(N == P * 64);
    let mut out = [H; N];
    let mut i = 0;
    while i < N {
        out[i] = phrases[i / 64][i % 64];
        i += 1;
    }
    out
}

/// Velocities for eight bars: one bar's pattern, scaled for each bar in percent.
const fn accents(bar: [u8; 16], scale: [u8; 8]) -> [u8; 128] {
    let mut t = [0u8; 128];
    let mut i = 0;
    while i < 128 {
        t[i] = (bar[i % 16] as u32 * scale[i / 16] as u32 / 100) as u8;
        i += 1;
    }
    t
}

// ---- The lead. Notes are semitones above C4: C 0, D 2, E 4, F 5, G 7, A 9, C5 12, D5 14, E5 16. ----
// In the comments a tie (~) is a slur, a comma a lift, a small letter the late eighth, a dot a rest.

/// Bars 1 to 4: the hook, its answer, open on G.
const LEAD_A1: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, H, // C:  C, d~E~G
    L(9), H, H, H, H, H, H, H, L(7), H, H, O, H, H, H, H,          // Am: ~A~~G .
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(9), H, H, O, // F:  A, g~F~A,
    V(7), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,             // G:  G~~ . .
];

/// Bars 5 to 8: the hook again, half closed on E.
const LEAD_A2: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, H, // C:  C, d~E~G
    L(9), H, H, H, H, H, H, H, L(7), H, H, O, H, H, H, H,          // Am: ~A~~G .
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(2), H, H, O, // Dm G: A, g~F~D,
    V(4), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,             // C:  E~~ . .
];

/// Bars 9 to 12 and 25 to 28: bars 1 to 4 with the long A struck again, with a cut.
const LEAD_A1R: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, O,
    Gr(12,9), H, H, H, H, H, H, H, L(7), H, H, O, H, H, H, H,
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(9), H, H, O,
    V(7), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

/// Bars 13 to 16 and 29 to 32: the hook lifts to C5 and closes on C.
const LEAD_A3: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, H, // C:  C, d~E~G
    L(9), H, H, H, H, H, H, H, L(12), H, H, O, H, H, H, H,         // Am: ~A~~C5 .
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(2), H, H, O, // Dm G: A, g~F~D,
    V(0), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,             // C:  C~~ . .
];

/// Bars 17 to 20: B floats over F, in longer notes, up to D5.
const LEAD_B1: [Cell; 64] = [
    N(9), H, H, H, H, H, H, H, L(7), H, H, H, L(9), H, H, O,       // F:  A~~G~A,
    V(12), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,            // C:  C5~~ . .
    N(12), H, H, H, H, H, H, H, L(9), H, H, H, L(12), H, H, O,     // F:  C5~~A~C5,
    V(14), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,            // G:  D5~~ . .
];

/// Bars 21 to 24: the top of the tune, E5, and the way down to G.
const LEAD_B2: [Cell; 64] = [
    N(16), H, H, H, H, H, H, H, L(14), H, H, H, L(12), H, H, H,    // Am: E5~~D5~C5
    L(9), H, H, H, H, H, H, H, L(12), H, H, O, H, H, H, H,         // F:  ~A~~C5 .
    N(14), H, H, H, H, H, H, H, L(12), H, H, H, L(9), H, H, O,     // Dm: D5~~C5~A,
    V(7), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,             // G:  G~~ . .
];

/// Second pass, bars 1 to 4: a passing G in the answer.
const LEAD_A1X: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, H,
    L(9), H, H, H, H, H, H, H, L(7), H, H, O, H, H, H, H,
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, L(7), H, L(9), H, H, O, // F: A, g~F~g~A,
    V(7), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

/// Second pass, bars 5 to 8: the cut on the long A comes here.
const LEAD_A2X: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, O,
    Gr(12,9), H, H, H, H, H, H, H, L(7), H, H, O, H, H, H, H,
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(2), H, H, O,
    V(4), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

/// Second pass, bars 9 to 12: a cut into the hook's first note.
const LEAD_A1Y: [Cell; 64] = [
    Gr(2,0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, H,
    L(9), H, H, H, H, H, H, H, L(7), H, H, O, H, H, H, H,
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(9), H, H, O,
    V(7), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

/// Second pass, bars 13 to 16: the C5 is struck, with a cut.
const LEAD_A3X: [Cell; 64] = [
    N(0), H, H, H, H, O, Lt(2,2), H, L(4), H, H, H, L(7), H, H, H,
    L(9), H, H, H, H, H, H, O, Gr(14,12), H, H, O, H, H, H, H,
    N(9), H, H, H, H, O, Lt(7,2), H, L(5), H, H, H, L(2), H, H, O,
    V(0), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

/// Second pass, bars 17 to 20: bar 19 turns over D5 instead of under A.
const LEAD_B1X: [Cell; 64] = [
    N(9), H, H, H, H, H, H, H, L(7), H, H, H, L(9), H, H, O,
    V(12), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
    N(12), H, H, H, H, H, H, H, L(14), H, H, H, L(12), H, H, O,    // F:  C5~~D5~C5,
    V(14), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

/// Second pass, bars 21 to 24: bar 23 comes down in the hook's rhythm.
const LEAD_B2X: [Cell; 64] = [
    N(16), H, H, H, H, H, H, H, L(14), H, H, H, L(12), H, H, H,
    L(9), H, H, H, H, H, H, H, L(12), H, H, O, H, H, H, H,
    N(14), H, H, H, H, O, Lt(12,2), H, L(9), H, H, H, H, H, H, O,  // Dm: D5, c5~A~~,
    V(7), H, H, H, H, H, H, H, O, H, H, H, H, H, H, H,
];

static LEAD_ROWS: [Cell; 512] = join([&LEAD_A1, &LEAD_A2, &LEAD_A1R, &LEAD_A3, &LEAD_B1, &LEAD_B2, &LEAD_A1R, &LEAD_A3]);
static LEAD_ALT: [Cell; 512] = join([&LEAD_A1X, &LEAD_A2X, &LEAD_A1Y, &LEAD_A3X, &LEAD_B1X, &LEAD_B2X, &LEAD_A1R, &LEAD_A3]);

// ---- The electric piano: one chord tone a beat, under the lead; a short rise in the lead's rests, its off-beat
// eighths late like the lead's. ----
// E3 -8, F3 -7, G3 -5, A3 -3, B3 -1, C4 0, D4 2, E4 4, F4 5, G4 7, A4 9, B4 11, C5 12.

const KEYS_A1: [Cell; 64] = [
    N(-5), H, H, O, N(0), H, H, O, N(-5), H, H, O, N(4), H, H, O,          // C:  G3 C4 G3 E4
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, O, N(0), O, Lt(4,2), O,        // Am: A3 C4 E4 C4 e4
    N(-7), H, H, O, N(0), H, H, O, N(-3), H, H, O, N(0), H, H, O,          // F:  F3 C4 A3 C4
    N(-5), H, H, O, N(-1), H, H, O, N(2), O, Lt(7,2), O, N(2), O, Lt(-1,2), O,   // G:  G3 B3, then D4 G4 D4 B3
];

const KEYS_A2: [Cell; 64] = [
    N(-5), H, H, O, N(0), H, H, O, N(-5), H, H, O, N(4), H, H, O,
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, O, N(0), O, Lt(4,2), O,
    N(-3), H, H, O, N(2), H, H, O, N(-5), H, H, O, N(-1), H, H, O,         // Dm G: A3 D4, G3 B3
    N(-5), H, H, O, N(0), H, H, O, N(4), O, Lt(7,2), O, N(4), O, Lt(0,2), O,     // C:  G3 C4, then E4 G4 E4 C4
];

const KEYS_A3: [Cell; 64] = [
    N(-5), H, H, O, N(0), H, H, O, N(-5), H, H, O, N(4), H, H, O,
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, O, N(0), O, Lt(4,2), O,
    N(-3), H, H, O, N(2), H, H, O, N(-5), H, H, O, N(-1), H, H, O,
    N(-8), H, H, O, N(-5), H, H, O, N(0), O, Lt(4,2), O, N(7), H, O, H,       // C:  E3 G3, then C4 E4 G4 and a breath
];

const KEYS_B1: [Cell; 64] = [
    N(-3), H, H, O, N(0), H, H, O, N(5), H, H, H, H, H, H, O,              // F:  A3 C4 F4--
    N(-5), H, H, O, N(0), H, H, O, N(4), H, H, O, N(7), H, H, O,           // C:  G3 C4 E4 G4
    N(-3), H, H, O, N(0), H, H, O, N(5), H, H, H, H, H, H, O,              // F:  A3 C4 F4--
    N(-5), H, H, O, N(-1), H, H, O, N(2), H, H, O, N(7), H, H, O,          // G:  G3 B3 D4 G4
];

const KEYS_B2: [Cell; 64] = [
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, H, H, H, H, O,              // Am: A3 C4 E4--
    N(-3), H, H, O, N(0), H, H, O, N(5), H, H, O, N(9), H, H, O,           // F:  A3 C4 F4 A4
    N(-3), H, H, O, N(2), H, H, O, N(5), H, H, H, H, H, H, O,              // Dm: A3 D4 F4--
    N(-5), H, H, O, N(-1), H, H, O, N(2), O, Lt(7,2), O, N(2), O, Lt(-1,2), O,   // G:  as bar 4
];

/// Second pass: the answer in bar 4 reaches B4.
const KEYS_A1X: [Cell; 64] = [
    N(-5), H, H, O, N(0), H, H, O, N(-5), H, H, O, N(4), H, H, O,
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, O, N(0), O, Lt(4,2), O,
    N(-7), H, H, O, N(0), H, H, O, N(-3), H, H, O, N(0), H, H, O,
    N(-5), H, H, O, N(-1), H, H, O, N(2), O, Lt(7,2), O, N(11), O, Lt(7,2), O,   // G:  G3 B3, then D4 G4 B4 G4
];

/// Second pass: the answer in bar 8 reaches C5.
const KEYS_A2X: [Cell; 64] = [
    N(-5), H, H, O, N(0), H, H, O, N(-5), H, H, O, N(4), H, H, O,
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, O, N(0), O, Lt(4,2), O,
    N(-3), H, H, O, N(2), H, H, O, N(-5), H, H, O, N(-1), H, H, O,
    N(-5), H, H, O, N(0), H, H, O, N(4), O, Lt(7,2), O, N(12), O, Lt(7,2), O,    // C:  G3 C4, then E4 G4 C5 G4
];

/// Second pass: the close rises a full octave.
const KEYS_A3X: [Cell; 64] = [
    N(-5), H, H, O, N(0), H, H, O, N(-5), H, H, O, N(4), H, H, O,
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, O, N(0), O, Lt(4,2), O,
    N(-3), H, H, O, N(2), H, H, O, N(-5), H, H, O, N(-1), H, H, O,
    N(-8), H, H, O, N(-5), H, H, O, N(0), O, Lt(4,2), O, N(7), O, Lt(12,2), O,   // C:  E3 G3, then C4 E4 G4 C5
];

/// Second pass: the way back in bar 24 reaches B4.
const KEYS_B2X: [Cell; 64] = [
    N(-3), H, H, O, N(0), H, H, O, N(4), H, H, H, H, H, H, O,
    N(-3), H, H, O, N(0), H, H, O, N(5), H, H, O, N(9), H, H, O,
    N(-3), H, H, O, N(2), H, H, O, N(5), H, H, H, H, H, H, O,
    N(-5), H, H, O, N(-1), H, H, O, N(2), O, Lt(7,2), O, N(11), O, Lt(7,2), O,
];

static KEYS_ROWS: [Cell; 512] = join([&KEYS_A1, &KEYS_A2, &KEYS_A1, &KEYS_A3, &KEYS_B1, &KEYS_B2, &KEYS_A1, &KEYS_A3]);
static KEYS_ALT: [Cell; 512] = join([&KEYS_A1X, &KEYS_A2X, &KEYS_A1X, &KEYS_A3X, &KEYS_B1, &KEYS_B2X, &KEYS_A1X, &KEYS_A3X]);

// ---- The bass: roots and fifths, half notes and quarters. C2 -24, F2 -19, G2 -17, A2 -15, C3 -12, D3 -10, E3 -8, F3 -7, G3 -5. ----

const BASS_A1: [Cell; 64] = [
    N(-12), H, H, H, H, H, H, O, N(-17), H, H, H, H, H, H, O,              // C:  C3 G2
    N(-15), H, H, H, H, H, H, O, N(-8), H, H, H, H, H, H, O,               // Am: A2 E3
    N(-19), H, H, H, H, H, H, O, N(-12), H, H, H, H, H, H, O,              // F:  F2 C3
    N(-17), H, H, H, H, H, H, O, N(-10), H, H, O, N(-17), H, H, O,         // G:  G2 D3 G2
];

const BASS_A2: [Cell; 64] = [
    N(-12), H, H, H, H, H, H, O, N(-17), H, H, O, N(-12), H, H, O,         // C:  C3 G2 C3
    N(-15), H, H, H, H, H, H, O, N(-8), H, H, O, N(-15), H, H, O,          // Am: A2 E3 A2
    N(-10), H, H, H, H, H, H, O, N(-17), H, H, H, H, H, H, O,              // Dm G: D3 G2
    N(-12), H, H, H, H, H, H, O, N(-17), H, H, O, N(-24), H, H, O,         // C:  C3 G2 C2
];

const BASS_A3: [Cell; 64] = [
    N(-12), H, H, H, H, H, H, O, N(-17), H, H, O, N(-12), H, H, O,
    N(-15), H, H, H, H, H, H, O, N(-8), H, H, O, N(-15), H, H, O,
    N(-10), H, H, H, H, H, H, O, N(-17), H, H, H, H, H, H, O,
    N(-12), H, H, H, H, H, H, O, N(-24), H, H, H, H, H, H, O,              // C:  C3, then the low C2
];

const BASS_B1: [Cell; 64] = [
    N(-7), H, H, H, H, H, H, O, N(-12), H, H, H, H, H, H, O,               // F:  F3 C3
    N(-12), H, H, H, H, H, H, O, N(-5), H, H, H, H, H, H, O,               // C:  C3 G3
    N(-7), H, H, H, H, H, H, O, N(-12), H, H, O, N(-19), H, H, O,          // F:  F3 C3 F2
    N(-17), H, H, H, H, H, H, O, N(-10), H, H, H, H, H, H, O,              // G:  G2 D3
];

const BASS_B2: [Cell; 64] = [
    N(-15), H, H, H, H, H, H, O, N(-8), H, H, H, H, H, H, O,               // Am: A2 E3
    N(-19), H, H, H, H, H, H, O, N(-12), H, H, H, H, H, H, O,              // F:  F2 C3
    N(-10), H, H, H, H, H, H, O, N(-15), H, H, H, H, H, H, O,              // Dm: D3 A2
    N(-17), H, H, H, H, H, H, O, N(-10), H, H, O, N(-17), H, H, O,         // G:  G2 D3 G2
];

static BASS_ROWS: [Cell; 512] = join([&BASS_A1, &BASS_A2, &BASS_A1, &BASS_A3, &BASS_B1, &BASS_B2, &BASS_A1, &BASS_A3]);

// ---- The percussion (level 2): a soft low thump on one, a shaker on two and four, soft late shakes between. ----

const DRUM_A1: [Cell; 64] = [
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, H, H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, Lt(50,2), H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, H, H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, T(-12), H, H, H, O, H, H, H, // bar 4: a second thump, then a breath
];

const DRUM_A2: [Cell; 64] = [
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, H, H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, Lt(50,2), H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, Lt(50,2), H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, R(48,3), H, O, H, // bar 8: one soft shake
];

const DRUM_A3: [Cell; 64] = [
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, H, H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, Lt(50,2), H,
    T(-12), H, H, H, N(48), H, Lt(50,2), H, H, H, Lt(48,2), H, N(48), H, Lt(50,2), H,
    T(-12), H, H, H, N(48), H, H, H, H, H, H, H, O, H, H, H, // bar 16: it thins out
];

/// B: half as much, the shaker on three.
const DRUM_B1: [Cell; 64] = [
    T(-12), H, H, H, H, H, H, H, N(48), H, H, H, H, H, Lt(50,2), H,
    T(-12), H, H, H, H, H, Lt(50,2), H, N(48), H, H, H, H, H, H, H,
    T(-12), H, H, H, H, H, H, H, N(48), H, H, H, H, H, Lt(50,2), H,
    T(-12), H, H, H, H, H, H, H, N(48), H, H, H, O, H, H, H,
];

const DRUM_B2: [Cell; 64] = [
    T(-12), H, H, H, H, H, H, H, N(48), H, H, H, H, H, Lt(50,2), H,
    T(-12), H, H, H, H, H, Lt(50,2), H, N(48), H, H, H, H, H, H, H,
    T(-12), H, H, H, H, H, H, H, N(48), H, H, H, H, H, Lt(50,2), H,
    T(-12), H, H, H, G(50), H, H, H, N(48), H, Lt(50,2), H, N(48), H, Lt(50,2), H, // bar 24: back towards the walk
];

// Sixteen bars: the rows play under A and A', the alt under B and the last A'.
static DRUM_ROWS: [Cell; 256] = join([&DRUM_A1, &DRUM_A2, &DRUM_A1, &DRUM_A3]);
static DRUM_ALT: [Cell; 256] = join([&DRUM_B1, &DRUM_B2, &DRUM_A1, &DRUM_A3]);

// ---- The countermelody (level 3): a low reed in long slurred notes under the lead; it moves when the lead rests. ----
// E3 -8, G3 -5, A3 -3, B3 -1, C4 0, D4 2, E4 4, F4 5, G4 7.

const REED_A1: [Cell; 64] = [
    V(-5), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,                    // G3
    L(-3), H, H, H, H, H, H, H, L(0), H, H, H, L(4), H, H, H,              // ~A3, then ~C4~E4 in the rest
    L(5), H, H, H, H, H, H, H, L(0), H, H, H, H, H, H, O,                  // ~F4~C4,
    V(-1), H, H, H, H, H, H, H, L(2), H, H, H, L(-1), H, H, O,             // B3, then ~D4~B3,
];

const REED_A2: [Cell; 64] = [
    N(-5), H, H, H, H, H, H, H, L(0), H, H, H, H, H, H, H,                 // G3~C4
    H, H, H, H, H, H, H, H, L(4), H, H, H, L(2), H, H, H,                  // ~~, then ~E4~D4
    L(5), H, H, H, H, H, H, H, L(2), H, H, H, L(-1), H, H, O,              // ~F4, then ~D4~B3 in thirds under the lead,
    V(0), H, H, H, H, H, H, H, L(-5), H, H, H, H, H, H, O,                 // C4~G3,
];

const REED_A3: [Cell; 64] = [
    N(-5), H, H, H, H, H, H, H, L(0), H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, L(4), H, H, H, H, H, H, H,                     // ~~, then ~E4
    L(5), H, H, H, H, H, H, H, L(2), H, H, H, L(-1), H, H, O,
    V(-8), H, H, H, H, H, H, H, L(-5), H, H, H, L(0), H, H, O,             // E3, then ~G3~C4,
];

const REED_B1: [Cell; 64] = [
    V(0), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,                     // C4
    L(4), H, H, H, H, H, H, H, L(7), H, H, H, L(4), H, H, O,               // ~E4, then ~G4~E4,
    V(5), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,                     // F4
    L(7), H, H, H, H, H, H, H, L(5), H, H, H, H, H, H, O,                  // ~G4~F4,
];

const REED_B2: [Cell; 64] = [
    N(4), H, H, H, H, H, H, H, L(0), H, H, H, H, H, H, H,                  // E4~C4
    L(5), H, H, H, H, H, H, H, L(0), H, H, H, L(-3), H, H, O,              // ~F4, then ~C4~A3,
    V(5), H, H, H, H, H, H, H, H, H, H, H, H, H, H, O,                     // F4,
    V(-1), H, H, H, H, H, H, H, L(2), H, H, H, L(-1), H, H, O,             // B3, then ~D4~B3,
];

static REED_ROWS: [Cell; 512] = join([&REED_A1, &REED_A2, &REED_A1, &REED_A3, &REED_B1, &REED_B2, &REED_A1, &REED_A3]);

// ---- Velocities: eight bars each, so every section swells to its third and seventh bar and eases at its ends. ----

static ACC_LEAD: [u8; 128] = accents(
    [255, 215, 215, 215, 235, 215, 240, 215, 240, 215, 205, 215, 235, 215, 205, 215],
    [90, 100, 95, 86, 92, 100, 96, 84],
);
static ACC_KEYS: [u8; 128] = accents(
    [215, 150, 150, 150, 165, 150, 150, 150, 190, 150, 170, 150, 165, 150, 120, 150],
    [88, 94, 100, 106, 90, 96, 104, 110],
);
static ACC_BASS: [u8; 128] = accents(
    [255, 190, 190, 190, 200, 190, 190, 190, 215, 190, 190, 190, 185, 190, 190, 190],
    [92, 96, 100, 94, 92, 96, 100, 90],
);
static ACC_DRUM: [u8; 128] = accents(
    [200, 110, 110, 110, 210, 110, 80, 110, 170, 110, 75, 110, 220, 110, 80, 110],
    [90, 95, 100, 92, 92, 97, 100, 88],
);
static ACC_REED: [u8; 128] = accents(
    [240, 200, 200, 200, 210, 200, 200, 200, 225, 200, 200, 200, 210, 200, 200, 200],
    [90, 96, 100, 92, 92, 98, 100, 88],
);

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Day,
    bpm: 92,
    rows_per_beat: 4,
    beats_per_bar: 4,
    root: 60,
    layers: &[
        Layer { voice: 1, from: 0, ins: KEYS, rows: &KEYS_ROWS, echo: None, accents: &ACC_KEYS, alt: &KEYS_ALT },
        Layer { voice: 2, from: 0, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &ACC_BASS, alt: &[] },
        // A quiet echo a dotted eighth behind the lead, in tune with it: room, not a second reed.
        Layer { voice: 0, from: 1, ins: LEAD, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 3, volume: 48, detune: 0 }), accents: &ACC_LEAD, alt: &LEAD_ALT },
        Layer { voice: 3, from: 2, ins: BRUSH, rows: &DRUM_ROWS, echo: None, accents: &ACC_DRUM, alt: &DRUM_ALT },
        Layer { voice: 5, from: 3, ins: REED, rows: &REED_ROWS, echo: None, accents: &ACC_REED, alt: &[] },
    ],
    // A celesta run up the chord of C and a high ring.
    stinger: Layer { voice: 0, from: 0, ins: BELL, rows: &[N(0), N(4), N(7), N(12), N(16), H, H, H, N(19), H, H, H, H, H, O, H], echo: None, accents: &[], alt: &[] },
    swing: 1,
    // Each A swells to its seventh bar and eases at its ends; B starts low and rises to bar 21, the top of the tune.
    dynamics: &[
        200, 215, 225, 195, 205, 220, 230, 190,
        210, 225, 235, 200, 215, 230, 240, 195,
        185, 200, 215, 225, 255, 240, 225, 200,
        215, 230, 240, 205, 215, 225, 215, 180,
    ],
    human: 50,
};

#[cfg(test)]
mod tests;
