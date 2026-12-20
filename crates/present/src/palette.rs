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
/// The lifted ground: grass, dirt, path and field, each an eighth of the way to `WINDOW_LIT`, in
/// the indexes 28 to 31 that no shape uses. A window lights the ground in front of it with these:
/// one step warmer and brighter than the night ground, never brighter than that ground by day.
pub const LIT_GRASS: u8 = 28;
pub const LIT_DIRT: u8 = 29;
pub const LIT_PATH: u8 = 30;
pub const LIT_FIELD: u8 = 31;
/// The shadow under a figure: the ground beneath it, one step darker (five eighths of each
/// channel), in the indexes 36 to 39 that the skin tones leave free (`SKIN` has four). Grass,
/// dirt, path and field each have one; `shaded` says which.
pub const SHADE_GRASS: u8 = 36;
pub const SHADE_DIRT: u8 = 37;
pub const SHADE_PATH: u8 = 38;
pub const SHADE_FIELD: u8 = 39;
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

/// Night: cool and dark, the five kinds of ground still apart by brightness.
const FIXED_NIGHT: [(u8, u8, u8); 28] = [
    (0, 0, 0),
    (24, 20, 28),
    (240, 232, 208),
    (120, 112, 104),
    (214, 64, 48),
    (70, 106, 112),
    (60, 96, 104),
    (70, 62, 78),
    (166, 166, 190),
    (36, 66, 140),
    (110, 150, 220),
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
    const SHADES: [(u8, u8, u8); 6] = [(16, 24, 16), (60, 76, 56), (104, 120, 92), (150, 166, 130), (196, 210, 176), (250, 252, 242)];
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
const DUSK: [Rgb; 64] = build(&FIXED_DUSK, 1);
const NIGHT: [Rgb; 64] = build(&FIXED_NIGHT, 2);

/// The lifted index of a ground index (`GRASS` and `GRASS_ALT` share one), or none for ground that
/// a window does not warm.
pub fn lifted(index: u8) -> Option<u8> {
    match index {
        GRASS | GRASS_ALT => Some(LIT_GRASS),
        DIRT => Some(LIT_DIRT),
        PATH => Some(LIT_PATH),
        FIELD => Some(LIT_FIELD),
        _ => None,
    }
}

/// The shadow index of a ground index: the step darker that a figure's shadow takes on that ground,
/// lifted ground (a window's light) included, or none for ground that has no shadow of its own.
pub fn shaded(index: u8) -> Option<u8> {
    match index {
        GRASS | GRASS_ALT | LIT_GRASS => Some(SHADE_GRASS),
        DIRT | LIT_DIRT => Some(SHADE_DIRT),
        PATH | LIT_PATH => Some(SHADE_PATH),
        FIELD | LIT_FIELD => Some(SHADE_FIELD),
        _ => None,
    }
}

/// Sets the four lifted ground colours from the ground beneath each and `WINDOW_LIT`: 32 of 256 of
/// the way from the ground to the window's colour.
const fn lift_all(mut out: [Rgb; 64]) -> [Rgb; 64] {
    let pairs = [(LIT_GRASS, GRASS), (LIT_DIRT, DIRT), (LIT_PATH, PATH), (LIT_FIELD, FIELD)];
    let w = out[WINDOW_LIT as usize];
    let mut k = 0;
    while k < 4 {
        let (to, from) = (pairs[k].0 as usize, pairs[k].1 as usize);
        let g = out[from];
        out[to] = Rgb { r: mix256(g.r, w.r, 32), g: mix256(g.g, w.g, 32), b: mix256(g.b, w.b, 32) };
        k += 1;
    }
    out
}

/// The palettes: daylight, dusk, six-shade monochrome, then night, before dawn and dawn.
pub const PALETTES: &[Palette] = &[
    Palette { name: "daylight", colors: DAYLIGHT },
    Palette { name: "dusk", colors: DUSK },
    Palette { name: "mono", colors: mono(&DAYLIGHT) },
    Palette { name: "night", colors: NIGHT },
    Palette { name: "before dawn", colors: blend(&NIGHT, &DAYLIGHT, 1, 0) },
    Palette { name: "dawn", colors: blend(&NIGHT, &DAYLIGHT, 5, 12) },
];

/// Minutes in a game day.
const DAY_MINUTES: u32 = 24 * 60;

/// How much daylight a minute of the game day has, 0 (night) to 256 (full day). The light
/// rises from 05:00 to 08:00 and falls from 17:00 to 20:00 along a smooth curve (a smoothstep,
/// in whole numbers), and is full between and night outside. Continuous: no minute steps.
pub fn daylight(minute: u32) -> u32 {
    let m = minute % DAY_MINUTES;
    let linear = match m {
        0..=299 => 0,
        300..=479 => (m - 300) * 256 / 180,
        480..=1019 => 256,
        1020..=1199 => 256 - (m - 1020) * 256 / 180,
        _ => 0,
    } as i64;
    // smoothstep on 0..=256: 3t^2 - 2t^3, scaled back to 0..=256.
    ((3 * linear * linear * 256 - 2 * linear * linear * linear) / (256 * 256)) as u32
}

/// Warmth of the light, 0 to 256: greatest half way through the change of light (about
/// 06:30 at dawn and 18:30 at dusk), none by full day or full night.
pub fn warmth(minute: u32) -> u32 {
    let d = daylight(minute) as i32;
    (256 - (2 * d - 256).abs()).max(0) as u32
}

/// One channel `t` of 256 of the way from `p` to `q`.
const fn mix256(p: u8, q: u8, t: i32) -> u8 {
    let v = (p as i32 * (256 - t) + q as i32 * t + 128) / 256;
    if v < 0 {
        0
    } else if v > 255 {
        255
    } else {
        v as u8
    }
}

/// The palette of a game minute: the night palette, the day palette and the dusk palette
/// blended in whole steps of 1/256 by `daylight` and `warmth`. The interface colours (the
/// first five) are the same in all of them. Windows of lit rooms take their warm colour from
/// here as the light goes, so a glow fades in rather than switching on.
pub fn light(minute: u32) -> Palette {
    let day = daylight(minute) as i32;
    let warm = warmth(minute) as i32;
    let mut colors = [Rgb { r: 0, g: 0, b: 0 }; 64];
    let mut i = 0;
    while i < 64 {
        let (n, d, u) = (NIGHT[i], DAYLIGHT[i], DUSK[i]);
        let b = Rgb { r: mix256(n.r, d.r, day), g: mix256(n.g, d.g, day), b: mix256(n.b, d.b, day) };
        colors[i] = Rgb { r: mix256(b.r, u.r, warm), g: mix256(b.g, u.g, warm), b: mix256(b.b, u.b, warm) };
        i += 1;
    }
    let lift = crate::light::fade(minute) as i32;
    let mut lifted = lift_all(colors);
    for i in [LIT_GRASS, LIT_DIRT, LIT_PATH, LIT_FIELD] {
        let c = lifted[i as usize];
        lifted[i as usize] = Rgb { r: mix256(0, c.r, lift), g: mix256(0, c.g, lift), b: mix256(0, c.b, lift) };
    }
    Palette { name: "light", colors: lifted }
}

/// True when the windows of a lit room glow at this minute: from the time the light starts to
/// fall until it is full again. The glow itself is the palette's, so this only saves the work.
pub fn glows(minute: u32) -> bool {
    daylight(minute) < 256
}

/// Copies the 64 colours into the frame's palette and sets the rest to black.
pub fn apply(palette: &Palette, frame: &mut Frame) {
    for (i, slot) in frame.palette.iter_mut().enumerate() {
        *slot = if i < 64 { palette.colors[i] } else { Rgb::default() };
    }
}

#[cfg(test)]
mod tests;
