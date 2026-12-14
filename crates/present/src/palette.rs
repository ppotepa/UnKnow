//! Fixed palette indexes and the palettes that colour them.

use platform::{Frame, Rgb};

/// Background outside the world.
pub const VOID: u8 = 0;
/// Dark text and lines.
pub const INK: u8 = 1;
/// Light text and panels.
pub const PAPER: u8 = 2;
/// Mid-tone for shadows and disabled things.
pub const SHADE: u8 = 3;
/// Highlight colour.
pub const ACCENT: u8 = 4;
/// Grass.
pub const GRASS: u8 = 5;
/// Grass, second tone.
pub const GRASS_ALT: u8 = 6;
/// Bare earth.
pub const DIRT: u8 = 7;
/// Worn path.
pub const PATH: u8 = 8;
/// Water.
pub const WATER: u8 = 9;
/// Water, second tone.
pub const WATER_ALT: u8 = 10;
/// Stone.
pub const ROCK: u8 = 11;
/// Foliage.
pub const LEAF: u8 = 12;
/// Foliage, second tone.
pub const LEAF_ALT: u8 = 13;
/// Tree trunk.
pub const TRUNK: u8 = 14;
/// Building wall.
pub const WALL: u8 = 15;
/// Building wall, second tone.
pub const WALL_ALT: u8 = 16;
/// Roof.
pub const ROOF: u8 = 17;
/// Roof, second tone.
pub const ROOF_ALT: u8 = 18;
/// Door.
pub const DOOR: u8 = 19;
/// Window glass.
pub const WINDOW: u8 = 20;
/// Crops.
pub const CROP: u8 = 21;
/// Fence.
pub const FENCE: u8 = 22;
/// Roof, lit edge.
pub const ROOF_LIGHT: u8 = 23;
/// Stone, shadow side.
pub const ROCK_DARK: u8 = 24;
/// Stone, lit side.
pub const ROCK_LIGHT: u8 = 25;
/// Ploughed field, a light earth that the furrows show dark on.
pub const FIELD: u8 = 26;
/// First of 4 skin tones.
pub const SKIN: u8 = 32;
/// First of 8 hair colours.
pub const HAIR: u8 = 40;
/// First of 8 cloth colours.
pub const CLOTH: u8 = 48;
/// First of 8 darker cloth colours, same hues as `CLOTH`.
pub const CLOTH_DARK: u8 = 56;

/// A named set of 64 colours.
pub struct Palette {
    /// Short name of the palette.
    pub name: &'static str,
    /// Colours for indexes 0 to 63.
    pub colors: [Rgb; 64],
}

const fn rgb(c: (u8, u8, u8)) -> Rgb {
    Rgb { r: c.0, g: c.1, b: c.2 }
}

/// Cools and mutes a colour for the dusk palette.
const fn dim(c: (u8, u8, u8)) -> (u8, u8, u8) {
    ((c.0 as u32 * 5 / 8 + 12) as u8, (c.1 as u32 * 5 / 8 + 14) as u8, (c.2 as u32 * 5 / 8 + 28) as u8)
}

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

const FIXED_DAY: [(u8, u8, u8); 27] = [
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
    (96, 160, 236),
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
    (214, 170, 100),
];

const FIXED_DUSK: [(u8, u8, u8); 27] = [
    (8, 8, 16),
    (20, 18, 32),
    (200, 196, 200),
    (96, 92, 112),
    (184, 96, 96),
    (80, 120, 90),
    (70, 104, 80),
    (96, 80, 80),
    (200, 184, 176),
    (44, 74, 140),
    (84, 120, 184),
    (96, 96, 112),
    (24, 52, 50),
    (44, 76, 72),
    (68, 52, 56),
    (152, 140, 148),
    (128, 116, 128),
    (120, 60, 80),
    (96, 48, 68),
    (72, 52, 56),
    (216, 180, 120),
    (160, 140, 80),
    (112, 92, 88),
    (160, 84, 96),
    (60, 60, 80),
    (130, 130, 150),
    (164, 134, 104),
];

