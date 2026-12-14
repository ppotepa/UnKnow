//! T5 · Fear. The TENSION figure in sixteenths with a tritone turn (0 1 3 7 8 7 6 3): a battle reel at 160.
//! Eight bars: the root, the flat second, and in bars 5 and 6 the whole figure a tritone away; bar 8 runs home.
//! The drums, the bass and the chop are written as a phrase, not a bar: every bar differs, bar 4 ends in a fill and a
//! run into the tritone, bar 5 is lighter, bar 8 builds to a kime (all voices strike rows 6, 7 and 9 together) and then
//! a whole beat of silence before the downbeat. The bed and the bass step into the new chord a sixteenth early. On every
//! second pass the fiddle slurs the runs and the drums and the bass play harder fills. Layers: a diminished chop and a
//! driving bass, then the lead with its echo, then drums, then a siren that answers where the lead holds.

use crate::score::Cell::{Acc, Arp, Ghost, Grace, Hold as H, Late, Leg, N, Off as O, Roll, Slide, Thump, Vib};
use crate::score::{Cell, Echo, Layer, Theme, ThemeId};
use crate::synth::{Instrument, Wave};

const LEAD: Instrument = Instrument { wave: Wave::Square, duty: 0, attack: 50, decay: 1500, sustain: 130, release: 400, volume: 140, sweep: 2 };
const BED: Instrument = Instrument { wave: Wave::Square, duty: 1, attack: 50, decay: 900, sustain: 100, release: 250, volume: 90, sweep: 0 };
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 40, decay: 1200, sustain: 160, release: 300, volume: 215, sweep: 0 };
const DRUMS: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 10, decay: 500, sustain: 0, release: 250, volume: 105, sweep: 0 };
const COUNTER: Instrument = Instrument { wave: Wave::Square, duty: 2, attack: 80, decay: 3000, sustain: 150, release: 1000, volume: 105, sweep: 2 };
const BOOM: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 40, decay: 6000, sustain: 30, release: 3000, volume: 240, sweep: 0 };

static LEAD_ROWS: [Cell; 128] = [
    Acc(12), N(13), N(15), N(19), N(20), N(19), N(18), N(15), Grace(13,12), N(13), N(15), N(19), N(20), N(19), N(18), Late(15,3),
    Acc(12), N(13), N(15), N(19), N(20), N(19), N(18), N(15), Acc(12), N(13), N(15), N(19), N(20), N(22), N(20), Late(16,2),
    Acc(17), N(18), N(20), N(24), N(25), N(24), N(23), N(20), Acc(17), N(18), N(20), N(24), Grace(26,25), H, N(23), Late(11,2),
    Acc(12), N(13), N(15), N(19), N(20), N(19), N(18), N(15), Acc(12), N(15), N(18), N(21), N(24), N(21), N(18), Late(17,2),
    Acc(18), N(19), N(21), N(25), Grace(28,26), H, N(24), N(21), Grace(19,18), N(19), N(21), N(25), N(26), N(25), N(24), N(21),
    Acc(18), N(19), N(21), N(25), N(26), N(25), N(24), N(21), Acc(12), N(13), N(15), N(19), N(20), N(19), N(18), Late(11,2),
    Acc(12), N(13), N(15), N(19), N(20), N(19), N(18), N(15), Acc(24), N(21), N(18), N(15), N(12), N(15), N(18), Late(23,2),
    Acc(24), N(22), N(20), N(19), N(17), N(15), Acc(19), Acc(22), H, Acc(25), O, H, H, H, H, H,
];

