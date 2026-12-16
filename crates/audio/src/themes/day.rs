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
mod tests {
    use super::*;

    /// Rows in a bar, in a phrase of four bars and in the tune of thirty-two.
    const BAR: usize = 16;
    const PHRASE: usize = 64;
    const TUNE: usize = 512;

    const C_MAJ: [i32; 3] = [0, 4, 7];
    const D_MIN: [i32; 3] = [2, 5, 9];
    const F_MAJ: [i32; 3] = [5, 9, 0];
    const G_MAJ: [i32; 3] = [7, 11, 2];
    const A_MIN: [i32; 3] = [9, 0, 4];

    /// The chord of every half bar of the tune, as the pitch classes of its root, third and fifth.
    fn chords() -> Vec<[i32; 3]> {
        let a = [C_MAJ, C_MAJ, A_MIN, A_MIN, F_MAJ, F_MAJ, G_MAJ, G_MAJ, C_MAJ, C_MAJ, A_MIN, A_MIN, D_MIN, G_MAJ, C_MAJ, C_MAJ];
        let b = [F_MAJ, F_MAJ, C_MAJ, C_MAJ, F_MAJ, F_MAJ, G_MAJ, G_MAJ, A_MIN, A_MIN, F_MAJ, F_MAJ, D_MIN, D_MIN, G_MAJ, G_MAJ];
        [a, a, b, a].concat()
    }