const fn build(fixed: &[(u8, u8, u8); 27], dusk: bool) -> [Rgb; 64] {
    let mut out = [Rgb { r: 0, g: 0, b: 0 }; 64];
    let mut i = 0;
    while i < 27 {
        out[i] = rgb(fixed[i]);
        i += 1;
    }
    i = 0;
    while i < 4 {
        out[SKIN as usize + i] = rgb(if dusk { dim(SKIN_DAY[i]) } else { SKIN_DAY[i] });
        i += 1;
    }
    i = 0;
    while i < 8 {
        let h = if dusk { dim(HAIR_DAY[i]) } else { HAIR_DAY[i] };
        let c = if dusk { dim(CLOTH_DAY[i]) } else { CLOTH_DAY[i] };
        out[HAIR as usize + i] = rgb(h);
        out[CLOTH as usize + i] = rgb(c);
        out[CLOTH_DARK as usize + i] =
            rgb((c.0 / 8 * 5, c.1 / 8 * 5, c.2 / 8 * 5));
        i += 1;
    }
    out
}

/// Six-shade monochrome version of `src`, chosen by brightness: enough steps to keep
/// tree, water, grass, field and path apart without colour.
const fn mono(src: &[Rgb; 64]) -> [Rgb; 64] {
    const SHADES: [(u8, u8, u8); 6] = [(16, 24, 16), (60, 76, 56), (104, 120, 92), (150, 166, 130), (196, 210, 176), (236, 244, 220)];
    let mut out = [Rgb { r: 0, g: 0, b: 0 }; 64];
    let mut i = 0;
    while i < 64 {
        let c = src[i];
        let luma = (c.r as u32 * 30 + c.g as u32 * 59 + c.b as u32 * 11) / 100;
        out[i] = rgb(SHADES[if luma / 43 > 5 { 5 } else { (luma / 43) as usize }]);
        i += 1;
    }
    out
}

const DAYLIGHT: [Rgb; 64] = build(&FIXED_DAY, false);

/// The palettes: daylight first, then dusk, then six-shade monochrome.
pub const PALETTES: &[Palette] = &[
    Palette { name: "daylight", colors: DAYLIGHT },
    Palette { name: "dusk", colors: build(&FIXED_DUSK, true) },
    Palette { name: "mono", colors: mono(&DAYLIGHT) },
];

/// Copies the 64 colours into the frame's palette and sets the rest to black.
pub fn apply(palette: &Palette, frame: &mut Frame) {
    for (i, slot) in frame.palette.iter_mut().enumerate() {
        *slot = if i < 64 { palette.colors[i] } else { Rgb::default() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luma(c: Rgb) -> i32 {
        (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
    }

    #[test]
    fn at_least_three_palettes_with_readable_ink() {
        assert!(PALETTES.len() >= 3);
        for p in PALETTES {
            let d = luma(p.colors[PAPER as usize]) - luma(p.colors[INK as usize]);
            assert!(d >= 120, "{}: contrast {d}", p.name);
        }
    }

    /// The five kinds of ground that must never be mistaken for one another.
    const GROUND: [(&str, u8); 5] = [("tree", LEAF), ("water", WATER), ("grass", GRASS), ("field", FIELD), ("path", PATH)];

    #[test]
    fn every_palette_keeps_ground_apart_by_brightness() {
        for p in PALETTES {
            for (i, (na, a)) in GROUND.iter().enumerate() {
                for (nb, b) in &GROUND[i + 1..] {
                    let d = (luma(p.colors[*a as usize]) - luma(p.colors[*b as usize])).abs();
                    assert!(d >= 24, "{}: {na} and {nb} differ by only {d}", p.name);
                }
            }
            let d = (luma(p.colors[WATER as usize]) - luma(p.colors[WATER_ALT as usize])).abs();
            assert!(d >= 16, "{}: water ripples differ by only {d}", p.name);
        }
    }

    #[test]
    fn mono_has_six_shades() {
        let mut seen: Vec<Rgb> = Vec::new();
        for c in PALETTES[2].colors {
            if !seen.contains(&c) {
                seen.push(c);
            }
        }
        assert!(seen.len() <= 6);
    }

    #[test]
    fn apply_sets_64_entries_and_blacks_the_rest() {
        let mut f = Frame::new();
        for s in f.palette.iter_mut() {
            *s = Rgb { r: 9, g: 9, b: 9 };
        }
        apply(&PALETTES[0], &mut f);
        for i in 0..64 {
            assert_eq!(f.palette[i], PALETTES[0].colors[i]);
        }
        for i in 64..256 {
            assert_eq!(f.palette[i], Rgb::default());
        }
    }
}
