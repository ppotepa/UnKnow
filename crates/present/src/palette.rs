//! Fixed palette indexes and the palettes that colour them.
//!
//! The colour tables are in `palette/tables.rs`. This file holds the indexes, the light of the
//! minute with the moon and the sky, and the copy into the frame.

use platform::{Frame, Rgb};

mod tables;
use tables::*;
mod shades;
pub use shades::*;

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
/// First of 4 wood colours: dark, mid, light, bark (decision 314).
pub const WOOD: u8 = 64;
/// First of 4 plaster colours, dark to light.
pub const PLASTER: u8 = 68;
/// First of 4 thatch colours, dark to light.
pub const THATCH: u8 = 72;
/// First of 4 slate and tile colours, dark to light.
pub const SLATE: u8 = 76;
/// Two birch leaf colours, dark and light.
pub const LEAF_BIRCH: u8 = 80;
/// Autumn leaves: yellow, then rust.
pub const LEAF_AUTUMN: u8 = 82;
/// First of 4 pine needle colours, dark to light.
pub const PINE: u8 = 84;
/// First of 4 more skin tones.
pub const SKIN2: u8 = 88;
/// First of 8 trim colours, the second colour of a garment.
pub const TRIM: u8 = 92;
/// Hair: grey, red, blond, blue-black.
pub const HAIR_AGE: u8 = 100;
/// Deep water.
pub const WATER_DEEP: u8 = 104;
/// Foam at a shore.
pub const FOAM: u8 = 105;
/// A light reflected on water or wet ground.
pub const GLINT: u8 = 106;
/// First of 4 snow and frost colours, dark to light.
pub const SNOW: u8 = 108;
/// Fog.
pub const FOG: u8 = 112;
/// Rain.
pub const RAIN: u8 = 113;
/// Cloud shade.
pub const CLOUD: u8 = 114;
/// Fire: ember, flame, spark, smoke.
pub const FIRE: u8 = 116;

/// A named set of 128 colours.
pub struct Palette {
    /// Short name of the palette.
    pub name: &'static str,
    /// Colours for indexes 0 to 127.
    pub colors: [Rgb; 128],
}

/// The sky over the world. Clouds, rain and fog hold half of the moonlight; for now nothing else
/// changes with the sky.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sky {
    Clear,
    Cloudy,
    Rain,
    Snow,
    Fog,
}

/// The shadow copies: index `i + SHADOW` is the shadow of colour `i`, for `i` below 128.
pub const SHADOW: u8 = 128;

/// The index of the shadow copy of an index: 128 more for a colour; a shadow copy stays as it is.
pub const fn in_shadow(i: u8) -> u8 {
    if i < 128 {
        i | 128
    } else {
        i
    }
}

/// The colour an index is a copy of: a shadow copy names the colour it shadows.
pub const fn base(i: u8) -> u8 {
    i & 127
}

/// The shadow of a colour: the same hue at about 5/8 of its brightness; by day a little cooler (blue plus 8).
pub fn shadow_rgb(c: Rgb, day: bool) -> Rgb {
    let scale = |v: u8| (v as i32 * 5 / 8) as u8;
    let blue = (c.b as i32 * 5 / 8 + if day { 8 } else { 0 }).min(255) as u8;
    Rgb { r: scale(c.r), g: scale(c.g), b: blue }
}

/// Whether a palette is a daylight one: its mean luma (the interface left out) is over the midway
/// between the means of the daylight and the night palettes.
fn is_day(colors: &[Rgb; 128]) -> bool {
    let mean = |c: &[Rgb; 128]| (5..128).map(|i| luma_of(c[i])).sum::<i32>() / 123;
    2 * mean(colors) > mean(&PALETTES[0].colors) + mean(&PALETTES[3].colors)
}

/// The 256 colours of a frame of `palette`: the 128 colours, then their shadow copies.
fn full_colours(palette: &Palette) -> [Rgb; 256] {
    let day = is_day(&palette.colors);
    let mut out = [Rgb::default(); 256];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = if i < 128 { palette.colors[i] } else { shadow_rgb(palette.colors[base(i as u8) as usize], day) };
    }
    out
}