static LEAD_ALT: [Cell; 128] = [
    Acc(12), Leg(13), Leg(15), Leg(19), N(20), Leg(19), Leg(18), Leg(15), N(12), Leg(13), Leg(15), Leg(19), N(20), Leg(19), Leg(18), Late(15,3),
    Acc(12), Leg(13), Leg(15), Leg(19), Grace(22,20), Leg(19), Leg(18), Leg(15), Acc(12), Leg(13), Leg(15), Leg(19), Grace(22,20), Leg(22), Leg(20), Late(16,2),
    Acc(17), Leg(18), Leg(20), Leg(24), N(25), Leg(24), Leg(23), Leg(20), Acc(17), Leg(18), Leg(20), Leg(24), N(25), H, Leg(23), Late(11,2),
    Acc(12), Leg(13), Leg(15), Leg(19), Grace(22,20), Leg(19), Leg(18), Leg(15), Acc(12), Leg(15), Leg(18), Leg(21), Grace(26,24), Leg(21), Leg(18), Late(17,2),
    Acc(18), Leg(19), Leg(21), Leg(25), N(26), H, Leg(24), Leg(21), N(18), Leg(19), Leg(21), Leg(25), N(26), Leg(25), Leg(24), Leg(21),
    Acc(18), Leg(19), Leg(21), Leg(25), Grace(28,26), Leg(25), Leg(24), Leg(21), Acc(12), Leg(13), Leg(15), Leg(19), Grace(22,20), Leg(19), Leg(18), Late(11,2),
    Acc(12), Leg(13), Leg(15), Leg(19), Grace(22,20), Leg(19), Leg(18), Leg(15), Acc(24), Leg(21), Leg(18), Leg(15), Grace(14,12), Leg(15), Leg(18), Late(23,2),
    Acc(24), Leg(22), Leg(20), Leg(19), N(17), Leg(15), Acc(19), Acc(22), H, Acc(25), O, H, H, H, H, H,
];

static BED_ROWS: [Cell; 128] = [
    Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, O,
    Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, Arp(0,3,6), H, H, H, Arp(3,3,6),
    Arp(3,3,6), H, H, Arp(3,3,6), H, H, Arp(3,3,6), H, Arp(3,3,6), H, H, H, Arp(3,3,6), H, H, O,
    Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, Arp(6,3,6),
    Arp(6,3,6), H, H, H, H, H, H, H, Arp(6,3,6), H, H, H, Arp(6,3,6), H, H, O,
    Arp(6,3,6), H, H, H, Arp(6,3,6), H, H, H, Arp(6,3,6), H, H, H, Arp(6,3,6), H, H, Arp(0,3,6),
    Arp(0,3,6), H, H, H, Arp(0,3,6), H, Arp(0,3,6), H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, Arp(7,3,6),
    Arp(7,3,6), H, H, H, Arp(7,3,6), H, Arp(7,3,6), Arp(7,3,6), H, Arp(7,3,6), O, H, H, H, H, H,
];

static BED_ALT: [Cell; 128] = [
    Arp(0,3,6), H, H, H, H, H, Arp(0,3,6), H, Arp(0,3,6), H, H, H, Arp(0,3,6), H, H, O,
    Arp(0,3,6), H, H, Arp(0,3,6), H, H, Arp(0,3,6), H, Arp(0,3,6), H, H, Arp(0,3,6), H, H, H, Arp(3,3,6),
    Arp(3,3,6), H, H, H, Arp(3,3,6), H, H, H, Arp(3,3,6), H, Arp(3,3,6), H, Arp(3,3,6), H, H, O,
    Arp(0,3,6), H, H, Arp(0,3,6), H, H, Arp(0,3,6), H, H, Arp(0,3,6), H, H, Arp(0,3,6), H, H, Arp(6,3,6),
    Arp(6,3,6), H, H, H, Arp(6,3,6), H, Arp(6,3,6), H, Arp(6,3,6), H, H, H, Arp(6,3,6), H, H, O,
    Arp(6,3,6), H, H, H, H, H, Arp(6,3,6), H, H, H, Arp(6,3,6), H, Arp(6,3,6), H, H, Arp(0,3,6),
    Arp(0,3,6), H, H, Arp(0,3,6), H, H, Arp(0,3,6), H, Arp(0,3,6), H, H, Arp(0,3,6), H, H, H, Arp(7,3,6),
    Arp(7,3,6), H, H, H, Arp(7,3,6), H, Arp(7,3,6), Arp(7,3,6), H, Arp(7,3,6), O, H, H, H, H, H,
];

