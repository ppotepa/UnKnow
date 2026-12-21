//! The light of a room (decision 350): its own ambient and window light by the sky, the light of a fire
//! (hearth, forge, candle, embers), and when a room's fire burns. Integers only; the evening of a house is a
//! pure hash of (seed, place, day), so the same evening always burns the same way.

use super::{light_of, mix, sun_dim, sun_temp, weather, Fire, Light, RoomKind, RoomLight};
use crate::palette::{self, Sky};

/// A room's ambient light by the sky, per channel in 8.8: at night (the plank under it has luma about 9),
/// at noon (about 49), and at dusk (bluer).
const NIGHT_AMBIENT: [i32; 3] = [16, 20, 28];
const DAY_AMBIENT: [i32; 3] = [100, 102, 108];
const DUSK_AMBIENT: [i32; 3] = [60, 64, 92];
/// What a back-wall window adds at its sill: the sun at noon, the sun at dusk (orange, as bright on a plank),
/// and the full moon (cool).
const WINDOW_DAY: [i32; 3] = [162, 152, 132];
const WINDOW_DUSK: [i32; 3] = [215, 115, 52];
const WINDOW_MOON: [i32; 3] = [14, 20, 34];

/// The light of a fire at its core, before the falloff. The forge has 1.2 times the hearth's light and is
/// redder; the embers 0.2 of the hearth's, deep red.
const HEARTH: [i32; 3] = [420, 380, 170];
const FORGE: [i32; 3] = [660, 390, 90];
const CANDLE: [i32; 3] = [330, 250, 110];
const EMBERS: [i32; 3] = [180, 14, 0];

/// The light of a fire at its core (before the falloff); `flicker` 0 to 255 moves it by at most 10 per cent
/// (128 is the fire's own strength).
pub fn fire_light(kind: Fire, flicker: u32) -> Light {
    let base = match kind {
        Fire::Hearth => HEARTH,
        Fire::Forge => FORGE,
        Fire::Candle => CANDLE,
        Fire::Embers => EMBERS,
    };
    light_of(base).scale(231 + flicker.min(255) * 50 / 255)
}

/// The room's own light at a game minute: the ambient light everywhere, and what a back-wall window adds at
/// its sill. The ambient goes from the night's to the day's by the daylight and leans blue at dusk; the
/// window carries the sun (warm by `sun_temp`, dimmed by `sun_dim`, held back by the weather) by day and the
/// moon's share by night. The season does not reach the light.
pub fn room_light(minute: u32, moon: u32, sky: Sky, season: u8) -> RoomLight {
    let _ = season;
    let d = palette::daylight(minute) as i32;
    let w = palette::warmth(minute) as i32;
    let (add, sun_num, moon_half) = weather(sky);
    let warm = (sun_temp(minute) * 3).min(256);
    let dim = sun_dim(minute);
    let mut moon_k = moon.min(256) as i32 * (256 - d) / 256;
    if moon_half {
        moon_k /= 2;
    }
    let (mut ambient, mut window) = ([0i32; 3], [0i32; 3]);
    for k in 0..3 {
        let by_day = mix(NIGHT_AMBIENT[k], DAY_AMBIENT[k], d);
        ambient[k] = mix(by_day, DUSK_AMBIENT[k], w * 48 / 256) + add[k] * d / 256 / 4;
        let sun = mix(WINDOW_DAY[k], WINDOW_DUSK[k], warm) * d / 256 * dim / 256 * sun_num / 256;
        window[k] = sun + WINDOW_MOON[k] * moon_k / 256;
    }
    RoomLight { ambient: light_of(ambient), window: light_of(window) }
}

const DAY: u32 = 24 * 60;
const GOLDEN: u64 = 0x9e37_79b9_7f4a_7c15;

const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A pure 64-bit draw of (seed, place, day, salt), in the style of the kernel's draws.
fn draw(seed: u64, place: u32, day: u64, salt: u64) -> u64 {
    let mut h = mix64(seed.wrapping_add(GOLDEN));
    h = mix64(h.wrapping_add(GOLDEN) ^ place as u64);
    h = mix64(h.wrapping_add(GOLDEN) ^ day);
    mix64(h.wrapping_add(GOLDEN) ^ salt)
}