/// The cool colour that night colours lean to as the moon grows.
const MOONLIGHT: Rgb = Rgb { r: 150, g: 170, b: 210 };

const fn rgb(c: (u8, u8, u8)) -> Rgb {
    Rgb { r: c.0, g: c.1, b: c.2 }
}

/// Emissive colours glow: they keep their day value at night and at dusk, and the moon does not
/// lift them. Windows of lit rooms and the fire.
pub const fn emissive(i: u8) -> bool {
    i == WINDOW_LIT || (i >= FIRE && i <= FIRE + 2)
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
const fn blend(a: &[Rgb; 128], b: &[Rgb; 128], n: i32, warm: i32) -> [Rgb; 128] {
    let mut out = *a;
    let mut i = 5;
    while i < 128 {
        if i < 28 || i >= SKIN as usize {
            let (x, y) = (a[i], b[i]);
            out[i] = Rgb { r: mid(x.r, y.r, n, warm), g: mid(x.g, y.g, n, warm / 4), b: mid(x.b, y.b, n, -warm / 2) };
        }
        i += 1;
    }
    out
}

/// The lifted index of a ground index (`GRASS` and `GRASS_ALT` share one), or none for ground that
/// a window does not warm.
/// Old: kept for old callers; new code uses `in_shadow` and `Shades`.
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
/// Old: kept for old callers; new code uses `in_shadow` and `Shades`.
pub fn shaded(index: u8) -> Option<u8> {
    match index {
        GRASS | GRASS_ALT | LIT_GRASS => Some(SHADE_GRASS),
        DIRT | LIT_DIRT => Some(SHADE_DIRT),
        PATH | LIT_PATH => Some(SHADE_PATH),
        FIELD | LIT_FIELD => Some(SHADE_FIELD),
        _ => None,
    }
}

/// The lifted ground, its ground, and the other ground that lifts to the same index (the grass
/// and its alternate). The lamp light of a lifted ground may not pass either ground by day.
const LAMP_GROUNDS: [(u8, u8, u8); 4] = [(LIT_GRASS, GRASS, GRASS_ALT), (LIT_DIRT, DIRT, DIRT), (LIT_PATH, PATH, PATH), (LIT_FIELD, FIELD, FIELD)];

/// The warm lamp light of a lifted ground: its night colour with red times 1.6, green times 1.35
/// and blue times 0.9, each channel kept at 255. Never brighter than `day_cap`, the luma of the
/// darker ground by day, so the lit ground stays under the same ground by day.
fn lamp_of(night: Rgb, day_cap: i32) -> Rgb {
    let w = Rgb {
        r: (night.r as i32 * 16 / 10).min(255) as u8,
        g: (night.g as i32 * 135 / 100).min(255) as u8,
        b: (night.b as i32 * 9 / 10).min(255) as u8,
    };
    if luma_of(w) > day_cap {
        let grey = day_cap.clamp(0, 255) as u8;
        keep_luma(w, Rgb { r: grey, g: grey, b: grey })
    } else {
        w
    }
}

/// Whether an index is one of the four lifted grounds, which take the lamp light and no sky,
/// season or moon.
const fn is_lamp(i: usize) -> bool {
    i >= LIT_GRASS as usize && i <= LIT_FIELD as usize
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

/// Towards `target` by `w` of 256.
fn toward(c: Rgb, target: (u8, u8, u8), w: i32) -> Rgb {
    Rgb { r: mix256(c.r, target.0, w), g: mix256(c.g, target.1, w), b: mix256(c.b, target.2, w) }
}

/// The luma of a colour, as the palette tests measure it.
fn luma_of(c: Rgb) -> i32 {
    (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
}

/// The colour `m` rescaled to the luma of `c`, so that only hue and saturation change. Each
/// channel is kept in 0 to 255.
fn keep_luma(m: Rgb, c: Rgb) -> Rgb {
    let (lm, lc) = (luma_of(m), luma_of(c));
    if lm <= 0 {
        return c;
    }
    let s = |v: u8| (v as i32 * lc / lm).clamp(0, 255) as u8;
    Rgb { r: s(m.r), g: s(m.g), b: s(m.b) }
}

/// The most the moon leans a colour, in 1/256. The lean keeps each colour's luma, so the moon
/// changes hue only: a brighter lift at night takes the tree and the water under the contrast
/// bound (see `every_sky_and_season_keeps_the_ground_apart`).
const MOON_CAP: i32 = 32;

/// Moonless darkness: the night colours are scaled by this, in 1/256, with no moon. 254 is the
/// strongest that keeps the contrast bounds; a darker night breaks them.
const MOONLESS: i32 = 254;

/// Moonlight: a full moon adds this to the night scale, in 1/256. 12 is the most that keeps the
/// bounds (the lifted ground must stay under the day ground, and the ground must stay apart).
const MOONLIGHT_UP: i32 = 12;

/// A colour scaled by `e` in 1/256, each channel kept at most 255.
fn scaled(c: Rgb, e: i32) -> Rgb {
    let s = |v: u8| (v as i32 * e / 256).min(255) as u8;
    Rgb { r: s(c.r), g: s(c.g), b: s(c.b) }
}

/// The sky's tint: the colour it mixes towards, the weight of it in 1/256, and the darkening in
/// 1/256 (256 is none). A clear sky has none. The weights and darkenings are the largest that keep
/// the contrast bounds at noon and at 22:00 in every season, with and without the moon (found by
/// a search of those checks): the packet's 3/16, 5/16, 6/16 and 4/16 do not keep them.
fn sky_tint(sky: Sky) -> Option<((u8, u8, u8), i32, i32)> {
    match sky {
        Sky::Clear => None,
        Sky::Cloudy => Some(((128, 134, 146), 40, 249)),
        Sky::Rain => Some(((104, 112, 128), 77, 253)),
        Sky::Fog => Some(((176, 180, 186), 26, 256)),
        Sky::Snow => Some(((200, 210, 226), 42, 256)),
    }
}

/// Whether a colour takes the sky's tint: terrain and things, not the interface (0 to 4), not the
/// emissive colours, not the people's colours (skin, hair, cloth, trim, hair of age) and not the
/// spares (black).
fn takes_sky(i: usize, c: Rgb) -> bool {
    let people = (32..36).contains(&i) || (40..64).contains(&i) || (88..104).contains(&i);
    i >= 5 && !people && !emissive(i as u8) && !(c.r == 0 && c.g == 0 && c.b == 0)
}

/// A colour under the sky: mixed towards the tint and kept at its own luma, then darkened by the
/// tint's darkening.
fn under_sky(c: Rgb, sky: Sky) -> Rgb {
    match sky_tint(sky) {
        None => c,
        Some((target, w, dark)) => {
            let m = keep_luma(toward(c, target, w), c);
            Rgb { r: (m.r as i32 * dark / 256) as u8, g: (m.g as i32 * dark / 256) as u8, b: (m.b as i32 * dark / 256) as u8 }
        }
    }
}

/// The season's shift of colour `i`: the target and its weight in 1/256. Grass, field, the leaves
/// of birch and pine take it; autumn leaves and the rest do not. Summer (1) takes none.
fn season_shift(i: usize, season: u8) -> Option<((u8, u8, u8), i32)> {
    let v = i as u8;
    let grass = matches!(v, GRASS | GRASS_ALT | LIT_GRASS | SHADE_GRASS);
    let field = v == FIELD;
    // LEAF_BIRCH is 80 and 81; the pine needles are 84 to 87.
    let leaf = matches!(v, LEAF | LEAF_ALT | 80 | 81 | 84..=87);
    match season {
        0 if grass || field || leaf => Some(((120, 190, 90), 32)),
        2 if grass || field || leaf => Some(((176, 150, 72), 64)),
        3 if grass || field => Some(((196, 204, 200), 96)),
        3 if leaf => Some(((110, 120, 110), 48)),
        _ => None,
    }
}

/// The palette of a game minute with the moon at `moon` (0 new, 256 full), the sky `sky` and the
/// season `season` (0 spring, 1 summer, 2 autumn, 3 winter).
///
/// The night palette, the day palette and the dusk palette are blended in whole steps of 1/256
/// by `daylight` and `warmth`; the lifted ground takes the warm lamp light of its night colour, by
/// the fade of the light, and no sky, season or moon; then the season shifts the greens and the
/// field, the sky tints the terrain and things; then, when it is not day,
/// every colour that is not emissive and not a spare leans towards the moonlight, keeping its luma, by
/// `moon * (256 - daylight) / 256 / 8`, half of that under clouds, rain or fog.
pub fn light_with(minute: u32, moon: u32, sky: Sky, season: u8) -> Palette {
    let day = daylight(minute) as i32;
    let warm = warmth(minute) as i32;
    let mut colors = [Rgb { r: 0, g: 0, b: 0 }; 128];
    for (i, slot) in colors.iter_mut().enumerate() {
        let (n, d, u) = (NIGHT[i], DAYLIGHT[i], DUSK[i]);
        let b = Rgb { r: mix256(n.r, d.r, day), g: mix256(n.g, d.g, day), b: mix256(n.b, d.b, day) };
        *slot = Rgb { r: mix256(b.r, u.r, warm), g: mix256(b.g, u.g, warm), b: mix256(b.b, u.b, warm) };
    }
    let fade = crate::light::fade(minute) as i32;
    let mut lifted = colors;
    for (lit, ground, other) in LAMP_GROUNDS {
        let cap = luma_of(DAYLIGHT[ground as usize]).min(luma_of(DAYLIGHT[other as usize]));
        let lamp = lamp_of(colors[ground as usize], cap);
        let l = &mut lifted[lit as usize];
        *l = Rgb { r: mix256(0, lamp.r, fade), g: mix256(0, lamp.g, fade), b: mix256(0, lamp.b, fade) };
    }
    for (i, slot) in lifted.iter_mut().enumerate() {
        if is_lamp(i) {
            continue;
        }
        let mut c = *slot;
        if let Some((target, w)) = season_shift(i, season) {
            c = keep_luma(toward(c, target, w), c);
        }
        if takes_sky(i, c) {
            c = under_sky(c, sky);
        }
        *slot = c;
    }
    if day < 256 {
        let mut t = moon.min(256) as i32 * (256 - day) / 256 / 8;
        if matches!(sky, Sky::Cloudy | Sky::Rain | Sky::Fog) {
            t /= 2;
        }
        t = t.min(MOON_CAP);
        for (i, c) in lifted.iter_mut().enumerate().skip(5) {
            let spare = c.r == 0 && c.g == 0 && c.b == 0;
            if !emissive(i as u8) && !spare && !is_lamp(i) {
                let moonlit = (MOONLIGHT.r, MOONLIGHT.g, MOONLIGHT.b);
                *c = keep_luma(toward(*c, moonlit, t), *c);
            }
        }
        // The night scale: moonless darkness, plus the moon's lift, weighted by the night (256 - day).
        let factor = MOONLESS + moon.min(256) as i32 * MOONLIGHT_UP / 256;
        let e = (256 * day + factor * (256 - day)) / 256;
        for (i, c) in lifted.iter_mut().enumerate() {
            if takes_sky(i, *c) && !is_lamp(i) {
                *c = scaled(*c, e);
            }
        }
    }
    Palette { name: "light", colors: lifted }
}

/// The palette of a game minute under a full moon, a clear sky and summer (no seasonal shift).
pub fn light(minute: u32) -> Palette {
    light_with(minute, 256, Sky::Clear, 1)
}

/// True when the windows of a lit room glow at this minute: from the time the light starts to
/// fall until it is full again. The glow itself is the palette's, so this only saves the work.
pub fn glows(minute: u32) -> bool {
    daylight(minute) < 256
}

/// Copies the 128 colours and their 128 shadow copies into the frame's palette.
pub fn apply(palette: &Palette, frame: &mut Frame) {
    frame.palette = full_colours(palette);
}

#[cfg(test)]
mod tests;