static BASS_ROWS: [Cell; 128] = [
    Acc(-12), H, Ghost(0), H, N(-12), H, Ghost(0), H, Acc(-12), H, Ghost(0), H, N(-5), H, Ghost(0), H,
    Acc(-12), H, H, N(-12), Ghost(0), H, N(-12), H, Acc(-12), H, Ghost(0), H, N(-5), H, N(0), N(-7),
    Acc(-7), H, Ghost(5), H, N(-7), H, Ghost(5), H, Acc(-7), H, H, N(-7), N(0), H, Ghost(5), H,
    Acc(-12), H, Ghost(0), H, N(-12), H, Ghost(0), H, Acc(-12), H, Ghost(0), H, N(-12), N(-10), N(-8), N(-6),
    Acc(-6), H, H, Ghost(6), N(-6), H, H, H, N(1), H, Ghost(6), N(-6), N(6), H, Ghost(6), H,
    Acc(-6), H, Ghost(6), H, N(-6), H, Ghost(6), H, Acc(-6), H, Ghost(6), H, N(1), H, N(6), N(-12),
    Acc(-12), H, Ghost(0), N(-12), N(0), H, Ghost(0), H, Acc(-12), H, Ghost(0), H, N(-10), N(-8), N(-7), N(-5),
    Acc(-5), H, Ghost(7), H, N(-5), H, Acc(-5), Acc(7), H, Acc(-17), O, H, H, H, H, H,
];

static BASS_ALT: [Cell; 128] = [
    Acc(-12), H, N(0), H, N(-12), H, N(0), H, Acc(-12), H, N(0), H, N(-12), H, N(0), H,
    Acc(-12), H, N(0), H, N(-12), H, N(0), H, Acc(-12), H, N(0), H, N(-5), H, N(0), N(-7),
    Acc(-7), H, N(5), N(-7), N(5), H, N(-7), H, Acc(-7), H, N(5), H, N(0), H, N(5), H,
    Acc(-12), H, N(0), H, N(-12), H, N(0), H, Acc(-12), H, N(0), N(-12), N(-11), N(-10), N(-8), N(-6),
    Acc(-6), H, N(6), N(-6), N(6), H, N(1), H, Acc(-6), H, N(6), H, N(1), H, N(6), H,
    Acc(-6), H, N(6), H, N(-6), H, N(6), H, Acc(-6), H, N(6), N(-6), N(6), H, N(1), N(-12),
    Acc(-12), H, N(0), N(-12), N(0), H, N(-12), H, Acc(-12), H, N(-11), N(-10), N(-9), N(-8), N(-7), N(-5),
    N(-12), N(-11), N(-10), N(-9), N(-8), N(-7), Acc(-5), Acc(7), H, Acc(-17), O, H, H, H, H, H,
];

static DRUM_ROWS: [Cell; 128] = [
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), Ghost(66),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), Thump(-6), Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), Ghost(66),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), Thump(-6), N(60), H, Ghost(66), Ghost(66),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), H, N(60), H, Roll(60,2), Thump(-6),
    Thump(-12), H, Ghost(66), Ghost(66), H, H, Ghost(66), H, N(60), H, Ghost(66), H, H, Thump(-6), Ghost(66), H,
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), H, N(60), H, Roll(66,3), Ghost(66),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, N(60), H, N(60), H, Roll(60,2), Roll(60,2),
    Thump(-12), H, Ghost(66), N(60), N(60), Roll(60,2), Acc(60), Acc(60), H, Acc(68), O, H, H, H, H, H,
];

