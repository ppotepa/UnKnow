//! Layered light: the sky's light (ambient, sun and moon), the lamps' light, the albedo of the world (the
//! day colours it is drawn with) and the composition of a colour with a light. Integers only. A light is in
//! 8.8 fixed point: `ONE` (256) is full light, and a light may reach 4.0.

use crate::palette::{self, Sky};
use platform::Rgb;

/// Full light: 1.0 in 8.8 fixed point.
pub const ONE: u16 = 256;
/// The most a light channel may be (4.0 in 8.8 fixed point).
pub const MAX_LIGHT: u16 = 1023;

/// A light, one channel each for red, green and blue, in 8.8 fixed point (256 is 1.0).
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Light {
    pub r: u16,
    pub g: u16,
    pub b: u16,
}

impl Light {
    /// The same light in each channel.
    pub const fn grey(v: u16) -> Light {
        Light { r: v, g: v, b: v }
    }

    /// The two lights added, each channel saturating at `MAX_LIGHT`.
    pub fn add(self, o: Light) -> Light {
        Light { r: (self.r + o.r).min(MAX_LIGHT), g: (self.g + o.g).min(MAX_LIGHT), b: (self.b + o.b).min(MAX_LIGHT) }
    }

    /// The light scaled by `k` in 256ths (256 keeps it), each channel at most `MAX_LIGHT`.
    pub fn scale(self, k: u32) -> Light {
        let s = |v: u16| ((v as u32 * k) / 256).min(MAX_LIGHT as u32) as u16;
        Light { r: s(self.r), g: s(self.g), b: s(self.b) }
    }
}

/// The light of the sky over the world at one minute: the ambient light (the sky's own, which also lights
/// the shadows of the sun), the sun, and the moon.
pub struct SkyLight {
    pub ambient: Light,
    pub sun: Light,
    pub moon: Light,
}

/// Moonless night's ambient light, and the full moon's added to it (bluer than the night).
const NIGHT_AMBIENT: [i32; 3] = [52, 58, 94];
const MOON_FULL: [i32; 3] = [26, 32, 66];
/// Full day's ambient light: cool, so that the shadow of the sun is cool; with the sun it sums to ONE.
const DAY_AMBIENT: [i32; 3] = [140, 146, 158];
/// The ambient light at dusk, which is bluer than the night's and the day's.
const DUSK_AMBIENT: [i32; 3] = [96, 110, 176];
/// The sun at noon, which with the day's ambient light sums to ONE in each channel; and at dusk, orange.
const SUN_DAY: [i32; 3] = [116, 110, 98];
const SUN_DUSK: [i32; 3] = [255, 150, 90];

/// How warm the sun is, in 256ths of the way from its noon colour to its dusk colour: a little through the
/// day (less near noon), all of it in the last hour before dark and the first hour after dawn.
fn sun_temp(minute: u32) -> i32 {
    let m = (minute % (24 * 60)) as i32;
    let base = 40 * (m - 720).abs().min(300) / 300;
    let eve = if (1080..=1140).contains(&m) {
        (m - 1080) * 256 / 60
    } else if m > 1140 && m <= 1200 {
        256
    } else {
        0
    };
    let morn = if (300..=360).contains(&m) {
        256
    } else if m > 360 && m <= 420 {
        (420 - m) * 256 / 60
    } else {
        0
    };
    base.max(eve).max(morn).min(256)
}

/// The sun's dimming through the day, in 256ths: full at noon, 45 less at 17:00 and at 09:00 about 25 less,
/// so the afternoon reads a little dimmer than noon without going grey.
fn sun_dim(minute: u32) -> i32 {
    let m = (minute % (24 * 60)) as i32;
    256 - 45 * (m - 720).abs().min(300) / 300
}

/// A channel-wise blend of `a` and `b`: `t` of 256 is `b`.
fn mix(a: i32, b: i32, t: i32) -> i32 {
    (a * (256 - t) + b * t + 128) / 256
}

