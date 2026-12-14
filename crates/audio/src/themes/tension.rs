//! T4 · Tension. E Phrygian: the DAY cell bent (0 1 3 7 8 7) as an ostinato of six eighths against a bar of eight,
//! so the figure slips across the bar line. A reed drone on the open fifth runs under it all and steps to the flat
//! second for bars 4 and 5, a sixteenth ahead of the bar line, then comes home with a wider chord. The ship creaks:
//! the tension builds by density and by accents, never by a groove. The bass starts with one note and ends with a
//! run down to the root; the ticks on the drums grow from one heartbeat to a roll. The lead is pushed late, cut with
//! graces, and picks up into the loop on an odd row. Layers: drone and figure with its echo, then the creaking
//! bass, then the ticks, then the glass bell a half beat behind, which answers the lead in its rests.

use crate::score::Cell::{Acc, Arp, Ghost, Grace, Hold as H, Late, N, Off as O, Roll, Slide, Thump, Vib};
use crate::score::{Cell, Echo, Layer, Theme, ThemeId};
use crate::synth::{table, Instrument, Wave};

const LEAD: Instrument = Instrument { wave: Wave::Square, duty: 0, attack: 60, decay: 1500, sustain: 130, release: 500, volume: 182, sweep: 2 };
const DRONE: Instrument = Instrument { wave: Wave::Table(table::REED), duty: 0, attack: 900, decay: 4000, sustain: 200, release: 800, volume: 143, sweep: 0 };
const BASS: Instrument = Instrument { wave: Wave::Triangle, duty: 0, attack: 40, decay: 1800, sustain: 200, release: 400, volume: 255, sweep: 0 };
const DRUMS: Instrument = Instrument { wave: Wave::Noise, duty: 0, attack: 10, decay: 500, sustain: 0, release: 250, volume: 117, sweep: 0 };
const HIT: Instrument = Instrument { wave: Wave::Table(table::STRING), duty: 0, attack: 80, decay: 5000, sustain: 40, release: 3000, volume: 247, sweep: 0 };
const GLASS: Instrument = Instrument { wave: Wave::Bell, duty: 0, attack: 0, decay: 3000, sustain: 30, release: 1500, volume: 169, sweep: 0 };

static LEAD_ROWS: [Cell; 96] = [
    N(12), H, N(13), H, N(15), H, N(19), H, N(20), H, Vib(19), H, Slide(11,12), H, N(13), H,
    N(15), H, N(19), H, Grace(22,20), H, Vib(19), H, N(12), H, Late(13,2), H, N(15), H, N(19), H,
    N(20), H, Vib(19), H, Slide(11,12), H, N(13), H, N(15), H, N(19), H, N(20), H, Vib(19), Ghost(11),
    N(12), H, N(13), H, N(15), H, N(19), H, Grace(22,20), H, Vib(19), H, Slide(11,12), H, Late(13,2), H,
    N(15), H, N(19), H, N(20), H, Vib(19), H, N(12), H, N(13), H, N(15), H, N(19), H,
    N(20), H, Vib(19), H, Slide(11,12), H, N(13), H, N(15), H, N(19), H, Grace(22,20), H, Vib(19), Ghost(11),
];

static LEAD_ALT: [Cell; 96] = [
    N(12), H, N(13), H, N(15), H, N(19), H, Grace(22,20), H, Vib(19), H, Slide(11,12), H, Late(13,2), H,
    N(15), H, N(19), H, N(20), H, Vib(19), H, N(12), H, N(13), H, N(15), H, Grace(20,19), H,
    N(20), H, Vib(19), H, Slide(11,12), H, N(13), H, N(15), H, N(19), H, Grace(22,20), H, Vib(19), Ghost(11),
    N(12), H, Late(13,2), H, N(15), H, N(18), H, N(20), H, Vib(18), H, Slide(11,12), H, N(13), H,
    N(15), H, Grace(20,18), H, N(20), H, Vib(18), H, N(12), H, Late(13,2), H, N(15), H, N(18), H,
    Grace(22,20), H, Vib(18), H, Slide(11,12), H, N(13), H, N(15), H, N(18), H, N(20), H, Vib(18), Ghost(11),
];

static DRONE_ROWS: [Cell; 96] = [
    Arp(-12,7,12), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, Arp(-11,7,12),
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, Arp(-12,7,19),
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, O,
];