static DRUM_ALT: [Cell; 128] = [
    Acc(68), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), Ghost(66),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), Thump(-6), Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), Thump(-6),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), Ghost(66), Ghost(66), H, N(60), H, Roll(66,3), Ghost(66),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, N(60), H, Roll(60,2), Roll(60,2), Thump(-6), Thump(-12),
    Thump(-12), H, Ghost(66), Ghost(66), N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), Ghost(66), N(60), H, Ghost(66), Thump(-6),
    Thump(-12), H, Ghost(66), H, N(60), H, Ghost(66), H, Thump(-12), H, Ghost(66), Thump(-6), N(60), H, Roll(66,3), Roll(60,2),
    Thump(-12), H, N(60), H, N(60), H, N(60), H, Thump(-12), H, N(60), H, Roll(60,2), Roll(60,2), Roll(60,2), Roll(60,2),
    Thump(-12), Roll(60,2), Roll(60,2), Roll(60,2), Roll(60,2), Roll(60,2), Acc(60), Acc(60), H, Acc(68), O, H, H, H, H, H,
];

static SIREN_ROWS: [Cell; 128] = [
    Slide(12,18), H, H, H, H, H, H, H, Slide(18,12), H, H, H, H, H, H, H,
    Slide(12,18), H, H, H, H, H, H, H, Slide(18,12), H, H, H, H, H, H, H,
    Slide(12,18), H, H, H, H, H, H, H, Slide(18,12), H, H, H, H, Acc(24), O, H,
    Slide(12,18), H, H, H, H, H, H, H, Slide(18,12), H, H, H, Slide(18,24), H, H, H,
    Slide(18,24), H, H, H, H, Acc(19), O, H, Slide(24,18), H, H, H, H, H, H, H,
    Slide(18,24), H, H, H, H, H, H, H, Slide(24,18), H, H, H, H, H, H, H,
    Vib(24), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    Slide(24,12), H, H, H, H, H, Acc(19), Acc(22), H, Acc(25), O, H, H, H, H, H,
];

static ACC_LEAD: [u8; 128] = [
    255, 170, 170, 170, 200, 170, 170, 170, 230, 170, 170, 170, 200, 170, 170, 170,
    235, 156, 156, 156, 184, 156, 156, 156, 211, 156, 156, 156, 184, 156, 156, 170,
    245, 163, 163, 163, 192, 163, 163, 163, 220, 163, 163, 163, 192, 105, 163, 163,
    245, 163, 163, 163, 192, 163, 163, 163, 220, 163, 163, 163, 192, 163, 163, 170,
    165, 110, 110, 110, 129, 71, 110, 110, 148, 110, 110, 110, 129, 110, 110, 110,
    215, 143, 143, 143, 168, 143, 143, 143, 193, 143, 143, 143, 168, 143, 143, 170,
    235, 156, 156, 156, 184, 156, 156, 156, 211, 156, 156, 156, 184, 156, 156, 170,
    255, 170, 170, 170, 200, 170, 255, 255, 230, 255, 40, 40, 40, 40, 40, 40,
];

static ACC_BED: [u8; 128] = [
    255, 100, 100, 100, 160, 100, 100, 100, 220, 100, 100, 100, 160, 100, 100, 100,
    235, 92, 92, 92, 147, 92, 92, 92, 202, 92, 92, 92, 147, 92, 92, 92,
    245, 96, 96, 96, 153, 96, 96, 96, 211, 96, 96, 96, 153, 96, 96, 96,
    250, 98, 98, 98, 156, 98, 98, 98, 215, 98, 98, 98, 156, 98, 98, 98,
    170, 66, 66, 66, 106, 66, 66, 66, 146, 66, 66, 66, 106, 66, 66, 66,
    225, 88, 88, 88, 141, 88, 88, 88, 194, 88, 88, 88, 141, 88, 88, 88,
    240, 94, 94, 94, 150, 94, 94, 94, 207, 94, 94, 94, 150, 94, 94, 94,
    255, 100, 100, 100, 160, 100, 255, 255, 220, 255, 40, 40, 40, 40, 40, 40,
];