/// A number below `n` from a draw.
fn below(r: u64, n: u32) -> u32 {
    (((r >> 32) * n as u64) >> 32) as u32
}

/// The closing minute of an opening window, counted from the midnight that starts the opening's day (past
/// 1440 when the room closes after midnight).
fn closing(open: (u32, u32)) -> u32 {
    let (from, to) = (open.0 % DAY, open.1 % DAY);
    if to <= from {
        to + DAY
    } else {
        to
    }
}

/// A fire lit at `on` and put out at `off` burns, then leaves embers for `embers` minutes.
fn span(on: u32, off: u32, embers: u32, t: u32) -> Option<Fire> {
    if t >= on && t < off {
        Some(Fire::Hearth)
    } else if t >= off && t < off + embers {
        Some(Fire::Embers)
    } else {
        None
    }
}

/// The fire of the evening (or opening day) `day` at `t` minutes after its midnight (past 1440 reaches into
/// the next morning).
fn evening(seed: u64, place: u32, kind: RoomKind, day: u64, t: u32, open: (u32, u32)) -> Option<Fire> {
    match kind {
        RoomKind::Home => {
            if below(draw(seed, place, day, 0), 8) == 0 {
                return None;
            }
            let on = 1050 + below(draw(seed, place, day, 1), 90);
            let off = 1290 + below(draw(seed, place, day, 2), 120);
            span(on, off, 60, t)
        }
        RoomKind::Tavern => {
            let on = (990 + below(draw(seed, place, day, 3), 61)).max(open.0 % DAY);
            span(on, closing(open), 60, t)
        }
        RoomKind::Workshop => span(open.0 % DAY, closing(open), 30, t).map(|f| if f == Fire::Hearth { Fire::Forge } else { f }),
        RoomKind::Shrine | RoomKind::Store => None,
    }
}

/// Whether the fire of the room of `place` burns at `minute` of `day` (seed-pure, D2-1), and which. A home
/// lights its hearth between 17:30 and 19:00 and puts it out between 21:30 and 23:30, each evening its own
/// times, and one evening in eight it stays cold. The tavern lights at 17:00 plus or minus 30 minutes (not
/// before it opens) and burns to its closing; a workshop's forge burns from its opening to its closing
/// (`open` is the opening and closing minute of the room; homes ignore it). After a fire goes out come
/// embers: 60 minutes for a hearth, 30 for the forge.
pub fn hearth_state(seed: u64, place: u32, kind: RoomKind, day: u64, minute: u32, open: (u32, u32)) -> Option<Fire> {
    let m = minute % DAY;
    evening(seed, place, kind, day, m, open).or_else(|| day.checked_sub(1).and_then(|d| evening(seed, place, kind, d, m + DAY, open)))
}