    fn layer(voice: u8) -> &'static Layer {
        THEME.layers.iter().find(|l| l.voice == voice).expect("a layer on this voice")
    }

    fn pitched() -> Vec<&'static Layer> {
        THEME.layers.iter().filter(|l| l.ins.wave != Wave::Noise).collect()
    }

    /// The pitch a cell starts, in semitones above the root. Day writes its notes with these cells only.
    fn start(c: Cell) -> Option<i32> {
        match c {
            N(n) | V(n) | L(n) | G(n) | Lt(n, _) | R(n, _) | Gr(_, n) => Some(i32::from(n)),
            H | O | T(_) => None,
            other => panic!("Day does not use {other:?}"),
        }
    }

    /// The notes of a line: the row each starts on, its pitch and the rows it sounds.
    fn notes(rows: &[Cell]) -> Vec<(usize, i32, usize)> {
        let mut out: Vec<(usize, i32, usize)> = Vec::new();
        let mut open = false;
        for (i, &c) in rows.iter().enumerate() {
            match c {
                H => {
                    if let (true, Some(n)) = (open, out.last_mut()) {
                        n.2 += 1;
                    }
                }
                // A drum body is not a note of the line.
                O | T(_) => open = false,
                _ => {
                    out.push((i, start(c).expect("a note"), 1));
                    open = true;
                }
            }
        }
        out
    }

    /// The two passes of a layer, one after the other: its rows, then its alt (or its rows again).
    fn passes(l: &Layer) -> Vec<Cell> {
        let again = if l.alt.is_empty() { l.rows } else { l.alt };
        l.rows.iter().chain(again).copied().collect()
    }

    /// What a line sounds on every row of the two passes, as `examples/harmony.rs` reads a score.
    fn sounding(l: &Layer) -> Vec<Option<i32>> {
        let cells = passes(l);
        let mut cur = None;
        let mut out = Vec::new();
        // Twice round, so that a note held over the seam is known on the first rows.
        for round in 0..2 {
            for &c in &cells {
                match c {
                    H => {}
                    O | T(_) => cur = None,
                    _ => cur = start(c),
                }
                if round == 1 {
                    out.push(cur);
                }
            }
        }
        out
    }

    #[test]
    fn the_melody_stays_within_a_tenth_and_moves_by_step() {
        let lead = layer(0);
        let cells = passes(lead);
        let all: Vec<i32> = cells
            .iter()
            .flat_map(|&c| match c {
                Gr(g, n) => vec![i32::from(g), i32::from(n)],
                _ => start(c).into_iter().collect(),
            })
            .collect();
        let (low, high) = (all.iter().min().copied().unwrap_or(0), all.iter().max().copied().unwrap_or(0));
        let root = i32::from(THEME.root);
        assert!(root + low >= 60 && root + high <= 79, "the melody runs from MIDI {} to {}", root + low, root + high);
        assert!(high - low <= 16, "the melody spans {} semitones; a tenth is 16", high - low);

        // Every move from note to note, round the two passes and back to the start.
        let line: Vec<i32> = notes(&cells).iter().map(|n| n.1).collect();
        let moves: Vec<i32> = (0..line.len()).map(|i| line[(i + 1) % line.len()] - line[i]).collect();
        let small = moves.iter().filter(|d| (1..=4).contains(&d.abs())).count();
        assert!(small * 10 >= moves.len() * 7, "{small} of {} moves are a second or a third; 70 % wanted", moves.len());
        for (i, &d) in moves.iter().enumerate() {
            if d.abs() >= 5 {
                let back = moves[(i + 1) % moves.len()];
                assert!(d.abs() <= 9, "note {i}: a leap of {d} semitones; a sixth is 9");
                assert!((1..=2).contains(&back.abs()) && (back > 0) != (d > 0), "note {i}: the leap of {d} is followed by {back}, not by a step back");
            }
        }
    }

    #[test]
    fn every_phrase_ends_on_a_long_note_and_a_rest() {
        let lead = layer(0);
        for (pass, rows) in [lead.rows, lead.alt].into_iter().enumerate() {
            assert_eq!(rows.len(), TUNE);
            let all = notes(rows);
            for phrase in 0..TUNE / PHRASE {
                let end = (phrase + 1) * PHRASE;
                let last = all.iter().rfind(|n| n.0 < end).expect("a note in the phrase");
                assert!(last.2 >= 6, "pass {pass} phrase {phrase}: the last note is {} rows; a beat and a half is 6", last.2);
                assert!(last.0 + last.2 + 4 <= end, "pass {pass} phrase {phrase}: the rest after the last note is under a beat");
            }
            // At most 2.2 note starts a second, and the lead is silent on a fifth of the rows.
            let rows_a_minute = usize::from(THEME.bpm) * usize::from(THEME.rows_per_beat);
            assert!(all.len() * rows_a_minute * 10 <= 22 * 60 * rows.len(), "pass {pass}: {} notes in {} rows", all.len(), rows.len());
            let sung: usize = all.iter().map(|n| n.2).sum();
            assert!((rows.len() - sung) * 5 >= rows.len(), "pass {pass}: the lead rests on {} of {} rows; a fifth wanted", rows.len() - sung, rows.len());
        }
    }

    #[test]
    fn the_hook_sounds_in_every_a_and_is_answered_in_its_third_bar() {
        let lead = layer(0);
        for (pass, rows) in [lead.rows, lead.alt].into_iter().enumerate() {
            for phrase in [0, 1, 2, 3, 6, 7] {
                let at = phrase * PHRASE;
                let bar = |b: usize| -> Vec<(usize, i32, usize)> {
                    notes(&rows[at..at + PHRASE]).into_iter().filter(|n| n.0 / BAR == b).map(|n| (n.0 % BAR, n.1, n.2)).collect()
                };
                // The DAY cell 0 2 4 7 9: a long C, a short D, E, G, and the A held for about two beats.
                let hook: Vec<(usize, i32)> = bar(0).iter().map(|n| (n.0, n.1)).collect();
                assert_eq!(hook, vec![(0, 0), (6, 2), (8, 4), (12, 7)], "pass {pass} phrase {phrase}: bar 1 is not the hook");
                assert!(bar(0)[0].2 >= 5 && bar(0)[1].2 == 2, "pass {pass} phrase {phrase}: the hook's rhythm is long, then short");
                assert!(matches!(bar(1).first(), Some(&(0, 9, len)) if len >= 6), "pass {pass} phrase {phrase}: the hook does not land on a held A");
                // The answer: the hook's rhythm, going down by step from A.
                let answer = bar(2);
                let down: Vec<(usize, i32)> = answer.iter().take(3).map(|n| (n.0, n.1)).collect();
                assert_eq!(down, vec![(0, 9), (6, 7), (8, 5)], "pass {pass} phrase {phrase}: bar 3 does not answer the hook");
                assert!(answer.iter().any(|n| n.0 == 12), "pass {pass} phrase {phrase}: the answer has no fourth beat");
            }
        }
    }

    #[test]
    fn vibrato_is_only_on_notes_of_two_beats_or_more_and_nothing_buzzes_or_slides() {
        for l in THEME.layers.iter().chain([&THEME.stinger]) {
            for rows in [l.rows, l.alt] {
                // `start` rejects an arpeggio, a slide and an accent.
                for n in notes(rows) {
                    if matches!(rows[n.0], V(_)) {
                        assert!(n.2 >= 8, "voice {}: a vibrato on a note of {} rows at row {}", l.voice, n.2, n.0);
                    }
                }
            }
        }
    }

    #[test]
    fn no_two_voices_are_a_semitone_apart_and_every_note_is_in_c_major() {
        let lead = layer(0);
        let mut lines: Vec<(String, Vec<Option<i32>>)> = pitched().into_iter().map(|l| (format!("voice {}", l.voice), sounding(l))).collect();
        // The echo is the lead again, some rows later.
        let echo = lead.echo.expect("the lead has an echo");
        let dry = sounding(lead);
        let wet: Vec<Option<i32>> = (0..dry.len()).map(|i| dry[(i + dry.len() - usize::from(echo.rows)) % dry.len()]).collect();
        lines.push(("the echo".to_string(), wet));
        let mut bad = Vec::new();
        for i in 0..2 * TUNE {
            for a in 0..lines.len() {
                for b in a + 1..lines.len() {
                    if let (Some(x), Some(y)) = (lines[a].1[i], lines[b].1[i]) {
                        if matches!((x - y).rem_euclid(12), 1 | 11) {
                            bad.push(format!("pass {} bar {} row {}: {} against {}", i / TUNE, i % TUNE / BAR + 1, i % BAR, lines[a].0, lines[b].0));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} rows with a semitone between two voices:\n{}", bad.len(), bad.join("\n"));

        for l in pitched().into_iter().chain([&THEME.stinger]) {
            for &c in l.rows.iter().chain(l.alt) {
                let grace = if let Gr(g, _) = c { Some(i32::from(g)) } else { None };
                for p in start(c).into_iter().chain(grace) {
                    assert!([0, 2, 4, 5, 7, 9, 11].contains(&p.rem_euclid(12)), "voice {}: {c:?} is outside C major", l.voice);
                }
            }
        }
    }

    #[test]
    fn the_bass_and_the_keys_follow_the_chords() {
        let chords = chords();
        let root = i32::from(THEME.root);
        let bass = layer(2);
        for rows in [bass.rows, bass.alt] {
            for (at, p, len) in notes(rows) {
                let chord = chords[at / 8 % chords.len()];
                assert!(p.rem_euclid(12) == chord[0] || p.rem_euclid(12) == chord[2], "bass bar {} row {}: neither the root nor the fifth", at / BAR + 1, at % BAR);
                assert!((36..=55).contains(&(root + p)), "bass bar {}: MIDI {}", at / BAR + 1, root + p);
                // A half note or a quarter, released a row before the next note.
                assert!(at % 4 == 0 && (len == 3 || len == 7), "bass bar {} row {}: {len} rows; a quarter sounds 3, a half note 7", at / BAR + 1, at % BAR);
            }
        }
        let keys = layer(1);
        for rows in [keys.rows, keys.alt] {
            for (at, p, _) in notes(rows) {
                assert!(chords[at / 8 % chords.len()].contains(&p.rem_euclid(12)), "keys bar {} row {}: not a chord tone", at / BAR + 1, at % BAR);
            }
        }
    }

    #[test]
    fn the_keys_and_the_reed_stay_under_the_lead() {
        let top = sounding(layer(0));
        for voice in [1, 5] {
            for (i, (under, lead)) in sounding(layer(voice)).iter().zip(&top).enumerate() {
                if let (Some(u), Some(t)) = (under, lead) {
                    assert!(u <= t, "pass {} bar {} row {}: voice {voice} is above the lead", i / TUNE, i % TUNE / BAR + 1, i % BAR);
                }
            }
        }
    }

    /// A note that starts while another sounds on its voice cuts it off, and the cut clicks. So every attack comes
    /// after an `Off` whose release fits in the row, and every slur (`Leg`) has a sounding note to move.
    #[test]
    fn no_note_cuts_off_a_sounding_one() {
        let row = crate::RATE * 60 / (u32::from(THEME.bpm) * u32::from(THEME.rows_per_beat));
        for l in pitched() {
            assert!(l.ins.release < row, "voice {}: a release of {} samples does not fit in a row of {row}", l.voice, l.ins.release);
            let cells = passes(l);
            // The last cell of the two passes comes before the first: the loop goes round.
            let mut open = !matches!(cells.iter().rfind(|c| !matches!(c, H)), Some(O) | None);
            for (i, &c) in cells.iter().enumerate() {
                let at = format!("voice {} pass {} bar {} row {}", l.voice, i / l.rows.len(), i % l.rows.len() / BAR + 1, i % BAR);
                match c {
                    H => {}
                    O => open = false,
                    L(_) => assert!(open, "{at}: a slur with no note to move"),
                    _ => {
                        assert!(!open, "{at}: {c:?} cuts off a sounding note");
                        open = true;
                    }
                }
            }
        }
    }

    #[test]
    fn the_levels_the_tempo_and_the_lead_are_as_asked() {
        // Level 0: bed and bass. 1: the lead and its echo. 2: percussion. 3: the countermelody.
        let from: Vec<(u8, u8)> = THEME.layers.iter().map(|l| (l.voice, l.from)).collect();
        assert_eq!(from, vec![(1, 0), (2, 0), (0, 1), (3, 2), (5, 3)]);
        assert!((88..=96).contains(&THEME.bpm) && THEME.swing == 1);
        // A loop of 16 or 32 bars and at least 40 seconds.
        let lead = layer(0);
        assert!(lead.rows.len() == 32 * BAR || lead.rows.len() == 16 * BAR);
        assert!(lead.rows.len() * 60 >= 40 * usize::from(THEME.bpm) * usize::from(THEME.rows_per_beat));
        // A soft lead: a table wave or a triangle (or a half square) with a slow attack and no sweep.
        let soft = matches!(lead.ins.wave, Wave::Table(_) | Wave::Triangle) || (lead.ins.wave == Wave::Square && lead.ins.duty == 2);
        assert!(soft && lead.ins.attack >= 300 && lead.ins.sweep == 0);
        let echo = lead.echo.expect("the lead has an echo");
        assert!(if echo.rows == 0 { echo.detune.abs() <= 1 && echo.volume <= 90 } else { (3..=6).contains(&echo.rows) && echo.volume <= 90 });
        // Any bell is a harmonic one.
        for l in THEME.layers.iter().chain([&THEME.stinger]) {
            assert!(l.ins.wave != Wave::Bell || (1..=3).contains(&l.ins.duty), "voice {}: the church bell is not in tune", l.voice);
        }
    }
}
