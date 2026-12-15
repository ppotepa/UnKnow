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
    fn windows_glow_warm_at_night_and_not_by_day() {
        assert!(!glows(12 * 60) && !glows(8 * 60) && glows(18 * 60 + 30) && glows(23 * 60) && glows(2 * 60));
        let (night, day) = (light(2 * 60), light(12 * 60));
        let lit = |p: &Palette| luma(p.colors[WINDOW_LIT as usize]) - luma(p.colors[WINDOW as usize]);
        assert!(lit(&night) > 80, "night glow {}", lit(&night));
        assert!(lit(&day).abs() <= 1, "day glow {}", lit(&day));
    }

    /// Brightness of the scene's ground, people and buildings (indexes 5 to 26) at a minute.
    fn scene(minute: u32) -> i32 {
        let p = light(minute);
        (5..27).map(|k| luma(p.colors[k])).sum::<i32>()
    }

    /// The light changes by small steps: no colour moves by more than 6 of 255 in a minute,
    /// at dawn, dusk or anywhere else, and the day closes on itself at midnight.
    #[test]
    fn light_is_continuous() {
        let mut worst = (0, 0);
        for m in 0..DAY_MINUTES {
            let (a, b) = (light(m), light((m + 1) % DAY_MINUTES));
            for i in 0..64 {
                let d = [(a.colors[i].r, b.colors[i].r), (a.colors[i].g, b.colors[i].g), (a.colors[i].b, b.colors[i].b)]
                    .iter()
                    .map(|&(x, y)| (x as i32 - y as i32).abs())
                    .max()
                    .unwrap_or(0);
                if d > worst.0 {
                    worst = (d, m);
                }
            }
        }
        assert!(worst.0 <= 6, "largest step {} at minute {}", worst.0, worst.1);
    }

    #[test]
    fn night_is_darker_than_noon() {
        let noon = scene(12 * 60);
        for m in [0, 2 * 60, 4 * 60, 22 * 60, 23 * 60 + 59] {
            assert!(scene(m) < noon * 3 / 4, "minute {m}: {} against noon {noon}", scene(m));
        }
        assert!(scene(6 * 60 + 30) < noon * 9 / 10, "dawn {} against noon {noon}", scene(6 * 60 + 30));
        assert!(scene(18 * 60 + 30) < noon * 9 / 10, "dusk {} against noon {noon}", scene(18 * 60 + 30));
    }

    /// The lifted ground is brighter than the night ground it lifts, and never brighter than the
    /// same ground by day, in the palette of the night and of the day alike; water and trunks do not lift.
    #[test]
    fn lifted_ground_is_a_faint_lift_never_brighter_than_day() {
        let (night, day) = (light(2 * 60), light(12 * 60));
        for g in [GRASS, GRASS_ALT, DIRT, PATH, FIELD] {
            let l = lifted(g).expect("ground lifts");
            let (n, lit, d) = (luma(night.colors[g as usize]), luma(night.colors[l as usize]), luma(day.colors[g as usize]));
            assert!(lit > n, "ground {g}: lifted {lit} not brighter than the night {n}");
            assert!(lit <= d, "ground {g}: lifted {lit} brighter than the day {d}");
        }
        assert!(lifted(WATER).is_none() && lifted(TRUNK).is_none());
    }

    #[test]
    fn full_day_is_the_day_palette_and_full_night_the_night_one() {
        assert!(light(12 * 60).colors == DAYLIGHT, "by day the lifted ground is black, so the palette is the same as before");
        assert!(light(2 * 60).colors[..LIT_GRASS as usize] == NIGHT[..LIT_GRASS as usize]);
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

    /// WCAG 2.x linearisation of an 8-bit sRGB channel, times 100000 and rounded: the value of
    /// `((c / 255 + 0.055) / 1.055) ^ 2.4`, or `c / 255 / 12.92` up to 0.04045. Generated once with
    /// those formulas; the contrast test below uses integers only.
    const LINEAR: [u32; 256] = [
        0, 30, 61, 91, 121, 152, 182, 212, 243, 273, 304, 335, 368, 402, 439, 478, 518, 561, 605, 651, 700, 750, 802, 857, 913, 972,
        1033, 1096, 1161, 1229, 1298, 1370, 1444, 1521, 1600, 1681, 1764, 1850, 1938, 2029, 2122, 2217, 2315, 2416, 2519, 2624,
        2732, 2843, 2956, 3071, 3190, 3310, 3434, 3560, 3689, 3820, 3955, 4092, 4231, 4374, 4519, 4667, 4817, 4971, 5127, 5286,
        5448, 5613, 5781, 5951, 6125, 6301, 6480, 6663, 6848, 7036, 7227, 7421, 7619, 7819, 8022, 8228, 8438, 8650, 8866, 9084,
        9306, 9531, 9759, 9990, 10224, 10462, 10702, 10946, 11193, 11444, 11697, 11954, 12214, 12477, 12744, 13014, 13287,
        13563, 13843, 14126, 14413, 14703, 14996, 15293, 15593, 15896, 16203, 16513, 16827, 17144, 17465, 17789, 18116, 18447,
        18782, 19120, 19462, 19807, 20156, 20508, 20864, 21223, 21586, 21953, 22323, 22697, 23074, 23455, 23840, 24228, 24620,
        25016, 25415, 25818, 26225, 26636, 27050, 27468, 27889, 28315, 28744, 29177, 29614, 30054, 30499, 30947, 31399, 31855,
        32314, 32778, 33245, 33716, 34191, 34670, 35153, 35640, 36131, 36625, 37124, 37626, 38133, 38643, 39157, 39676, 40198,
        40724, 41254, 41789, 42327, 42869, 43415, 43966, 44520, 45079, 45641, 46208, 46778, 47353, 47932, 48515, 49102, 49693,
        50289, 50888, 51492, 52100, 52712, 53328, 53948, 54572, 55201, 55834, 56471, 57112, 57758, 58408, 59062, 59720, 60383,
        61050, 61721, 62396, 63076, 63760, 64448, 65141, 65837, 66539, 67244, 67954, 68669, 69387, 70110, 70838, 71569, 72306,
        73046, 73791, 74540, 75294, 76052, 76815, 77582, 78354, 79130, 79910, 80695, 81485, 82279, 83077, 83880, 84687, 85499,
        86316, 87137, 87962, 88792, 89627, 90466, 91310, 92158, 93011, 93869, 94731, 95597, 96469, 97345, 98225, 99110, 100000,
    ];

    /// Relative luminance times 100000: the channels weighted 2126, 7152 and 722 (WCAG's
    /// 0.2126, 0.7152 and 0.0722), each divided by 10000 at the end.
    fn luminance(c: Rgb) -> u32 {
        (2126 * LINEAR[c.r as usize] + 7152 * LINEAR[c.g as usize] + 722 * LINEAR[c.b as usize]) / 10000
    }

    /// The contrast ratio of two colours times 1000, rounded down: (lighter + 0.05) / (darker + 0.05).
    /// The 0.05 is 5000 in the units of `luminance`.
    fn contrast_x1000(a: Rgb, b: Rgb) -> u32 {
        let (p, q) = (luminance(a), luminance(b));
        let (hi, lo) = if p > q { (p, q) } else { (q, p) };
        (hi + 5000) * 1000 / (lo + 5000)
    }

    /// Lists every pair whose contrast is under `min` (times 1000), by palette and names.
    fn failing(pairs: &[(&str, &str, Rgb, Rgb)], min: u32) -> Vec<String> {
        let mut out = Vec::new();
        for (a, b, x, y) in pairs {
            let r = contrast_x1000(*x, *y);
            if r < min {
                out.push(format!("{a} on {b}: {}.{:03}", r / 1000, r % 1000));
            }
        }
        out
    }

    #[test]
    fn contrast_function_matches_the_known_extremes() {
        let black = Rgb { r: 0, g: 0, b: 0 };
        let white = Rgb { r: 255, g: 255, b: 255 };
        assert_eq!(contrast_x1000(black, white), 21000);
        assert_eq!(contrast_x1000(white, white), 1000);
    }

    /// Text is read at 4.5 to 1 (WCAG AA for normal text); the accent is a picture of its own,
    /// so it needs 3 to 1 against the side (WCAG's graphic objects).
    #[test]
    fn text_and_the_accent_have_enough_contrast_in_every_palette() {
        let mut bad = Vec::new();
        for p in PALETTES {
            let c = |i: u8| p.colors[i as usize];
            let pairs = [("text ink", "paper", c(INK), c(PAPER)), ("accent", "side", c(ACCENT), c(PAPER))];
            for f in failing(&pairs[..1], 4500).into_iter().chain(failing(&pairs[1..], 3000)) {
                bad.push(format!("{}: {f}", p.name));
            }
        }
        assert!(bad.is_empty(), "contrast below the bound: {bad:?}");
    }

    /// The five kinds of ground that must never be mistaken for one another, and the colour of
    /// each: tree (its canopy), water, grass, field and path. Every pair needs 1.5 to 1, so that
    /// they differ in brightness and not only in hue.
    #[test]
    fn terrain_colours_differ_in_brightness_in_every_palette() {
        let mut bad = Vec::new();
        for p in PALETTES {
            let kinds = [("tree", LEAF), ("water", WATER), ("grass", GRASS), ("field", FIELD), ("path", PATH)];
            for (i, (na, a)) in kinds.iter().enumerate() {
                for (nb, b) in &kinds[i + 1..] {
                    let pair = [(*na, *nb, p.colors[*a as usize], p.colors[*b as usize])];
                    for f in failing(&pair, 1500) {
                        bad.push(format!("{}: {f}", p.name));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "terrain pairs under 1.5 to 1: {bad:?}");
    }

    /// The ripples of water are a tone of their own: their brightness differs from grass by at
    /// least the bound the palettes keep for the ground (24). This is the mono fault: the ripples
    /// had the tone of grass, so in mono water read as grass with dark gaps.
    #[test]
    fn water_ripples_differ_from_grass_in_every_palette() {
        let mut bad = Vec::new();
        for p in PALETTES {
            let d = (luma(p.colors[WATER_ALT as usize]) - luma(p.colors[GRASS as usize])).abs();
            if d < 24 {
                bad.push(format!("{}: ripples and grass differ by {d}", p.name));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// A figure's shadow is one step darker than the ground under it, in every palette and at
    /// every light of the day, and each ground has its own shadow index.
    #[test]
    fn every_shadow_is_a_step_darker_than_its_ground() {
        let mut palettes: Vec<Palette> = PALETTES.iter().map(|p| Palette { name: p.name, colors: p.colors }).collect();
        for minute in (0..24 * 60).step_by(37) {
            palettes.push(light(minute));
        }
        for p in &palettes {
            for g in [GRASS, GRASS_ALT, DIRT, PATH, FIELD] {
                let s = shaded(g).expect("ground has a shadow");
                let (gl, sl) = (luma(p.colors[g as usize]), luma(p.colors[s as usize]));
                assert!(sl < gl && sl * 4 >= gl, "{}: ground {g} luma {gl}, shadow {s} luma {sl}", p.name);
            }
            // Lifted ground (black by day) shades as the ground it lifts.
            for (lit, g) in [(LIT_GRASS, GRASS), (LIT_DIRT, DIRT), (LIT_PATH, PATH), (LIT_FIELD, FIELD)] {
                assert_eq!(shaded(lit), shaded(g));
            }
            assert!(shaded(WATER).is_none() && shaded(TRUNK).is_none());
            assert_ne!(shaded(GRASS), shaded(PATH));
        }
    }
}
