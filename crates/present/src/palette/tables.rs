//! The colour tables of the palettes: the fixed colours, the people's colours dimmed for dusk and
//! night, the new ramps (indexes 64 to 127) and the monochrome palette. Integers only.

use super::*;

const SKIN_DAY: [(u8, u8, u8); 4] = [(255, 224, 196), (236, 188, 148), (196, 138, 98), (130, 86, 58)];
const HAIR_DAY: [(u8, u8, u8); 8] = [
    (24, 20, 20),
    (64, 40, 28),
    (120, 72, 36),
    (184, 128, 56),
    (220, 196, 112),
    (168, 60, 36),
    (150, 150, 156),
    (236, 236, 236),
];
const CLOTH_DAY: [(u8, u8, u8); 8] = [
    (200, 56, 56),
    (224, 132, 48),
    (230, 200, 64),
    (72, 160, 72),
    (48, 160, 160),
    (60, 100, 200),
    (132, 76, 180),
    (230, 130, 170),
];

const FIXED_DAY: [(u8, u8, u8); 28] = [
    (0, 0, 0),
    (24, 20, 28),
    (240, 232, 208),
    (120, 112, 104),
    (214, 64, 48),
    (104, 160, 72),
    (88, 140, 60),
    (136, 100, 64),
    (236, 222, 176),
    (48, 96, 176),
    (150, 200, 250),
    (128, 128, 136),
    (28, 70, 34),
    (56, 128, 56),
    (96, 64, 40),
    (216, 200, 168),
    (184, 168, 136),
    (176, 64, 56),
    (144, 48, 48),
    (104, 68, 40),
    (152, 208, 232),
    (216, 184, 56),
    (160, 120, 72),
    (208, 96, 80),
    (84, 84, 96),
    (184, 184, 192),
    (218, 174, 104),
    (152, 208, 232),
];

const FIXED_DUSK: [(u8, u8, u8); 28] = [
    (0, 0, 0),
    (24, 20, 28),
    (240, 232, 208),
    (120, 112, 104),
    (214, 64, 48),
    (80, 120, 90),
    (70, 104, 80),
    (80, 66, 66),
    (200, 184, 176),
    (44, 74, 140),
    (120, 160, 220),
    (96, 96, 112),
    (24, 52, 50),
    (44, 76, 72),
    (68, 52, 56),
    (152, 140, 148),
    (128, 116, 128),
    (120, 60, 80),
    (96, 48, 68),
    (72, 52, 56),
    (70, 84, 128),
    (160, 140, 80),
    (112, 92, 88),
    (160, 84, 96),
    (60, 60, 80),
    (130, 130, 150),
    (170, 140, 108),
    (250, 196, 104),
];

/// Night: cool and dark, the five kinds of ground still apart by brightness. Indexes 6, 7, 11,
/// 13 to 25 are a quarter darker than the first version; 5, 8, 9, 10, 12 and 26 (the ground the
/// contrast tests measure) are kept, see the report of lane H1. `WINDOW_LIT` keeps its warm glow.
const FIXED_NIGHT: [(u8, u8, u8); 28] = [
    (0, 0, 0),
    (24, 20, 28),
    (240, 232, 208),
    (120, 112, 104),
    (214, 64, 48),
    (70, 106, 112),
    (45, 72, 78),
    (52, 46, 58),
    (166, 166, 190),
    (36, 66, 140),
    (110, 150, 220),
    (72, 75, 90),
    (20, 44, 56),
    (25, 49, 55),
    (42, 33, 45),
    (97, 94, 112),
    (81, 78, 96),
    (75, 42, 63),
    (60, 33, 52),
    (46, 34, 42),
    (30, 39, 72),
    (90, 93, 63),
    (82, 67, 75),
    (99, 57, 75),
    (42, 42, 60),
    (94, 96, 112),
    (140, 130, 130),
    (255, 214, 110),
];

