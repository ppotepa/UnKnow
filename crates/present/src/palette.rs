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
/// Window glass with a light behind it: the same as `WINDOW` by day, warm at dusk and night.
pub const WINDOW_LIT: u8 = 27;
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

/// Cools and mutes a colour: by 5/8 at dusk, by 4/8 and bluer at night.
const fn dim(c: (u8, u8, u8), night: bool) -> (u8, u8, u8) {
    if night {
        return ((c.0 as u32 / 2 + 10) as u8, (c.1 as u32 / 2 + 14) as u8, (c.2 as u32 / 2 + 34) as u8);
    }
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
    (70, 84, 128),
    (160, 140, 80),
    (112, 92, 88),
    (160, 84, 96),
    (60, 60, 80),
    (130, 130, 150),
    (164, 134, 104),
    (250, 196, 104),
];

/// Night: cool and dark, the five kinds of ground still apart by brightness.
const FIXED_NIGHT: [(u8, u8, u8); 28] = [
    (0, 0, 0),
    (24, 20, 28),
    (240, 232, 208),
    (120, 112, 104),
    (214, 64, 48),
    (70, 106, 112),
    (60, 96, 104),
    (84, 76, 92),
    (160, 160, 184),
    (38, 70, 148),
    (74, 110, 200),
    (96, 100, 120),
    (20, 44, 56),
    (34, 66, 74),
    (56, 44, 60),
    (130, 126, 150),
    (108, 104, 128),
    (100, 56, 84),
    (80, 44, 70),
    (62, 46, 56),
    (40, 52, 96),
    (120, 124, 84),
    (110, 90, 100),
    (132, 76, 100),
    (56, 56, 80),
    (126, 128, 150),
    (140, 130, 130),
    (255, 214, 110),
];

/// The colours of people for a table of fixed ones; `level` is 0 by day, 1 at dusk, 2 at night.
const fn build(fixed: &[(u8, u8, u8); 28], level: u8) -> [Rgb; 64] {
    let mut out = [Rgb { r: 0, g: 0, b: 0 }; 64];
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
    i = 0;
    while i < 8 {
        let h = if level > 0 { dim(HAIR_DAY[i], level > 1) } else { HAIR_DAY[i] };
        let c = if level > 0 { dim(CLOTH_DAY[i], level > 1) } else { CLOTH_DAY[i] };
        out[HAIR as usize + i] = rgb(h);
        out[CLOTH as usize + i] = rgb(c);
        out[CLOTH_DARK as usize + i] = rgb((c.0 / 8 * 5, c.1 / 8 * 5, c.2 / 8 * 5));
        i += 1;
    }
    out
}

/// One channel `n` eighths of the way from `p` to `q`, plus `w`, kept in range.
const fn mid(p: u8, q: u8, n: i32, w: i32) -> u8 {
    let v = (p as i32 * (8 - n) + q as i32 * n) / 8 + w;
    if v < 0 {
        0
    } else if v > 255 {
        255
    } else {
        v as u8
    }
}

/// A palette `n` eighths of the way from `a` to `b`, warmed by `warm`. The interface colours
/// (the first five) keep their own values.
const fn blend(a: &[Rgb; 64], b: &[Rgb; 64], n: i32, warm: i32) -> [Rgb; 64] {
    let mut out = *a;
    let mut i = 5;
    while i < 64 {
        if i < 28 || i >= SKIN as usize {
            let (x, y) = (a[i], b[i]);
            out[i] = Rgb { r: mid(x.r, y.r, n, warm), g: mid(x.g, y.g, n, warm / 4), b: mid(x.b, y.b, n, -warm / 2) };
        }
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

const DAYLIGHT: [Rgb; 64] = build(&FIXED_DAY, 0);
const NIGHT: [Rgb; 64] = build(&FIXED_NIGHT, 2);

/// The palettes: daylight, dusk, six-shade monochrome, then night, before dawn and dawn.
pub const PALETTES: &[Palette] = &[
    Palette { name: "daylight", colors: DAYLIGHT },
    Palette { name: "dusk", colors: build(&FIXED_DUSK, 1) },
    Palette { name: "mono", colors: mono(&DAYLIGHT) },
    Palette { name: "night", colors: NIGHT },
    Palette { name: "before dawn", colors: blend(&NIGHT, &DAYLIGHT, 1, 0) },
    Palette { name: "dawn", colors: blend(&NIGHT, &DAYLIGHT, 5, 12) },
];

/// The palette that suits an hour of the game, changing by steps: before dawn (4 to 6),
/// dawn (6 to 8), day (8 to 17), dusk (17 to 20), night (20 to 4).
pub fn for_hour(hour: u32) -> usize {
    match hour % 24 {
        4..=5 => 4,
        6..=7 => 5,
        8..=16 => 0,
        17..=19 => 1,
        _ => 3,
    }
}

/// True when the windows of occupied buildings show a light: every hour but day and dawn.
pub fn windows_lit(hour: u32) -> bool {
    !matches!(for_hour(hour), 0 | 5)
}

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
    fn every_hour_has_a_palette_and_lights_follow_the_dark() {
        for h in 0..24 {
            assert!(for_hour(h) < PALETTES.len());
        }
        assert!(!windows_lit(12) && !windows_lit(7) && windows_lit(18) && windows_lit(23) && windows_lit(2));
        let lit = |i: usize| luma(PALETTES[i].colors[WINDOW_LIT as usize]) - luma(PALETTES[i].colors[WINDOW as usize]);
        assert!(lit(3) > 80 && lit(1) > 60);
    }

    #[test]
    fn night_is_darker_than_day_but_the_interface_keeps_its_colours() {
        let sum = |i: usize| (5..27).map(|k| luma(PALETTES[i].colors[k])).sum::<i32>();
        assert!(sum(3) < sum(0) * 3 / 4 && sum(4) < sum(0) && sum(4) > sum(3));
        for p in PALETTES.iter().skip(3) {
            for k in [INK, PAPER, SHADE, ACCENT] {
                assert_eq!(p.colors[k as usize], PALETTES[0].colors[k as usize]);
            }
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
        let mut f = Frame::new(640, 480);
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