static ACC_BASS: [u8; 128] = [
    255, 90, 90, 90, 200, 90, 90, 90, 230, 90, 90, 90, 200, 90, 90, 90,
    235, 82, 110, 156, 82, 82, 156, 82, 211, 82, 82, 82, 184, 82, 156, 156,
    245, 86, 86, 86, 192, 86, 86, 86, 220, 86, 115, 163, 192, 86, 86, 86,
    250, 88, 88, 88, 196, 88, 88, 88, 225, 88, 88, 88, 196, 166, 166, 166,
    170, 60, 80, 60, 133, 60, 80, 60, 153, 60, 60, 113, 133, 60, 60, 60,
    225, 79, 79, 79, 176, 79, 79, 79, 202, 79, 79, 79, 176, 79, 150, 150,
    245, 86, 86, 163, 192, 86, 86, 86, 220, 86, 86, 86, 192, 163, 163, 163,
    255, 90, 90, 90, 200, 90, 255, 255, 230, 255, 40, 40, 40, 40, 40, 40,
];

static ACC_DRUM: [u8; 128] = [
    255, 60, 90, 60, 220, 60, 90, 60, 255, 60, 90, 60, 220, 60, 90, 60,
    235, 55, 82, 55, 202, 55, 82, 119, 235, 55, 82, 55, 202, 55, 82, 55,
    245, 57, 86, 57, 211, 57, 86, 57, 245, 57, 86, 124, 211, 57, 86, 57,
    250, 58, 88, 58, 215, 58, 88, 58, 250, 58, 88, 58, 215, 58, 147, 127,
    170, 40, 60, 40, 146, 40, 60, 40, 170, 40, 60, 40, 146, 86, 60, 40,
    225, 52, 79, 52, 194, 52, 79, 52, 225, 52, 79, 52, 194, 52, 132, 52,
    245, 57, 86, 57, 211, 57, 86, 57, 245, 57, 163, 57, 211, 57, 144, 144,
    255, 60, 90, 170, 220, 150, 255, 255, 255, 255, 40, 40, 40, 40, 40, 40,
];

static ACC_SIREN: [u8; 128] = [
    200, 90, 90, 90, 90, 90, 90, 90, 200, 90, 90, 90, 90, 90, 90, 90,
    184, 82, 82, 82, 82, 82, 82, 82, 184, 82, 82, 82, 82, 82, 82, 82,
    192, 86, 86, 86, 86, 86, 86, 86, 192, 86, 86, 86, 86, 192, 86, 86,
    196, 88, 88, 88, 88, 88, 88, 88, 196, 88, 88, 88, 88, 88, 88, 88,
    133, 60, 60, 60, 60, 133, 60, 60, 133, 60, 60, 60, 60, 60, 60, 60,
    176, 79, 79, 79, 79, 79, 79, 79, 176, 79, 79, 79, 79, 79, 79, 79,
    192, 86, 86, 86, 86, 86, 86, 86, 192, 86, 86, 86, 86, 86, 86, 86,
    200, 90, 90, 90, 90, 90, 255, 255, 200, 255, 40, 40, 40, 40, 40, 40,
];

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Fear,
    bpm: 160,
    rows_per_beat: 4,
    beats_per_bar: 4,
    root: 57,
    layers: &[
        Layer { voice: 1, from: 0, ins: BED, rows: &BED_ROWS, echo: None, accents: &ACC_BED, alt: &BED_ALT },
        Layer { voice: 2, from: 0, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &ACC_BASS, alt: &BASS_ALT },
        Layer { voice: 0, from: 1, ins: LEAD, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 2, volume: 100, detune: 0 }), accents: &ACC_LEAD, alt: &LEAD_ALT },
        Layer { voice: 3, from: 2, ins: DRUMS, rows: &DRUM_ROWS, echo: None, accents: &ACC_DRUM, alt: &DRUM_ALT },
        Layer { voice: 5, from: 3, ins: COUNTER, rows: &SIREN_ROWS, echo: None, accents: &ACC_SIREN, alt: &[] },
    ],
    // An impact: a low boom that falls from the high tritone onto the root.
    stinger: Layer {
        voice: 0,
        from: 0,
        ins: BOOM,
        rows: &[Slide(18, -12), H, H, H, H, H, H, H, N(-12), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, O, H],
        echo: None,
        accents: &[],
        alt: &[],
    },
    swing: 1,
    dynamics: &[190, 205, 225, 245, 175, 225, 245, 255],
    human: 60,
};