/// The new ramps, indexes 64 to 127 by day (`WOOD` first). Index 107 and 115 are spare and
/// 120 to 127 are spare: all black, and black stays black in every form.
const RAMP_DAY: [(u8, u8, u8); 64] = [
    // 64 to 67: wood, dark, mid, light, bark
    (60, 40, 26),
    (104, 72, 44),
    (150, 110, 70),
    (82, 66, 52),
    // 68 to 71: plaster, dark to light
    (150, 136, 112),
    (192, 178, 150),
    (220, 208, 182),
    (238, 230, 208),
    // 72 to 75: thatch, dark ochre to straw
    (110, 76, 34),
    (150, 108, 50),
    (196, 156, 80),
    (226, 190, 112),
    // 76 to 79: slate, dark to light
    (60, 68, 80),
    (96, 106, 120),
    (140, 150, 162),
    (184, 192, 200),
    // 80, 81: birch leaves, dark and light
    (136, 164, 72),
    (206, 220, 120),
    // 82, 83: autumn leaves, yellow and rust
    (214, 170, 52),
    (168, 84, 40),
    // 84 to 87: pine needles, dark to light
    (20, 44, 46),
    (28, 64, 62),
    (40, 88, 82),
    (60, 116, 104),
    // 88 to 91: skin tones not in SKIN: very pale, olive, deep brown, dark umber
    (252, 240, 228),
    (196, 170, 112),
    (98, 62, 40),
    (66, 42, 30),
    // 92 to 99: trim, saturated garment colours
    (28, 38, 96),
    (120, 28, 48),
    (34, 100, 52),
    (168, 112, 36),
    (20, 96, 104),
    (84, 40, 120),
    (160, 30, 60),
    (110, 120, 36),
    // 100 to 103: hair of age: grey, red, blond, blue-black
    (168, 168, 172),
    (150, 60, 30),
    (214, 186, 110),
    (30, 32, 48),
    // 104 to 107: deep water, foam, glint, spare
    (30, 58, 110),
    (226, 240, 248),
    (255, 244, 214),
    (0, 0, 0),
    // 108 to 111: snow, dark to pale blue-white
    (176, 196, 214),
    (206, 220, 232),
    (228, 238, 246),
    (246, 250, 255),
    // 112 to 115: fog, rain, cloud, spare
    (196, 200, 206),
    (92, 108, 132),
    (150, 156, 166),
    (0, 0, 0),
    // 116 to 119: fire, ember, flame, spark, smoke
    (150, 40, 20),
    (240, 150, 40),
    (255, 230, 140),
    (90, 88, 92),
    // 120 to 127: spare
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
    (0, 0, 0),
];

/// Cools and mutes a colour: by 5/8 at dusk, by 4/8 and bluer at night.
const fn dim(c: (u8, u8, u8), night: bool) -> (u8, u8, u8) {
    if night {
        return ((c.0 as u32 / 2 + 10) as u8, (c.1 as u32 / 2 + 14) as u8, (c.2 as u32 / 2 + 34) as u8);
    }
    ((c.0 as u32 * 5 / 8 + 12) as u8, (c.1 as u32 * 5 / 8 + 14) as u8, (c.2 as u32 * 5 / 8 + 28) as u8)
}

/// Three quarters of each channel: the quarter darker of the night ramps.
const fn gloom(c: (u8, u8, u8)) -> (u8, u8, u8) {
    ((c.0 as u32 * 3 / 4) as u8, (c.1 as u32 * 3 / 4) as u8, (c.2 as u32 * 3 / 4) as u8)
}

/// Halfway between two colours.
const fn half(a: (u8, u8, u8), b: (u8, u8, u8)) -> (u8, u8, u8) {
    (((a.0 as u32 + b.0 as u32) / 2) as u8, ((a.1 as u32 + b.1 as u32) / 2) as u8, ((a.2 as u32 + b.2 as u32) / 2) as u8)
}

const fn is_black(c: (u8, u8, u8)) -> bool {
    c.0 == 0 && c.1 == 0 && c.2 == 0
}