/// Whether candles are lit in the room at `minute`: in the tavern from dusk (the light's fade above nothing)
/// to 23:00, at the shrine from dusk to its closing (`open`); nowhere else.
pub fn candles_lit(kind: RoomKind, minute: u32, open: (u32, u32)) -> bool {
    let m = minute % DAY;
    let dusk = crate::light::fade(m) > 0;
    let t = if m < 720 { m + DAY } else { m };
    match kind {
        RoomKind::Tavern => dusk && t < 23 * 60,
        RoomKind::Shrine => dusk && t < closing(open),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lighting::{albedo, lit};
    use crate::palette::FENCE;
    use platform::Rgb;

    const TAVERN: (u32, u32) = (10 * 60, 23 * 60 + 30);
    const SHRINE: (u32, u32) = (6 * 60, 21 * 60);
    const SHOP: (u32, u32) = (7 * 60, 18 * 60);

    fn plank(l: Light) -> Rgb {
        let v = lit(albedo(Sky::Clear, 1)[FENCE as usize], l);
        Rgb { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 }
    }

    fn luma(c: Rgb) -> i32 {
        (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
    }

    fn floor(l: Light) -> i32 {
        luma(plank(l))
    }

    /// The state of a home at the absolute minute `abs` of the world.
    fn home(place: u32, abs: u64) -> Option<Fire> {
        hearth_state(7, place, RoomKind::Home, abs / 1440, (abs % 1440) as u32, (0, 0))
    }

    #[test]
    fn hearths_burn_only_in_the_evening() {
        for place in 0..6 {
            for day in 1..40u64 {
                for m in (0..1440u32).step_by(7) {
                    for (kind, open) in [(RoomKind::Home, (0, 0)), (RoomKind::Tavern, TAVERN)] {
                        if hearth_state(7, place, kind, day, m, open).is_some() {
                            assert!(m >= 990 || m < 90, "{kind:?} burns at minute {m}");
                        }
                    }
                }
                assert_eq!(home(place, day * 1440 + 12 * 60), None);
            }
        }
    }

    #[test]
    fn houses_light_their_hearths_at_their_own_times() {
        let first = |place: u32, day: u64| (1000..1200u32).find(|&m| home(place, day * 1440 + m as u64) == Some(Fire::Hearth));
        let mut times = Vec::new();
        for place in 0..8 {
            for day in 1..20u64 {
                if let Some(m) = first(place, day) {
                    assert!((1050..1140).contains(&m), "lit at {m}");
                    times.push(m);
                }
            }
        }
        times.sort_unstable();
        times.dedup();
        assert!(times.len() >= 20, "only {} different times", times.len());
        // The same evening of the same house is the same twice, and two houses differ.
        assert_eq!(first(3, 9), first(3, 9));
        assert!((0..20u64).any(|d| first(1, d) != first(2, d)));
    }

    #[test]
    fn one_evening_in_eight_a_hearth_stays_cold() {
        let cold = (1..=800u64).filter(|&day| home(5, day * 1440 + 20 * 60).is_none()).count();
        assert!((70..=130).contains(&cold), "{cold} cold evenings of 800");
    }

    #[test]
    fn embers_follow_the_fire_for_an_hour() {
        let mut checked = 0;
        for day in 1..40u64 {
            let base = day * 1440;
            let Some(off) = (1290..1500u64).find(|&m| home(2, base + m) == Some(Fire::Embers)) else { continue };
            assert_eq!(home(2, base + off - 1), Some(Fire::Hearth));
            assert_eq!(home(2, base + off + 59), Some(Fire::Embers));
            assert_eq!(home(2, base + off + 60), None);
            checked += 1;
        }
        assert!(checked > 20, "{checked} evenings with embers");
        // The forge burns while the workshop is open and leaves embers for half an hour after closing.
        let forge = |m: u32| hearth_state(7, 1, RoomKind::Workshop, 5, m, SHOP);
        assert_eq!(forge(9 * 60), Some(Fire::Forge));
        assert_eq!(forge(18 * 60), Some(Fire::Embers));
        assert_eq!(forge(18 * 60 + 29), Some(Fire::Embers));
        assert_eq!(forge(18 * 60 + 30), None);
        assert_eq!(forge(3 * 60), None);
        // The tavern burns to its closing, then embers for an hour, across midnight.
        let tavern = |m: u32| hearth_state(7, 1, RoomKind::Tavern, 5, m, TAVERN);
        assert_eq!(tavern(22 * 60), Some(Fire::Hearth));
        assert_eq!(tavern(23 * 60 + 29), Some(Fire::Hearth));
        assert_eq!(tavern(23 * 60 + 30), Some(Fire::Embers));
        assert_eq!(tavern(29), Some(Fire::Embers));
        assert_eq!(tavern(30), None);
        assert_eq!(hearth_state(7, 1, RoomKind::Shrine, 5, 20 * 60, SHRINE), None);
    }

    #[test]
    fn a_room_at_night_is_almost_black() {
        for moon in [0, 256] {
            for minute in [21 * 60, 22 * 60, 23 * 60 + 59, 60, 2 * 60, 4 * 60, 5 * 60 - 1, 5 * 60] {
                let r = room_light(minute, moon, Sky::Clear, 1);
                let v = floor(r.ambient);
                assert!((8..=10).contains(&v), "floor luma {v} at {minute} with the moon at {moon}");
            }
        }
        let moonlit = room_light(2 * 60, 256, Sky::Clear, 1);
        let v = floor(moonlit.ambient.add(moonlit.window));
        assert!((15..=20).contains(&v), "moonlit window {v}");
        let dark = room_light(2 * 60, 0, Sky::Clear, 1);
        assert_eq!(dark.window, Light::default());
    }

    #[test]
    fn a_window_lets_the_noon_in() {
        let noon = room_light(12 * 60, 0, Sky::Clear, 1);
        let ambient = floor(noon.ambient);
        let sill = floor(noon.ambient.add(noon.window));
        assert!((45..=55).contains(&ambient), "ambient at noon {ambient}");
        assert!((120..=140).contains(&sill), "sill at noon {sill}");
        // At 17:00 the window gives 0.8 of noon's, and warmer.
        let five = room_light(17 * 60, 0, Sky::Clear, 1);
        let (w5, w12) = (floor(five.window), floor(noon.window));
        assert!(w5 * 100 >= w12 * 75 && w5 * 100 <= w12 * 85, "window at 17:00 {w5} against noon {w12}");
        let warm = |l: Light| l.r as u32 * 256 / (l.b as u32 + 1);
        assert!(warm(five.window) > warm(noon.window));
        // A fog holds the sun back.
        assert!(floor(room_light(12 * 60, 0, Sky::Fog, 1).window) < w12);
    }

    #[test]
    fn fire_keeps_its_warmth() {
        for kind in [Fire::Hearth, Fire::Forge, Fire::Candle, Fire::Embers] {
            for flicker in [0, 128, 255] {
                let c = plank(fire_light(kind, flicker));
                assert!(c.r > c.g && c.g > c.b, "{kind:?} at {flicker}: {c:?}");
            }
        }
        let hearth = fire_light(Fire::Hearth, 128);
        assert!((170..=200).contains(&floor(hearth)), "hearth {}", floor(hearth));
        for flicker in [0, 255] {
            assert!((160..=205).contains(&floor(fire_light(Fire::Hearth, flicker))));
        }
        let candle = floor(fire_light(Fire::Candle, 128));
        assert!((120..=140).contains(&candle), "candle {candle}");
        // The light's own luma: the forge has 1.2 times the hearth's, and is redder.
        let own = |l: Light| (l.r as u32 * 30 + l.g as u32 * 59 + l.b as u32 * 11) / 100;
        let forge = fire_light(Fire::Forge, 128);
        let ratio = own(forge) * 100 / own(hearth);
        assert!((115..=125).contains(&ratio), "forge ratio {ratio}");
        let red = |l: Light| l.r as u32 * 256 / (l.r as u32 + l.g as u32 + l.b as u32);
        assert!(red(forge) > red(hearth));
        // Embers: 0.2 of the hearth, deep red.
        let embers = fire_light(Fire::Embers, 128);
        let ratio = floor(embers) * 100 / floor(hearth);
        assert!((15..=25).contains(&ratio), "embers ratio {ratio}");
        assert!(embers.r > embers.g * 8 && embers.b == 0);
        // The flicker moves the light by at most 10 per cent.
        let (lo, hi) = (fire_light(Fire::Hearth, 0).r as u32, fire_light(Fire::Hearth, 255).r as u32);
        assert!(lo * 100 >= hearth.r as u32 * 90 && hi * 100 <= hearth.r as u32 * 110, "{lo} {hi}");
    }

    #[test]
    fn candles_light_from_dusk() {
        let at = |kind, h: u32, m: u32| candles_lit(kind, h * 60 + m, if kind == RoomKind::Shrine { SHRINE } else { TAVERN });
        for kind in [RoomKind::Tavern, RoomKind::Shrine] {
            assert!(!at(kind, 12, 0), "{kind:?} at noon");
            assert!(!at(kind, 17, 0), "{kind:?} at 17:00");
            assert!(at(kind, 19, 0), "{kind:?} at 19:00");
            assert!(at(kind, 20, 30), "{kind:?} at 20:30");
            assert!(!at(kind, 7, 0), "{kind:?} at 07:00");
        }
        assert!(at(RoomKind::Tavern, 22, 30));
        assert!(!at(RoomKind::Tavern, 23, 30));
        assert!(!at(RoomKind::Tavern, 3, 0));
        assert!(!at(RoomKind::Shrine, 21, 30));
        assert!(!at(RoomKind::Shrine, 3, 0));
        for kind in [RoomKind::Home, RoomKind::Workshop, RoomKind::Store] {
            assert!(!candles_lit(kind, 21 * 60, TAVERN));
        }
    }
}