/// What the sky does to the light: the ambient light it adds, the sun's strength in 256ths, and whether it holds
/// half of the moonlight (clouds, rain and fog do).
fn weather(sky: Sky) -> ([i32; 3], i32, bool) {
    match sky {
        Sky::Clear => ([0, 0, 0], 256, false),
        Sky::Cloudy => ([10, 10, 12], 150, true),
        Sky::Rain => ([6, 8, 12], 96, true),
        Sky::Fog => ([30, 30, 30], 128, true),
        Sky::Snow => ([30, 34, 40], 160, false),
    }
}

/// A channel triple as a light, each channel kept in 0 to `MAX_LIGHT`.
fn light_of(v: [i32; 3]) -> Light {
    let c = |x: i32| x.clamp(0, MAX_LIGHT as i32) as u16;
    Light { r: c(v[0]), g: c(v[1]), b: c(v[2]) }
}

/// The sky's light at a game minute, with the moon at `moon` (0 new, 256 full), the sky `sky` and the
/// season `season`. The season reaches the light through the albedo only. The ambient light goes from the
/// night's to the day's by the daylight, and at dusk it leans blue; the sun goes from nothing to its strength
/// by the daylight, warm by `sun_temp` and dimmed by `sun_dim`; the weather acts here only, never in the
/// albedo; the moon lights the night only.
pub fn sky_light(minute: u32, moon: u32, sky: Sky, season: u8) -> SkyLight {
    let _ = season;
    let d = palette::daylight(minute) as i32;
    let w = palette::warmth(minute) as i32;
    let (t, dim) = (sun_temp(minute), sun_dim(minute));
    let (add, sun_num, moon_half) = weather(sky);
    let mut ambient = [0i32; 3];
    let mut sun = [0i32; 3];
    for k in 0..3 {
        let by_day = mix(NIGHT_AMBIENT[k], DAY_AMBIENT[k], d);
        ambient[k] = mix(by_day, DUSK_AMBIENT[k], w * 48 / 256) + add[k];
        sun[k] = mix(SUN_DAY[k], SUN_DUSK[k], t) * d / 256 * dim / 256 * sun_num / 256;
    }
    let mut moon_k = moon.min(256) as i32 * (256 - d) / 256;
    if moon_half {
        moon_k /= 2;
    }
    let moonlight = [0, 1, 2].map(|k| MOON_FULL[k] * moon_k / 256);
    SkyLight { ambient: light_of(ambient), sun: light_of(sun), moon: light_of(moonlight) }
}

/// The light of a lamp at full strength, by its kind: 0 a post (warm white), 1 a lantern (a little warmer),
/// 2 a brazier (orange, flickering by 10 per cent with `flicker`, 0 to 255).
pub fn lamp_light(kind: u8, flicker: u32) -> Light {
    match kind {
        1 => Light { r: 255, g: 176, b: 108 },
        2 => {
            let k = 230 + flicker.min(255) * 52 / 255;
            Light { r: 255, g: 150, b: 70 }.scale(k)
        }
        _ => Light { r: 255, g: 196, b: 128 },
    }
}

/// A fire indoors (decision 350): a hearth, a smith's forge, a candle, or the embers a hearth leaves.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fire {
    Hearth,
    Forge,
    Candle,
    Embers,
}

/// The kinds of room a fire is lit in, as the view maps the world's place kinds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomKind {
    Home,
    Tavern,
    Workshop,
    Shrine,
    Store,
}

/// A room's own light: `ambient` everywhere (the sky through the walls and the door; almost nothing at night),
/// `window` the light a back-wall window lets in at its sill.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct RoomLight {
    pub ambient: Light,
    pub window: Light,
}

mod room;
pub use room::{candles_lit, fire_light, hearth_state, room_light};