static DRONE_ALT: [Cell; 96] = [
    Arp(-12,7,12), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, Arp(-11,7,12),
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, Arp(-11,7,19),
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, Arp(-12,7,19),
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, O,
];

static BASS_ROWS: [Cell; 96] = [
    Acc(-12), H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    Acc(-12), H, H, H, H, H, H, H, H, H, Ghost(-11), H, H, H, H, H,
    Acc(-12), H, H, H, H, H, O, H, Ghost(-11), H, H, H, O, H, H, N(-11),
    Acc(-11), H, H, H, Ghost(-12), H, O, H, Ghost(-11), H, H, H, N(-7), H, O, H,
    Acc(-11), H, H, H, Ghost(-12), H, Acc(-11), H, H, H, Ghost(-12), H, N(-7), H, H, N(-12),
    Acc(-12), H, H, Ghost(-11), N(-12), H, Acc(-12), H, H, Ghost(-11), N(-7), H, N(-4), N(-5), N(-7), N(-11),
];

static BASS_ALT: [Cell; 96] = [
    Acc(-12), H, H, H, H, H, H, H, H, H, H, H, Ghost(-11), H, H, H,
    Acc(-12), H, H, H, H, H, H, Ghost(-11), H, H, N(-12), H, H, H, H, H,
    Acc(-12), H, H, H, Ghost(-11), H, O, H, N(-12), H, H, H, O, H, H, N(-11),
    Acc(-11), H, H, Ghost(-12), H, H, N(-7), H, Ghost(-11), H, N(-7), H, N(-5), H, O, H,
    Acc(-11), H, H, H, Ghost(-12), H, Acc(-11), H, N(-7), H, Ghost(-12), H, N(-5), N(-7), H, N(-12),
    Acc(-12), H, H, Ghost(-11), N(-12), H, Acc(-12), H, N(-11), N(-9), N(-7), N(-5), N(-4), N(-5), N(-7), N(-11),
];

static DRUM_ROWS: [Cell; 96] = [
    Thump(-4), H, H, H, H, H, H, H, H, H, H, H, H, Ghost(60), H, H,
    Thump(-4), H, H, H, Ghost(60), H, H, Ghost(60), H, H, H, Ghost(60), H, H, H, H,
    Thump(-4), H, H, Ghost(60), H, H, Ghost(60), H, H, Thump(-8), H, H, Ghost(60), H, H, Ghost(60),
    Thump(-4), H, Ghost(60), H, Ghost(60), H, Ghost(60), Ghost(60), Thump(-8), H, Ghost(60), H, Ghost(60), H, Ghost(60), Roll(60,3),
    Thump(-4), H, Ghost(60), Ghost(60), Acc(50), H, Ghost(60), Ghost(60), Thump(-8), H, Ghost(60), H, Roll(60,2), H, Roll(60,2), H,
    Thump(-4), H, Ghost(60), Ghost(60), Roll(60,2), H, Roll(60,2), Roll(60,2), Acc(52), Roll(60,2), Acc(54), Roll(60,2), Acc(56), Roll(60,2), Acc(58), Acc(58),
];

static DRUM_ALT: [Cell; 96] = [
    Thump(-4), H, H, H, H, H, H, H, Ghost(60), H, H, H, H, H, Ghost(60), H,
    Thump(-4), H, H, Thump(-8), H, H, H, Ghost(60), H, H, H, Ghost(60), H, Ghost(60), H, H,
    Thump(-4), H, H, H, Ghost(60), H, Ghost(60), H, H, Thump(-8), Ghost(60), H, Roll(66,3), H, H, H,
    Thump(-4), H, Ghost(60), H, Ghost(60), Ghost(60), Ghost(60), H, Thump(-8), H, Ghost(60), Ghost(60), Ghost(60), Ghost(60), Roll(60,2), Roll(60,2),
    Thump(-4), H, Ghost(60), H, Acc(50), Ghost(60), H, Ghost(60), Thump(-8), Ghost(60), Roll(60,2), H, Roll(60,2), Roll(60,2), Acc(56), Acc(56),
    Thump(-4), H, Roll(60,2), Roll(60,2), Roll(60,2), Roll(60,2), Roll(60,2), Roll(60,2), Acc(52), Acc(52), Acc(54), Acc(54), Acc(56), Acc(56), Acc(58), Acc(58),
];