/// The night form of new ramp colour `i`: the dim rule for people, and the dim rule then a quarter
/// darker for the ground-like ramps. Emissive colours and spares keep their value.
const fn night_of(i: usize, c: (u8, u8, u8)) -> (u8, u8, u8) {
    if is_black(c) || emissive(i as u8) {
        return c;
    }
    let d = dim(c, true);
    if i >= SKIN2 as usize && i < WATER_DEEP as usize {
        d
    } else {
        gloom(d)
    }
}

/// The dusk form of new ramp colour `i`: halfway from its day value to its night form.
const fn dusk_of(i: usize, c: (u8, u8, u8)) -> (u8, u8, u8) {
    if is_black(c) || emissive(i as u8) {
        return c;
    }
    half(c, night_of(i, c))
}

/// The colours of people for a table of fixed ones; `level` is 0 by day, 1 at dusk, 2 at night.
const fn build(fixed: &[(u8, u8, u8); 28], level: u8) -> [Rgb; 128] {
    let mut out = [Rgb { r: 0, g: 0, b: 0 }; 128];
    let mut i = 0;
    while i < 28 {
        out[i] = rgb(fixed[i]);
        i += 1;
    }
    i = 0;
    while i < 4 {
        out[SKIN as usize + i] = rgb(if level > 0 { dim(SKIN_DAY[i], level > 1) } else { SKIN_DAY[i] });
        i += 1;
    }
    let pairs = [(SHADE_GRASS, GRASS), (SHADE_DIRT, DIRT), (SHADE_PATH, PATH), (SHADE_FIELD, FIELD)];
    i = 0;
    while i < 4 {
        let g = out[pairs[i].1 as usize];
        out[pairs[i].0 as usize] = Rgb { r: g.r / 8 * 5, g: g.g / 8 * 5, b: g.b / 8 * 5 };
        i += 1;
    }
    i = 0;
    while i < 8 {
        let h = if level > 0 { dim(HAIR_DAY[i], level > 1) } else { HAIR_DAY[i] };
        let c = if level > 0 { dim(CLOTH_DAY[i], level > 1) } else { CLOTH_DAY[i] };
        out[HAIR as usize + i] = rgb(h);
        out[CLOTH as usize + i] = rgb(c);
        out[CLOTH_DARK as usize + i] = rgb((c.0 / 8 * 5, c.1 / 8 * 5, c.2 / 8 * 5));
        i += 1;
    }
    i = 0;
    while i < 64 {
        let index = 64 + i;
        let c = RAMP_DAY[i];
        let v = match level {
            0 => c,
            1 => dusk_of(index, c),
            _ => night_of(index, c),
        };
        out[index] = rgb(v);
        i += 1;
    }
    out
}

/// Six-shade monochrome version of `src`, chosen by brightness: enough steps to keep
/// tree, water, grass, field and path apart without colour.
pub(super) const fn mono(src: &[Rgb; 128]) -> [Rgb; 128] {
    const SHADES: [(u8, u8, u8); 6] = [(16, 24, 16), (60, 76, 56), (104, 120, 92), (150, 166, 130), (196, 210, 176), (250, 252, 242)];
    let mut out = [Rgb { r: 0, g: 0, b: 0 }; 128];
    let mut i = 0;
    while i < 128 {
        let c = src[i];
        let luma = (c.r as u32 * 30 + c.g as u32 * 59 + c.b as u32 * 11) / 100;
        out[i] = rgb(SHADES[if luma / 43 > 5 { 5 } else { (luma / 43) as usize }]);
        i += 1;
    }
    out
}

pub(super) const DAYLIGHT: [Rgb; 128] = build(&FIXED_DAY, 0);
pub(super) const DUSK: [Rgb; 128] = build(&FIXED_DUSK, 1);
pub(super) const NIGHT: [Rgb; 128] = build(&FIXED_NIGHT, 2);