/// The day colours of the world at noon in a clear sky, for this season: the 128 colours, then their shadow
/// copies. The weather is not in the albedo; `sky_light` carries it. A pixel of the world is drawn as its
/// albedo lit by the light of its place.
pub fn albedo(sky: Sky, season: u8) -> [Rgb; 256] {
    let _ = sky;
    let noon = palette::light_with(12 * 60, 0, Sky::Clear, season);
    let mut out = [Rgb::default(); 256];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = if i < 128 { noon.colors[i] } else { palette::shadow_rgb(noon.colors[i - 128], true) };
    }
    out
}

/// A colour under a light, per channel `c * l / 256`, clamped to 255, as 0x00RRGGBB.
pub fn lit(c: Rgb, l: Light) -> u32 {
    let ch = |v: u8, k: u16| ((v as u32 * k as u32) / 256).min(255);
    (ch(c.r, l.r) << 16) | (ch(c.g, l.g) << 8) | ch(c.b, l.b)
}

/// A colour as 0x00RRGGBB, the form `platform::Frame::rgb` takes.
pub const fn rgb32(c: Rgb) -> u32 {
    (c.r as u32) << 16 | (c.g as u32) << 8 | c.b as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{GRASS, PALETTES};

    fn unpack(v: u32) -> Rgb {
        Rgb { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 }
    }

    fn luma(c: Rgb) -> i32 {
        (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
    }

    fn sum(s: &SkyLight) -> Light {
        s.ambient.add(s.sun).add(s.moon)
    }

    #[test]
    fn noon_light_matches_the_day_palette() {
        let alb = albedo(Sky::Clear, 1);
        let l = sum(&sky_light(12 * 60, 0, Sky::Clear, 1));
        for i in 5..128usize {
            if (28..=31).contains(&i) {
                continue;
            }
            let (got, want) = (luma(unpack(lit(alb[i], l))), luma(PALETTES[0].colors[i]));
            assert!((got - want).abs() <= (want / 25).max(1), "index {i}: lit {got} against the day palette {want}");
        }
    }

    #[test]
    fn night_is_darker_and_bluer() {
        let alb = albedo(Sky::Clear, 1);
        let day = unpack(lit(alb[GRASS as usize], sum(&sky_light(12 * 60, 0, Sky::Clear, 1))));
        let night = unpack(lit(alb[GRASS as usize], sum(&sky_light(22 * 60, 0, Sky::Clear, 1))));
        assert!(luma(night) < luma(day), "night {night:?} is not darker than day {day:?}");
        let blue = |c: Rgb| c.b as i32 * 256 / (c.r as i32 + c.g as i32 + c.b as i32 + 1);
        assert!(blue(night) > blue(day), "night {night:?} is not bluer than day {day:?}");
    }

    #[test]
    fn a_full_moon_lightens_the_night() {
        let alb = albedo(Sky::Clear, 1);
        let none = unpack(lit(alb[GRASS as usize], sum(&sky_light(22 * 60, 0, Sky::Clear, 1))));
        let full = unpack(lit(alb[GRASS as usize], sum(&sky_light(22 * 60, 256, Sky::Clear, 1))));
        assert!(luma(full) > luma(none), "full moon {full:?} is not lighter than no moon {none:?}");
    }

    #[test]
    fn lamp_light_is_warm() {
        for (kind, flicker) in [(0, 0), (1, 0), (2, 0), (2, 255)] {
            let l = lamp_light(kind, flicker);
            assert!(l.r > l.g && l.g > l.b, "lamp {kind} at flicker {flicker} is not warm: {l:?}");
        }
    }

    #[test]
    fn lit_clamps() {
        assert_eq!(lit(Rgb { r: 255, g: 255, b: 255 }, Light::grey(MAX_LIGHT)), 0x00FF_FFFF);
        assert_eq!(lit(Rgb { r: 200, g: 100, b: 50 }, Light::grey(0)), 0);
        assert_eq!(lit(Rgb { r: 100, g: 0, b: 0 }, Light::grey(512)), 0x00C8_0000);
        assert_eq!(Light::grey(1000).add(Light::grey(1000)).r, MAX_LIGHT);
    }
}