static GLASS_ROWS: [Cell; 96] = [
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, H, H,
    H, H, H, H, H, H, H, H, H, H, H, H, H, H, Acc(25), H,
    H, H, H, H, H, H, Acc(24), H, H, H, H, H, H, H, H, H,
    Ghost(20), H, H, H, H, H, H, H, H, H, H, H, H, H, Acc(25), H,
    Ghost(20), H, H, H, H, H, Ghost(20), H, H, H, H, H, H, H, Acc(25), H,
    Acc(24), H, H, H, Ghost(20), H, H, H, Ghost(20), H, H, H, Acc(25), H, H, H,
];

static ACC_LEAD: [u8; 96] = [
    127, 45, 76, 46, 93, 47, 79, 48, 108, 49, 82, 50, 143, 51, 86, 52,
    105, 53, 89, 54, 121, 54, 92, 55, 159, 56, 95, 57, 116, 58, 98, 59,
    133, 60, 101, 61, 175, 62, 105, 63, 127, 64, 108, 65, 146, 66, 111, 67,
    191, 68, 114, 69, 139, 70, 117, 71, 158, 72, 120, 72, 208, 73, 123, 74,
    150, 75, 127, 76, 171, 77, 130, 78, 224, 79, 133, 80, 162, 81, 136, 82,
    184, 83, 139, 84, 240, 85, 142, 86, 173, 87, 146, 88, 196, 89, 149, 90,
];

static ACC_BASS: [u8; 96] = [
    150, 52, 52, 52, 70, 52, 52, 52, 52, 52, 88, 52, 52, 52, 52, 52,
    170, 60, 60, 60, 80, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60,
    195, 68, 68, 68, 91, 68, 68, 68, 68, 68, 114, 68, 68, 68, 68, 130,
    215, 75, 75, 75, 75, 75, 75, 75, 75, 75, 126, 75, 75, 75, 75, 75,
    238, 84, 84, 84, 84, 84, 186, 84, 84, 84, 84, 84, 84, 84, 84, 158,
    255, 90, 90, 90, 120, 90, 200, 90, 90, 90, 170, 90, 90, 170, 170, 170,
];

static ACC_DRUM: [u8; 96] = [
    150, 35, 52, 35, 70, 35, 52, 35, 117, 35, 52, 35, 70, 35, 52, 35,
    170, 40, 60, 40, 60, 40, 60, 40, 133, 40, 60, 40, 80, 40, 60, 40,
    195, 45, 68, 45, 91, 45, 68, 45, 152, 99, 68, 45, 68, 45, 68, 45,
    215, 50, 75, 50, 75, 50, 75, 50, 168, 50, 75, 50, 75, 50, 75, 126,
    238, 56, 84, 56, 186, 56, 84, 56, 186, 56, 84, 56, 140, 56, 140, 56,
    255, 60, 90, 60, 150, 60, 150, 150, 200, 150, 200, 150, 200, 150, 200, 200,
];

/// The theme.
pub static THEME: Theme = Theme {
    id: ThemeId::Tension,
    bpm: 100,
    rows_per_beat: 4,
    beats_per_bar: 4,
    root: 52,
    layers: &[
        Layer { voice: 1, from: 0, ins: DRONE, rows: &DRONE_ROWS, echo: None, accents: &[], alt: &DRONE_ALT },
        Layer { voice: 0, from: 0, ins: LEAD, rows: &LEAD_ROWS, echo: Some(Echo { voice: 4, rows: 2, volume: 100, detune: 0 }), accents: &ACC_LEAD, alt: &LEAD_ALT },
        Layer { voice: 2, from: 1, ins: BASS, rows: &BASS_ROWS, echo: None, accents: &ACC_BASS, alt: &BASS_ALT },
        Layer { voice: 3, from: 2, ins: DRUMS, rows: &DRUM_ROWS, echo: None, accents: &ACC_DRUM, alt: &DRUM_ALT },
        Layer { voice: 5, from: 3, ins: GLASS, rows: &GLASS_ROWS, echo: None, accents: &[], alt: &[] },
    ],
    // Two low string hits: the flat second, then the root.
    stinger: Layer { voice: 0, from: 0, ins: HIT, rows: &[N(13), H, H, H, H, H, N(12), H, H, H, H, H, H, H, H, H], echo: None, accents: &[], alt: &[] },
    swing: 0,
    dynamics: &[110, 130, 160, 190, 225, 255],
    human: 60,
};
